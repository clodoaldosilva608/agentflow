//! Casa inteligente do AGENTFLOW — integração local com Home Assistant.
//!
//! Regra central: nunca declarar um dispositivo ligado/desligado sem
//! confirmação técnica do estado real. Depois de chamar um serviço, o
//! cliente relê o estado da entidade e só declara sucesso se ele confere.
//! Dispositivo offline/indisponível falha com clareza.
//!
//! Fechaduras, alarmes e portões são ações críticas e ficam fora desta
//! fatia: entram com confirmação reforçada na Fase 7.

use agentflow_shared_contracts::{Platform, RiskLevel, ToolManifest};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const HOME_LIST_ID: &str = "home.list_devices";
pub const HOME_SET_ID: &str = "home.set_state";
pub const HOME_SCENE_ID: &str = "home.activate_scene";

/// Domínios permitidos nesta fatia. Críticos (lock, `alarm_control_panel`,
/// cover de portão) são recusados até a Fase 7.
pub const ALLOWED_DOMAINS: &[&str] = &["light", "switch", "fan", "scene", "input_boolean"];

#[derive(Debug, Error)]
pub enum HomeError {
    #[error("Home Assistant inacessível: {0}")]
    Unreachable(String),
    #[error("Home Assistant recusou (HTTP {status}): {body}")]
    Http { status: u16, body: String },
    #[error("resposta inesperada do Home Assistant: {0}")]
    InvalidResponse(String),
    #[error("entidade fora do escopo permitido nesta fase: {0}")]
    ForbiddenEntity(String),
    #[error("estado não confirmado: esperado {expected}, atual {actual}")]
    StateNotConfirmed { expected: String, actual: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeConfig {
    /// Ex.: `http://homeassistant.local:8123`
    pub base_url: String,
}

impl Default for HomeConfig {
    fn default() -> Self {
        Self {
            base_url: "http://homeassistant.local:8123".to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub entity_id: String,
    pub name: String,
    pub domain: String,
    pub state: String,
    pub available: bool,
}

/// Cliente REST do Home Assistant. O token de longa duração é do usuário,
/// fica no cofre do sistema e só é entregue aqui no momento do uso.
pub struct HomeAssistantClient {
    config: HomeConfig,
    token: String,
}

impl HomeAssistantClient {
    #[must_use]
    pub fn new(config: HomeConfig, token: String) -> Self {
        Self { config, token }
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value, HomeError> {
        let url = format!("{}{}", self.config.base_url.trim_end_matches('/'), path);
        let request = ureq::request(method, &url)
            .timeout(std::time::Duration::from_secs(15))
            .set("Authorization", &format!("Bearer {}", self.token))
            .set("Content-Type", "application/json");
        let result = match body {
            Some(payload) => request.send_json(payload),
            None => request.call(),
        };
        match result {
            Ok(response) => response
                .into_json()
                .map_err(|e| HomeError::InvalidResponse(e.to_string())),
            Err(ureq::Error::Status(status, response)) => Err(HomeError::Http {
                status,
                body: response.into_string().unwrap_or_default(),
            }),
            Err(ureq::Error::Transport(transport)) => {
                Err(HomeError::Unreachable(transport.to_string()))
            }
        }
    }

    /// Testa a conexão e devolve a versão do Home Assistant.
    ///
    /// # Errors
    /// Inacessível, HTTP ou resposta inválida.
    pub fn ping(&self) -> Result<String, HomeError> {
        let body = self.request("GET", "/api/config", None)?;
        Ok(body
            .get("version")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("desconhecida")
            .to_owned())
    }

    /// Lista dispositivos dos domínios permitidos, com estado real.
    ///
    /// # Errors
    /// Inacessível, HTTP ou resposta inválida.
    pub fn list_devices(&self) -> Result<Vec<Device>, HomeError> {
        let body = self.request("GET", "/api/states", None)?;
        let states = body
            .as_array()
            .ok_or_else(|| HomeError::InvalidResponse("states não é lista".to_owned()))?;
        let mut devices = Vec::new();
        for state in states {
            let entity_id = state
                .get("entity_id")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let domain = entity_id.split('.').next().unwrap_or_default().to_owned();
            if !ALLOWED_DOMAINS.contains(&domain.as_str()) {
                continue;
            }
            let current = state
                .get("state")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("unknown")
                .to_owned();
            let name = state
                .get("attributes")
                .and_then(|attrs| attrs.get("friendly_name"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or(&entity_id)
                .to_owned();
            devices.push(Device {
                available: current != "unavailable" && current != "unknown",
                entity_id,
                name,
                domain,
                state: current,
            });
        }
        devices.sort_by(|a, b| a.domain.cmp(&b.domain).then(a.name.cmp(&b.name)));
        Ok(devices)
    }

    /// Estado atual de uma entidade.
    ///
    /// # Errors
    /// Inacessível, HTTP ou resposta inválida.
    pub fn entity_state(&self, entity_id: &str) -> Result<String, HomeError> {
        let body = self.request("GET", &format!("/api/states/{entity_id}"), None)?;
        body.get("state")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| HomeError::InvalidResponse("sem state".to_owned()))
    }

    /// Liga/desliga uma entidade permitida e confirma o estado real.
    ///
    /// # Errors
    /// Entidade crítica/fora do escopo, inacessível, ou estado não
    /// confirmado após o comando.
    pub fn set_state(&self, entity_id: &str, on: bool) -> Result<Device, HomeError> {
        let domain = entity_id.split('.').next().unwrap_or_default();
        if !ALLOWED_DOMAINS.contains(&domain) || domain == "scene" {
            return Err(HomeError::ForbiddenEntity(entity_id.to_owned()));
        }
        let before = self.entity_state(entity_id)?;
        if before == "unavailable" || before == "unknown" {
            return Err(HomeError::StateNotConfirmed {
                expected: if on { "on" } else { "off" }.to_owned(),
                actual: before,
            });
        }
        let service = if on { "turn_on" } else { "turn_off" };
        self.request(
            "POST",
            &format!("/api/services/{domain}/{service}"),
            Some(serde_json::json!({ "entity_id": entity_id })),
        )?;
        // Verificação do estado real, com algumas tentativas curtas.
        let expected = if on { "on" } else { "off" };
        let mut actual = String::new();
        for attempt in 0..5 {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(400));
            }
            actual = self.entity_state(entity_id)?;
            if actual == expected {
                return Ok(Device {
                    entity_id: entity_id.to_owned(),
                    name: entity_id.to_owned(),
                    domain: domain.to_owned(),
                    state: actual,
                    available: true,
                });
            }
        }
        Err(HomeError::StateNotConfirmed {
            expected: expected.to_owned(),
            actual,
        })
    }

    /// Ativa uma cena e confirma que o serviço respondeu.
    ///
    /// # Errors
    /// Entidade fora do escopo, inacessível ou HTTP.
    pub fn activate_scene(&self, entity_id: &str) -> Result<(), HomeError> {
        if !entity_id.starts_with("scene.") {
            return Err(HomeError::ForbiddenEntity(entity_id.to_owned()));
        }
        self.request(
            "POST",
            "/api/services/scene/turn_on",
            Some(serde_json::json!({ "entity_id": entity_id })),
        )?;
        Ok(())
    }
}

/// Manifestos das ferramentas de casa inteligente.
#[must_use]
pub fn home_manifests() -> Vec<ToolManifest> {
    vec![
        ToolManifest {
            id: HOME_LIST_ID.to_owned(),
            version: "0.1.0".to_owned(),
            description: "Lista dispositivos da casa e seus estados reais".to_owned(),
            input_schema: serde_json::json!({ "type": "object", "properties": {} }),
            platforms: vec![Platform::Gateway, Platform::Any],
            risk: RiskLevel::ReadOnly,
            required_permissions: vec!["home:read".to_owned()],
            idempotent: true,
            verification: "estados lidos diretamente do Home Assistant".to_owned(),
        },
        ToolManifest {
            id: HOME_SET_ID.to_owned(),
            version: "0.1.0".to_owned(),
            description: "Liga ou desliga luz/interruptor/ventilador e confirma o estado real"
                .to_owned(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "entity_id": { "type": "string" },
                    "on": { "type": "boolean" }
                },
                "required": ["entity_id", "on"]
            }),
            platforms: vec![Platform::Gateway, Platform::Any],
            risk: RiskLevel::Medium,
            required_permissions: vec!["home:control".to_owned()],
            idempotent: true,
            verification: "reler o estado da entidade até confirmar on/off".to_owned(),
        },
        ToolManifest {
            id: HOME_SCENE_ID.to_owned(),
            version: "0.1.0".to_owned(),
            description: "Ativa uma cena do Home Assistant".to_owned(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": { "entity_id": { "type": "string" } },
                "required": ["entity_id"]
            }),
            platforms: vec![Platform::Gateway, Platform::Any],
            risk: RiskLevel::Medium,
            required_permissions: vec!["home:control".to_owned()],
            idempotent: false,
            verification: "resposta do serviço de cena do Home Assistant".to_owned(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// Servidor HTTP mínimo simulando o Home Assistant, com estado mutável.
    fn mock_ha() -> (String, Arc<Mutex<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new("off".to_owned()));
        let shared = state.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut buffer = [0_u8; 8192];
                let read = stream.read(&mut buffer).unwrap_or(0);
                let request = String::from_utf8_lossy(&buffer[..read]).into_owned();
                let current = shared.lock().unwrap().clone();
                let body = if request.contains("/api/services/light/turn_on") {
                    *shared.lock().unwrap() = "on".to_owned();
                    "[]".to_owned()
                } else if request.contains("/api/services/light/turn_off") {
                    *shared.lock().unwrap() = "off".to_owned();
                    "[]".to_owned()
                } else if request.contains("/api/states/light.sala") {
                    serde_json::json!({
                        "entity_id": "light.sala", "state": current,
                        "attributes": { "friendly_name": "Luz da sala" }
                    })
                    .to_string()
                } else if request.contains("/api/states") {
                    serde_json::json!([
                        { "entity_id": "light.sala", "state": current,
                          "attributes": { "friendly_name": "Luz da sala" } },
                        { "entity_id": "lock.porta", "state": "locked",
                          "attributes": { "friendly_name": "Fechadura" } },
                        { "entity_id": "scene.cinema", "state": "off",
                          "attributes": { "friendly_name": "Cinema" } }
                    ])
                    .to_string()
                } else if request.contains("/api/config") {
                    serde_json::json!({ "version": "2026.12.0" }).to_string()
                } else {
                    "{}".to_owned()
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (format!("http://{addr}"), state)
    }

    fn client(url: &str) -> HomeAssistantClient {
        HomeAssistantClient::new(
            HomeConfig {
                base_url: url.to_owned(),
            },
            "token-teste".to_owned(),
        )
    }

    #[test]
    fn lista_dispositivos_sem_expor_fechadura() {
        let (url, _) = mock_ha();
        let devices = client(&url).list_devices().unwrap();
        assert_eq!(devices.len(), 2);
        assert!(devices.iter().all(|d| d.domain != "lock"));
        assert_eq!(devices[0].name, "Luz da sala");
    }

    #[test]
    fn liga_e_confirma_estado_real() {
        let (url, _) = mock_ha();
        let device = client(&url).set_state("light.sala", true).unwrap();
        assert_eq!(device.state, "on");
        let device = client(&url).set_state("light.sala", false).unwrap();
        assert_eq!(device.state, "off");
    }

    #[test]
    fn fechadura_e_recusada_nesta_fase() {
        let (url, _) = mock_ha();
        assert!(matches!(
            client(&url).set_state("lock.porta", true),
            Err(HomeError::ForbiddenEntity(_))
        ));
    }
}
