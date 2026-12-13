//! Casca desktop do AGENTFLOW (Tauri 2).
//!
//! A interface só acessa o núcleo por comandos explícitos. Nesta fundação há
//! um único comando de leitura: o estado real do Agent Core e do banco local.

use std::sync::Mutex;

use agentflow_agent_core::AgentCore;
use serde::Serialize;
use tauri::{Manager, State};

struct CoreState(Mutex<Option<AgentCore>>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FoundationStatus {
    app_version: String,
    phase: String,
    schema_version: i64,
    core_ready: bool,
}

/// Estado real da fundação: versão, fase e schema do banco local aplicado.
#[tauri::command]
fn foundation_status(state: State<'_, CoreState>) -> Result<FoundationStatus, String> {
    let guard = state.0.lock().map_err(|_| "núcleo indisponível".to_owned())?;
    match guard.as_ref() {
        Some(core) => Ok(FoundationStatus {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            phase: "Fase 1 — Fundação".to_owned(),
            schema_version: core.schema_version().map_err(|e| e.to_string())?,
            core_ready: true,
        }),
        None => Ok(FoundationStatus {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            phase: "Fase 1 — Fundação".to_owned(),
            schema_version: 0,
            core_ready: false,
        }),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Banco local no diretório de dados do aplicativo. Se a abertura
            // falhar, o app abre mesmo assim e a tela mostra o núcleo como
            // indisponível — nunca finge estar pronto.
            let core = app
                .path()
                .app_data_dir()
                .ok()
                .and_then(|dir| {
                    std::fs::create_dir_all(&dir).ok()?;
                    AgentCore::open(&dir.join("agentflow.sqlite")).ok()
                });
            app.manage(CoreState(Mutex::new(core)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![foundation_status])
        .run(tauri::generate_context!())
        .expect("erro ao executar o AGENTFLOW Desktop");
}
