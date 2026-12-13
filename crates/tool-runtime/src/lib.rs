//! Runtime de ferramentas do AGENTFLOW.
//!
//! Executa apenas ferramentas conhecidas, dentro do recurso concedido, e
//! verifica o resultado antes de declarar sucesso. Primeira ferramenta real:
//! `files.list` (somente leitura).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use agentflow_shared_contracts::{Platform, RiskLevel, ToolManifest};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const FILES_LIST_ID: &str = "files.list";
/// Limite de itens devolvidos numa listagem, para não inundar a interface.
pub const MAX_ENTRIES: usize = 500;

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("ferramenta desconhecida neste runtime: {0}")]
    UnknownTool(String),
    #[error("parâmetros inválidos: {0}")]
    InvalidParameters(String),
    #[error("caminho fora do escopo concedido: {0}")]
    OutOfScope(String),
    #[error("falha de leitura: {0}")]
    Io(String),
    #[error("verificação do resultado falhou: {0}")]
    VerificationFailed(String),
}

/// Manifesto da ferramenta `files.list`.
#[must_use]
pub fn files_list_manifest() -> ToolManifest {
    ToolManifest {
        id: FILES_LIST_ID.to_owned(),
        version: "0.1.0".to_owned(),
        description: "Lista arquivos e pastas de um diretório autorizado, somente leitura"
            .to_owned(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": { "path": { "type": "string" } },
            "required": ["path"]
        }),
        platforms: vec![Platform::Any],
        risk: RiskLevel::ReadOnly,
        required_permissions: vec!["files:read".to_owned()],
        idempotent: true,
        verification: "reler o diretório e conferir a contagem de itens".to_owned(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesListResult {
    pub path: String,
    pub entries: Vec<FileEntry>,
    pub truncated: bool,
    /// Evidência da verificação pós-execução.
    pub verified_count: usize,
}

/// Executa uma ferramenta pelo id. `granted_resource` é o escopo que o
/// usuário concedeu; qualquer caminho fora dele é recusado mesmo que o
/// modelo peça.
///
/// # Errors
/// Ferramenta desconhecida, parâmetros inválidos, caminho fora do escopo,
/// falha de leitura ou verificação divergente.
pub fn execute(
    tool_id: &str,
    parameters: &serde_json::Value,
    granted_resource: &str,
) -> Result<serde_json::Value, RuntimeError> {
    match tool_id {
        FILES_LIST_ID => {
            let path = parameters
                .get("path")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| RuntimeError::InvalidParameters("path ausente".to_owned()))?;
            let result = files_list(Path::new(path), Path::new(granted_resource))?;
            serde_json::to_value(result)
                .map_err(|e| RuntimeError::VerificationFailed(e.to_string()))
        }
        FILES_READ_ID => {
            let path = parameters
                .get("path")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| RuntimeError::InvalidParameters("path ausente".to_owned()))?;
            files_read_text(Path::new(path), Path::new(granted_resource))
        }
        FILES_WRITE_ID => {
            let path = parameters
                .get("path")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| RuntimeError::InvalidParameters("path ausente".to_owned()))?;
            let content = parameters
                .get("content")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| RuntimeError::InvalidParameters("content ausente".to_owned()))?;
            files_write_text(Path::new(path), content, Path::new(granted_resource))
        }
        SYSTEM_INFO_ID => Ok(system_info()),
        other => Err(RuntimeError::UnknownTool(other.to_owned())),
    }
}

fn canonical(path: &Path) -> Result<PathBuf, RuntimeError> {
    path.canonicalize()
        .map_err(|e| RuntimeError::Io(format!("{}: {e}", path.display())))
}

