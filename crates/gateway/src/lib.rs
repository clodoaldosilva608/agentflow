//! Gateway do AGENTFLOW — controle remoto seguro (ADR-004).
//!
//! Modelo: o gateway em casa **não abre portas**. Ele faz conexão de saída
//! (polling HTTPS) para um broker substituível/auto-hospedável e só aceita
//! comandos **assinados** (Ed25519) por dispositivos pareados, com escopo
//! mínimo, validade curta, nonce anti-replay e revogação imediata.
//! Emergency Lock bloqueia todo comando remoto.
//!
//! Comando remoto verificado vira proposta local: ações que alteram estado
//! continuam passando pela política e aprovação do núcleo.

use chrono::{DateTime, Duration, Utc};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;
use uuid::Uuid;

pub const MAX_COMMAND_TTL_MINUTES: i64 = 5;

#[derive(Debug, Error, PartialEq)]
pub enum GatewayError {
    #[error("dispositivo não pareado ou revogado: {0}")]
    UnknownDevice(String),
    #[error("assinatura inválida")]
    InvalidSignature,
    #[error("comando expirado")]
    Expired,
    #[error("validade do comando acima do máximo permitido")]
    TtlTooLong,
    #[error("nonce repetido (replay bloqueado)")]
    Replay,
    #[error("escopo insuficiente para a ação pedida")]
    ScopeDenied,
    #[error("Emergency Lock ativo: comandos remotos bloqueados")]
    EmergencyLock,
    #[error("broker inacessível: {0}")]
    BrokerUnreachable(String),
    #[error("resposta inválida do broker: {0}")]
    InvalidBrokerResponse(String),
}

/// Escopos que um dispositivo pareado pode receber.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Ler estados da casa.
    HomeRead,
    /// Ligar/desligar dispositivos comuns e cenas.
    HomeControl,
    /// Ações críticas (fechadura, alarme, portão) — confirmação reforçada.
    HomeCritical,
}

/// Dispositivo pareado (celular, outro computador).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    /// Chave pública Ed25519 em hex (64 caracteres).
    pub public_key_hex: String,
    pub scopes: Vec<Scope>,
    pub revoked: bool,
}

/// Comando remoto assinado.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteCommand {
    pub id: Uuid,
    pub device_id: String,
    pub tool_id: String,
    pub parameters: serde_json::Value,
    pub required_scope: Scope,
    pub nonce: String,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    /// Assinatura Ed25519 (hex) sobre a forma canônica do comando.
    pub signature_hex: String,
}

fn canonical(command: &RemoteCommand) -> Vec<u8> {
    format!(
        "{}|{}|{}|{}|{:?}|{}|{}|{}",
        command.id,
        command.device_id,
        command.tool_id,
        command.parameters,
        command.required_scope,
        command.nonce,
        command.issued_at.to_rfc3339(),
        command.expires_at.to_rfc3339()
    )
    .into_bytes()
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut acc, byte| {
        use std::fmt::Write as _;
        let _ = write!(acc, "{byte:02x}");
        acc
    })
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

/// Identidade de um dispositivo (chave privada fica no aparelho/cofre).
pub struct DeviceIdentity {
    signing_key: SigningKey,
}

impl DeviceIdentity {
    #[must_use]
    pub fn generate() -> Self {
        Self {
            signing_key: SigningKey::generate(&mut rand_core::OsRng),
        }
    }

    #[must_use]
    pub fn public_key_hex(&self) -> String {
        to_hex(self.signing_key.verifying_key().as_bytes())
    }

    /// Assina um comando com validade curta e nonce único.
    #[must_use]
    pub fn sign_command(
        &self,
        device_id: &str,
        tool_id: &str,
        parameters: serde_json::Value,
        required_scope: Scope,
    ) -> RemoteCommand {
        let now = Utc::now();
        let mut command = RemoteCommand {
            id: Uuid::new_v4(),
            device_id: device_id.to_owned(),
            tool_id: tool_id.to_owned(),
            parameters,
            required_scope,
            nonce: Uuid::new_v4().to_string(),
            issued_at: now,
            expires_at: now + Duration::minutes(MAX_COMMAND_TTL_MINUTES),
            signature_hex: String::new(),
        };
        command.signature_hex = to_hex(&self.signing_key.sign(&canonical(&command)).to_bytes());
        command
    }
}

/// Estado do gateway: dispositivos pareados, nonces vistos, Emergency Lock.
#[derive(Default)]
pub struct Gateway {
    devices: Vec<PairedDevice>,
    seen_nonces: HashSet<String>,
    emergency_lock: bool,
}

impl Gateway {
    #[must_use]
    pub fn new(devices: Vec<PairedDevice>) -> Self {
        Self {
            devices,
            seen_nonces: HashSet::new(),
            emergency_lock: false,
        }
    }

    pub fn pair(&mut self, device: PairedDevice) {
        self.devices.retain(|existing| existing.id != device.id);
        self.devices.push(device);
    }

    pub fn revoke(&mut self, device_id: &str) {
        for device in &mut self.devices {
            if device.id == device_id {
                device.revoked = true;
            }
        }
    }

    #[must_use]
    pub fn devices(&self) -> &[PairedDevice] {
        &self.devices
    }

    pub fn set_emergency_lock(&mut self, on: bool) {
        self.emergency_lock = on;
    }

    #[must_use]
    pub fn emergency_lock(&self) -> bool {
        self.emergency_lock
    }

