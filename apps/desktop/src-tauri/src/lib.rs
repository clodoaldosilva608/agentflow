//! Casca desktop do AGENTFLOW (Tauri 2).
//!
//! A interface só acessa o núcleo por comandos explícitos. A chave do
//! provedor de IA vive no cofre do sistema operacional (keyring): ela nunca
//! é gravada no banco, em arquivo ou em log, e nunca volta para a interface.

use std::sync::Mutex;

use agentflow_agent_core::AgentCore;
use agentflow_ai_provider::{
    AiProvider, MockProvider, OpenAiCompatibleProvider, ProviderConfig,
};
use agentflow_planner::{ExecutionReport, PendingPlan, Planner};
use serde::Serialize;
use tauri::{Manager, State};

const KEYRING_SERVICE: &str = "com.agentflow.desktop";
const KEYRING_USER: &str = "ai-provider-api-key";

struct AppState {
    core: Option<AgentCore>,
    planner: Planner,
}

type SharedState = Mutex<AppState>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FoundationStatus {
    app_version: String,
    phase: String,
    schema_version: i64,
    core_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProviderConfigView {
    base_url: String,
    model: String,
    has_key: bool,
}

fn with_core<T>(
    state: &State<'_, SharedState>,
    action: impl FnOnce(&AgentCore, &mut Planner) -> Result<T, String>,
) -> Result<T, String> {
    let mut guard = state.lock().map_err(|_| "núcleo indisponível".to_owned())?;
    let AppState { core, planner } = &mut *guard;
    let core = core
        .as_ref()
        .ok_or_else(|| "banco local indisponível".to_owned())?;
    action(core, planner)
}

fn stored_config(core: &AgentCore) -> ProviderConfig {
    let default = ProviderConfig::default();
    ProviderConfig {
        base_url: core
            .get_setting("provider.base_url")
            .ok()
            .flatten()
            .unwrap_or(default.base_url),
        model: core
            .get_setting("provider.model")
            .ok()
            .flatten()
            .unwrap_or(default.model),
    }
}

fn stored_key() -> Option<String> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .ok()?
        .get_password()
        .ok()
        .filter(|key| !key.is_empty())
}

/// Estado real da fundação: versão, fase e schema do banco local aplicado.
#[tauri::command]
fn foundation_status(state: State<'_, SharedState>) -> Result<FoundationStatus, String> {
    let guard = state.lock().map_err(|_| "núcleo indisponível".to_owned())?;
    match guard.core.as_ref() {
        Some(core) => Ok(FoundationStatus {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            phase: "Fase 2 — Primeira fatia vertical".to_owned(),
            schema_version: core.schema_version().map_err(|e| e.to_string())?,
            core_ready: true,
        }),
        None => Ok(FoundationStatus {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            phase: "Fase 2 — Primeira fatia vertical".to_owned(),
            schema_version: 0,
            core_ready: false,
        }),
    }
}

/// Configuração do provedor (sem a chave, que nunca volta à interface).
#[tauri::command]
fn get_provider_config(state: State<'_, SharedState>) -> Result<ProviderConfigView, String> {
    with_core(&state, |core, _planner| {
        let config = stored_config(core);
        Ok(ProviderConfigView {
            base_url: config.base_url,
            model: config.model,
            has_key: stored_key().is_some(),
        })
    })
}

/// Salva URL/modelo no banco e a chave (se informada) no cofre do sistema.
#[tauri::command]
fn save_provider_config(
    state: State<'_, SharedState>,
    base_url: String,
    model: String,
    api_key: Option<String>,
) -> Result<ProviderConfigView, String> {
    if let Some(key) = api_key.filter(|key| !key.trim().is_empty()) {
        keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
            .map_err(|e| format!("cofre do sistema indisponível: {e}"))?
            .set_password(key.trim())
            .map_err(|e| format!("não foi possível guardar a chave no cofre: {e}"))?;
    }
    with_core(&state, |core, _planner| {
        core.set_setting("provider.base_url", base_url.trim())
            .map_err(|e| e.to_string())?;
        core.set_setting("provider.model", model.trim())
            .map_err(|e| e.to_string())?;
        Ok(ProviderConfigView {
            base_url: base_url.trim().to_owned(),
            model: model.trim().to_owned(),
            has_key: stored_key().is_some(),
        })
    })
}

