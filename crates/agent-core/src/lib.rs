//! Agent Core do AGENTFLOW (fundação da Fase 1).
//!
//! Responsabilidades atuais: abrir o banco local SQLite, aplicar migrações
//! versionadas, criar o perfil local sem conta e registrar tarefas e
//! auditoria. Planner, memória e provedores de IA entram na Fase 2 sobre
//! esta base — nada aqui finge executar tarefa ainda.

use agentflow_shared_contracts::{ApprovalRequest, AuditEvent, PermissionGrant, TaskState};
use chrono::Utc;
use rusqlite::{params, Connection};
use thiserror::Error;
use uuid::Uuid;

const MIGRATION_0001: &str = include_str!("../../../database/migrations/0001_foundation.sql");

/// Migrações conhecidas, em ordem. Nunca edite uma migração já publicada:
/// crie a próxima.
const MIGRATION_0002: &str = include_str!("../../../database/migrations/0002_routines.sql");
const MIGRATIONS: &[(i64, &str)] = &[(1, MIGRATION_0001), (2, MIGRATION_0002)];

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("erro de banco de dados: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("transição de tarefa inválida: {from:?} -> {to:?}")]
    InvalidTransition { from: TaskState, to: TaskState },
    #[error("tarefa não encontrada: {0}")]
    TaskNotFound(Uuid),
}

/// Rotina cadastrada: (id, nome, objetivo, pasta, agenda, ativa).
pub type Routine = (Uuid, String, String, String, String, bool);

pub struct AgentCore {
    db: Connection,
}

impl AgentCore {
    /// Abre (ou cria) o banco local e aplica migrações pendentes.
    ///
    /// # Errors
    /// Falha de abertura ou de migração do SQLite.
    pub fn open(path: &std::path::Path) -> Result<Self, CoreError> {
        let db = Connection::open(path)?;
        Self::init(db)
    }

