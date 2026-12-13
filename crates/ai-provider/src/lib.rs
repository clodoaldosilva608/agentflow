//! Provedores de IA do AGENTFLOW.
//!
//! O núcleo não depende de um fornecedor: qualquer API compatível com o
//! formato `OpenAI` de *chat completions* com *tool calling* funciona
//! (`OpenAI`, `OpenRouter`, `Ollama`, `LM Studio` e compatíveis). O
//! `Google Gemini` usa a **API nativa** (`generateContent` +
//! `functionDeclarations`, chave em `x-goog-api-key`): o endpoint
//! compatível com `OpenAI` do Google exige `Authorization`, que as chaves
//! novas do AI Studio (`AQ.…`) não podem usar — a chamada era recusada
//! com "Missing or invalid Authorization header". A chave é do usuário
//! (BYOK), fica no cofre do aparelho e só é entregue a este cliente no
//! momento da chamada — nunca é gravada no banco ou em log.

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
    #[error("{0}")]
    Unsupported(String),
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
    /// Id do provedor (`gemini`, `openai`, …). Define o protocolo: o
    /// Gemini usa a API nativa com a chave em `x-goog-api-key`; os
    /// demais, *chat completions* com Bearer.
    #[serde(default)]
    pub provider: String,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.openai.com/v1".to_owned(),
            model: "gpt-4o-mini".to_owned(),
            provider: "openai".to_owned(),
        }
    }
}

/// Remove espaços/quebras das pontas de uma chave colada. Chave colada
/// com espaço ou quebra de linha não pode falhar por isso.
#[must_use]
pub fn clean_api_key(raw: &str) -> String {
    raw.trim().to_owned()
}

/// Base da API **nativa** do Gemini (sem o sufixo `/openai` do endpoint
/// compatível, que não aceita as chaves novas `AQ.…`).
pub const GEMINI_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
/// Modelo padrão do Gemini. O anterior (`gemini-2.5-flash-lite`) deixou
/// de estar disponível para usuários novos; o próprio Google orienta
/// usar este.
pub const GEMINI_DEFAULT_MODEL: &str = "gemini-3.5-flash-lite";
const GEMINI_RETIRED_MODEL: &str = "gemini-2.5-flash-lite";

/// Este perfil/configuração é do Gemini? Pelo id do provedor ou pela
/// URL oficial — assim perfil antigo/personalizado apontando para o
/// Google também usa a API nativa.
#[must_use]
pub fn is_gemini(provider: &str, base_url: &str) -> bool {
    provider == "gemini" || base_url.contains("generativelanguage.googleapis.com")
}

/// Normaliza um perfil Gemini antigo para a API nativa: remove o
/// sufixo `/openai` da URL e troca o modelo aposentado pelo padrão
/// atual. Devolve `(base_url, model)` novos; fora do Gemini, devolve
/// os valores intactos. Não mexe na chave (ela nem passa por aqui).
#[must_use]
pub fn normalize_gemini(provider: &str, base_url: &str, model: &str) -> (String, String) {
    if !is_gemini(provider, base_url) {
        return (base_url.to_owned(), model.to_owned());
    }
    let trimmed = base_url.trim().trim_end_matches('/');
    let base = trimmed.strip_suffix("/openai").unwrap_or(trimmed);
    let base = if base.is_empty() {
        GEMINI_BASE_URL.to_owned()
    } else {
        base.to_owned()
    };
    let model = if model.trim() == GEMINI_RETIRED_MODEL {
        GEMINI_DEFAULT_MODEL.to_owned()
    } else {
        model.to_owned()
    };
    (base, model)
}

/// Reconhece o provedor pelo formato da chave, para a interface
/// configurar tudo sozinha ao colar. `None` = formato desconhecido
/// (não bloqueia: o usuário mantém o provedor escolhido/personalizado).
/// As chaves novas do Google AI Studio começam com `AQ.` (auth keys,
/// substituindo as antigas `AIza…`) — os dois formatos são Gemini.
#[must_use]
pub fn detect_provider_from_key(raw_key: &str) -> Option<&'static str> {
    let key = raw_key.trim();
    if key.starts_with("AQ.") || key.starts_with("AIza") {
        Some("gemini")
    } else if key.starts_with("sk-ant-") {
        Some("anthropic")
    } else if key.starts_with("sk-or-") {
        Some("openrouter")
    } else if key.starts_with("gsk_") {
        Some("groq")
    } else if key.starts_with("sk-") {
        Some("openai")
    } else {
        None
    }
}

/// Cliente HTTP para APIs compatíveis com `OpenAI`.
pub struct OpenAiCompatibleProvider {
    config: ProviderConfig,
    api_key: String,
}

impl OpenAiCompatibleProvider {
    #[must_use]
    pub fn new(mut config: ProviderConfig, api_key: String) -> Self {
        // Perfil Gemini antigo (endpoint /openai, modelo aposentado)
        // funciona sem o usuário reconfigurar nada.
        let (base_url, model) = normalize_gemini(&config.provider, &config.base_url, &config.model);
        config.base_url = base_url;
        config.model = model;
        Self {
            config,
            api_key: {
                let owned = api_key;
                clean_api_key(&owned)
            },
        }
    }

    fn is_gemini(&self) -> bool {
        is_gemini(&self.config.provider, &self.config.base_url)
    }

    /// Erro HTTP legível e curto: extrai `error.message` do JSON do
    /// provedor (sem despejar o corpo cru na tela) e remove qualquer
    /// eco da chave.
    fn http_error(&self, status: u16, body: &str) -> ProviderError {
        ProviderError::Http {
            status,
            body: extract_error_message(body)
                .map_or_else(|| self.scrub(body), |message| self.scrub(&message)),
        }
    }

    /// Aplica a autenticação correta do provedor. A chave nunca é logada.
    fn authorize(&self, request: ureq::Request) -> ureq::Request {
        if self.api_key.is_empty() {
            request
        } else if self.is_gemini() {
            request.set("x-goog-api-key", &self.api_key)
        } else {
            request.set("Authorization", &format!("Bearer {}", self.api_key))
        }
    }
}