/// Pede ao modelo uma proposta. Nada executa: devolve o plano para aprovação.
#[tauri::command]
fn propose_task(
    state: State<'_, SharedState>,
    objective: String,
    folder: String,
    use_simulated: bool,
) -> Result<PendingPlan, String> {
    with_core(&state, |core, planner| {
        let provider: Box<dyn AiProvider> = if use_simulated {
            Box::new(MockProvider)
        } else {
            let key = stored_key().ok_or_else(|| {
                "nenhuma chave de provedor no cofre; configure o provedor ou use o simulado"
                    .to_owned()
            })?;
            Box::new(OpenAiCompatibleProvider::new(stored_config(core), key))
        };
        planner
            .propose(core, provider.as_ref(), objective.trim(), folder.trim())
            .map_err(|e| e.to_string())
    })
}

fn build_provider(
    core: &AgentCore,
    use_simulated: bool,
) -> Result<Box<dyn AiProvider>, String> {
    if use_simulated {
        return Ok(Box::new(MockProvider));
    }
    let key = stored_key().ok_or_else(|| {
        "nenhuma chave de provedor no cofre; configure o provedor ou use o simulado".to_owned()
    })?;
    Ok(Box::new(OpenAiCompatibleProvider::new(
        stored_config(core),
        key,
    )))
}

/// Aprova e executa a proposta pendente, com verificação e auditoria.
#[tauri::command]
fn approve_task(
    state: State<'_, SharedState>,
    use_simulated: bool,
) -> Result<ExecutionReport, String> {
    with_core(&state, |core, planner| {
        let provider = build_provider(core, use_simulated)?;
        planner
            .approve_and_execute(core, provider.as_ref())
            .map_err(|e| e.to_string())
    })
}

/// Cancela a proposta pendente imediatamente.
#[tauri::command]
fn cancel_task(state: State<'_, SharedState>) -> Result<(), String> {
    with_core(&state, |core, planner| {
        planner.cancel(core).map_err(|e| e.to_string())
    })
}

