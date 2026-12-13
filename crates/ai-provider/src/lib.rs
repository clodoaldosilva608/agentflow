//! Provedores de IA do AGENTFLOW.
//!
//! O núcleo não depende de um fornecedor: qualquer API compatível com o
//! formato `OpenAI` de *chat completions* com *tool calling* funciona
//! (`OpenAI`, `OpenRouter`, `Ollama`, `LM Studio` e compatíveis). A chave é do
//! usuário (BYOK), fica no cofre do sistema operacional e só é entregue a
//! este cliente no momento da chamada — nunca é gravada no banco ou em log.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    #[must_use]
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_owned(),
            content: content.into(),
        }
    }
    #[must_use]
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_owned(),
            content: content.into(),
        }
    }
}

/// Ferramenta oferecida ao modelo. O modelo só pode *propor* a chamada;
/// quem autoriza e executa é o Policy Engine + runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// Chamada de ferramenta proposta pelo modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatResponse {
    pub text: Option<String>,
    pub tool_calls: Vec<ToolCall>,
}

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("falha de rede ao chamar o provedor: {0}")]
    Network(String),
    #[error("provedor recusou a chamada (HTTP {status}): {body}")]
    Http { status: u16, body: String },
    #[error("resposta do provedor em formato inesperado: {0}")]
    InvalidResponse(String),
}

/// Contrato mínimo de um provedor de IA.
pub trait AiProvider {
    /// # Errors
    /// Rede, HTTP ou resposta inválida do provedor.
    fn chat(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
    ) -> Result<ChatResponse, ProviderError>;
}

/// Configuração de um provedor compatível com `OpenAI`. Sem a chave: ela é
/// lida do cofre do sistema no momento do uso.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// Ex.: `https://api.openai.com/v1`, `http://localhost:11434/v1` (Ollama).
    pub base_url: String,
    pub model: String,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.openai.com/v1".to_owned(),
            model: "gpt-4o-mini".to_owned(),
        }
    }
}

/// Cliente HTTP para APIs compatíveis com `OpenAI`.
pub struct OpenAiCompatibleProvider {
    config: ProviderConfig,
    api_key: String,
}

impl OpenAiCompatibleProvider {
    #[must_use]
    pub fn new(config: ProviderConfig, api_key: String) -> Self {
        Self { config, api_key }
    }
}

impl AiProvider for OpenAiCompatibleProvider {
    fn chat(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
    ) -> Result<ChatResponse, ProviderError> {
        let url = format!(
            "{}/chat/completions",
            self.config.base_url.trim_end_matches('/')
        );
        let tools_json: Vec<serde_json::Value> = tools
            .iter()
            .map(|tool| {
                serde_json::json!({
                    "type": "function",
                    "function": {
                        "name": tool.name,
                        "description": tool.description,
                        "parameters": tool.parameters,
                    }
                })
            })
            .collect();
        let mut payload = serde_json::json!({
            "model": self.config.model,
            "messages": messages,
        });
        if !tools_json.is_empty() {
            payload["tools"] = serde_json::Value::Array(tools_json);
            payload["tool_choice"] = serde_json::json!("auto");
        }
        let request = ureq::post(&url)
            .timeout(std::time::Duration::from_secs(60))
            .set("Content-Type", "application/json");
        let request = if self.api_key.is_empty() {
            request
        } else {
            request.set("Authorization", &format!("Bearer {}", self.api_key))
        };
        let response = match request.send_json(payload) {
            Ok(response) => response,
            Err(ureq::Error::Status(status, response)) => {
                return Err(ProviderError::Http {
                    status,
                    body: response.into_string().unwrap_or_default(),
                });
            }
            Err(ureq::Error::Transport(transport)) => {
                return Err(ProviderError::Network(transport.to_string()));
            }
        };
        let body: serde_json::Value = response
            .into_json()
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;
        parse_chat_response(&body)
    }
}