fn files_list(path: &Path, granted: &Path) -> Result<FilesListResult, RuntimeError> {
    let granted = canonical(granted)?;
    let target = canonical(path)?;
    if !target.starts_with(&granted) {
        return Err(RuntimeError::OutOfScope(target.display().to_string()));
    }
    if !target.is_dir() {
        return Err(RuntimeError::InvalidParameters(format!(
            "{} não é um diretório",
            target.display()
        )));
    }
    let mut entries = Vec::new();
    let read_dir = std::fs::read_dir(&target).map_err(|e| RuntimeError::Io(e.to_string()))?;
    for entry in read_dir {
        let entry = entry.map_err(|e| RuntimeError::Io(e.to_string()))?;
        let metadata = entry.metadata().ok();
        let is_dir = metadata.as_ref().is_some_and(std::fs::Metadata::is_dir);
        entries.push(FileEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_dir,
            size_bytes: if is_dir {
                None
            } else {
                metadata.map(|m| m.len())
            },
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));
    let total = entries.len();
    let truncated = total > MAX_ENTRIES;
    entries.truncate(MAX_ENTRIES);

    // Verificação: reler e conferir a contagem antes de declarar sucesso.
    let recount = std::fs::read_dir(&target)
        .map_err(|e| RuntimeError::Io(e.to_string()))?
        .count();
    if recount != total {
        return Err(RuntimeError::VerificationFailed(format!(
            "contagem divergiu: {total} listados, {recount} na reverificação"
        )));
    }
    Ok(FilesListResult {
        path: target.display().to_string(),
        entries,
        truncated,
        verified_count: recount,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "agentflow-test-{name}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn lista_pasta_autorizada_e_verifica() {
        let dir = temp_dir("list");
        std::fs::write(dir.join("a.txt"), "ola").unwrap();
        std::fs::write(dir.join("b.pdf"), "pdf").unwrap();
        std::fs::create_dir(dir.join("sub")).unwrap();
        let result = execute(
            FILES_LIST_ID,
            &serde_json::json!({ "path": dir.to_string_lossy() }),
            &dir.to_string_lossy(),
        )
        .unwrap();
        assert_eq!(result["verified_count"], 3);
        assert_eq!(result["entries"].as_array().unwrap().len(), 3);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn caminho_fora_do_escopo_e_recusado() {
        let granted = temp_dir("granted");
        let outside = temp_dir("outside");
        let error = execute(
            FILES_LIST_ID,
            &serde_json::json!({ "path": outside.to_string_lossy() }),
            &granted.to_string_lossy(),
        );
        assert!(matches!(error, Err(RuntimeError::OutOfScope(_))));
        std::fs::remove_dir_all(granted).unwrap();
        std::fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn ferramenta_desconhecida_e_recusada() {
        assert!(matches!(
            execute("files.delete", &serde_json::json!({}), "/tmp"),
            Err(RuntimeError::UnknownTool(_))
        ));
    }
}

pub const FILES_READ_ID: &str = "files.read_text";
pub const FILES_WRITE_ID: &str = "files.write_text";
pub const SYSTEM_INFO_ID: &str = "system.info";
/// Limite de leitura de texto por chamada.
pub const MAX_READ_BYTES: u64 = 256 * 1024;

/// Manifesto de `files.read_text`.
#[must_use]
pub fn files_read_manifest() -> ToolManifest {
    ToolManifest {
        id: FILES_READ_ID.to_owned(),
        version: "0.1.0".to_owned(),
        description: "Lê um arquivo de texto dentro do escopo autorizado, somente leitura"
            .to_owned(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": { "path": { "type": "string" } },
            "required": ["path"]
        }),
        platforms: vec![Platform::Any],
        risk: RiskLevel::ReadOnly,
        required_permissions: vec!["files:read".to_owned()],
        idempotent: true,
        verification: "conferir tamanho e reler os primeiros bytes".to_owned(),
    }
}

/// Manifesto de `files.write_text` (risco médio: altera estado).
#[must_use]
pub fn files_write_manifest() -> ToolManifest {
    ToolManifest {
        id: FILES_WRITE_ID.to_owned(),
        version: "0.1.0".to_owned(),
        description:
            "Escreve um arquivo de texto dentro do escopo autorizado, com backup do anterior"
                .to_owned(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string" },
                "content": { "type": "string" }
            },
            "required": ["path", "content"]
        }),
        platforms: vec![Platform::Any],
        risk: RiskLevel::Medium,
        required_permissions: vec!["files:write".to_owned()],
        idempotent: false,
        verification: "reler o arquivo e comparar o conteúdo escrito".to_owned(),
    }
}

