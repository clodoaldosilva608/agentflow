//! Plugins e sincronização seletiva (Fase 10).
//!
//! Plugin de terceiro **não herda permissões** do núcleo nem de outros
//! módulos: o manifesto declara capacidades e cada capacidade precisa de
//! concessão explícita do usuário. Sem concessão, a capacidade é negada.
//! A execução isolada (WASM/processo) entra atrás deste contrato; este
//! crate é a barreira de permissões e o formato de sync.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum PluginError {
    #[error("manifesto inválido: {0}")]
    InvalidManifest(String),
    #[error("capacidade não concedida ao plugin: {0}")]
    CapabilityDenied(String),
    #[error("pacote de sync corrompido ou adulterado")]
    CorruptBundle,
}

/// Manifesto de um plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    /// Capacidades pedidas (ex.: `files:read`, `home:read`).
    pub capabilities: Vec<String>,
    /// Ferramentas que o plugin oferece.
    pub tools: Vec<String>,
}

impl PluginManifest {
    /// Valida o manifesto. Capacidades críticas nunca são concedíveis a
    /// plugin de terceiro nesta fase.
    ///
    /// # Errors
    /// Id/nome/versão vazios ou capacidade crítica pedida.
    pub fn validate(&self) -> Result<(), PluginError> {
        if self.id.trim().is_empty()
            || self.name.trim().is_empty()
            || self.version.trim().is_empty()
        {
            return Err(PluginError::InvalidManifest(
                "id, nome e versão são obrigatórios".to_owned(),
            ));
        }
        if self
            .capabilities
            .iter()
            .any(|capability| capability == "home:critical" || capability == "secrets:read")
        {
            return Err(PluginError::InvalidManifest(
                "capacidade crítica não é concedível a plugin".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Plugin instalado com as capacidades que o usuário concedeu.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPlugin {
    pub manifest: PluginManifest,
    pub granted_capabilities: Vec<String>,
    pub enabled: bool,
}

impl InstalledPlugin {
    /// Verifica se o plugin pode usar uma capacidade: precisa estar ativo,
    /// ter pedido no manifesto **e** ter recebido concessão do usuário.
    ///
    /// # Errors
    /// Capacidade não pedida, não concedida ou plugin desativado.
    pub fn require_capability(&self, capability: &str) -> Result<(), PluginError> {
        if !self.enabled
            || !self.manifest.capabilities.iter().any(|c| c == capability)
            || !self.granted_capabilities.iter().any(|c| c == capability)
        {
            return Err(PluginError::CapabilityDenied(capability.to_owned()));
        }
        Ok(())
    }
}

/// Pacote de sincronização seletiva: só as categorias escolhidas pelo
/// usuário, nunca segredos, com checksum de integridade.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncBundle {
    pub categories: Vec<String>,
    pub payload: serde_json::Value,
    pub checksum_sha256: String,
}

fn checksum(payload: &serde_json::Value) -> String {
    let mut hasher = Sha256::new();
    hasher.update(payload.to_string().as_bytes());
    hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut acc, byte| {
            use std::fmt::Write as _;
            let _ = write!(acc, "{byte:02x}");
            acc
        })
}

/// Monta um pacote de sync apenas com as categorias selecionadas.
/// Chaves que pareçam segredo são removidas antes de empacotar.
#[must_use]
pub fn build_sync_bundle(
    categories: Vec<String>,
    mut data: serde_json::Map<String, serde_json::Value>,
) -> SyncBundle {
    data.retain(|key, _| categories.contains(key));
    for value in data.values_mut() {
        strip_secrets(value);
    }
    let payload = serde_json::Value::Object(data);
    SyncBundle {
        categories,
        checksum_sha256: checksum(&payload),
        payload,
    }
}

fn strip_secrets(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.retain(|key, _| {
                let lower = key.to_lowercase();
                !lower.contains("token")
                    && !lower.contains("secret")
                    && !lower.contains("password")
                    && !lower.contains("api_key")
                    && !lower.contains("apikey")
            });
            for nested in map.values_mut() {
                strip_secrets(nested);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                strip_secrets(item);
            }
        }
        _ => {}
    }
}

impl SyncBundle {
    /// Verifica integridade antes de importar.
    ///
    /// # Errors
    /// Checksum divergente.
    pub fn verify(&self) -> Result<(), PluginError> {
        if checksum(&self.payload) == self.checksum_sha256 {
            Ok(())
        } else {
            Err(PluginError::CorruptBundle)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin(granted: Vec<String>) -> InstalledPlugin {
        InstalledPlugin {
            manifest: PluginManifest {
                id: "exemplo".to_owned(),
                name: "Exemplo".to_owned(),
                version: "0.1.0".to_owned(),
                author: "comunidade".to_owned(),
                capabilities: vec!["files:read".to_owned()],
                tools: vec!["exemplo.ola".to_owned()],
            },
            granted_capabilities: granted,
            enabled: true,
        }
    }

    #[test]
    fn plugin_sem_concessao_e_negado() {
        assert!(plugin(vec![]).require_capability("files:read").is_err());
        assert!(plugin(vec!["files:read".to_owned()])
            .require_capability("files:read")
            .is_ok());
        assert!(plugin(vec!["files:read".to_owned()])
            .require_capability("home:control")
            .is_err());
    }

    #[test]
    fn manifesto_com_capacidade_critica_e_invalido() {
        let mut manifest = plugin(vec![]).manifest;
        manifest.capabilities.push("home:critical".to_owned());
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn sync_seletiva_remove_segredos_e_verifica() {
        let mut data = serde_json::Map::new();
        data.insert(
            "memory".to_owned(),
            serde_json::json!([{ "text": "oi", "api_key": "segredo" }]),
        );
        data.insert("routines".to_owned(), serde_json::json!([]));
        let bundle = build_sync_bundle(vec!["memory".to_owned()], data);
        assert!(bundle.payload.get("routines").is_none());
        assert!(!bundle.payload.to_string().contains("segredo"));
        assert!(bundle.verify().is_ok());
        let mut tampered = bundle;
        tampered.payload = serde_json::json!({ "memory": [] });
        assert_eq!(tampered.verify(), Err(PluginError::CorruptBundle));
    }
}