impl AiProvider for OpenAiCompatibleProvider {
    fn chat(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
    ) -> Result<ChatResponse, ProviderError> {
        if self.is_gemini() {
            return self.chat_gemini_native(messages, tools);
        }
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
        let request = self.authorize(request);
        let response = match request.send_json(payload) {
            Ok(response) => response,
            Err(ureq::Error::Status(status, response)) => {
                return Err(self.http_error(status, &response.into_string().unwrap_or_default()));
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

/// Nome de função aceito pelo Gemini: letras, números, `_` e `-`
/// (sem ponto). `files.list` vira `files_list` na ida e volta ao
/// nome original na resposta, pelo mapa das ferramentas oferecidas.
fn gemini_function_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Converte um JSON Schema simples para o formato do Gemini: tipos em
/// maiúsculas (`OBJECT`, `STRING`, …) e só as chaves que a API aceita.
fn gemini_schema(schema: &serde_json::Value) -> serde_json::Value {
    let Some(object) = schema.as_object() else {
        return serde_json::json!({ "type": "OBJECT", "properties": {} });
    };
    let mut out = serde_json::Map::new();
    let kind = object
        .get("type")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("object")
        .to_uppercase();
    out.insert("type".to_owned(), serde_json::json!(kind));
    if let Some(description) = object.get("description") {
        out.insert("description".to_owned(), description.clone());
    }
    if let Some(properties) = object
        .get("properties")
        .and_then(serde_json::Value::as_object)
    {
        let converted: serde_json::Map<String, serde_json::Value> = properties
            .iter()
            .map(|(key, value)| (key.clone(), gemini_schema(value)))
            .collect();
        out.insert(
            "properties".to_owned(),
            serde_json::Value::Object(converted),
        );
    }
    if let Some(required) = object.get("required") {
        out.insert("required".to_owned(), required.clone());
    }
    if let Some(items) = object.get("items") {
        out.insert("items".to_owned(), gemini_schema(items));
    }
    if let Some(values) = object.get("enum") {
        out.insert("enum".to_owned(), values.clone());
    }
    serde_json::Value::Object(out)
}

/// Extrai a mensagem curta de um corpo de erro JSON (`error.message`,
/// inclusive no formato em lista do Google). `None` se não houver.
fn extract_error_message(body: &str) -> Option<String> {
    let parsed: serde_json::Value = serde_json::from_str(body).ok()?;
    let root = parsed
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or(&parsed);
    root.get("error")?
        .get("message")?
        .as_str()
        .map(str::to_owned)
}

impl OpenAiCompatibleProvider {
    /// Chat pela API nativa do Gemini:
    /// `POST {base}/models/{model}:generateContent`, chave só em
    /// `x-goog-api-key` (sem `Authorization` — é o que as chaves novas
    /// `AQ.…` exigem). Ferramentas vão como `functionDeclarations` e
    /// voltam como `functionCall`, mapeadas ao nome original.
    fn chat_gemini_native(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
    ) -> Result<ChatResponse, ProviderError> {
        let base = self.config.base_url.trim_end_matches('/');
        let model = self
            .config
            .model
            .trim()
            .strip_prefix("models/")
            .unwrap_or(self.config.model.trim());
        let url = format!("{base}/models/{model}:generateContent");

        let system_text: Vec<&str> = messages
            .iter()
            .filter(|message| message.role == "system")
            .map(|message| message.content.as_str())
            .collect();
        let contents: Vec<serde_json::Value> = messages
            .iter()
            .filter(|message| message.role != "system")
            .map(|message| {
                serde_json::json!({
                    "role": if message.role == "assistant" { "model" } else { "user" },
                    "parts": [{ "text": message.content }],
                })
            })
            .collect();
        let mut payload = serde_json::json!({
            "contents": if contents.is_empty() {
                vec![serde_json::json!({"role": "user", "parts": [{"text": ""}]})]
            } else {
                contents
            },
            "generationConfig": { "temperature": 0.7, "maxOutputTokens": 2048 },
        });
        if !system_text.is_empty() {
            payload["systemInstruction"] = serde_json::json!({
                "parts": [{ "text": system_text.join("\n\n") }],
            });
        }
        if !tools.is_empty() {
            let declarations: Vec<serde_json::Value> = tools
                .iter()
                .map(|tool| {
                    let mut declaration = serde_json::json!({
                        "name": gemini_function_name(&tool.name),
                        "description": tool.description,
                    });
                    let schema = gemini_schema(&tool.parameters);
                    let has_properties = schema
                        .get("properties")
                        .and_then(serde_json::Value::as_object)
                        .is_some_and(|properties| !properties.is_empty());
                    if has_properties {
                        declaration["parameters"] = schema;
                    }
                    declaration
                })
                .collect();
            payload["tools"] = serde_json::json!([{ "functionDeclarations": declarations }]);
            payload["toolConfig"] = serde_json::json!({
                "functionCallingConfig": { "mode": "AUTO" },
            });
        }

        let request = ureq::post(&url)
            .timeout(std::time::Duration::from_secs(60))
            .set("Content-Type", "application/json");
        let request = self.authorize(request);
        let response = match request.send_json(payload) {
            Ok(response) => response,
            Err(ureq::Error::Status(status, response)) => {
                return Err(self.http_error(status, &response.into_string().unwrap_or_default()));
            }
            Err(ureq::Error::Transport(transport)) => {
                return Err(ProviderError::Network(transport.to_string()));
            }
        };
        let body: serde_json::Value = response
            .into_json()
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;
        parse_gemini_response(&body, tools)
    }
}

fn parse_gemini_response(
    body: &serde_json::Value,
    tools: &[ToolDefinition],
) -> Result<ChatResponse, ProviderError> {
    if let Some(reason) = body
        .get("promptFeedback")
        .and_then(|feedback| feedback.get("blockReason"))
        .and_then(serde_json::Value::as_str)
    {
        return Err(ProviderError::InvalidResponse(format!(
            "o Gemini bloqueou a resposta ({reason})"
        )));
    }
    let candidate = body
        .get("candidates")
        .and_then(|candidates| candidates.get(0))
        .ok_or_else(|| {
            ProviderError::InvalidResponse("resposta do Gemini sem candidates".to_owned())
        })?;
    let parts = candidate
        .get("content")
        .and_then(|content| content.get("parts"))
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut text = String::new();
    let mut tool_calls = Vec::new();
    for part in &parts {
        if let Some(chunk) = part.get("text").and_then(serde_json::Value::as_str) {
            text.push_str(chunk);
        }
        if let Some(call) = part.get("functionCall") {
            let called = call
                .get("name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            // Volta ao nome original da ferramenta (files_list -> files.list).
            let name = tools
                .iter()
                .find(|tool| gemini_function_name(&tool.name) == called)
                .map_or_else(|| called.to_owned(), |tool| tool.name.clone());
            let arguments = call
                .get("args")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({}));
            if !name.is_empty() {
                tool_calls.push(ToolCall { name, arguments });
            }
        }
    }
    let text = if text.trim().is_empty() {
        None
    } else {
        Some(text)
    };
    if text.is_none() && tool_calls.is_empty() {
        let finish = candidate
            .get("finishReason")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("sem conteúdo");
        return Err(ProviderError::InvalidResponse(format!(
            "o Gemini não devolveu texto nem proposta de ferramenta ({finish})"
        )));
    }
    Ok(ChatResponse { text, tool_calls })
}

// ---------- Voz: transcrição e síntese (Gemini nativo) ----------
// O WebView Android do Tauri não oferece SpeechRecognition/
// speechSynthesis confiáveis; por isso a voz é real de ponta a ponta:
// o app grava o áudio, transcreve com o provedor ativo (Gemini, via
// inlineData) e sintetiza a resposta (Gemini TTS). Provedor sem áudio
// devolve Unsupported — a interface avisa, sem fingir.

/// Modelo de síntese de voz do Gemini.
pub const GEMINI_TTS_MODEL: &str = "gemini-2.5-flash-preview-tts";
/// Teto do áudio gravado aceito para transcrição (bytes decodificados).
pub const MAX_AUDIO_BYTES: usize = 15 * 1024 * 1024;
/// Teto de caracteres falados por resposta (resumo curto, sem travar).
pub const MAX_SPOKEN_CHARS: usize = 500;

/// Áudio sintetizado pronto para tocar no app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechAudio {
    pub audio_base64: String,
    pub mime_type: String,
}

/// Mimes de gravação aceitos. O app grava WAV (PCM) via Web Audio —
/// formato que o Gemini aceita — e aparelhos que só oferecem
/// `MediaRecorder` pode mandar webm/mp4/ogg, declarados como são.
const AUDIO_MIMES: [&str; 10] = [
    "audio/wav",
    "audio/x-wav",
    "audio/mpeg",
    "audio/mp3",
    "audio/aiff",
    "audio/aac",
    "audio/ogg",
    "audio/flac",
    "audio/webm",
    "audio/mp4",
];

/// Normaliza e valida o mime do áudio gravado (remove parâmetros como
/// `;codecs=opus`, que o Gemini não espera no `mimeType`).
///
/// # Errors
/// Mime fora da lista de formatos de áudio aceitos.
pub fn validate_audio_mime(raw: &str) -> Result<String, ProviderError> {
    let mime = raw
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    if AUDIO_MIMES.contains(&mime.as_str()) {
        Ok(mime)
    } else {
        Err(ProviderError::Unsupported(format!(
            "formato de áudio não suportado para transcrição: {raw}"
        )))
    }
}

/// Valida mime e tamanho do áudio em base64 antes de enviar.
///
/// # Errors
/// Mime inválido, base64 inválido ou áudio acima do teto.
pub fn validate_audio(audio_base64: &str, mime: &str) -> Result<String, ProviderError> {
    let mime = validate_audio_mime(mime)?;
    let decoded = base64_decode(audio_base64).ok_or_else(|| {
        ProviderError::InvalidResponse("áudio gravado inválido (base64)".to_owned())
    })?;
    if decoded.is_empty() {
        return Err(ProviderError::InvalidResponse(
            "gravação vazia; fale um pouco mais e tente de novo".to_owned(),
        ));
    }
    if decoded.len() > MAX_AUDIO_BYTES {
        return Err(ProviderError::Unsupported(
            "gravação longa demais para transcrever; fale em frases mais curtas".to_owned(),
        ));
    }
    Ok(mime)
}

/// Texto que será falado: no máximo [`MAX_SPOKEN_CHARS`] caracteres,
/// cortando numa fronteira de frase/palavra quando possível.
#[must_use]
pub fn spoken_text(text: &str) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() <= MAX_SPOKEN_CHARS {
        return clean;
    }
    let mut cut = String::new();
    for ch in clean.chars() {
        if cut.chars().count() >= MAX_SPOKEN_CHARS {
            break;
        }
        cut.push(ch);
    }
    if let Some(pos) = cut.rfind(['.', '!', '?']) {
        cut.truncate(pos + 1);
    } else if let Some(pos) = cut.rfind(' ') {
        cut.truncate(pos);
    }
    cut.trim().to_owned()
}

fn transcribe_payload(mime: &str, audio_base64: &str) -> serde_json::Value {
    serde_json::json!({
        "contents": [{
            "role": "user",
            "parts": [
                { "text": "Transcreva o áudio a seguir em português brasileiro, exatamente como foi falado, sem comentários, sem aspas e sem marcas de tempo. Se não houver fala compreensível, responda apenas: [sem fala]" },
                { "inlineData": { "mimeType": mime, "data": audio_base64 } },
            ],
        }],
        "generationConfig": { "temperature": 0.0, "maxOutputTokens": 1024 },
    })
}

fn parse_transcription(body: &serde_json::Value) -> Result<String, ProviderError> {
    let response = parse_gemini_response(body, &[])?;
    let text = response.text.unwrap_or_default().trim().to_owned();
    if text.is_empty() || text == "[sem fala]" {
        return Err(ProviderError::InvalidResponse(
            "não entendi a fala; aproxime o celular e tente de novo".to_owned(),
        ));
    }
    Ok(text)
}

fn tts_payload(text: &str) -> serde_json::Value {
    serde_json::json!({
        "contents": [{
            "role": "user",
            "parts": [{ "text": format!("Diga em português brasileiro, com voz natural e ritmo calmo: {text}") }],
        }],
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": {
                "voiceConfig": {
                    "prebuiltVoiceConfig": { "voiceName": "Kore" }
                }
            }
        },
    })
}