/// Manifesto de `system.info`.
#[must_use]
pub fn system_info_manifest() -> ToolManifest {
    ToolManifest {
        id: SYSTEM_INFO_ID.to_owned(),
        version: "0.1.0".to_owned(),
        description: "Informa sistema operacional e arquitetura do dispositivo".to_owned(),
        input_schema: serde_json::json!({ "type": "object", "properties": {} }),
        platforms: vec![Platform::Any],
        risk: RiskLevel::ReadOnly,
        required_permissions: vec!["system:read".to_owned()],
        idempotent: true,
        verification: "valores constantes do sistema em execução".to_owned(),
    }
}

fn scoped_file(path: &Path, granted: &Path) -> Result<PathBuf, RuntimeError> {
    let granted = canonical(granted)?;
    // Para escrita em arquivo novo, valida o diretório pai dentro do escopo.
    let target = if path.exists() {
        canonical(path)?
    } else {
        let parent = path
            .parent()
            .ok_or_else(|| RuntimeError::InvalidParameters("caminho sem diretório".to_owned()))?;
        let name = path
            .file_name()
            .ok_or_else(|| RuntimeError::InvalidParameters("caminho sem nome".to_owned()))?;
        canonical(parent)?.join(name)
    };
    if !target.starts_with(&granted) {
        return Err(RuntimeError::OutOfScope(target.display().to_string()));
    }
    Ok(target)
}

fn files_read_text(path: &Path, granted: &Path) -> Result<serde_json::Value, RuntimeError> {
    let target = scoped_file(path, granted)?;
    let metadata = std::fs::metadata(&target).map_err(|e| RuntimeError::Io(e.to_string()))?;
    if !metadata.is_file() {
        return Err(RuntimeError::InvalidParameters(
            "caminho não é um arquivo".to_owned(),
        ));
    }
    if metadata.len() > MAX_READ_BYTES {
        return Err(RuntimeError::InvalidParameters(format!(
            "arquivo de {} bytes excede o limite de leitura de {MAX_READ_BYTES}",
            metadata.len()
        )));
    }
    let bytes = std::fs::read(&target).map_err(|e| RuntimeError::Io(e.to_string()))?;
    // Verificação: tamanho lido confere com o metadado.
    if bytes.len() as u64 != metadata.len() {
        return Err(RuntimeError::VerificationFailed(
            "tamanho lido diverge do arquivo".to_owned(),
        ));
    }
    Ok(serde_json::json!({
        "path": target.display().to_string(),
        "sizeBytes": metadata.len(),
        "content": String::from_utf8_lossy(&bytes),
    }))
}

fn files_write_text(
    path: &Path,
    content: &str,
    granted: &Path,
) -> Result<serde_json::Value, RuntimeError> {
    let target = scoped_file(path, granted)?;
    let mut backup: Option<String> = None;
    if target.exists() {
        let backup_path = target.with_extension(format!(
            "{}.bak",
            target
                .extension()
                .map(|e| e.to_string_lossy().into_owned())
                .unwrap_or_default()
        ));
        std::fs::copy(&target, &backup_path).map_err(|e| RuntimeError::Io(e.to_string()))?;
        backup = Some(backup_path.display().to_string());
    }
    std::fs::write(&target, content).map_err(|e| RuntimeError::Io(e.to_string()))?;
    // Verificação: reler e comparar exatamente.
    let written = std::fs::read_to_string(&target).map_err(|e| RuntimeError::Io(e.to_string()))?;
    if written != content {
        return Err(RuntimeError::VerificationFailed(
            "conteúdo relido diverge do escrito".to_owned(),
        ));
    }
    Ok(serde_json::json!({
        "path": target.display().to_string(),
        "bytesWritten": content.len(),
        "backup": backup,
        "verified": true,
    }))
}

fn system_info() -> serde_json::Value {
    serde_json::json!({
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "family": std::env::consts::FAMILY,
    })
}