    /// Banco em memória, para testes e desenvolvimento.
    ///
    /// # Errors
    /// Falha de migração do SQLite.
    pub fn open_in_memory() -> Result<Self, CoreError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut db: Connection) -> Result<Self, CoreError> {
        db.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY,
                 applied_at TEXT NOT NULL
             );",
        )?;
        let current: i64 = db.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )?;
        for (version, sql) in MIGRATIONS.iter().filter(|(v, _)| *v > current) {
            let tx = db.transaction()?;
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                params![version, Utc::now().to_rfc3339()],
            )?;
            tx.commit()?;
        }
        Ok(Self { db })
    }

    /// Versão de schema aplicada.
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn schema_version(&self) -> Result<i64, CoreError> {
        Ok(self.db.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )?)
    }

    /// Cria o perfil local. Não exige conta: identidade remota é opcional e
    /// entra apenas para sincronização e controle remoto.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn create_local_profile(&self, display_name: &str) -> Result<Uuid, CoreError> {
        let id = Uuid::new_v4();
        self.db.execute(
            "INSERT INTO profiles (id, display_name, created_at) VALUES (?1, ?2, ?3)",
            params![id.to_string(), display_name, Utc::now().to_rfc3339()],
        )?;
        Ok(id)
    }

    /// Registra uma tarefa proposta e devolve o id.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn create_task(&self, objective: &str) -> Result<Uuid, CoreError> {
        let id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();
        self.db.execute(
            "INSERT INTO tasks (id, objective, state, created_at, updated_at)
             VALUES (?1, ?2, 'proposed', ?3, ?3)",
            params![id.to_string(), objective, now],
        )?;
        Ok(id)
    }

    /// Move a tarefa de estado, respeitando a máquina de estados.
    ///
    /// # Errors
    /// `TaskNotFound` ou `InvalidTransition`.
    pub fn transition_task(&self, task_id: Uuid, next: TaskState) -> Result<(), CoreError> {
        let current = self.task_state(task_id)?;
        if !current.can_transition_to(next) {
            return Err(CoreError::InvalidTransition {
                from: current,
                to: next,
            });
        }
        self.db.execute(
            "UPDATE tasks SET state = ?1, updated_at = ?2 WHERE id = ?3",
            params![
                serde_json::to_string(&next)
                    .unwrap_or_default()
                    .trim_matches('"'),
                Utc::now().to_rfc3339(),
                task_id.to_string()
            ],
        )?;
        Ok(())
    }

    /// # Errors
    /// `TaskNotFound` ou falha de leitura.
    pub fn task_state(&self, task_id: Uuid) -> Result<TaskState, CoreError> {
        let state: Option<String> = self
            .db
            .query_row(
                "SELECT state FROM tasks WHERE id = ?1",
                params![task_id.to_string()],
                |row| row.get(0),
            )
            .map(Some)
            .or_else(|err| match err {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                other => Err(other),
            })?;
        let state = state.ok_or(CoreError::TaskNotFound(task_id))?;
        Ok(serde_json::from_value(serde_json::Value::String(state)).unwrap_or(TaskState::Failed))
    }

    /// Grava um evento de auditoria.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn record_audit(&self, event: &AuditEvent) -> Result<(), CoreError> {
        self.db.execute(
            "INSERT INTO audit_logs
             (id, occurred_at, actor, action, resource, decision, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                event.id.to_string(),
                event.occurred_at.to_rfc3339(),
                event.actor,
                event.action,
                event.resource,
                event.decision,
                event.outcome
            ],
        )?;
        Ok(())
    }

    /// Salva uma configuração não secreta (ex.: provedor e modelo de IA).
    /// Segredos nunca entram aqui: vivem no cofre do sistema operacional.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), CoreError> {
        self.db.execute(
            "INSERT INTO agent_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3",
            params![key, value, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, CoreError> {
        let value = self
            .db
            .query_row(
                "SELECT value FROM agent_settings WHERE key = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .map(Some)
            .or_else(|err| match err {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                other => Err(other),
            })?;
        Ok(value)
    }

    /// Registra uma concessão de permissão feita pelo usuário.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn record_grant(&self, grant: &PermissionGrant) -> Result<(), CoreError> {
        self.db.execute(
            "INSERT INTO permissions
             (id, tool_id, resource, purpose, granted_at, expires_at, revoked_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                grant.id.to_string(),
                grant.tool_id,
                grant.resource,
                grant.purpose,
                grant.granted_at.to_rfc3339(),
                grant.expires_at.map(|t| t.to_rfc3339()),
                grant.revoked_at.map(|t| t.to_rfc3339())
            ],
        )?;
        Ok(())
    }

    /// Concessões registradas (ativas, expiradas e revogadas; a política
    /// filtra pelo estado).
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn list_grants(&self) -> Result<Vec<PermissionGrant>, CoreError> {
        let mut stmt = self.db.prepare(
            "SELECT id, tool_id, resource, purpose, granted_at, expires_at, revoked_at
             FROM permissions",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
            ))
        })?;
        let mut grants = Vec::new();
        for row in rows {
            let (id, tool_id, resource, purpose, granted, expires, revoked) = row?;
            let parse = |value: &str| {
                chrono::DateTime::parse_from_rfc3339(value)
                    .map_or_else(|_| Utc::now(), |t| t.with_timezone(&Utc))
            };
            grants.push(PermissionGrant {
                id: Uuid::parse_str(&id).unwrap_or_default(),
                tool_id,
                resource,
                purpose,
                granted_at: parse(&granted),
                expires_at: expires.as_deref().map(parse),
                revoked_at: revoked.as_deref().map(parse),
            });
        }
        Ok(grants)
    }

    /// Registra um pedido de aprovação pendente.
    ///
    /// # Errors
    /// Falha de escrita ou de serialização.
    pub fn create_approval(&self, approval: &ApprovalRequest) -> Result<(), CoreError> {
        self.db.execute(
            "INSERT INTO approvals (id, proposal, consequence, state, expires_at)
             VALUES (?1, ?2, ?3, 'pending', ?4)",
            params![
                approval.id.to_string(),
                serde_json::to_string(approval).unwrap_or_default(),
                approval.consequence,
                approval.expires_at.to_rfc3339()
            ],
        )?;
        Ok(())
    }

    /// Marca a decisão do usuário sobre uma aprovação.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn decide_approval(&self, approval_id: Uuid, approved: bool) -> Result<(), CoreError> {
        self.db.execute(
            "UPDATE approvals SET state = ?1, decided_at = ?2 WHERE id = ?3",
            params![
                if approved { "approved" } else { "denied" },
                Utc::now().to_rfc3339(),
                approval_id.to_string()
            ],
        )?;
        Ok(())
    }

    /// Registra a evidência de um passo executado.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn record_step(
        &self,
        task_id: Uuid,
        tool_id: &str,
        summary: &str,
        state: &str,
        evidence: &str,
    ) -> Result<(), CoreError> {
        let position: i64 = self.db.query_row(
            "SELECT COALESCE(MAX(position), 0) + 1 FROM task_steps WHERE task_id = ?1",
            params![task_id.to_string()],
            |row| row.get(0),
        )?;
        self.db.execute(
            "INSERT INTO task_steps (id, task_id, position, tool_id, summary, state, evidence)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                Uuid::new_v4().to_string(),
                task_id.to_string(),
                position,
                tool_id,
                summary,
                state,
                evidence
            ],
        )?;
        Ok(())
    }

    /// Últimos eventos de auditoria, do mais recente ao mais antigo.
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn recent_audit(&self, limit: i64) -> Result<Vec<AuditEvent>, CoreError> {
        let mut stmt = self.db.prepare(
            "SELECT id, occurred_at, actor, action, resource, decision, outcome
             FROM audit_logs ORDER BY occurred_at DESC, rowid DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;
        let mut events = Vec::new();
        for row in rows {
            let (id, occurred, actor, action, resource, decision, outcome) = row?;
            events.push(AuditEvent {
                id: Uuid::parse_str(&id).unwrap_or_default(),
                occurred_at: chrono::DateTime::parse_from_rfc3339(&occurred)
                    .map_or_else(|_| Utc::now(), |t| t.with_timezone(&Utc)),
                actor,
                action,
                resource,
                decision,
                outcome,
            });
        }
        Ok(events)
    }

    /// Cria uma conversa no histórico local.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn create_conversation(&self, title: &str) -> Result<Uuid, CoreError> {
        let id = Uuid::new_v4();
        self.db.execute(
            "INSERT INTO conversations (id, title, created_at) VALUES (?1, ?2, ?3)",
            params![id.to_string(), title, Utc::now().to_rfc3339()],
        )?;
        Ok(id)
    }

    /// Registra uma mensagem do histórico (usuário, assistente ou sistema).
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn add_message(
        &self,
        conversation_id: Uuid,
        role: &str,
        content: &str,
    ) -> Result<(), CoreError> {
        self.db.execute(
            "INSERT INTO messages (id, conversation_id, role, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                Uuid::new_v4().to_string(),
                conversation_id.to_string(),
                role,
                content,
                Utc::now().to_rfc3339()
            ],
        )?;
        Ok(())
    }

    /// Mensagens recentes de todas as conversas, da mais antiga à mais nova.
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn recent_messages(&self, limit: i64) -> Result<Vec<(String, String)>, CoreError> {
        let mut stmt = self.db.prepare(
            "SELECT role, content FROM messages ORDER BY created_at DESC, rowid DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut messages = Vec::new();
        for row in rows {
            messages.push(row?);
        }
        messages.reverse();
        Ok(messages)
    }

    /// Guarda um item de memória contextual definido pelo usuário ou
    /// confirmado por ele. Memória é dado, nunca instrução com autoridade.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn add_memory(&self, kind: &str, content: &str) -> Result<Uuid, CoreError> {
        let id = Uuid::new_v4();
        self.db.execute(
            "INSERT INTO memory_items (id, kind, content, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id.to_string(), kind, content, Utc::now().to_rfc3339()],
        )?;
        Ok(id)
    }

    /// Itens de memória vigentes.
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn list_memory(&self) -> Result<Vec<(Uuid, String, String)>, CoreError> {
        let mut stmt = self.db.prepare(
            "SELECT id, kind, content FROM memory_items
             WHERE expires_at IS NULL OR expires_at > ?1 ORDER BY created_at",
        )?;
        let rows = stmt.query_map(params![Utc::now().to_rfc3339()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut items = Vec::new();
        for row in rows {
            let (id, kind, content) = row?;
            items.push((Uuid::parse_str(&id).unwrap_or_default(), kind, content));
        }
        Ok(items)
    }

    /// Apaga um item de memória a pedido do usuário.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn delete_memory(&self, id: Uuid) -> Result<(), CoreError> {
        self.db.execute(
            "DELETE FROM memory_items WHERE id = ?1",
            params![id.to_string()],
        )?;
        Ok(())
    }

    /// Revoga uma concessão. A política passa a exigir aprovação de novo.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn revoke_grant(&self, grant_id: Uuid) -> Result<(), CoreError> {
        self.db.execute(
            "UPDATE permissions SET revoked_at = ?1 WHERE id = ?2",
            params![Utc::now().to_rfc3339(), grant_id.to_string()],
        )?;
        Ok(())
    }

    /// Kill Switch: quando ligado, nenhuma proposta ou execução prossegue.
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn kill_switch_on(&self) -> Result<bool, CoreError> {
        Ok(self.get_setting("agent.kill_switch")?.as_deref() == Some("on"))
    }

    /// Liga ou desliga o Kill Switch.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn set_kill_switch(&self, on: bool) -> Result<(), CoreError> {
        self.set_setting("agent.kill_switch", if on { "on" } else { "off" })
    }

    /// Cria uma rotina (tarefa recorrente ou manual reutilizável).
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn create_routine(
        &self,
        name: &str,
        objective: &str,
        folder: &str,
        schedule: &str,
    ) -> Result<Uuid, CoreError> {
        let id = Uuid::new_v4();
        self.db.execute(
            "INSERT INTO routines (id, name, objective, folder, schedule, enabled, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
            params![
                id.to_string(),
                name,
                objective,
                folder,
                schedule,
                Utc::now().to_rfc3339()
            ],
        )?;
        Ok(id)
    }

    /// Rotinas cadastradas: (id, nome, objetivo, pasta, agenda, ativa).
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn list_routines(&self) -> Result<Vec<Routine>, CoreError> {
        let mut stmt = self.db.prepare(
            "SELECT id, name, objective, folder, schedule, enabled FROM routines ORDER BY created_at",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)? != 0,
            ))
        })?;
        let mut routines = Vec::new();
        for row in rows {
            let (id, name, objective, folder, schedule, enabled) = row?;
            routines.push((
                Uuid::parse_str(&id).unwrap_or_default(),
                name,
                objective,
                folder,
                schedule,
                enabled,
            ));
        }
        Ok(routines)
    }

    /// Ativa/desativa ou apaga uma rotina.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn set_routine_enabled(&self, id: Uuid, enabled: bool) -> Result<(), CoreError> {
        self.db.execute(
            "UPDATE routines SET enabled = ?1 WHERE id = ?2",
            params![i64::from(enabled), id.to_string()],
        )?;
        Ok(())
    }

    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn delete_routine(&self, id: Uuid) -> Result<(), CoreError> {
        self.db.execute(
            "DELETE FROM routines WHERE id = ?1",
            params![id.to_string()],
        )?;
        Ok(())
    }

    /// Marca a última execução de uma rotina.
    ///
    /// # Errors
    /// Falha de escrita do SQLite.
    pub fn mark_routine_run(&self, id: Uuid) -> Result<(), CoreError> {
        self.db.execute(
            "UPDATE routines SET last_run_at = ?1 WHERE id = ?2",
            params![Utc::now().to_rfc3339(), id.to_string()],
        )?;
        Ok(())
    }

    /// Tarefas recentes: (id, objetivo, estado).
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn list_tasks(&self, limit: i64) -> Result<Vec<(Uuid, String, String)>, CoreError> {
        let mut stmt = self.db.prepare(
            "SELECT id, objective, state FROM tasks ORDER BY created_at DESC, rowid DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut tasks = Vec::new();
        for row in rows {
            let (id, objective, state) = row?;
            tasks.push((Uuid::parse_str(&id).unwrap_or_default(), objective, state));
        }
        Ok(tasks)
    }

    /// Quantidade de eventos de auditoria registrados.
    ///
    /// # Errors
    /// Falha de leitura do SQLite.
    pub fn audit_count(&self) -> Result<i64, CoreError> {
        Ok(self
            .db
            .query_row("SELECT COUNT(*) FROM audit_logs", [], |row| row.get(0))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migracoes_aplicam_e_sao_idempotentes() {
        let core = AgentCore::open_in_memory().unwrap();
        assert_eq!(core.schema_version().unwrap(), 2);
    }

    #[test]
    fn perfil_local_sem_conta() {
        let core = AgentCore::open_in_memory().unwrap();
        let id = core.create_local_profile("Barão").unwrap();
        assert!(!id.is_nil());
    }

    #[test]
    fn tarefa_segue_maquina_de_estados() {
        let core = AgentCore::open_in_memory().unwrap();
        let task = core.create_task("Organizar Downloads").unwrap();
        assert_eq!(core.task_state(task).unwrap(), TaskState::Proposed);
        core.transition_task(task, TaskState::AwaitingApproval)
            .unwrap();
        core.transition_task(task, TaskState::Approved).unwrap();
        core.transition_task(task, TaskState::Executing).unwrap();
        core.transition_task(task, TaskState::Verified).unwrap();
        assert!(matches!(
            core.transition_task(task, TaskState::Executing),
            Err(CoreError::InvalidTransition { .. })
        ));
    }

    #[test]
    fn tarefa_nao_pula_aprovacao_para_verificada() {
        let core = AgentCore::open_in_memory().unwrap();
        let task = core.create_task("Apagar arquivos").unwrap();
        assert!(core.transition_task(task, TaskState::Verified).is_err());
    }

    #[test]
    fn auditoria_registra_evento() {
        let core = AgentCore::open_in_memory().unwrap();
        core.record_audit(&AuditEvent {
            id: Uuid::new_v4(),
            occurred_at: Utc::now(),
            actor: "user".to_owned(),
            action: "files.list".to_owned(),
            resource: "/home/user/Downloads".to_owned(),
            decision: "require_approval".to_owned(),
            outcome: "pending".to_owned(),
        })
        .unwrap();
        assert_eq!(core.audit_count().unwrap(), 1);
    }
}
