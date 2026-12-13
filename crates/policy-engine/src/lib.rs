//! Policy Engine do AGENTFLOW.
//!
//! Recebe uma proposta de ação e as concessões do usuário e decide:
//! permitir, exigir aprovação ou negar. Regras inegociáveis da Fase 0:
//!
//! - Ação crítica sempre exige confirmação específica, mesmo com concessão.
//! - Agente externo, plugin e automação nunca elevam as próprias permissões.
//! - Sem concessão ativa que cubra ferramenta e recurso, nada executa em
//!   silêncio: ou o usuário aprova, ou a ação é negada.

use agentflow_shared_contracts::{
    ActionProposal, AutonomyLevel, PermissionGrant, PolicyDecision, Requester, RiskLevel,
    ToolManifest,
};
use chrono::{DateTime, Utc};

/// Avalia uma proposta contra o manifesto da ferramenta e as concessões.
#[must_use]
pub fn evaluate(
    proposal: &ActionProposal,
    manifest: &ToolManifest,
    grants: &[PermissionGrant],
    autonomy: AutonomyLevel,
    now: DateTime<Utc>,
) -> PolicyDecision {
    if proposal.tool_id != manifest.id {
        return PolicyDecision::Deny {
            reason: "proposta não corresponde ao manifesto da ferramenta".to_owned(),
        };
    }
    if manifest.validate().is_err() {
        return PolicyDecision::Deny {
            reason: "manifesto da ferramenta é inválido".to_owned(),
        };
    }
    if autonomy == AutonomyLevel::Observation && manifest.risk != RiskLevel::ReadOnly {
        return PolicyDecision::Deny {
            reason: "nível de autonomia é somente observação".to_owned(),
        };
    }
    // Nível 3: crítica sempre confirma, sem exceção por concessão prévia.
    if manifest.risk == RiskLevel::Critical || autonomy == AutonomyLevel::Critical {
        return PolicyDecision::RequireApproval {
            reason: "ação crítica exige confirmação específica".to_owned(),
        };
    }
    let covering = grants
        .iter()
        .find(|grant| grant.covers(&proposal.tool_id, &proposal.resource, now));
    match covering {
        Some(grant) => {
            // Origem externa nunca executa só com concessão genérica quando o
            // risco passa de baixo: o usuário confirma a ação concreta.
            let external = !matches!(proposal.requested_by, Requester::User);
            if external && manifest.risk >= RiskLevel::Medium {
                PolicyDecision::RequireApproval {
                    reason: "ação de origem externa com risco médio ou maior".to_owned(),
                }
            } else if autonomy == AutonomyLevel::Assisted && manifest.risk != RiskLevel::ReadOnly {
                PolicyDecision::RequireApproval {
                    reason: "nível assistido aprova cada ação que altera estado".to_owned(),
                }
            } else {
                PolicyDecision::Allow { grant_id: grant.id }
            }
        }
        None => PolicyDecision::RequireApproval {
            reason: "nenhuma concessão ativa cobre esta ferramenta e recurso".to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentflow_shared_contracts::Platform;
    use uuid::Uuid;

    fn manifest(risk: RiskLevel) -> ToolManifest {
        ToolManifest {
            id: "files.move".to_owned(),
            version: "0.1.0".to_owned(),
            description: "Move arquivos dentro de pasta autorizada".to_owned(),
            input_schema: serde_json::json!({"type": "object"}),
            platforms: vec![Platform::Any],
            risk,
            required_permissions: vec!["files:write".to_owned()],
            idempotent: false,
            verification: "conferir destino e origem após mover".to_owned(),
        }
    }

    fn proposal(requested_by: Requester) -> ActionProposal {
        ActionProposal {
            id: Uuid::new_v4(),
            tool_id: "files.move".to_owned(),
            resource: "/home/user/Downloads/a.pdf".to_owned(),
            summary: "Mover a.pdf para Documentos".to_owned(),
            parameters: serde_json::json!({}),
            requested_by,
        }
    }

    fn grant(now: DateTime<Utc>) -> PermissionGrant {
        PermissionGrant {
            id: Uuid::new_v4(),
            tool_id: "files.move".to_owned(),
            resource: "/home/user/Downloads".to_owned(),
            purpose: "organizar documentos".to_owned(),
            granted_at: now,
            expires_at: None,
            revoked_at: None,
        }
    }

    #[test]
    fn sem_concessao_exige_aprovacao() {
        let now = Utc::now();
        let decision = evaluate(
            &proposal(Requester::User),
            &manifest(RiskLevel::Low),
            &[],
            AutonomyLevel::Bounded,
            now,
        );
        assert!(matches!(decision, PolicyDecision::RequireApproval { .. }));
    }

    #[test]
    fn com_concessao_e_autonomia_delimitada_permite() {
        let now = Utc::now();
        let decision = evaluate(
            &proposal(Requester::User),
            &manifest(RiskLevel::Low),
            &[grant(now)],
            AutonomyLevel::Bounded,
            now,
        );
        assert!(matches!(decision, PolicyDecision::Allow { .. }));
    }

    #[test]
    fn critica_sempre_confirma_mesmo_com_concessao() {
        let now = Utc::now();
        let decision = evaluate(
            &proposal(Requester::User),
            &manifest(RiskLevel::Critical),
            &[grant(now)],
            AutonomyLevel::Bounded,
            now,
        );
        assert!(matches!(decision, PolicyDecision::RequireApproval { .. }));
    }

    #[test]
    fn agente_externo_nao_executa_risco_medio_so_com_concessao() {
        let now = Utc::now();
        let decision = evaluate(
            &proposal(Requester::ExternalAgent {
                agent_id: "openbot".to_owned(),
            }),
            &manifest(RiskLevel::Medium),
            &[grant(now)],
            AutonomyLevel::Bounded,
            now,
        );
        assert!(matches!(decision, PolicyDecision::RequireApproval { .. }));
    }

    #[test]
    fn observacao_nega_escrita() {
        let now = Utc::now();
        let decision = evaluate(
            &proposal(Requester::User),
            &manifest(RiskLevel::Low),
            &[grant(now)],
            AutonomyLevel::Observation,
            now,
        );
        assert!(matches!(decision, PolicyDecision::Deny { .. }));
    }

    #[test]
    fn concessao_revogada_volta_a_exigir_aprovacao() {
        let now = Utc::now();
        let mut revoked = grant(now);
        revoked.revoked_at = Some(now);
        let decision = evaluate(
            &proposal(Requester::User),
            &manifest(RiskLevel::Low),
            &[revoked],
            AutonomyLevel::Bounded,
            now,
        );
        assert!(matches!(decision, PolicyDecision::RequireApproval { .. }));
    }
}