#[cfg(test)]
mod extra_tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "agentflow-test-{name}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn le_texto_dentro_do_escopo() {
        let dir = temp_dir("read");
        std::fs::write(dir.join("nota.txt"), "conteudo da nota").unwrap();
        let result = execute(
            FILES_READ_ID,
            &serde_json::json!({ "path": dir.join("nota.txt").to_string_lossy() }),
            &dir.to_string_lossy(),
        )
        .unwrap();
        assert_eq!(result["content"], "conteudo da nota");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn escreve_com_backup_e_verifica() {
        let dir = temp_dir("write");
        let file = dir.join("saida.txt");
        std::fs::write(&file, "antigo").unwrap();
        let result = execute(
            FILES_WRITE_ID,
            &serde_json::json!({ "path": file.to_string_lossy(), "content": "novo" }),
            &dir.to_string_lossy(),
        )
        .unwrap();
        assert_eq!(result["verified"], true);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "novo");
        assert!(result["backup"].as_str().is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn escrita_fora_do_escopo_e_recusada() {
        let granted = temp_dir("wgranted");
        let outside = temp_dir("woutside");
        let error = execute(
            FILES_WRITE_ID,
            &serde_json::json!({
                "path": outside.join("x.txt").to_string_lossy(),
                "content": "x"
            }),
            &granted.to_string_lossy(),
        );
        assert!(matches!(error, Err(RuntimeError::OutOfScope(_))));
        std::fs::remove_dir_all(granted).unwrap();
        std::fs::remove_dir_all(outside).unwrap();
    }
}

// ---------- Ferramentas system.* (abrir no aparelho) ----------
// A validação e a montagem do destino vivem aqui (testável sem SO);
// quem abre de verdade é a casca Tauri (tauri-plugin-opener), após
// aprovação. Verificação honesta: o SO aceitou abrir o destino.

pub const SYSTEM_OPEN_URL_ID: &str = "system.open_url";
pub const SYSTEM_WEB_SEARCH_ID: &str = "system.web_search";
pub const SYSTEM_OPEN_MAPS_ID: &str = "system.open_maps";
pub const SYSTEM_CALL_ID: &str = "system.call";
pub const SYSTEM_WHATSAPP_ID: &str = "system.whatsapp";
pub const SYSTEM_EMAIL_ID: &str = "system.email";

fn system_manifest(
    id: &str,
    description: &str,
    properties: &serde_json::Value,
    required: &[&str],
    risk: RiskLevel,
    permission: &str,
) -> ToolManifest {
    ToolManifest {
        id: id.to_owned(),
        version: "0.1.0".to_owned(),
        description: description.to_owned(),
        input_schema: serde_json::json!({
            "type": "object", "properties": properties.clone(), "required": required
        }),
        platforms: vec![Platform::Any],
        risk,
        required_permissions: vec![permission.to_owned()],
        idempotent: false,
        verification: "destino validado e aberto para o usuário (mini navegador do app ou aplicativo de destino)".to_owned(),
    }
}

/// Manifestos das ferramentas `system.*`.
#[must_use]
pub fn system_manifests() -> Vec<ToolManifest> {
    vec![
        system_manifest(
            SYSTEM_OPEN_URL_ID,
            "Abre um endereço https/http no mini navegador dentro do próprio AGENTFLOW, mostrando a execução na tela",
            &serde_json::json!({ "url": { "type": "string" } }),
            &["url"],
            RiskLevel::Medium,
            "system:open-url",
        ),
        system_manifest(
            SYSTEM_WEB_SEARCH_ID,
            "Pesquisa na web no mini navegador dentro do próprio AGENTFLOW (sem consulta, abre a página inicial de busca)",
            &serde_json::json!({ "query": { "type": "string" } }),
            &[],
            RiskLevel::Medium,
            "system:open-url",
        ),
        system_manifest(
            SYSTEM_OPEN_MAPS_ID,
            "Mostra um lugar ou endereço no mapa dentro do próprio AGENTFLOW (mini navegador)",
            &serde_json::json!({ "query": { "type": "string" } }),
            &["query"],
            RiskLevel::Medium,
            "system:open-url",
        ),
        system_manifest(
            SYSTEM_CALL_ID,
            "Abre o discador do aparelho com o número preenchido para ligar",
            &serde_json::json!({ "number": { "type": "string" } }),
            &["number"],
            RiskLevel::High,
            "system:call",
        ),
        system_manifest(
            SYSTEM_WHATSAPP_ID,
            "Abre o WhatsApp para um número, com mensagem opcional preenchida",
            &serde_json::json!({
                "number": { "type": "string" }, "message": { "type": "string" }
            }),
            &[],
            RiskLevel::High,
            "system:open-url",
        ),
        system_manifest(
            SYSTEM_EMAIL_ID,
            "Abre o aplicativo de e-mail com destinatário, assunto e corpo opcionais",
            &serde_json::json!({
                "to": { "type": "string" }, "subject": { "type": "string" },
                "body": { "type": "string" }
            }),
            &[],
            RiskLevel::Medium,
            "system:open-url",
        ),
    ]
}