    /// Verifica um comando remoto: pareamento, revogação, escopo, validade,
    /// anti-replay e assinatura. Só então ele pode virar proposta local.
    ///
    /// # Errors
    /// Qualquer verificação reprovada, com motivo específico.
    pub fn verify(&mut self, command: &RemoteCommand) -> Result<(), GatewayError> {
        if self.emergency_lock {
            return Err(GatewayError::EmergencyLock);
        }
        let device = self
            .devices
            .iter()
            .find(|device| device.id == command.device_id && !device.revoked)
            .ok_or_else(|| GatewayError::UnknownDevice(command.device_id.clone()))?;
        if !device.scopes.contains(&command.required_scope) {
            return Err(GatewayError::ScopeDenied);
        }
        let now = Utc::now();
        if command.expires_at < now || command.issued_at > now + Duration::minutes(1) {
            return Err(GatewayError::Expired);
        }
        if command.expires_at - command.issued_at > Duration::minutes(MAX_COMMAND_TTL_MINUTES) {
            return Err(GatewayError::TtlTooLong);
        }
        if self.seen_nonces.contains(&command.nonce) {
            return Err(GatewayError::Replay);
        }
        let key_bytes: [u8; 32] = from_hex(&device.public_key_hex)
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or(GatewayError::InvalidSignature)?;
        let verifying_key =
            VerifyingKey::from_bytes(&key_bytes).map_err(|_| GatewayError::InvalidSignature)?;
        let signature_bytes: [u8; 64] = from_hex(&command.signature_hex)
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or(GatewayError::InvalidSignature)?;
        verifying_key
            .verify(
                &canonical(command),
                &Signature::from_bytes(&signature_bytes),
            )
            .map_err(|_| GatewayError::InvalidSignature)?;
        self.seen_nonces.insert(command.nonce.clone());
        Ok(())
    }

    /// Busca comandos pendentes no broker (conexão de saída, sem abrir
    /// portas). O broker é substituível e pode ser auto-hospedado; ele só
    /// transporta comandos assinados, nunca decide nada.
    ///
    /// # Errors
    /// Broker inacessível ou resposta fora do protocolo.
    pub fn poll_broker(&self, broker_url: &str) -> Result<Vec<RemoteCommand>, GatewayError> {
        let url = format!("{}/commands", broker_url.trim_end_matches('/'));
        let response = ureq::get(&url)
            .timeout(std::time::Duration::from_secs(20))
            .call()
            .map_err(|error| GatewayError::BrokerUnreachable(error.to_string()))?;
        let body: serde_json::Value = response
            .into_json()
            .map_err(|error| GatewayError::InvalidBrokerResponse(error.to_string()))?;
        let commands = body
            .get("commands")
            .cloned()
            .ok_or_else(|| GatewayError::InvalidBrokerResponse("sem commands".to_owned()))?;
        serde_json::from_value(commands)
            .map_err(|error| GatewayError::InvalidBrokerResponse(error.to_string()))
    }
}

/// Código de pareamento legível para o usuário confirmar no outro aparelho.
#[must_use]
pub fn pairing_code(public_key_hex: &str) -> String {
    let digest: String = public_key_hex.chars().take(12).collect();
    format!("{}-{}-{}", &digest[0..4], &digest[4..8], &digest[8..12]).to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (Gateway, DeviceIdentity) {
        let identity = DeviceIdentity::generate();
        let gateway = Gateway::new(vec![PairedDevice {
            id: "celular".to_owned(),
            name: "Celular".to_owned(),
            public_key_hex: identity.public_key_hex(),
            scopes: vec![Scope::HomeRead, Scope::HomeControl],
            revoked: false,
        }]);
        (gateway, identity)
    }

    fn command(identity: &DeviceIdentity) -> RemoteCommand {
        identity.sign_command(
            "celular",
            "home.set_state",
            serde_json::json!({ "entity_id": "light.sala", "on": true }),
            Scope::HomeControl,
        )
    }

    #[test]
    fn comando_assinado_valido_e_aceito() {
        let (mut gateway, identity) = setup();
        assert!(gateway.verify(&command(&identity)).is_ok());
    }

    #[test]
    fn replay_e_bloqueado() {
        let (mut gateway, identity) = setup();
        let command = command(&identity);
        assert!(gateway.verify(&command).is_ok());
        assert_eq!(gateway.verify(&command), Err(GatewayError::Replay));
    }

    #[test]
    fn comando_adulterado_e_recusado() {
        let (mut gateway, identity) = setup();
        let mut command = command(&identity);
        command.parameters = serde_json::json!({ "entity_id": "lock.porta", "on": true });
        assert_eq!(
            gateway.verify(&command),
            Err(GatewayError::InvalidSignature)
        );
    }

    #[test]
    fn revogacao_e_emergency_lock_bloqueiam() {
        let (mut gateway, identity) = setup();
        gateway.revoke("celular");
        assert!(matches!(
            gateway.verify(&command(&identity)),
            Err(GatewayError::UnknownDevice(_))
        ));
        let (mut gateway, identity) = setup();
        gateway.set_emergency_lock(true);
        assert_eq!(
            gateway.verify(&command(&identity)),
            Err(GatewayError::EmergencyLock)
        );
    }

    #[test]
    fn escopo_critico_sem_concessao_e_negado() {
        let (mut gateway, identity) = setup();
        let critical = identity.sign_command(
            "celular",
            "home.set_state",
            serde_json::json!({ "entity_id": "lock.porta", "on": false }),
            Scope::HomeCritical,
        );
        assert_eq!(gateway.verify(&critical), Err(GatewayError::ScopeDenied));
    }
}
