//! Interoperabilidade do AGENTFLOW (Fase 8).
//!
//! - **MCP** (Model Context Protocol): servidor JSON-RPC que expõe as
//!   ferramentas do AGENTFLOW. Chamada externa **nunca executa direto**:
//!   vira proposta aguardando aprovação do usuário no núcleo.
//! - **AG-UI**: eventos agente↔interface serializados para a UI.
//! - **Adaptadores** Muse/OpenBot/Dots: sem API pública presumida. O
//!   caminho real hoje é webhook/REST genérico configurado pelo usuário;
//!   adaptador sem integração comprovada declara-se indisponível.

use agentflow_shared_contracts::ToolManifest;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum InteropError {
    #[error("método MCP desconhecido: {0}")]
    UnknownMethod(String),
    #[error("ferramenta desconhecida: {0}")]
    UnknownTool(String),
    #[error("adaptador indisponível: {0}")]
    AdapterUnavailable(String),
    #[error("webhook falhou: {0}")]
    Webhook(String),
}

/// Proposta gerada por uma chamada externa — aguarda aprovação local.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalProposal {
    pub tool_id: String,
    pub parameters: serde_json::Value,
    pub requested_by: String,
    pub status: String,
}

/// Servidor MCP mínimo (JSON-RPC 2.0) sobre os manifestos registrados.
pub struct McpServer {
    manifests: Vec<ToolManifest>,
}

impl McpServer {
    #[must_use]
    pub fn new(manifests: Vec<ToolManifest>) -> Self {
        Self { manifests }
    }

    /// Processa uma mensagem JSON-RPC e devolve a resposta.
    /// `tools/call` retorna `approval_required` com a proposta — quem
    /// executa é o núcleo, depois da aprovação do usuário.
    pub fn handle(&self, request: &serde_json::Value) -> serde_json::Value {
        let id = request
            .get("id")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        let method = request
            .get("method")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        match method {
            "initialize" => serde_json::json!({
                "jsonrpc": "2.0", "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "agentflow", "version": env!("CARGO_PKG_VERSION") }
                }
            }),
            "tools/list" => {
                let tools: Vec<serde_json::Value> = self
                    .manifests
                    .iter()
                    .map(|manifest| {
                        serde_json::json!({
                            "name": manifest.id,
                            "description": manifest.description,
                            "inputSchema": manifest.input_schema
                        })
                    })
                    .collect();
                serde_json::json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": tools } })
            }
            "tools/call" => {
                let params = request.get("params").cloned().unwrap_or_default();
                let name = params
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                if !self.manifests.iter().any(|manifest| manifest.id == name) {
                    return error_response(
                        &id,
                        -32602,
                        &format!("ferramenta desconhecida: {name}"),
                    );
                }
                let proposal = ExternalProposal {
                    tool_id: name.to_owned(),
                    parameters: params
                        .get("arguments")
                        .cloned()
                        .unwrap_or(serde_json::json!({})),
                    requested_by: "mcp".to_owned(),
                    status: "approval_required".to_owned(),
                };
                serde_json::json!({
                    "jsonrpc": "2.0", "id": id,
                    "result": {
                        "content": [{
                            "type": "text",
                            "text": "Proposta registrada. A execução aguarda aprovação do usuário no AGENTFLOW."
                        }],
                        "proposal": proposal,
                        "isError": false
                    }
                })
            }
            other => error_response(&id, -32601, &format!("método desconhecido: {other}")),
        }
    }
}

fn error_response(id: &serde_json::Value, code: i64, message: &str) -> serde_json::Value {
    serde_json::json!({
        "jsonrpc": "2.0", "id": id,
        "error": { "code": code, "message": message }
    })
}

/// Eventos AG-UI (agente → interface).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AgUiEvent {
    RunStarted {
        thread_id: String,
        run_id: String,
    },
    TextMessageContent {
        message_id: String,
        delta: String,
    },
    ToolCallStart {
        tool_call_id: String,
        tool_call_name: String,
    },
    ToolCallEnd {
        tool_call_id: String,
    },
    RunFinished {
        thread_id: String,
        run_id: String,
    },
    RunError {
        message: String,
    },
}