#[must_use]
pub fn is_system_tool(tool_id: &str) -> bool {
    matches!(
        tool_id,
        SYSTEM_OPEN_URL_ID
            | SYSTEM_WEB_SEARCH_ID
            | SYSTEM_OPEN_MAPS_ID
            | SYSTEM_CALL_ID
            | SYSTEM_WHATSAPP_ID
            | SYSTEM_EMAIL_ID
    )
}

/// Ferramentas que executam **dentro do app**, no mini navegador, para o
/// usuário ver a execução acontecendo sem sair do AGENTFLOW.
#[must_use]
pub fn is_embeddable_tool(tool_id: &str) -> bool {
    // Busca não entra: buscadores bloqueiam incorporação
    // (frame-ancestors), então ela executa com resultados nativos no
    // painel do app, buscados pelo núcleo.
    matches!(tool_id, SYSTEM_OPEN_URL_ID | SYSTEM_OPEN_MAPS_ID)
}

/// Destino de execução visível: URL incorporável no mini navegador do
/// app, URL externa equivalente (reserva, se o site bloquear
/// incorporação) e título para a barra do painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmbedTarget {
    pub url: String,
    pub external_url: String,
    pub title: String,
}

/// Monta o destino do mini navegador para `system.open_url` e
/// `system.open_maps` (embed oficial do Google Maps). Sites
/// arbitrários podem bloquear com
/// `X-Frame-Options`/CSP — nesse caso a interface oferece abrir fora,
/// sem fingir que carregou.
///
/// # Errors
/// Ferramenta não incorporável ou parâmetros inválidos (mesma
/// validação de [`system_target`]).
pub fn embed_target(
    tool_id: &str,
    parameters: &serde_json::Value,
) -> Result<EmbedTarget, RuntimeError> {
    let external_url = system_target(tool_id, parameters)?;
    match tool_id {
        SYSTEM_OPEN_URL_ID => {
            let host = external_url
                .split("://")
                .nth(1)
                .unwrap_or_default()
                .split(['/', '?', '#'])
                .next()
                .unwrap_or_default()
                .to_owned();
            Ok(EmbedTarget {
                title: format!("Mini navegador · {host}"),
                url: external_url.clone(),
                external_url,
            })
        }
        SYSTEM_OPEN_MAPS_ID => {
            let query = param(parameters, "query").ok_or_else(|| invalid("query ausente"))?;
            Ok(EmbedTarget {
                url: format!(
                    "https://maps.google.com/maps?q={}&output=embed",
                    percent_encode(query)
                ),
                external_url,
                title: format!("Mapa · {query}"),
            })
        }
        other => Err(RuntimeError::UnknownTool(format!(
            "{other} não executa no mini navegador"
        ))),
    }
}

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

fn param<'a>(parameters: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    parameters
        .get(key)
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn invalid(message: &str) -> RuntimeError {
    RuntimeError::InvalidParameters(message.to_owned())
}

