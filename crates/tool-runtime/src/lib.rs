//! Runtime de ferramentas do AGENTFLOW.
//!
//! Executa apenas ferramentas conhecidas, dentro do recurso concedido, e
//! verifica o resultado antes de declarar sucesso. Primeira ferramenta real:
//! `files.list` (somente leitura).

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