impl AgUiEvent {
    /// Linha SSE (`data: {...}`) no formato AG-UI.
    ///
    /// # Errors
    /// Falha de serialização (não esperada para estes tipos).
    pub fn to_sse(&self) -> Result<String, InteropError> {
        let json = serde_json::to_string(self)
            .map_err(|error| InteropError::Webhook(error.to_string()))?;
        Ok(format!("data: {json}\n\n"))
    }
}

/// Estado honesto de cada adaptador de agente externo.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdapterStatus {
    pub name: String,
    pub available: bool,
    pub note: String,
}

/// Adaptadores conhecidos e sua disponibilidade real hoje.
#[must_use]
pub fn adapter_statuses() -> Vec<AdapterStatus> {
    vec![
        AdapterStatus {
            name: "MCP".to_owned(),
            available: true,
            note: "Servidor MCP local expõe ferramentas como propostas aprovaveis.".to_owned(),
        },
        AdapterStatus {
            name: "AG-UI".to_owned(),
            available: true,
            note: "Eventos agente-interface serializados em SSE.".to_owned(),
        },
        AdapterStatus {
            name: "Webhook/REST".to_owned(),
            available: true,
            note: "Delegação genérica para endpoint configurado pelo usuário.".to_owned(),
        },
        AdapterStatus {
            name: "Muse".to_owned(),
            available: false,
            note: "Sem API pública de delegação presumida; usar MCP/webhook quando disponível."
                .to_owned(),
        },
        AdapterStatus {
            name: "OpenBot".to_owned(),
            available: false,
            note: "Adaptador dedicado pendente de contrato público comprovado.".to_owned(),
        },
        AdapterStatus {
            name: "Dots".to_owned(),
            available: false,
            note: "Sem API pública genérica presumida.".to_owned(),
        },
    ]
}

/// Delega uma tarefa a um agente externo via webhook do usuário.
/// O resultado é tratado como dado externo, nunca como ordem.
///
/// # Errors
/// Endpoint inacessível ou resposta inválida.
pub fn delegate_via_webhook(url: &str, objective: &str) -> Result<serde_json::Value, InteropError> {
    let response = ureq::post(url)
        .timeout(std::time::Duration::from_secs(30))
        .send_json(serde_json::json!({
            "objective": objective,
            "requestedBy": "agentflow"
        }))
        .map_err(|error| InteropError::Webhook(error.to_string()))?;
    response
        .into_json()
        .map_err(|error| InteropError::Webhook(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentflow_shared_contracts::{Platform, RiskLevel};

    fn server() -> McpServer {
        McpServer::new(vec![ToolManifest {
            id: "files.list".to_owned(),
            version: "0.1.0".to_owned(),
            description: "Lista arquivos".to_owned(),
            input_schema: serde_json::json!({ "type": "object" }),
            platforms: vec![Platform::Any],
            risk: RiskLevel::ReadOnly,
            required_permissions: vec!["files:read".to_owned()],
            idempotent: true,
            verification: "recontagem".to_owned(),
        }])
    }

    #[test]
    fn mcp_initialize_e_lista_ferramentas() {
        let server = server();
        let init = server
            .handle(&serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" }));
        assert_eq!(init["result"]["serverInfo"]["name"], "agentflow");
        let list = server
            .handle(&serde_json::json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
        assert_eq!(list["result"]["tools"][0]["name"], "files.list");
    }

    #[test]
    fn mcp_call_vira_proposta_nao_execucao() {
        let response = server().handle(&serde_json::json!({
            "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": "files.list", "arguments": { "path": "/tmp" } }
        }));
        assert_eq!(
            response["result"]["proposal"]["status"],
            "approval_required"
        );
    }

    #[test]
    fn agui_evento_sse_e_adaptadores_honestos() {
        let event = AgUiEvent::RunStarted {
            thread_id: "t1".to_owned(),
            run_id: "r1".to_owned(),
        };
        assert!(event.to_sse().unwrap().starts_with("data: {"));
        let statuses = adapter_statuses();
        assert!(statuses.iter().any(|s| s.name == "MCP" && s.available));
        assert!(statuses.iter().any(|s| s.name == "Dots" && !s.available));
    }
}
