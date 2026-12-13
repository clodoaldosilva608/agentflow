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