fn parse_tts(body: &serde_json::Value) -> Result<SpeechAudio, ProviderError> {
    let parts = body
        .get("candidates")
        .and_then(|candidates| candidates.get(0))
        .and_then(|candidate| candidate.get("content"))
        .and_then(|content| content.get("parts"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| {
            ProviderError::InvalidResponse("resposta de voz do Gemini sem áudio".to_owned())
        })?;
    for part in parts {
        if let Some(inline) = part.get("inlineData") {
            let data = inline
                .get("data")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            let mime = inline
                .get("mimeType")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            if data.is_empty() {
                continue;
            }
            // O Gemini TTS devolve PCM cru (audio/L16;codec=pcm;rate=24000):
            // embrulha em WAV para o app tocar em qualquer aparelho.
            if mime.to_lowercase().contains("l16") || mime.to_lowercase().contains("pcm") {
                let rate = mime
                    .split(';')
                    .find_map(|part| part.trim().strip_prefix("rate="))
                    .and_then(|value| value.parse::<u32>().ok())
                    .unwrap_or(24_000);
                let pcm = base64_decode(data).ok_or_else(|| {
                    ProviderError::InvalidResponse("áudio de voz inválido (base64)".to_owned())
                })?;
                return Ok(SpeechAudio {
                    audio_base64: base64_encode(&wav_wrap(&pcm, rate)),
                    mime_type: "audio/wav".to_owned(),
                });
            }
            return Ok(SpeechAudio {
                audio_base64: data.to_owned(),
                mime_type: mime.split(';').next().unwrap_or("audio/wav").to_owned(),
            });
        }
    }
    Err(ProviderError::InvalidResponse(
        "o Gemini não devolveu áudio para esta resposta".to_owned(),
    ))
}

/// WAV (PCM 16 bits, mono) em volta do áudio cru do TTS.
fn wav_wrap(pcm: &[u8], sample_rate: u32) -> Vec<u8> {
    let data_len = u32::try_from(pcm.len()).unwrap_or(u32::MAX);
    let mut out = Vec::with_capacity(44 + pcm.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1_u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2_u16.to_le_bytes());
    out.extend_from_slice(&16_u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(pcm);
    out
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        out.push(BASE64[(b[0] >> 2) as usize] as char);
        out.push(BASE64[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            BASE64[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[(b[2] & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn base64_decode(raw: &str) -> Option<Vec<u8>> {
    let mut values = Vec::with_capacity(raw.len());
    for ch in raw.bytes() {
        match ch {
            b'A'..=b'Z' => values.push(ch - b'A'),
            b'a'..=b'z' => values.push(ch - b'a' + 26),
            b'0'..=b'9' => values.push(ch - b'0' + 52),
            b'+' => values.push(62),
            b'/' => values.push(63),
            b'=' | b'\n' | b'\r' | b' ' => {}
            _ => return None,
        }
    }
    if values.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(values.len() / 4 * 3 + 3);
    for chunk in values.chunks(4) {
        let v = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
            *chunk.get(3).unwrap_or(&0),
        ];
        out.push((v[0] << 2) | (v[1] >> 4));
        if chunk.len() > 2 {
            out.push(((v[1] & 15) << 4) | (v[2] >> 2));
        }
        if chunk.len() > 3 {
            out.push(((v[2] & 3) << 6) | v[3]);
        }
    }
    Some(out)
}

impl OpenAiCompatibleProvider {
    /// O provedor ativo sabe ouvir e falar? (Gemini nativo, sim.)
    #[must_use]
    pub fn supports_voice(&self) -> bool {
        self.is_gemini()
    }

    fn gemini_generate(
        &self,
        model: &str,
        payload: serde_json::Value,
        timeout_secs: u64,
    ) -> Result<serde_json::Value, ProviderError> {
        let base = self.config.base_url.trim_end_matches('/');
        let model = model.trim().strip_prefix("models/").unwrap_or(model.trim());
        let url = format!("{base}/models/{model}:generateContent");
        let request = ureq::post(&url)
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .set("Content-Type", "application/json");
        let request = self.authorize(request);
        let response = match request.send_json(payload) {
            Ok(response) => response,
            Err(ureq::Error::Status(status, response)) => {
                return Err(self.http_error(status, &response.into_string().unwrap_or_default()));
            }
            Err(ureq::Error::Transport(transport)) => {
                return Err(ProviderError::Network(transport.to_string()));
            }
        };
        response
            .into_json()
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))
    }

    /// Transcreve o áudio gravado no app (pt-BR) com o Gemini.
    ///
    /// # Errors
    /// Provedor sem áudio, mime/tamanho inválidos, rede ou HTTP.
    pub fn transcribe_audio(
        &self,
        audio_base64: &str,
        mime: &str,
    ) -> Result<String, ProviderError> {
        if !self.is_gemini() {
            return Err(ProviderError::Unsupported(
                "o provedor ativo não transcreve áudio; ative um perfil Google Gemini para falar com o agente"
                    .to_owned(),
            ));
        }
        let mime = validate_audio(audio_base64, mime)?;
        let body = self.gemini_generate(
            &self.config.model.clone(),
            transcribe_payload(&mime, audio_base64),
            90,
        )?;
        parse_transcription(&body)
    }

    /// Sintetiza a resposta em voz (Gemini TTS), já em WAV tocável.
    ///
    /// # Errors
    /// Provedor sem áudio, texto vazio, rede, HTTP (cota/modelo) ou
    /// resposta sem áudio. Quem chama trata sem travar o chat.
    pub fn synthesize_speech(&self, text: &str) -> Result<SpeechAudio, ProviderError> {
        if !self.is_gemini() {
            return Err(ProviderError::Unsupported(
                "o provedor ativo não sintetiza voz; ative um perfil Google Gemini para ouvir as respostas"
                    .to_owned(),
            ));
        }
        let spoken = spoken_text(text);
        if spoken.is_empty() {
            return Err(ProviderError::InvalidResponse(
                "nada para falar nesta resposta".to_owned(),
            ));
        }
        let body = self.gemini_generate(GEMINI_TTS_MODEL, tts_payload(&spoken), 90)?;
        parse_tts(&body)
    }
}

// ---------- Busca web executada dentro do app ----------
// Buscadores bloqueiam incorporação em iframe (frame-ancestors), então
// a busca não é uma página embutida: o núcleo busca de verdade e a
// interface mostra os resultados no painel de execução. Com Gemini,
// usa o Google Search grounding (resposta + fontes); sem ele, a API
// pública de respostas instantâneas do DuckDuckGo (resumo + links).

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebSearchSource {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSearchResult {
    pub query: String,
    pub answer: Option<String>,
    pub sources: Vec<WebSearchSource>,
    /// Quem respondeu a busca (transparência na tela).
    pub engine: String,
}

fn search_payload(query: &str) -> serde_json::Value {
    serde_json::json!({
        "contents": [{
            "role": "user",
            "parts": [{ "text": format!(
                "Pesquise na web e responda em português brasileiro, de forma objetiva e com as informações mais atuais: {query}"
            ) }],
        }],
        "tools": [{ "googleSearch": {} }],
        "generationConfig": { "temperature": 0.2, "maxOutputTokens": 1024 },
    })
}

fn parse_grounded_search(
    query: &str,
    body: &serde_json::Value,
) -> Result<WebSearchResult, ProviderError> {
    let candidate = body
        .get("candidates")
        .and_then(|candidates| candidates.get(0))
        .ok_or_else(|| {
            ProviderError::InvalidResponse("busca do Gemini sem candidates".to_owned())
        })?;
    let mut answer = String::new();
    if let Some(parts) = candidate
        .get("content")
        .and_then(|content| content.get("parts"))
        .and_then(serde_json::Value::as_array)
    {
        for part in parts {
            if let Some(text) = part.get("text").and_then(serde_json::Value::as_str) {
                answer.push_str(text);
            }
        }
    }
    let mut sources: Vec<WebSearchSource> = Vec::new();
    if let Some(chunks) = candidate
        .get("groundingMetadata")
        .and_then(|metadata| metadata.get("groundingChunks"))
        .and_then(serde_json::Value::as_array)
    {
        for chunk in chunks {
            if let Some(web) = chunk.get("web") {
                let url = web
                    .get("uri")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let title = web
                    .get("title")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                if url.starts_with("http") && !sources.iter().any(|source| source.url == url) {
                    sources.push(WebSearchSource {
                        title: if title.is_empty() { url.clone() } else { title },
                        url,
                    });
                }
            }
        }
    }
    if answer.trim().is_empty() && sources.is_empty() {
        return Err(ProviderError::InvalidResponse(
            "a busca não devolveu resposta nem fontes".to_owned(),
        ));
    }
    Ok(WebSearchResult {
        query: query.to_owned(),
        answer: if answer.trim().is_empty() {
            None
        } else {
            Some(answer.trim().to_owned())
        },
        sources,
        engine: "Google Search via Gemini".to_owned(),
    })
}

fn collect_topics(topics: &[serde_json::Value], sources: &mut Vec<WebSearchSource>) {
    for topic in topics {
        if let Some(nested) = topic.get("Topics").and_then(serde_json::Value::as_array) {
            collect_topics(nested, sources);
        }
        let url = topic
            .get("FirstURL")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let text = topic
            .get("Text")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        if url.starts_with("http") && !sources.iter().any(|source| source.url == url) {
            sources.push(WebSearchSource {
                title: text.chars().take(120).collect(),
                url: url.to_owned(),
            });
        }
    }
}

fn parse_duckduckgo(query: &str, body: &serde_json::Value) -> WebSearchResult {
    let mut sources: Vec<WebSearchSource> = Vec::new();
    let heading = body
        .get("Heading")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let abstract_url = body
        .get("AbstractURL")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if abstract_url.starts_with("http") {
        sources.push(WebSearchSource {
            title: if heading.is_empty() {
                abstract_url.to_owned()
            } else {
                heading.to_owned()
            },
            url: abstract_url.to_owned(),
        });
    }
    if let Some(topics) = body
        .get("RelatedTopics")
        .and_then(serde_json::Value::as_array)
    {
        collect_topics(topics, &mut sources);
    }
    sources.truncate(12);
    let answer = body
        .get("AbstractText")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    WebSearchResult {
        query: query.to_owned(),
        answer,
        sources,
        engine: "DuckDuckGo (respostas instantâneas)".to_owned(),
    }
}

/// Busca pública sem chave (`DuckDuckGo` Instant Answer): resumo e links
/// relacionados. Mais limitada que uma busca completa — a tela mostra
/// a origem e oferece abrir a busca completa fora do app.
///
/// # Errors
/// Rede ou resposta inválida.
pub fn duckduckgo_search(query: &str) -> Result<WebSearchResult, ProviderError> {
    duckduckgo_search_at("https://api.duckduckgo.com", query)
}

fn duckduckgo_search_at(base: &str, query: &str) -> Result<WebSearchResult, ProviderError> {
    let encoded: String = query
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    let url = format!("{base}/?q={encoded}&format=json&no_html=1&skip_disambig=1");
    let response = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(30))
        .set("User-Agent", "AGENTFLOW/0.9 (open-source personal agent)")
        .call()
        .map_err(|e| ProviderError::Network(e.to_string()))?;
    let body: serde_json::Value = response
        .into_json()
        .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;
    Ok(parse_duckduckgo(query, &body))
}

impl OpenAiCompatibleProvider {
    /// Busca web com fontes, executada pelo núcleo para o painel do
    /// app. Gemini usa Google Search grounding; outro provedor cai
    /// para a busca pública sem chave.
    ///
    /// # Errors
    /// Rede, HTTP ou resposta inválida (quem chama pode oferecer a
    /// busca completa fora do app).
    pub fn web_search(&self, query: &str) -> Result<WebSearchResult, ProviderError> {
        if self.is_gemini() {
            let body =
                self.gemini_generate(&self.config.model.clone(), search_payload(query), 90)?;
            return parse_grounded_search(query, &body);
        }
        duckduckgo_search(query)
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

/// Preset de provedor conhecido: preenche URL/modelo na interface e aponta
/// a página oficial onde o usuário gera a própria chave. O Gemini usa a
/// API nativa; os demais, o formato compatível com `OpenAI`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProviderPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub base_url: &'static str,
    pub default_model: &'static str,
    /// Página oficial para gerar a chave (ou baixar, no caso local).
    pub key_url: &'static str,
    /// `false` apenas para provedor local sem chave (Ollama).
    pub requires_key: bool,
}

/// Presets oferecidos na interface, na ordem de exibição.
#[must_use]
pub fn provider_presets() -> Vec<ProviderPreset> {
    vec![
        ProviderPreset {
            id: "gemini",
            name: "Google Gemini",
            base_url: GEMINI_BASE_URL,
            default_model: GEMINI_DEFAULT_MODEL,
            key_url: "https://aistudio.google.com/apikey",
            requires_key: true,
        },
        ProviderPreset {
            id: "openai",
            name: "OpenAI",
            base_url: "https://api.openai.com/v1",
            default_model: "gpt-4o-mini",
            key_url: "https://platform.openai.com/api-keys",
            requires_key: true,
        },
        ProviderPreset {
            id: "anthropic",
            name: "Anthropic Claude",
            base_url: "https://api.anthropic.com/v1/",
            default_model: "claude-sonnet-4-5",
            key_url: "https://console.anthropic.com/settings/keys",
            requires_key: true,
        },
        ProviderPreset {
            id: "openrouter",
            name: "OpenRouter",
            base_url: "https://openrouter.ai/api/v1",
            default_model: "openai/gpt-4o-mini",
            key_url: "https://openrouter.ai/keys",
            requires_key: true,
        },
        ProviderPreset {
            id: "groq",
            name: "Groq",
            base_url: "https://api.groq.com/openai/v1",
            default_model: "llama-3.3-70b-versatile",
            key_url: "https://console.groq.com/keys",
            requires_key: true,
        },
        ProviderPreset {
            id: "ollama",
            name: "Ollama (local)",
            base_url: "http://localhost:11434/v1",
            default_model: "llama3.2",
            key_url: "https://ollama.com/download",
            requires_key: false,
        },
        ProviderPreset {
            id: "custom",
            name: "Personalizado",
            base_url: "",
            default_model: "",
            key_url: "",
            requires_key: true,
        },
    ]
}

/// Um perfil de provedor salvo pelo usuário. **Não contém a chave**: ela
/// fica somente no cofre do sistema operacional, associada ao `id`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderProfile {
    pub id: String,
    pub name: String,
    /// Id do preset (`gemini`, `openai`, …, `custom`).
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub active: bool,
}

impl ProviderProfile {
    /// Migração suave do Gemini para a API nativa (URL sem `/openai`,
    /// modelo aposentado trocado). `true` se algo mudou — a casca
    /// persiste de volta. A chave, no cofre, não é tocada.
    pub fn normalize(&mut self) -> bool {
        let mut changed = false;
        if is_gemini(&self.provider, &self.base_url) && self.provider != "gemini" {
            "gemini".clone_into(&mut self.provider);
            changed = true;
        }
        let (base_url, model) = normalize_gemini(&self.provider, &self.base_url, &self.model);
        changed |= base_url != self.base_url || model != self.model;
        self.base_url = base_url;
        self.model = model;
        changed
    }

    /// Este perfil pode funcionar sem chave no cofre? Só provedor local
    /// (Ollama ou URL em `localhost`/`127.0.0.1`).
    #[must_use]
    pub fn key_optional(&self) -> bool {
        self.provider == "ollama"
            || self.base_url.contains("://localhost")
            || self.base_url.contains("://127.0.0.1")
    }
}

/// Coleção de perfis com exatamente um ativo (quando há perfis).
/// Persistida como JSON nas settings não secretas; chaves nunca entram aqui.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProviderProfiles {
    pub profiles: Vec<ProviderProfile>,
}

impl ProviderProfiles {
    /// Migração suave da configuração antiga de provedor único: vira o
    /// primeiro perfil, já ativo. A chave antiga é movida no cofre pela
    /// casca desktop — aqui só entram os dados não secretos.
    #[must_use]
    pub fn from_legacy(id: String, base_url: String, model: String) -> Self {
        // URL antiga do Gemini (endpoint /openai) também é Gemini.
        let provider = if base_url.contains("generativelanguage.googleapis.com") {
            "gemini".to_owned()
        } else {
            provider_presets()
                .into_iter()
                .find(|preset| {
                    !preset.base_url.is_empty()
                        && base_url.trim_end_matches('/') == preset.base_url.trim_end_matches('/')
                })
                .map_or_else(|| "custom".to_owned(), |preset| preset.id.to_owned())
        };
        let name = provider_presets()
            .into_iter()
            .find(|preset| preset.id == provider)
            .map_or_else(|| "Provedor".to_owned(), |preset| preset.name.to_owned());
        let mut profiles = Self {
            profiles: vec![ProviderProfile {
                id,
                name,
                provider,
                base_url,
                model,
                active: true,
            }],
        };
        profiles.normalize();
        profiles
    }

    /// Normaliza todos os perfis (migração do Gemini). `true` se
    /// algum mudou e a coleção deve ser persistida de volta.
    pub fn normalize(&mut self) -> bool {
        let mut changed = false;
        for profile in &mut self.profiles {
            changed |= profile.normalize();
        }
        changed
    }

    #[must_use]
    pub fn active(&self) -> Option<&ProviderProfile> {
        self.profiles
            .iter()
            .find(|profile| profile.active)
            .or_else(|| self.profiles.first())
    }

    /// Cria ou atualiza um perfil. O primeiro perfil vira o ativo; editar o
    /// ativo mantém a ativação. Devolve `true` se foi criação.
    pub fn upsert(&mut self, mut profile: ProviderProfile) -> bool {
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.id == profile.id) {
            profile.active = existing.active;
            *existing = profile;
            false
        } else {
            profile.active = self.profiles.is_empty();
            self.profiles.push(profile);
            true
        }
    }

    /// Ativa um perfil e desativa os demais. `false` se o id não existe.
    pub fn set_active(&mut self, id: &str) -> bool {
        if !self.profiles.iter().any(|p| p.id == id) {
            return false;
        }
        for profile in &mut self.profiles {
            profile.active = profile.id == id;
        }
        true
    }

    /// Perfil a reutilizar ao colar uma chave deste provedor: o ativo
    /// daquele provedor, senão o primeiro dele. Evita duplicar perfis a
    /// cada colagem (o perfil antigo "sem chave" era o que a tela
    /// mostrava, e o usuário concluía que a chave não salvou).
    #[must_use]
    pub fn reusable_for(&self, provider: &str) -> Option<&ProviderProfile> {
        self.profiles
            .iter()
            .find(|p| p.provider == provider && p.active)
            .or_else(|| self.profiles.iter().find(|p| p.provider == provider))
    }

    /// Remove duplicados SEM chave do mesmo provedor, exceto `keep_id`.
    /// `has_key` informa quais perfis têm chave guardada — perfil com
    /// chave nunca é removido aqui. Devolve os ids removidos.
    pub fn remove_keyless_duplicates(
        &mut self,
        provider: &str,
        keep_id: &str,
        has_key: impl Fn(&str) -> bool,
    ) -> Vec<String> {
        let mut removed = Vec::new();
        self.profiles.retain(|p| {
            let drop_it = p.provider == provider && p.id != keep_id && !has_key(&p.id);
            if drop_it {
                removed.push(p.id.clone());
            }
            !drop_it
        });
        // Se o ativo foi removido (não deveria: keep_id é o salvo/testado),
        // garante um ativo.
        if !self.profiles.is_empty() && !self.profiles.iter().any(|p| p.active) {
            if let Some(keep) = self.profiles.iter_mut().find(|p| p.id == keep_id) {
                keep.active = true;
            } else if let Some(first) = self.profiles.first_mut() {
                first.active = true;
            }
        }
        removed
    }

    /// Remove um perfil; se era o ativo, o primeiro restante assume.
    /// Devolve o perfil removido, se existia.
    pub fn remove(&mut self, id: &str) -> Option<ProviderProfile> {
        let index = self.profiles.iter().position(|p| p.id == id)?;
        let removed = self.profiles.remove(index);
        if removed.active {
            if let Some(first) = self.profiles.first_mut() {
                first.active = true;
            }
        }
        Some(removed)
    }
}

impl OpenAiCompatibleProvider {
    /// Teste real e mínimo de conexão/chave: `GET {base}/models` (no
    /// Gemini, API nativa com `x-goog-api-key`, conferindo se o modelo
    /// configurado está na lista da chave); provedor compatível sem
    /// esse endpoint (404/405) cai para um *chat completion* de 1
    /// token. Devolve mensagem legível; a chave nunca aparece no
    /// retorno nem no erro.
    ///
    /// # Errors
    /// Rede ou recusa HTTP do provedor (ex.: chave inválida → 401/403).
    pub fn test_connection(&self) -> Result<String, ProviderError> {
        let base = self.config.base_url.trim_end_matches('/');
        let request =
            ureq::get(&format!("{base}/models")).timeout(std::time::Duration::from_secs(30));
        let request = self.authorize(request);
        match request.call() {
            Ok(response) => {
                let body = response.into_json::<serde_json::Value>().ok();
                let models = body.as_ref().map_or_else(Vec::new, |body| {
                    // Gemini nativo: {"models":[{"name":"models/…",
                    // "supportedGenerationMethods":["generateContent"]}]}.
                    // Compatível: {"data":[{"id":"…"}]}.
                    let items = body
                        .get("models")
                        .and_then(serde_json::Value::as_array)
                        .or_else(|| body.get("data").and_then(serde_json::Value::as_array));
                    items.map_or_else(Vec::new, |items| {
                        items
                            .iter()
                            .filter(|item| {
                                item.get("supportedGenerationMethods")
                                    .and_then(serde_json::Value::as_array)
                                    .is_none_or(|methods| {
                                        methods.iter().any(|method| {
                                            method.as_str() == Some("generateContent")
                                        })
                                    })
                            })
                            .filter_map(|item| {
                                item.get("name")
                                    .or_else(|| item.get("id"))
                                    .and_then(serde_json::Value::as_str)
                                    .map(|id| id.strip_prefix("models/").unwrap_or(id).to_owned())
                            })
                            .collect()
                    })
                });
                Ok(self.models_message(&models))
            }
            Err(ureq::Error::Status(status, response))
                if !self.is_gemini() && (status == 404 || status == 405) =>
            {
                let _ = response.into_string();
                self.test_via_chat()
            }
            Err(ureq::Error::Status(status, response)) => {
                Err(self.http_error(status, &response.into_string().unwrap_or_default()))
            }
            Err(ureq::Error::Transport(transport)) => {
                Err(ProviderError::Network(transport.to_string()))
            }
        }
    }

    /// Mensagem do teste a partir da lista de modelos: confirma a chave
    /// e avisa se o modelo configurado não está disponível para ela
    /// (projetos novos do Gemini podem não ter todos os modelos),
    /// sugerindo um modelo da própria lista retornada.
    fn models_message(&self, models: &[String]) -> String {
        if models.is_empty() {
            return format!(
                "Conexão OK: o provedor aceitou a chave. Modelo configurado: {}.",
                self.config.model
            );
        }
        if models.iter().any(|model| model == &self.config.model) {
            format!(
                "Conexão OK: o provedor aceitou a chave, listou {} modelo(s) e o modelo {} está disponível.",
                models.len(),
                self.config.model
            )
        } else {
            let suggestion = models
                .iter()
                .find(|model| model.as_str() == GEMINI_DEFAULT_MODEL)
                .or_else(|| models.iter().find(|model| model.contains("flash-lite")))
                .or_else(|| models.iter().find(|model| model.contains("flash")))
                .unwrap_or(&models[0]);
            format!(
                "Conexão OK: o provedor aceitou a chave e listou {} modelo(s), mas o modelo {} não aparece na lista desta chave. Sugestão disponível: {suggestion} — troque o modelo no perfil se o chat falhar.",
                models.len(),
                self.config.model
            )
        }
    }

    fn test_via_chat(&self) -> Result<String, ProviderError> {
        let url = format!(
            "{}/chat/completions",
            self.config.base_url.trim_end_matches('/')
        );
        let request = ureq::post(&url)
            .timeout(std::time::Duration::from_secs(30))
            .set("Content-Type", "application/json");
        let request = self.authorize(request);
        let payload = serde_json::json!({
            "model": self.config.model,
            "messages": [{"role": "user", "content": "ping"}],
            "max_tokens": 1,
        });
        match request.send_json(payload) {
            Ok(_) => Ok(format!(
                "Conexão OK: o modelo {} respondeu ao teste.",
                self.config.model
            )),
            Err(ureq::Error::Status(status, response)) => {
                Err(self.http_error(status, &response.into_string().unwrap_or_default()))
            }
            Err(ureq::Error::Transport(transport)) => {
                Err(ProviderError::Network(transport.to_string()))
            }
        }
    }

    /// Remove qualquer eco da chave e limita o tamanho do erro.
    fn scrub(&self, body: &str) -> String {
        let cleaned = if self.api_key.is_empty() {
            body.to_owned()
        } else {
            body.replace(&self.api_key, "[chave omitida]")
        };
        cleaned.chars().take(200).collect()
    }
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
        // Ações system.* a partir de pedidos simples em pt-BR (chat/voz).
        let action = |name: &str, text: String, arguments: serde_json::Value| {
            has_tool(name).then(|| ChatResponse {
                text: Some(text),
                tool_calls: vec![ToolCall {
                    name: name.to_owned(),
                    arguments,
                }],
            })
        };
        let digits: String = objective.chars().filter(char::is_ascii_digit).collect();
        if lower.contains("whatsapp") || lower.contains("whats") {
            let message = objective
                .split("dizendo")
                .nth(1)
                .or_else(|| objective.split("mensagem").nth(1))
                .map(|rest| rest.trim().trim_matches('"').to_owned())
                .filter(|value| !value.is_empty());
            if let Some(response) = action(
                "system.whatsapp",
                "Posso abrir o WhatsApp para você — aprove no cartão para executar.".to_owned(),
                serde_json::json!({
                    "number": if digits.len() >= 8 { Some(digits.clone()) } else { None },
                    "message": message,
                }),
            ) {
                return Ok(response);
            }
        }
        if (lower.contains("ligue") || lower.contains("liga para") || lower.contains("ligar"))
            && digits.len() >= 8
        {
            if let Some(response) = action(
                "system.call",
                "Posso abrir o discador nesse número — confira e aprove para executar.".to_owned(),
                serde_json::json!({ "number": digits }),
            ) {
                return Ok(response);
            }
        }
        if lower.contains("e-mail") || lower.contains("email") {
            let to = objective
                .split_whitespace()
                .find(|token| token.contains('@'))
                .map(|token| token.trim_matches(|c: char| ",.;".contains(c)).to_owned());
            if let Some(response) = action(
                "system.email",
                "Posso abrir o e-mail para você — aprove no cartão para executar.".to_owned(),
                serde_json::json!({ "to": to }),
            ) {
                return Ok(response);
            }
        }
        if lower.contains("mapa") || lower.contains("rota para") || lower.contains("como chegar") {
            let query = ["rota para", "mapas", "mapa", "como chegar"]
                .iter()
                .find_map(|key| lower.split(key).nth(1))
                .map(|rest| rest.trim().trim_start_matches(['a', 'o', ' ']).to_owned())
                .filter(|value| value.len() > 2)
                .unwrap_or_else(|| objective.clone());
            if let Some(response) = action(
                "system.open_maps",
                "Posso abrir os mapas para você — aprove no cartão para executar.".to_owned(),
                serde_json::json!({ "query": query }),
            ) {
                return Ok(response);
            }
        }
        let url_token = objective
            .split_whitespace()
            .find(|token| {
                token.contains("://")
                    || token.starts_with("www.")
                    || [".com", ".com.br", ".org", ".net", ".io"]
                        .iter()
                        .any(|suffix| token.to_lowercase().contains(suffix))
            })
            .map(|token| token.trim_matches(|c: char| ",.;".contains(c)).to_owned());
        if (lower.contains("abre") || lower.contains("abrir") || lower.contains("acesse"))
            && url_token.is_some()
        {
            if let Some(response) = action(
                "system.open_url",
                "Posso abrir esse endereço no navegador — aprove no cartão para executar."
                    .to_owned(),
                serde_json::json!({ "url": url_token }),
            ) {
                return Ok(response);
            }
        }
        if lower.contains("pesquis") || lower.contains("busca") || lower.contains("procura") {
            let query = [
                "pesquise", "pesquisa", "busque", "busca", "procure", "procura",
            ]
            .iter()
            .find_map(|key| lower.split(key).nth(1))
            .map(|rest| {
                rest.trim()
                    .trim_start_matches("por ")
                    .trim_start_matches("sobre ")
                    .to_owned()
            })
            .filter(|value| value.len() > 2);
            if let Some(response) = action(
                "system.web_search",
                "Posso pesquisar isso no navegador — aprove no cartão para executar.".to_owned(),
                serde_json::json!({ "query": query }),
            ) {
                return Ok(response);
            }
        }
        if lower.contains("navegador") || lower.contains("internet") {
            if let Some(response) = action(
                "system.web_search",
                "Posso abrir o navegador para você — aprove no cartão para executar.".to_owned(),
                serde_json::json!({}),
            ) {
                return Ok(response);
            }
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
    fn mock_propoe_acoes_system_no_chat() {
        let tools: Vec<ToolDefinition> = [
            "system.open_url",
            "system.web_search",
            "system.open_maps",
            "system.call",
            "system.whatsapp",
            "system.email",
        ]
        .iter()
        .map(|name| ToolDefinition {
            name: (*name).to_owned(),
            description: String::new(),
            parameters: serde_json::json!({}),
        })
        .collect();
        let cases = [
            ("Vc consegue abrir meu navegador?", "system.web_search"),
            ("pesquisa preço do café", "system.web_search"),
            ("abre o site example.com", "system.open_url"),
            ("liga para 81 99999-0000", "system.call"),
            (
                "manda whatsapp para 5581999990000 dizendo oi",
                "system.whatsapp",
            ),
            ("abre mapas rota para praia", "system.open_maps"),
        ];
        for (message, expected) in cases {
            let response = MockProvider
                .chat(&[ChatMessage::user(message.to_owned())], &tools)
                .unwrap();
            assert_eq!(response.tool_calls.len(), 1, "{message}");
            assert_eq!(response.tool_calls[0].name, expected, "{message}");
        }
    }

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
                provider: String::new(),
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

    fn profile(id: &str, provider: &str) -> ProviderProfile {
        ProviderProfile {
            id: id.to_owned(),
            name: format!("Perfil {id}"),
            provider: provider.to_owned(),
            base_url: "https://exemplo.invalid/v1".to_owned(),
            model: "modelo".to_owned(),
            active: false,
        }
    }

    #[test]
    fn perfis_criar_listar_ativar_apagar() {
        let mut profiles = ProviderProfiles::default();
        assert!(profiles.active().is_none());
        assert!(profiles.upsert(profile("a", "gemini")));
        assert!(profiles.upsert(profile("b", "openai")));
        // Primeiro perfil nasce ativo; o segundo, não.
        assert_eq!(profiles.active().unwrap().id, "a");
        // Editar não muda a ativação nem duplica.
        let mut edited = profile("a", "gemini");
        edited.model = "outro-modelo".to_owned();
        assert!(!profiles.upsert(edited));
        assert_eq!(profiles.profiles.len(), 2);
        assert_eq!(profiles.active().unwrap().model, "outro-modelo");
        // Ativar troca o ativo; id inexistente não muda nada.
        assert!(profiles.set_active("b"));
        assert_eq!(profiles.active().unwrap().id, "b");
        assert!(!profiles.set_active("zzz"));
        assert_eq!(profiles.active().unwrap().id, "b");
        // Apagar o ativo promove o restante; apagar o último esvazia.
        assert_eq!(profiles.remove("b").unwrap().id, "b");
        assert_eq!(profiles.active().unwrap().id, "a");
        assert!(profiles.remove("a").is_some());
        assert!(profiles.active().is_none());
        assert!(profiles.remove("a").is_none());
    }

    #[test]
    fn reutilizar_perfil_do_provedor_e_limpar_duplicados_sem_chave() {
        let mut profiles = ProviderProfiles::default();
        profiles.upsert(profile("g1", "gemini")); // nasce ativo, sem chave
        profiles.upsert(profile("g2", "gemini"));
        profiles.upsert(profile("o1", "openai"));
        // Reutiliza o ativo do provedor; provedor novo não reutiliza.
        assert_eq!(profiles.reusable_for("gemini").unwrap().id, "g1");
        assert_eq!(profiles.reusable_for("openai").unwrap().id, "o1");
        assert!(profiles.reusable_for("groq").is_none());
        // Sem ativo daquele provedor, reutiliza o primeiro dele.
        profiles.set_active("o1");
        assert_eq!(profiles.reusable_for("gemini").unwrap().id, "g1");
        // Limpeza: só duplicados sem chave do mesmo provedor; com chave fica.
        let removed = profiles.remove_keyless_duplicates("gemini", "g1", |id| id == "g2");
        assert_eq!(removed.len(), 0);
        let removed = profiles.remove_keyless_duplicates("gemini", "g1", |_| false);
        assert_eq!(removed, vec!["g2".to_owned()]);
        assert_eq!(profiles.profiles.len(), 2);
        assert_eq!(profiles.active().unwrap().id, "o1");
    }

    #[test]
    fn migracao_da_config_antiga_vira_primeiro_perfil_ativo() {
        let profiles = ProviderProfiles::from_legacy(
            "legado-1".to_owned(),
            "https://generativelanguage.googleapis.com/v1beta/openai/".to_owned(),
            "gemini-2.5-flash".to_owned(),
        );
        let active = profiles.active().unwrap();
        assert_eq!(active.provider, "gemini");
        assert_eq!(active.name, "Google Gemini");
        assert!(active.active);
        // URL antiga /openai migra para a API nativa.
        assert_eq!(active.base_url, GEMINI_BASE_URL);
        // URL desconhecida vira perfil personalizado, sem perder dados.
        let custom = ProviderProfiles::from_legacy(
            "legado-2".to_owned(),
            "https://meu-servidor.exemplo/v1".to_owned(),
            "modelo-x".to_owned(),
        );
        assert_eq!(custom.active().unwrap().provider, "custom");
        assert_eq!(custom.active().unwrap().model, "modelo-x");
    }

    #[test]
    fn presets_tem_link_oficial_e_ollama_sem_chave() {
        let presets = provider_presets();
        assert_eq!(presets.len(), 7);
        for preset in &presets {
            if preset.id != "custom" {
                assert!(preset.key_url.starts_with("https://"), "{}", preset.id);
                assert!(!preset.base_url.is_empty(), "{}", preset.id);
                assert!(!preset.default_model.is_empty(), "{}", preset.id);
            }
        }
        let ollama = presets.iter().find(|p| p.id == "ollama").unwrap();
        assert!(!ollama.requires_key);
        let mut local = profile("l", "ollama");
        local.base_url = ollama.base_url.to_owned();
        assert!(local.key_optional());
        assert!(!profile("g", "gemini").key_optional());
    }

    #[test]
    fn teste_de_conexao_usa_models_e_nao_expoe_chave() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0_u8; 8192];
            let read = stream.read(&mut buffer).unwrap();
            let request = String::from_utf8_lossy(&buffer[..read]).into_owned();
            assert!(request.starts_with("GET /v1/models"), "{request}");
            let body = "{\"data\":[{\"id\":\"m1\"},{\"id\":\"m2\"}]}";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
        });
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: format!("http://{addr}/v1"),
                model: "modelo-teste".to_owned(),
                provider: String::new(),
            },
            "chave-de-teste".to_owned(),
        );
        let message = provider.test_connection().unwrap();
        handle.join().unwrap();
        assert!(message.contains("2 modelo(s)"), "{message}");
        assert!(message.contains("não aparece na lista"), "{message}");
        assert!(message.contains("Sugestão disponível: m1"), "{message}");
        assert!(!message.contains("chave-de-teste"));
    }
    #[test]
    fn deteccao_de_provedor_pelo_formato_da_chave() {
        // Chaves fictícias, só para o formato — nenhuma é real.
        assert_eq!(detect_provider_from_key("AQ.ficticia123"), Some("gemini"));
        assert_eq!(detect_provider_from_key("AIzaFicticia123"), Some("gemini"));
        assert_eq!(
            detect_provider_from_key("sk-ant-ficticia"),
            Some("anthropic")
        );
        assert_eq!(
            detect_provider_from_key("sk-or-ficticia"),
            Some("openrouter")
        );
        assert_eq!(detect_provider_from_key("gsk_ficticia"), Some("groq"));
        assert_eq!(detect_provider_from_key("sk-ficticia"), Some("openai"));
        assert_eq!(
            detect_provider_from_key("  AQ.com-espacos\n"),
            Some("gemini")
        );
        assert_eq!(detect_provider_from_key("formato-desconhecido"), None);
        assert_eq!(detect_provider_from_key(""), None);
        assert_eq!(clean_api_key("  chave \n"), "chave");
    }

    /// Servidor local que captura a requisição inteira e responde o
    /// corpo dado (simula a API do provedor, sem rede externa).
    fn capture_request(body: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            // Lê até o fim do corpo (Content-Length): uma leitura só
            // pode vir parcial e deixar o teste instável.
            let mut raw = Vec::new();
            let mut buffer = [0_u8; 4096];
            loop {
                let read = stream.read(&mut buffer).unwrap();
                if read == 0 {
                    break;
                }
                raw.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&raw);
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let length = head
                        .lines()
                        .find_map(|line| {
                            line.to_lowercase()
                                .strip_prefix("content-length:")
                                .and_then(|value| value.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if body.len() >= length {
                        break;
                    }
                }
            }
            let request = String::from_utf8_lossy(&raw).into_owned();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
            request
        });
        (format!("http://{addr}"), handle)
    }

    fn capture_headers() -> (String, std::thread::JoinHandle<String>) {
        let (base, handle) = capture_request("{\"choices\":[{\"message\":{\"content\":\"ok\"}}]}");
        (format!("{base}/v1"), handle)
    }

    #[test]
    fn gemini_nativo_texto_com_x_goog_sem_authorization() {
        let (base, handle) = capture_request(
            "{\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"Olá!\"}]},\"finishReason\":\"STOP\"}]}",
        );
        // Perfil antigo: endpoint /openai e modelo aposentado — a
        // normalização tem de levar à API nativa com o modelo novo.
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: format!("{base}/v1beta/openai/"),
                model: "gemini-2.5-flash-lite".to_owned(),
                provider: "gemini".to_owned(),
            },
            "  AQ.chave-ficticia\n".to_owned(),
        );
        let response = provider
            .chat(
                &[ChatMessage::system("Seja breve."), ChatMessage::user("oi")],
                &[],
            )
            .unwrap();
        assert_eq!(response.text.as_deref(), Some("Olá!"));
        let request = handle.join().unwrap();
        let lower = request.to_lowercase();
        assert!(
            request.starts_with("POST /v1beta/models/gemini-3.5-flash-lite:generateContent"),
            "{request}"
        );
        assert!(
            lower.contains("x-goog-api-key: aq.chave-ficticia"),
            "{request}"
        );
        assert!(!lower.contains("authorization"), "{request}");
        assert!(request.contains("systemInstruction"), "{request}");
        assert!(request.contains("\"contents\""), "{request}");
    }

    #[test]
    fn gemini_nativo_function_call_mapeia_nome_da_ferramenta() {
        let (base, handle) = capture_request(
            "{\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"functionCall\":{\"name\":\"files_list\",\"args\":{\"path\":\"/tmp\"},\"id\":\"abc\"},\"thoughtSignature\":\"xyz\"}]},\"finishReason\":\"STOP\"}]}",
        );
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: format!("{base}/v1beta"),
                model: GEMINI_DEFAULT_MODEL.to_owned(),
                provider: "gemini".to_owned(),
            },
            "AQ.chave-ficticia".to_owned(),
        );
        let tools = vec![ToolDefinition {
            name: "files.list".to_owned(),
            description: "Lista arquivos".to_owned(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"]
            }),
        }];
        let response = provider
            .chat(&[ChatMessage::user("liste /tmp")], &tools)
            .unwrap();
        assert_eq!(response.tool_calls.len(), 1);
        assert_eq!(response.tool_calls[0].name, "files.list");
        assert_eq!(response.tool_calls[0].arguments["path"], "/tmp");
        let request = handle.join().unwrap();
        assert!(request.contains("functionDeclarations"), "{request}");
        assert!(request.contains("\"name\":\"files_list\""), "{request}");
        assert!(request.contains("\"type\":\"OBJECT\""), "{request}");
        assert!(request.contains("\"type\":\"STRING\""), "{request}");
    }

    #[test]
    fn gemini_teste_de_conexao_lista_modelos_nativos() {
        let (base, handle) = capture_request(
            "{\"models\":[{\"name\":\"models/gemini-3.5-flash-lite\",\"supportedGenerationMethods\":[\"generateContent\"]},{\"name\":\"models/gemini-3.5-flash\",\"supportedGenerationMethods\":[\"generateContent\"]},{\"name\":\"models/text-embedding\",\"supportedGenerationMethods\":[\"embedContent\"]}]}",
        );
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: format!("{base}/v1beta/openai/"),
                model: "gemini-2.5-flash-lite".to_owned(),
                provider: "gemini".to_owned(),
            },
            "AQ.chave-ficticia".to_owned(),
        );
        let message = provider.test_connection().unwrap();
        let request = handle.join().unwrap();
        assert!(request.starts_with("GET /v1beta/models"), "{request}");
        assert!(
            request
                .to_lowercase()
                .contains("x-goog-api-key: aq.chave-ficticia"),
            "{request}"
        );
        assert!(
            !request.to_lowercase().contains("authorization"),
            "{request}"
        );
        assert!(message.contains("Conexão OK"), "{message}");
        assert!(
            message.contains("gemini-3.5-flash-lite está disponível"),
            "{message}"
        );
        assert!(!message.contains("chave-ficticia"));
    }

    #[test]
    fn gemini_teste_sugere_modelo_quando_configurado_indisponivel() {
        let (base, _handle) = capture_request(
            "{\"models\":[{\"name\":\"models/gemini-3.5-flash\",\"supportedGenerationMethods\":[\"generateContent\"]},{\"name\":\"models/gemini-3.5-flash-lite\",\"supportedGenerationMethods\":[\"generateContent\"]}]}",
        );
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: format!("{base}/v1beta"),
                model: "modelo-que-nao-existe".to_owned(),
                provider: "gemini".to_owned(),
            },
            "AQ.chave-ficticia".to_owned(),
        );
        let message = provider.test_connection().unwrap();
        assert!(message.contains("não aparece na lista"), "{message}");
        assert!(
            message.contains("Sugestão disponível: gemini-3.5-flash-lite"),
            "{message}"
        );
    }

    #[test]
    fn normalizacao_do_perfil_gemini_antigo() {
        let mut profiles = ProviderProfiles::default();
        profiles.upsert(ProviderProfile {
            id: "g".to_owned(),
            name: "Google Gemini".to_owned(),
            provider: "gemini".to_owned(),
            base_url: "https://generativelanguage.googleapis.com/v1beta/openai/".to_owned(),
            model: "gemini-2.5-flash-lite".to_owned(),
            active: false,
        });
        profiles.upsert(profile("o", "openai"));
        assert!(profiles.normalize());
        let gemini = &profiles.profiles[0];
        assert_eq!(gemini.base_url, GEMINI_BASE_URL);
        assert_eq!(gemini.model, GEMINI_DEFAULT_MODEL);
        // Idempotente e sem tocar nos demais provedores.
        assert!(!profiles.normalize());
        assert_eq!(profiles.profiles[1].model, "modelo");
        // Modelo escolhido pelo usuário (não aposentado) é preservado.
        let (base, model) = normalize_gemini("gemini", GEMINI_BASE_URL, "gemini-3.5-flash");
        assert_eq!(base, GEMINI_BASE_URL);
        assert_eq!(model, "gemini-3.5-flash");
    }

    #[test]
    fn erro_http_vira_mensagem_curta_sem_json_cru() {
        let body = "[{\"error\":{\"code\":400,\"message\":\"Missing or invalid Authorization header.\",\"status\":\"INVALID_ARGUMENT\"}}]";
        assert_eq!(
            extract_error_message(body).as_deref(),
            Some("Missing or invalid Authorization header.")
        );
        assert_eq!(extract_error_message("sem json"), None);
    }

    #[test]
    fn openai_usa_bearer_sem_x_goog() {
        let (base_url, handle) = capture_headers();
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url,
                model: "gpt-4o-mini".to_owned(),
                provider: "openai".to_owned(),
            },
            "sk-chave-ficticia".to_owned(),
        );
        provider.chat(&[ChatMessage::user("oi")], &[]).unwrap();
        let request = handle.join().unwrap().to_lowercase();
        assert!(
            request.contains("authorization: bearer sk-chave-ficticia"),
            "{request}"
        );
        assert!(!request.contains("x-goog-api-key"), "{request}");
    }

    #[test]
    fn voz_valida_mime_tamanho_e_limita_texto_falado() {
        assert_eq!(
            validate_audio_mime("audio/webm;codecs=opus").unwrap(),
            "audio/webm"
        );
        assert_eq!(validate_audio_mime("AUDIO/WAV").unwrap(), "audio/wav");
        assert!(validate_audio_mime("video/mp4").is_err());
        assert!(validate_audio_mime("text/plain").is_err());
        // Base64 válido e pequeno passa; vazio/inválido não.
        assert!(validate_audio(&base64_encode(b"audio-ficticio"), "audio/wav").is_ok());
        assert!(validate_audio("", "audio/wav").is_err());
        assert!(validate_audio("!!!nao-base64!!!", "audio/wav").is_err());
        // Ida e volta do base64 interno (sem dependência nova).
        for sample in [&b""[..], b"a", b"ab", b"abc", b"ola mundo pt-BR"] {
            assert_eq!(base64_decode(&base64_encode(sample)).unwrap(), sample);
        }
        // Texto falado tem teto e corta em fronteira de frase.
        let long = "Frase um. ".repeat(100);
        let spoken = spoken_text(&long);
        assert!(spoken.chars().count() <= MAX_SPOKEN_CHARS);
        assert!(spoken.ends_with('.'));
        assert_eq!(spoken_text("  oi   mundo "), "oi mundo");
    }

    #[test]
    fn gemini_transcreve_audio_gravado() {
        let (base, handle) = capture_request(
            "{\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"abre meu navegador\"}]},\"finishReason\":\"STOP\"}]}",
        );
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: format!("{base}/v1beta"),
                model: GEMINI_DEFAULT_MODEL.to_owned(),
                provider: "gemini".to_owned(),
            },
            "AQ.chave-ficticia".to_owned(),
        );
        assert!(provider.supports_voice());
        let audio = base64_encode(b"RIFF-audio-ficticio");
        let text = provider.transcribe_audio(&audio, "audio/wav").unwrap();
        assert_eq!(text, "abre meu navegador");
        let request = handle.join().unwrap();
        assert!(
            request.starts_with("POST /v1beta/models/gemini-3.5-flash-lite:generateContent"),
            "{request}"
        );
        assert!(request.contains("inlineData"), "{request}");
        assert!(request.contains("\"mimeType\":\"audio/wav\""), "{request}");
        assert!(request.contains(&audio), "{request}");
        assert!(
            request.to_lowercase().contains("x-goog-api-key: "),
            "{request}"
        );
        assert!(
            !request.to_lowercase().contains("authorization"),
            "{request}"
        );
    }

    #[test]
    fn gemini_tts_devolve_wav_tocavel() {
        // PCM cru de 4 amostras, como o Gemini TTS devolve.
        let pcm: Vec<u8> = vec![0, 0, 255, 127, 0, 128, 100, 0];
        let body = serde_json::json!({
            "candidates": [{ "content": { "parts": [{
                "inlineData": {
                    "mimeType": "audio/L16;codec=pcm;rate=24000",
                    "data": base64_encode(&pcm),
                }
            }] } }]
        })
        .to_string();
        // capture_request pede &'static str; vaza a string do teste.
        let body: &'static str = Box::leak(body.into_boxed_str());
        let (base, handle) = capture_request(body);
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: format!("{base}/v1beta"),
                model: GEMINI_DEFAULT_MODEL.to_owned(),
                provider: "gemini".to_owned(),
            },
            "AQ.chave-ficticia".to_owned(),
        );
        let speech = provider.synthesize_speech("Olá, Barão!").unwrap();
        assert_eq!(speech.mime_type, "audio/wav");
        let wav = base64_decode(&speech.audio_base64).unwrap();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[44..], pcm.as_slice());
        let request = handle.join().unwrap();
        assert!(
            request.starts_with("POST /v1beta/models/gemini-2.5-flash-preview-tts:generateContent"),
            "{request}"
        );
        assert!(request.contains("responseModalities"), "{request}");
        assert!(request.contains("prebuiltVoiceConfig"), "{request}");
    }

    #[test]
    fn provedor_sem_audio_avisa_sem_fingir() {
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: "https://api.openai.com/v1".to_owned(),
                model: "gpt-4o-mini".to_owned(),
                provider: "openai".to_owned(),
            },
            "sk-ficticia".to_owned(),
        );
        assert!(!provider.supports_voice());
        let audio = base64_encode(b"audio");
        let error = provider.transcribe_audio(&audio, "audio/wav").unwrap_err();
        assert!(error.to_string().contains("não transcreve"), "{error}");
        let error = provider.synthesize_speech("oi").unwrap_err();
        assert!(error.to_string().contains("não sintetiza"), "{error}");
    }

    #[test]
    fn busca_grounding_parseia_resposta_e_fontes() {
        let body = serde_json::json!({
            "candidates": [{
                "content": { "parts": [{ "text": "O café está a R$ 32 o quilo." }] },
                "groundingMetadata": { "groundingChunks": [
                    { "web": { "uri": "https://exemplo.com/cafe", "title": "exemplo.com" } },
                    { "web": { "uri": "https://exemplo.com/cafe", "title": "duplicado" } },
                    { "web": { "uri": "https://outro.example/preco", "title": "outro.example" } }
                ] }
            }]
        });
        let result = parse_grounded_search("preço do café", &body).unwrap();
        assert_eq!(
            result.answer.as_deref(),
            Some("O café está a R$ 32 o quilo.")
        );
        assert_eq!(result.sources.len(), 2);
        assert_eq!(result.sources[0].url, "https://exemplo.com/cafe");
        assert!(result.engine.contains("Gemini"));
        assert!(search_payload("x")["tools"][0]
            .get("googleSearch")
            .is_some());
    }

    #[test]
    fn busca_duckduckgo_parseia_resumo_e_links() {
        let body = serde_json::json!({
            "Heading": "Café",
            "AbstractText": "Café é uma bebida produzida a partir dos grãos torrados.",
            "AbstractURL": "https://pt.wikipedia.org/wiki/Caf%C3%A9",
            "RelatedTopics": [
                { "Text": "Cafeína - substância", "FirstURL": "https://pt.wikipedia.org/wiki/Cafe%C3%ADna" },
                { "Name": "Grupo", "Topics": [
                    { "Text": "Espresso", "FirstURL": "https://pt.wikipedia.org/wiki/Espresso" }
                ] }
            ]
        });
        let result = parse_duckduckgo("café", &body);
        assert!(result.answer.unwrap().contains("bebida"));
        assert_eq!(result.sources.len(), 3);
        assert_eq!(result.sources[0].title, "Café");
    }
}