/// Valida os parâmetros e monta o destino exato que será aberto.
/// Esquemas perigosos (javascript:, file:, data:, intent:...) são
/// recusados aqui, antes de qualquer aprovação.
///
/// # Errors
/// Parâmetro ausente ou inválido (URL, número, e-mail).
pub fn system_target(
    tool_id: &str,
    parameters: &serde_json::Value,
) -> Result<String, RuntimeError> {
    match tool_id {
        SYSTEM_OPEN_URL_ID => {
            let raw = param(parameters, "url").ok_or_else(|| invalid("url ausente"))?;
            let url = if raw.contains("://") {
                raw.to_owned()
            } else {
                format!("https://{raw}")
            };
            let lower = url.to_lowercase();
            if !(lower.starts_with("https://") || lower.starts_with("http://")) {
                return Err(invalid(
                    "só abro endereços https/http; esquema recusado por segurança",
                ));
            }
            let host = url
                .split("://")
                .nth(1)
                .unwrap_or_default()
                .split(['/', '?', '#'])
                .next()
                .unwrap_or_default();
            if host.is_empty() || host.contains(char::is_whitespace) || !host.contains('.') {
                return Err(invalid("endereço sem domínio válido"));
            }
            if url.contains(char::is_whitespace) {
                return Err(invalid("endereço com espaços"));
            }
            Ok(url)
        }
        SYSTEM_WEB_SEARCH_ID => Ok(match param(parameters, "query") {
            Some(query) => format!("https://www.google.com/search?q={}", percent_encode(query)),
            None => "https://www.google.com/".to_owned(),
        }),
        SYSTEM_OPEN_MAPS_ID => {
            let query = param(parameters, "query").ok_or_else(|| invalid("query ausente"))?;
            Ok(format!(
                "https://www.google.com/maps/search/?api=1&query={}",
                percent_encode(query)
            ))
        }
        SYSTEM_CALL_ID => {
            let number = clean_number(
                param(parameters, "number").ok_or_else(|| invalid("number ausente"))?,
            )?;
            Ok(format!("tel:{number}"))
        }
        SYSTEM_WHATSAPP_ID => {
            let mut url = match param(parameters, "number") {
                Some(raw) => format!(
                    "https://wa.me/{}",
                    clean_number(raw)?.trim_start_matches('+')
                ),
                None => "https://wa.me/".to_owned(),
            };
            if let Some(message) = param(parameters, "message") {
                {
                    let _ = write!(url, "?text={}", percent_encode(message));
                }
            }
            Ok(url)
        }
        SYSTEM_EMAIL_ID => {
            let mut url = "mailto:".to_owned();
            if let Some(to) = param(parameters, "to") {
                if !to.contains('@') || to.contains(char::is_whitespace) {
                    return Err(invalid("endereço de e-mail inválido"));
                }
                url.push_str(to);
            }
            let mut parts = Vec::new();
            if let Some(subject) = param(parameters, "subject") {
                parts.push(format!("subject={}", percent_encode(subject)));
            }
            if let Some(body) = param(parameters, "body") {
                parts.push(format!("body={}", percent_encode(body)));
            }
            if !parts.is_empty() {
                url.push('?');
                url.push_str(&parts.join("&"));
            }
            Ok(url)
        }
        other => Err(RuntimeError::UnknownTool(other.to_owned())),
    }
}

fn clean_number(raw: &str) -> Result<String, RuntimeError> {
    let mut cleaned = String::new();
    for (index, ch) in raw.chars().enumerate() {
        match ch {
            '0'..='9' => cleaned.push(ch),
            '+' if index == 0 => cleaned.push(ch),
            ' ' | '-' | '(' | ')' | '.' => {}
            _ => return Err(invalid("número de telefone inválido")),
        }
    }
    let digits = cleaned.chars().filter(char::is_ascii_digit).count();
    if !(3..=15).contains(&digits) {
        return Err(invalid("número de telefone com tamanho inválido"));
    }
    Ok(cleaned)
}

#[cfg(test)]
mod system_tests {
    use super::*;

    #[test]
    fn open_url_aceita_https_e_completa_dominio() {
        let target = system_target(
            SYSTEM_OPEN_URL_ID,
            &serde_json::json!({ "url": "example.com/pagina" }),
        )
        .unwrap();
        assert_eq!(target, "https://example.com/pagina");
    }

