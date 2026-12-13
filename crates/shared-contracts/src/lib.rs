//! Contratos compartilhados do AGENTFLOW.
//!
//! Estes tipos são a fronteira entre interface, Agent Core, ferramentas e
//! agentes externos. A IA propõe ações nestes formatos; quem decide se elas
//! podem executar é o Policy Engine, nunca o modelo.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Nível de autonomia concedido pelo usuário (ver Fase 0, documento 05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutonomyLevel {
    /// 0 — somente observação.
    Observation,
    /// 1 — cada ação aguarda aprovação.
    Assisted,
    /// 2 — executa dentro de escopo previamente concedido.
    Bounded,
    /// 3 — ação crítica, sempre com confirmação específica.
    Critical,
}

/// Risco declarado por uma ferramenta no seu manifesto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    ReadOnly,
    Low,
    Medium,
    High,
    Critical,
}

/// Plataformas onde uma ferramenta pode existir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
    Android,
    Ios,
    Gateway,
    Any,
}

/// Manifesto de uma ferramenta registrada.
///
/// Nenhuma ferramenta executa sem manifesto válido: schema de entrada,
/// plataformas, risco e permissões exigidas são declarados antes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolManifest {
    pub id: String,
    pub version: String,
    pub description: String,
    /// JSON Schema dos parâmetros de entrada.
    pub input_schema: serde_json::Value,
    pub platforms: Vec<Platform>,
    pub risk: RiskLevel,
    /// Permissões exigidas, no formato `categoria:acao` (ex.: `files:read`).
    pub required_permissions: Vec<String>,
    pub idempotent: bool,
    /// Como o resultado é verificado após a execução.
    pub verification: String,
}

impl ToolManifest {
    /// Valida as regras mínimas de um manifesto.
    ///
    /// # Errors
    /// Retorna a lista de problemas encontrados.
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut problems = Vec::new();
        if self.id.trim().is_empty() {
            problems.push("id vazio".to_owned());
        }
        if !self
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
        {
            problems.push("id deve usar apenas [a-z0-9._-]".to_owned());
        }
        if self.description.trim().is_empty() {
            problems.push("descrição vazia".to_owned());
        }
        if self.platforms.is_empty() {
            problems.push("nenhuma plataforma declarada".to_owned());
        }
        if self.verification.trim().is_empty() {
            problems.push("verificação do resultado não declarada".to_owned());
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }
}

/// Concessão de permissão feita pelo usuário.
///
/// Sempre vinculada a ferramenta, recurso, escopo e validade. Somente o
/// usuário concede; o agente nunca concede permissão a si mesmo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PermissionGrant {
    pub id: Uuid,
    pub tool_id: String,
    /// Recurso exato ou prefixo autorizado (ex.: uma pasta).
    pub resource: String,
    pub purpose: String,
    pub granted_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

impl PermissionGrant {
    #[must_use]
    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        self.revoked_at.is_none() && self.expires_at.is_none_or(|exp| exp > now)
    }

    /// Verdadeiro se a concessão cobre a ferramenta e o recurso pedidos.
    #[must_use]
    pub fn covers(&self, tool_id: &str, resource: &str, now: DateTime<Utc>) -> bool {
        self.is_active(now)
            && self.tool_id == tool_id
            && (resource == self.resource
                || resource
                    .strip_prefix(&self.resource)
                    .is_some_and(|rest| rest.starts_with(['/', '\\'])))
    }
}

/// Proposta de ação submetida à política. Pode vir do modelo de IA, de um
/// agente externo ou de uma automação — a origem nunca concede autoridade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionProposal {
    pub id: Uuid,
    pub tool_id: String,
    pub resource: String,
    pub summary: String,
    pub parameters: serde_json::Value,
    pub requested_by: Requester,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Requester {
    User,
    AgentCore,
    ExternalAgent { agent_id: String },
    Automation { automation_id: String },
    Plugin { plugin_id: String },
}