/// Kill Switch: bloqueia propostas e execuções na hora.
#[tauri::command]
fn set_kill_switch(state: State<'_, SharedState>, on: bool) -> Result<bool, String> {
    with_core(&state, |core, _planner| {
        core.set_kill_switch(on).map_err(|e| e.to_string())?;
        core.kill_switch_on().map_err(|e| e.to_string())
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MemoryView {
    id: String,
    kind: String,
    content: String,
}

/// Memória contextual do usuário.
#[tauri::command]
fn list_memory(state: State<'_, SharedState>) -> Result<Vec<MemoryView>, String> {
    with_core(&state, |core, _planner| {
        Ok(core
            .list_memory()
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|(id, kind, content)| MemoryView {
                id: id.to_string(),
                kind,
                content,
            })
            .collect())
    })
}

#[tauri::command]
fn add_memory(
    state: State<'_, SharedState>,
    kind: String,
    content: String,
) -> Result<Vec<MemoryView>, String> {
    with_core(&state, |core, _planner| {
        core.add_memory(kind.trim(), content.trim())
            .map_err(|e| e.to_string())?;
        Ok(core
            .list_memory()
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|(id, kind, content)| MemoryView {
                id: id.to_string(),
                kind,
                content,
            })
            .collect())
    })
}

#[tauri::command]
fn delete_memory(state: State<'_, SharedState>, id: String) -> Result<(), String> {
    with_core(&state, |core, _planner| {
        let uuid = id.parse().map_err(|_| "id inválido".to_owned())?;
        core.delete_memory(uuid).map_err(|e| e.to_string())
    })
}

/// Histórico recente e auditoria, para a tela de transparência.
#[tauri::command]
fn recent_activity(state: State<'_, SharedState>) -> Result<serde_json::Value, String> {
    with_core(&state, |core, _planner| {
        Ok(serde_json::json!({
            "messages": core.recent_messages(20).map_err(|e| e.to_string())?,
            "audit": core.recent_audit(20).map_err(|e| e.to_string())?,
            "killSwitch": core.kill_switch_on().map_err(|e| e.to_string())?,
        }))
    })
}

/// Nega a proposta pendente. Nada executa.
#[tauri::command]
fn deny_task(state: State<'_, SharedState>) -> Result<(), String> {
    with_core(&state, |core, planner| {
        planner.deny(core).map_err(|e| e.to_string())
    })
}


/// Conversa com o assistente (histórico + memória como contexto).
#[tauri::command]
fn chat(
    state: State<'_, SharedState>,
    message: String,
    use_simulated: bool,
) -> Result<String, String> {
    with_core(&state, |core, planner| {
        let provider = build_provider(core, use_simulated)?;
        planner
            .chat(core, provider.as_ref(), message.trim())
            .map_err(|e| e.to_string())
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RoutineView {
    id: String,
    name: String,
    objective: String,
    folder: String,
    schedule: String,
    enabled: bool,
}

fn routines_view(core: &AgentCore) -> Result<Vec<RoutineView>, String> {
    Ok(core
        .list_routines()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|(id, name, objective, folder, schedule, enabled)| RoutineView {
            id: id.to_string(),
            name,
            objective,
            folder,
            schedule,
            enabled,
        })
        .collect())
}

#[tauri::command]
fn list_routines(state: State<'_, SharedState>) -> Result<Vec<RoutineView>, String> {
    with_core(&state, |core, _planner| routines_view(core))
}

#[tauri::command]
fn create_routine(
    state: State<'_, SharedState>,
    name: String,
    objective: String,
    folder: String,
    schedule: String,
) -> Result<Vec<RoutineView>, String> {
    with_core(&state, |core, _planner| {
        core.create_routine(name.trim(), objective.trim(), folder.trim(), schedule.trim())
            .map_err(|e| e.to_string())?;
        routines_view(core)
    })
}

#[tauri::command]
fn delete_routine(state: State<'_, SharedState>, id: String) -> Result<Vec<RoutineView>, String> {
    with_core(&state, |core, _planner| {
        let uuid = id.parse().map_err(|_| "id inválido".to_owned())?;
        core.delete_routine(uuid).map_err(|e| e.to_string())?;
        routines_view(core)
    })
}

/// Executa uma rotina: vira proposta de tarefa, ainda com aprovação humana.
#[tauri::command]
fn run_routine(
    state: State<'_, SharedState>,
    id: String,
    use_simulated: bool,
) -> Result<PendingPlan, String> {
    with_core(&state, |core, planner| {
        let routine = core
            .list_routines()
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|(routine_id, ..)| routine_id.to_string() == id)
            .ok_or_else(|| "rotina não encontrada".to_owned())?;
        if !routine.5 {
            return Err("rotina desativada".to_owned());
        }
        let provider = build_provider(core, use_simulated)?;
        let plan = planner
            .propose(core, provider.as_ref(), &routine.2, &routine.3)
            .map_err(|e| e.to_string())?;
        let _ = core.mark_routine_run(routine.0);
        Ok(plan)
    })
}

/// Tarefas recentes para a tela.
#[tauri::command]
fn list_tasks(state: State<'_, SharedState>) -> Result<serde_json::Value, String> {
    with_core(&state, |core, _planner| {
        let tasks: Vec<serde_json::Value> = core
            .list_tasks(20)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|(id, objective, state)| {
                serde_json::json!({ "id": id.to_string(), "objective": objective, "state": state })
            })
            .collect();
        Ok(serde_json::Value::Array(tasks))
    })
}

/// Notificação do sistema operacional.
#[tauri::command]
fn notify(app: tauri::AppHandle, title: String, body: String) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            // Banco local no diretório de dados do aplicativo. Se a abertura
            // falhar, o app abre mesmo assim e a tela mostra o núcleo como
            // indisponível — nunca finge estar pronto.
            let core = app.path().app_data_dir().ok().and_then(|dir| {
                std::fs::create_dir_all(&dir).ok()?;
                AgentCore::open(&dir.join("agentflow.sqlite")).ok()
            });
            app.manage(Mutex::new(AppState {
                core,
                planner: Planner::new(),
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            foundation_status,
            get_provider_config,
            save_provider_config,
            propose_task,
            approve_task,
            deny_task,
            cancel_task,
            set_kill_switch,
            list_memory,
            add_memory,
            delete_memory,
            recent_activity,
            chat,
            list_routines,
            create_routine,
            delete_routine,
            run_routine,
            list_tasks,
            notify
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar o AGENTFLOW Desktop");
}
