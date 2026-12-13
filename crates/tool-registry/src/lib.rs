//! Registro de ferramentas do AGENTFLOW.
//!
//! O modelo de IA só enxerga ferramentas registradas aqui, com manifesto
//! válido. Ferramenta sem manifesto não existe para o agente.

use std::collections::BTreeMap;

use agentflow_shared_contracts::ToolManifest;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RegistryError {
    #[error("manifesto inválido: {0:?}")]
    InvalidManifest(Vec<String>),
    #[error("ferramenta já registrada: {0}")]
    Duplicate(String),
    #[error("ferramenta não registrada: {0}")]
    NotFound(String),
}

#[derive(Debug, Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, ToolManifest>,
}

impl ToolRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra uma ferramenta após validar o manifesto.
    ///
    /// # Errors
    /// `InvalidManifest` se o manifesto falhar na validação;
    /// `Duplicate` se o id já estiver registrado.
    pub fn register(&mut self, manifest: ToolManifest) -> Result<(), RegistryError> {
        manifest
            .validate()
            .map_err(RegistryError::InvalidManifest)?;
        if self.tools.contains_key(&manifest.id) {
            return Err(RegistryError::Duplicate(manifest.id));
        }
        self.tools.insert(manifest.id.clone(), manifest);
        Ok(())
    }

    /// # Errors
    /// `NotFound` se o id não estiver registrado.
    pub fn get(&self, tool_id: &str) -> Result<&ToolManifest, RegistryError> {
        self.tools
            .get(tool_id)
            .ok_or_else(|| RegistryError::NotFound(tool_id.to_owned()))
    }

    #[must_use]
    pub fn list(&self) -> Vec<&ToolManifest> {
        self.tools.values().collect()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.tools.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentflow_shared_contracts::{Platform, RiskLevel};

    fn manifest(id: &str) -> ToolManifest {
        ToolManifest {
            id: id.to_owned(),
            version: "0.1.0".to_owned(),
            description: "ferramenta de teste".to_owned(),
            input_schema: serde_json::json!({"type": "object"}),
            platforms: vec![Platform::Any],
            risk: RiskLevel::ReadOnly,
            required_permissions: vec![],
            idempotent: true,
            verification: "conferir resultado".to_owned(),
        }
    }

    #[test]
    fn registra_e_lista() {
        let mut registry = ToolRegistry::new();
        registry.register(manifest("files.list")).unwrap();
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.get("files.list").unwrap().id, "files.list");
    }

    #[test]
    fn duplicada_e_rejeitada() {
        let mut registry = ToolRegistry::new();
        registry.register(manifest("files.list")).unwrap();
        assert!(matches!(
            registry.register(manifest("files.list")),
            Err(RegistryError::Duplicate(_))
        ));
    }

    #[test]
    fn manifesto_invalido_e_rejeitado() {
        let mut registry = ToolRegistry::new();
        let mut bad = manifest("Files List");
        bad.verification = String::new();
        assert!(matches!(
            registry.register(bad),
            Err(RegistryError::InvalidManifest(_))
        ));
        assert!(registry.is_empty());
    }
}