/// Decisão do Policy Engine sobre uma proposta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "decision")]
pub enum PolicyDecision {
    Allow { grant_id: Uuid },
    RequireApproval { reason: String },
    Deny { reason: String },
}

/// Pedido de aprovação mostrado ao usuário com a consequência exata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub id: Uuid,
    pub proposal: ActionProposal,
    pub consequence: String,
    pub expires_at: DateTime<Utc>,
}

/// Estado de uma tarefa. Transições inválidas são erro, não silêncio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Proposed,
    AwaitingApproval,
    Approved,
    Executing,
    Verified,
    Failed,
    Cancelled,
    Denied,
}

impl TaskState {
    #[must_use]
    pub fn can_transition_to(self, next: Self) -> bool {
        use TaskState::{
            Approved, AwaitingApproval, Cancelled, Denied, Executing, Failed, Proposed, Verified,
        };
        matches!(
            (self, next),
            (Proposed, AwaitingApproval | Approved | Denied | Cancelled)
                | (AwaitingApproval, Approved | Denied | Cancelled)
                | (Approved, Executing | Cancelled)
                | (Executing, Verified | Failed | Cancelled)
        )
    }

    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            TaskState::Verified | TaskState::Failed | TaskState::Cancelled | TaskState::Denied
        )
    }
}

/// Evento de auditoria: quem pediu, o que foi decidido e o resultado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub actor: String,
    pub action: String,
    pub resource: String,
    pub decision: String,
    pub outcome: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> ToolManifest {
        ToolManifest {
            id: "files.list".to_owned(),
            version: "0.1.0".to_owned(),
            description: "Lista arquivos de uma pasta autorizada".to_owned(),
            input_schema: serde_json::json!({"type": "object"}),
            platforms: vec![Platform::Any],
            risk: RiskLevel::ReadOnly,
            required_permissions: vec!["files:read".to_owned()],
            idempotent: true,
            verification: "reler a listagem e conferir a contagem".to_owned(),
        }
    }

    #[test]
    fn manifesto_valido_passa() {
        assert!(manifest().validate().is_ok());
    }

    #[test]
    fn manifesto_sem_verificacao_falha() {
        let mut m = manifest();
        m.verification = String::new();
        assert!(m.validate().is_err());
    }

    #[test]
    fn concessao_expirada_nao_cobre() {
        let now = Utc::now();
        let grant = PermissionGrant {
            id: Uuid::new_v4(),
            tool_id: "files.list".to_owned(),
            resource: "/home/user/Downloads".to_owned(),
            purpose: "organizar documentos".to_owned(),
            granted_at: now,
            expires_at: Some(now - chrono::Duration::hours(1)),
            revoked_at: None,
        };
        assert!(!grant.covers("files.list", "/home/user/Downloads/a.pdf", now));
    }

    #[test]
    fn concessao_cobre_subcaminho_mas_nao_prefixo_parcial() {
        let now = Utc::now();
        let grant = PermissionGrant {
            id: Uuid::new_v4(),
            tool_id: "files.list".to_owned(),
            resource: "/home/user/Downloads".to_owned(),
            purpose: "organizar documentos".to_owned(),
            granted_at: now,
            expires_at: None,
            revoked_at: None,
        };
        assert!(grant.covers("files.list", "/home/user/Downloads/a.pdf", now));
        assert!(!grant.covers("files.list", "/home/user/Downloads2/a.pdf", now));
        assert!(!grant.covers("files.delete", "/home/user/Downloads/a.pdf", now));
    }

    #[test]
    fn maquina_de_estados_rejeita_salto_invalido() {
        assert!(TaskState::Proposed.can_transition_to(TaskState::AwaitingApproval));
        assert!(!TaskState::Proposed.can_transition_to(TaskState::Verified));
        assert!(!TaskState::Verified.can_transition_to(TaskState::Executing));
        assert!(TaskState::Verified.is_terminal());
    }
}