    #[test]
    fn esquemas_perigosos_sao_recusados() {
        for url in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,oi",
            "intent://scan#Intent;scheme=zxing;end",
            "https://sem-dominio",
        ] {
            assert!(
                system_target(SYSTEM_OPEN_URL_ID, &serde_json::json!({ "url": url })).is_err(),
                "deveria recusar {url}"
            );
        }
    }

    #[test]
    fn busca_e_mapas_codificam_a_consulta() {
        assert_eq!(
            system_target(
                SYSTEM_WEB_SEARCH_ID,
                &serde_json::json!({ "query": "preço do café & açúcar" })
            )
            .unwrap(),
            "https://www.google.com/search?q=pre%C3%A7o%20do%20caf%C3%A9%20%26%20a%C3%A7%C3%BAcar"
        );
        assert_eq!(
            system_target(SYSTEM_WEB_SEARCH_ID, &serde_json::json!({})).unwrap(),
            "https://www.google.com/"
        );
        assert!(system_target(
            SYSTEM_OPEN_MAPS_ID,
            &serde_json::json!({ "query": "praia de boa viagem" })
        )
        .unwrap()
        .contains("query=praia%20de%20boa%20viagem"));
    }

    #[test]
    fn ligacao_whatsapp_e_email_validam() {
        assert_eq!(
            system_target(
                SYSTEM_CALL_ID,
                &serde_json::json!({ "number": "+55 (81) 99999-0000" })
            )
            .unwrap(),
            "tel:+5581999990000"
        );
        assert!(system_target(SYSTEM_CALL_ID, &serde_json::json!({ "number": "abc" })).is_err());
        assert_eq!(
            system_target(
                SYSTEM_WHATSAPP_ID,
                &serde_json::json!({ "number": "5581999990000", "message": "olá mundo" })
            )
            .unwrap(),
            "https://wa.me/5581999990000?text=ol%C3%A1%20mundo"
        );
        assert_eq!(
            system_target(
                SYSTEM_EMAIL_ID,
                &serde_json::json!({ "to": "a@b.com", "subject": "oi você" })
            )
            .unwrap(),
            "mailto:a@b.com?subject=oi%20voc%C3%AA"
        );
        assert!(
            system_target(SYSTEM_EMAIL_ID, &serde_json::json!({ "to": "sem-arroba" })).is_err()
        );
    }

    #[test]
    fn mini_navegador_usa_destinos_incorporaveis_com_reserva_externa() {
        // Busca não é iframe (buscadores bloqueiam incorporação): ela
        // executa com resultados nativos buscados pelo núcleo.
        assert!(!is_embeddable_tool(SYSTEM_WEB_SEARCH_ID));
        assert!(embed_target(
            SYSTEM_WEB_SEARCH_ID,
            &serde_json::json!({ "query": "preço do café" })
        )
        .is_err());
        // Mapas incorporado; site direto vai como está, com título do host.
        let maps = embed_target(
            SYSTEM_OPEN_MAPS_ID,
            &serde_json::json!({ "query": "praia de boa viagem" }),
        )
        .unwrap();
        assert_eq!(
            maps.url,
            "https://maps.google.com/maps?q=praia%20de%20boa%20viagem&output=embed"
        );
        let site = embed_target(
            SYSTEM_OPEN_URL_ID,
            &serde_json::json!({ "url": "example.com/pagina" }),
        )
        .unwrap();
        assert_eq!(site.url, "https://example.com/pagina");
        assert_eq!(site.external_url, site.url);
        assert!(site.title.contains("example.com"));
        // Ligação/WhatsApp/e-mail não embutem; esquema perigoso é recusado.
        assert!(is_embeddable_tool(SYSTEM_OPEN_URL_ID));
        assert!(!is_embeddable_tool(SYSTEM_CALL_ID));
        assert!(embed_target(SYSTEM_CALL_ID, &serde_json::json!({ "number": "123" })).is_err());
        assert!(embed_target(
            SYSTEM_OPEN_URL_ID,
            &serde_json::json!({ "url": "javascript:alert(1)" })
        )
        .is_err());
    }
}