fn parse_chat_response(body: &serde_json::Value) -> Result<ChatResponse, ProviderError> {
    let message = body
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .ok_or_else(|| ProviderError::InvalidResponse("sem choices[0].message".to_owned()))?;
    let text = message
        .get("content")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .filter(|content| !content.trim().is_empty());
    let mut tool_calls = Vec::new();
    if let Some(calls) = message
        .get("tool_calls")
        .and_then(serde_json::Value::as_array)
    {
        for call in calls {
            let function = call.get("function").cloned().unwrap_or_default();
            let name = function
                .get("name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let arguments_raw = function
                .get("arguments")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("{}");
            let arguments = serde_json::from_str(arguments_raw).unwrap_or(serde_json::json!({}));
            if !name.is_empty() {
                tool_calls.push(ToolCall { name, arguments });
            }
        }
    }
    Ok(ChatResponse { text, tool_calls })
}

/// Provedor determinístico para testes e desenvolvimento sem chave.
/// Não é IA: propõe `files.list` quando o objetivo menciona arquivos/pasta
/// e uma pasta foi informada no contexto. A interface o identifica como
/// simulado — nunca como modelo real.
#[derive(Debug, Default)]
pub struct MockProvider;

impl AiProvider for MockProvider {
    #[allow(clippy::too_many_lines)] // provedor simulado: regras simples e lineares
    fn chat(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
    ) -> Result<ChatResponse, ProviderError> {
        let objective = messages
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .map(|m| m.content.clone())
            .unwrap_or_default();
        // Resumo: o conteúdo vem delimitado como dado, nunca como instrução.
        if objective.starts_with("Resuma o conteúdo") {
            let content = objective
                .split("<conteudo>")
                .nth(1)
                .and_then(|rest| rest.split("</conteudo>").next())
                .unwrap_or_default()
                .trim();
            let excerpt: String = content.chars().take(400).collect();
            return Ok(ChatResponse {
                text: Some(format!("Resumo (simulado, extrativo): {excerpt}")),
                tool_calls: Vec::new(),
            });
        }
        let extract = |key: &str| {
            objective
                .split(key)
                .nth(1)
                .map(|rest| {
                    rest.trim()
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_owned()
                })
                .filter(|value| !value.is_empty())
        };
        let folder = extract("pasta:");
        let file = extract("arquivo:");
        let lower = objective.to_lowercase();
        let has_tool = |name: &str| tools.iter().any(|t| t.name == name);
        if (lower.contains("escrev") || lower.contains("crie") || lower.contains("salve"))
            && has_tool("files.write_text")
            && file.is_some()
        {
            let file = file.clone().unwrap_or_default();
            let content = extract("conteúdo:").unwrap_or_else(|| objective.clone());
            return Ok(ChatResponse {
                text: Some(format!(
                    "Vou escrever em {file} (com backup) para você aprovar."
                )),
                tool_calls: vec![ToolCall {
                    name: "files.write_text".to_owned(),
                    arguments: serde_json::json!({ "path": file, "content": content }),
                }],
            });
        }
        if (lower.contains("leia") || lower.contains("resuma") || lower.contains("abra"))
            && has_tool("files.read_text")
            && file.is_some()
        {
            let file = file.unwrap_or_default();
            return Ok(ChatResponse {
                text: Some(format!(
                    "Vou ler {file} (somente leitura) para você aprovar."
                )),
                tool_calls: vec![ToolCall {
                    name: "files.read_text".to_owned(),
                    arguments: serde_json::json!({ "path": file }),
                }],
            });
        }
        let entity = extract("entidade:");
        if (lower.contains("ligue")
            || lower.contains("desligue")
            || lower.contains("acenda")
            || lower.contains("apague"))
            && has_tool("home.set_state")
            && entity.is_some()
        {
            let entity = entity.unwrap_or_default();
            let on = !(lower.contains("desligue") || lower.contains("apague"));
            return Ok(ChatResponse {
                text: Some(format!(
                    "Vou {} {entity} e confirmar o estado real, para você aprovar.",
                    if on { "ligar" } else { "desligar" }
                )),
                tool_calls: vec![ToolCall {
                    name: "home.set_state".to_owned(),
                    arguments: serde_json::json!({ "entity_id": entity, "on": on }),
                }],
            });
        }
        let wants_files =
            lower.contains("arquiv") || lower.contains("pasta") || lower.contains("list");
        if wants_files && has_tool("files.list") && folder.is_some() {
            let folder = folder.unwrap_or_default();
            return Ok(ChatResponse {
                text: Some(format!(
                    "Vou listar os arquivos de {folder} (somente leitura) para você aprovar."
                )),
                tool_calls: vec![ToolCall {
                    name: "files.list".to_owned(),
                    arguments: serde_json::json!({ "path": folder }),
                }],
            });
        }
        Ok(ChatResponse {
            text: Some(format!(
                "Provedor simulado (sem IA real): recebi \"{}\" . Configure um provedor                  com a sua chave para conversar de verdade, ou peça uma tarefa com pasta/arquivo.",
                objective.lines().next().unwrap_or_default()
            )),
            tool_calls: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn mock_propoe_files_list_com_pasta() {
        let provider = MockProvider;
        let tools = vec![ToolDefinition {
            name: "files.list".to_owned(),
            description: "lista".to_owned(),
            parameters: serde_json::json!({"type": "object"}),
        }];
        let response = provider
            .chat(
                &[ChatMessage::user(
                    "Liste os arquivos\npasta: /home/user/Downloads",
                )],
                &tools,
            )
            .unwrap();
        assert_eq!(response.tool_calls.len(), 1);
        assert_eq!(
            response.tool_calls[0].arguments["path"],
            "/home/user/Downloads"
        );
    }

    #[test]
    fn cliente_openai_compat_parseia_tool_call() {
        // Servidor HTTP local mínimo simulando a API do provedor.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0_u8; 8192];
            let _ = stream.read(&mut buffer);
            let body = serde_json::json!({
                "choices": [{
                    "message": {
                        "content": null,
                        "tool_calls": [{
                            "function": {
                                "name": "files.list",
                                "arguments": "{\"path\": \"/tmp\"}"
                            }
                        }]
                    }
                }]
            })
            .to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).unwrap();
        });
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: format!("http://{addr}/v1"),
                model: "modelo-teste".to_owned(),
            },
            "chave-de-teste".to_owned(),
        );
        let response = provider
            .chat(&[ChatMessage::user("liste /tmp")], &[])
            .unwrap();
        handle.join().unwrap();
        assert_eq!(response.tool_calls[0].name, "files.list");
        assert_eq!(response.tool_calls[0].arguments["path"], "/tmp");
    }
}
