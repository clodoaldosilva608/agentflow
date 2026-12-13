//! Casca desktop/mobile do AGENTFLOW (Tauri 2).
//!
//! A interface só acessa o núcleo por comandos explícitos. Segredos
//! (chaves de IA, token do Home Assistant) nunca vão para o banco, log
//! ou interface: tenta-se o cofre do sistema operacional com leitura
//! de volta e, onde ele não persiste (Android), usa-se o armazenamento
//! cifrado privado do app (`agentflow-secret-store`).

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use agentflow_agent_core::AgentCore;
use agentflow_ai_provider::{
    detect_provider_from_key, AiProvider, MockProvider, OpenAiCompatibleProvider, ProviderConfig,
    ProviderProfile, ProviderProfiles, SpeechAudio, WebSearchResult,
};
use agentflow_planner::{ChatOutcome, ExecutionReport, PendingPlan, Planner};
use serde::Serialize;
use tauri::{Manager, State};

const KEYRING_SERVICE: &str = "com.agentflow.desktop";
const KEYRING_USER: &str = "ai-provider-api-key";
const KEYRING_HOME_USER: &str = "home-assistant-token";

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

/// Diretório privado de segredos (app_data_dir/secrets), definido no
/// setup. `OnceLock` porque os comandos Tauri não carregam o caminho.
static SECRETS_DIR: OnceLock<PathBuf> = OnceLock::new();

fn file_store() -> Option<agentflow_secret_store::FileSecretStore> {
    SECRETS_DIR
        .get()
        .map(|dir| agentflow_secret_store::FileSecretStore::new(dir.clone()))
}

fn keyring_get(user: &str) -> Option<String> {
    keyring::Entry::new(KEYRING_SERVICE, user)
        .ok()?
        .get_password()
        .ok()
        .filter(|value| !value.is_empty())
}

/// Onde o segredo foi guardado de fato (para diagnóstico honesto na
/// tela, sem expor caminho nem valor).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SecretMethod {
    OsKeyring,
    EncryptedFile,
}

impl SecretMethod {
    fn label(self) -> &'static str {
        match self {
            Self::OsKeyring => "cofre do sistema operacional",
            Self::EncryptedFile => "arquivo cifrado privado do app",
        }
    }
}

static LAST_SECRET_METHOD: Mutex<Option<SecretMethod>> = Mutex::new(None);

fn note_secret_method(method: SecretMethod) {
    if let Ok(mut guard) = LAST_SECRET_METHOD.lock() {
        *guard = Some(method);
    }
}

/// Guarda um segredo com verificação e devolve onde ele ficou.
/// Desktop: primeiro o cofre do SO (só vale se a leitura de volta for
/// igual). Mobile (Android/iOS): direto o arquivo cifrado privado do
/// app — o backend do keyring não persiste no Android e era isso que
/// deixava o perfil "sem chave". Erro claro se nada guardar: nunca
/// "salvo sem chave" silencioso.
fn set_secret(user: &str, value: &str) -> Result<SecretMethod, String> {
    #[cfg(not(mobile))]
    {
        if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, user) {
            if entry.set_password(value).is_ok()
                && entry.get_password().ok().as_deref() == Some(value)
            {
                note_secret_method(SecretMethod::OsKeyring);
                return Ok(SecretMethod::OsKeyring);
            }
        }
    }
    let store = file_store()
        .ok_or_else(|| "armazenamento de segredos indisponível neste aparelho".to_owned())?;
    store
        .set_secret(user, value)
        .map_err(|e| format!("não foi possível guardar o segredo no aparelho: {e}"))?;
    // Leitura de volta pela mesma via que o app usa depois.
    if store.get_secret(user).ok().flatten().as_deref() != Some(value) {
        return Err("o segredo foi gravado mas não pôde ser relido neste aparelho".to_owned());
    }
    note_secret_method(SecretMethod::EncryptedFile);
    Ok(SecretMethod::EncryptedFile)
}

/// Lê um segredo: arquivo cifrado do app primeiro (caminho verificado
/// ao salvar), depois o cofre do SO (migração de instalações antigas).
fn get_secret(user: &str) -> Option<String> {
    if let Some(store) = file_store() {
        if let Ok(Some(value)) = store.get_secret(user) {
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    keyring_get(user)
}

fn delete_secret(user: &str) {
    if let Some(store) = file_store() {
        let _ = store.delete_secret(user);
    }
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, user) {
        let _ = entry.delete_credential();
    }
}

fn key_for_profile(id: &str) -> Option<String> {
    get_secret(&format!("ai-provider-key-{id}"))
}

fn legacy_key() -> Option<String> {
    get_secret(KEYRING_USER)
}

fn save_profiles(core: &AgentCore, profiles: &ProviderProfiles) -> Result<(), String> {
    let raw = serde_json::to_string(profiles).map_err(|e| e.to_string())?;
    core.set_setting("provider.profiles", &raw)
        .map_err(|e| e.to_string())
}

/// Perfis de provedor (dados não secretos nas settings; chaves só no
/// cofre, uma por perfil). Migração suave: se ainda não há perfis mas
/// existe a configuração antiga de provedor único (settings e/ou chave no
/// cofre), ela vira o primeiro perfil ativo e a chave é movida no cofre
/// para `ai-provider-key-<id>`, sem ser perdida nem exposta.
fn load_profiles(core: &AgentCore) -> Result<ProviderProfiles, String> {
    if let Some(raw) = core
        .get_setting("provider.profiles")
        .map_err(|e| e.to_string())?
    {
        if let Ok(mut profiles) = serde_json::from_str::<ProviderProfiles>(&raw) {
            // Migração suave do Gemini para a API nativa: perfil antigo
            // (endpoint /openai, modelo aposentado) é corrigido ao
            // carregar e persistido — o usuário só toca em Testar.
            // A chave guardada não é tocada.
            if profiles.normalize() {
                save_profiles(core, &profiles)?;
            }
            return Ok(profiles);
        }
    }
    let legacy_base = core
        .get_setting("provider.base_url")
        .map_err(|e| e.to_string())?;
    let legacy_model = core
        .get_setting("provider.model")
        .map_err(|e| e.to_string())?;
    let legacy = legacy_key();
    if legacy_base.is_none() && legacy_model.is_none() && legacy.is_none() {
        return Ok(ProviderProfiles::default());
    }
    let default = ProviderConfig::default();
    let id = uuid::Uuid::new_v4().to_string();
    let profiles = ProviderProfiles::from_legacy(
        id.clone(),
        legacy_base.unwrap_or(default.base_url),
        legacy_model.unwrap_or(default.model),
    );
    if let Some(key) = legacy {
        // Move a chave; só apaga a antiga depois de guardar a nova
        // com leitura de volta verificada.
        set_secret(&format!("ai-provider-key-{id}"), &key)?;
        delete_secret(KEYRING_USER);
    }
    save_profiles(core, &profiles)?;
    Ok(profiles)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProviderProfileView {
    id: String,
    name: String,
    provider: String,
    base_url: String,
    model: String,
    active: bool,
    has_key: bool,
}

fn profile_views(profiles: &ProviderProfiles) -> Vec<ProviderProfileView> {
    profiles
        .profiles
        .iter()
        .map(|profile| ProviderProfileView {
            id: profile.id.clone(),
            name: profile.name.clone(),
            provider: profile.provider.clone(),
            base_url: profile.base_url.clone(),
            model: profile.model.clone(),
            active: profile.active,
            has_key: key_for_profile(&profile.id).is_some(),
        })
        .collect()
}

/// Retorno inequívoco do salvamento: a lista e QUAL perfil foi salvo
/// (a UI não adivinha pela posição — era parte do bug "não salvou").
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveProviderResult {
    profiles: Vec<ProviderProfileView>,
    saved_id: String,
    storage: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CleanupResult {
    profiles: Vec<ProviderProfileView>,
    removed: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SecretStorageStatus {
    method: String,
    verified: bool,
    detail: String,
}

/// Diagnóstico do armazenamento de segredos: grava, relê e apaga um
/// segredo de sonda e diz onde ele ficou. Sem expor valor nem caminho.
#[tauri::command]
fn secret_storage_status() -> SecretStorageStatus {
    let probe_user = "agentflow-storage-probe";
    let probe_value = "sonda-agentflow";
    match set_secret(probe_user, probe_value) {
        Ok(method) => {
            let verified = get_secret(probe_user).as_deref() == Some(probe_value);
            delete_secret(probe_user);
            SecretStorageStatus {
                method: method.label().to_owned(),
                verified,
                detail: if verified {
                    "gravação e leitura de volta verificadas".to_owned()
                } else {
                    "gravou mas a leitura de volta falhou".to_owned()
                },
            }
        }
        Err(error) => SecretStorageStatus {
            method: "indisponível".to_owned(),
            verified: false,
            detail: error,
        },
    }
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

/// Configuração do perfil ativo (compatibilidade; sem a chave, que nunca
/// volta à interface).
#[tauri::command]
fn get_provider_config(state: State<'_, SharedState>) -> Result<ProviderConfigView, String> {
    with_core(&state, |core, _planner| {
        let profiles = load_profiles(core)?;
        Ok(match profiles.active() {
            Some(profile) => ProviderConfigView {
                base_url: profile.base_url.clone(),
                model: profile.model.clone(),
                has_key: key_for_profile(&profile.id).is_some(),
            },
            None => {
                let default = ProviderConfig::default();
                ProviderConfigView {
                    base_url: default.base_url,
                    model: default.model,
                    has_key: false,
                }
            }
        })
    })
}

/// Compatibilidade com a tela antiga: atualiza (ou cria) o perfil ativo.
#[tauri::command]
fn save_provider_config(
    state: State<'_, SharedState>,
    base_url: String,
    model: String,
    api_key: Option<String>,
) -> Result<ProviderConfigView, String> {
    with_core(&state, |core, _planner| {
        let mut profiles = load_profiles(core)?;
        let mut profile = match profiles.active() {
            Some(active) => ProviderProfile {
                base_url: base_url.trim().to_owned(),
                model: model.trim().to_owned(),
                ..active.clone()
            },
            None => ProviderProfile {
                id: uuid::Uuid::new_v4().to_string(),
                name: "Provedor".to_owned(),
                provider: "custom".to_owned(),
                base_url: base_url.trim().to_owned(),
                model: model.trim().to_owned(),
                active: false,
            },
        };
        profile.normalize();
        let id = profile.id.clone();
        let view_base_url = profile.base_url.clone();
        let view_model = profile.model.clone();
        profiles.upsert(profile);
        if let Some(key) = api_key.filter(|key| !key.trim().is_empty()) {
            set_secret(&format!("ai-provider-key-{id}"), key.trim())?;
        }
        save_profiles(core, &profiles)?;
        Ok(ProviderConfigView {
            base_url: view_base_url,
            model: view_model,
            has_key: key_for_profile(&id).is_some(),
        })
    })
}

/// Todos os perfis de provedor (sem as chaves; só `hasKey`).
#[tauri::command]
fn list_provider_profiles(
    state: State<'_, SharedState>,
) -> Result<Vec<ProviderProfileView>, String> {
    with_core(&state, |core, _planner| {
        Ok(profile_views(&load_profiles(core)?))
    })
}

/// Cria ou edita um perfil. Chave vazia/ausente mantém a já guardada;
/// chave informada substitui e SÓ declara sucesso depois de reler o
/// segredo guardado para este perfil. Devolve a lista + `savedId`.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // comando Tauri: campos do formulário
fn save_provider_profile(
    state: State<'_, SharedState>,
    id: Option<String>,
    name: String,
    provider: String,
    base_url: String,
    model: String,
    api_key: Option<String>,
    activate: Option<bool>,
) -> Result<SaveProviderResult, String> {
    if base_url.trim().is_empty() || model.trim().is_empty() {
        return Err("informe a URL base e o modelo do provedor".to_owned());
    }
    with_core(&state, |core, _planner| {
        let mut profiles = load_profiles(core)?;
        // Provedor efetivo: formato reconhecido manda quando o
        // formulário veio como personalizado/vazio.
        let provider = {
            let chosen = provider.trim().to_owned();
            if chosen.is_empty() || chosen == "custom" {
                api_key
                    .as_deref()
                    .and_then(detect_provider_from_key)
                    .map_or(chosen, str::to_owned)
            } else {
                chosen
            }
        };
        // Sem id: reutiliza o perfil existente do mesmo provedor
        // (ativo primeiro) em vez de criar duplicado a cada colagem.
        let existing = id
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .and_then(|wanted| profiles.profiles.iter().find(|p| p.id == wanted))
            .or_else(|| {
                if id.as_deref().is_some_and(|v| !v.trim().is_empty()) {
                    None
                } else {
                    profiles.reusable_for(&provider)
                }
            })
            .cloned();
        let profile_id = existing
            .as_ref()
            .map(|p| p.id.clone())
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        // Guarda e VERIFICA a chave antes de mexer nos perfis: se não
        // confirmar, erro claro e nada vira ativo nem "salvo sem chave".
        let mut storage = LAST_SECRET_METHOD
            .lock()
            .ok()
            .and_then(|guard| *guard)
            .map_or("cofre do aparelho", SecretMethod::label)
            .to_owned();
        if let Some(key) = api_key.filter(|key| !key.trim().is_empty()) {
            let key = key.trim();
            let method = set_secret(&format!("ai-provider-key-{profile_id}"), key)?;
            if key_for_profile(&profile_id).as_deref() != Some(key) {
                return Err(
                    "a chave foi enviada mas não pôde ser confirmada como guardada neste aparelho; nada foi ativado"
                        .to_owned(),
                );
            }
            storage = method.label().to_owned();
        }
        let mut profile = ProviderProfile {
            id: profile_id.clone(),
            name: if name.trim().is_empty() {
                existing
                    .as_ref()
                    .map_or_else(|| "Provedor".to_owned(), |p| p.name.clone())
            } else {
                name.trim().to_owned()
            },
            provider,
            base_url: base_url.trim().to_owned(),
            model: model.trim().to_owned(),
            active: false,
        };
        profile.normalize();
        profiles.upsert(profile);
        if activate.unwrap_or(false) {
            profiles.set_active(&profile_id);
        }
        save_profiles(core, &profiles)?;
        Ok(SaveProviderResult {
            profiles: profile_views(&profiles),
            saved_id: profile_id,
            storage,
        })
    })
}

/// Remove duplicados SEM chave do mesmo provedor (sobras de colagens
/// anteriores), preservando `keep_id` e qualquer perfil com chave.
#[tauri::command]
fn cleanup_keyless_duplicates(
    state: State<'_, SharedState>,
    provider: String,
    keep_id: String,
) -> Result<CleanupResult, String> {
    with_core(&state, |core, _planner| {
        let mut profiles = load_profiles(core)?;
        let removed = profiles
            .remove_keyless_duplicates(&provider, &keep_id, |id| key_for_profile(id).is_some());
        if !removed.is_empty() {
            save_profiles(core, &profiles)?;
        }
        Ok(CleanupResult {
            profiles: profile_views(&profiles),
            removed: removed.len(),
        })
    })
}

/// Apaga um perfil e a chave dele no cofre.
#[tauri::command]
fn delete_provider_profile(
    state: State<'_, SharedState>,
    id: String,
) -> Result<Vec<ProviderProfileView>, String> {
    with_core(&state, |core, _planner| {
        let mut profiles = load_profiles(core)?;
        if profiles.remove(&id).is_none() {
            return Err("perfil de provedor não encontrado".to_owned());
        }
        delete_secret(&format!("ai-provider-key-{id}"));
        save_profiles(core, &profiles)?;
        Ok(profile_views(&profiles))
    })
}

/// Define qual perfil o chat e o planner usam.
#[tauri::command]
fn set_active_provider(
    state: State<'_, SharedState>,
    id: String,
) -> Result<Vec<ProviderProfileView>, String> {
    with_core(&state, |core, _planner| {
        let mut profiles = load_profiles(core)?;
        if !profiles.set_active(&id) {
            return Err("perfil de provedor não encontrado".to_owned());
        }
        save_profiles(core, &profiles)?;
        Ok(profile_views(&profiles))
    })
}

/// Teste real e mínimo da chave/conexão do perfil (`GET /models`, com
/// reserva para chat de 1 token). Devolve mensagem legível, sem a chave.
#[tauri::command]
fn test_provider_profile(state: State<'_, SharedState>, id: String) -> Result<String, String> {
    with_core(&state, |core, _planner| {
        let profiles = load_profiles(core)?;
        let profile = profiles
            .profiles
            .iter()
            .find(|profile| profile.id == id)
            .ok_or_else(|| "perfil de provedor não encontrado".to_owned())?;
        let key = match key_for_profile(&profile.id) {
            Some(key) => key,
            None if profile.key_optional() => String::new(),
            None => {
                return Err(format!(
                    "o perfil \"{}\" ainda não tem chave guardada; cole a chave e salve antes de testar",
                    profile.name
                ))
            }
        };
        let provider = OpenAiCompatibleProvider::new(
            ProviderConfig {
                base_url: profile.base_url.clone(),
                model: profile.model.clone(),
                provider: profile.provider.clone(),
            },
            key,
        );
        provider
            .test_connection()
            .map(|message| format!("{}: {message}", profile.name))
            .map_err(|e| format!("{}: {e}", profile.name))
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
        let provider = build_provider(core, use_simulated)?;
        planner
            .propose(core, provider.as_ref(), objective.trim(), folder.trim())
            .map_err(|e| e.to_string())
    })
}

fn build_provider(core: &AgentCore, use_simulated: bool) -> Result<Box<dyn AiProvider>, String> {
    if use_simulated {
        return Ok(Box::new(MockProvider));
    }
    Ok(Box::new(build_real_provider(core)?))
}

/// Provedor real do perfil ativo (chave lida do cofre só neste momento).
fn build_real_provider(core: &AgentCore) -> Result<OpenAiCompatibleProvider, String> {
    let profiles = load_profiles(core)?;
    let profile = profiles.active().ok_or_else(|| {
        "nenhum provedor de IA configurado; adicione um perfil com a sua chave em Configurações ou use o simulado"
            .to_owned()
    })?;
    let key = match key_for_profile(&profile.id) {
        Some(key) => key,
        None if profile.key_optional() => String::new(),
        None => {
            return Err(format!(
                "o perfil ativo \"{}\" não tem chave guardada; cole a chave em Configurações ou use o simulado",
                profile.name
            ))
        }
    };
    Ok(OpenAiCompatibleProvider::new(
        ProviderConfig {
            base_url: profile.base_url.clone(),
            model: profile.model.clone(),
            provider: profile.provider.clone(),
        },
        key,
    ))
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
) -> Result<ChatOutcome, String> {
    with_core(&state, |core, planner| {
        let provider = build_provider(core, use_simulated)?;
        planner
            .chat(core, provider.as_ref(), message.trim())
            .map_err(|e| e.to_string())
    })
}

/// Transcreve o áudio gravado no app com o provedor ativo (Gemini).
/// A chave nunca sai do cofre; o áudio vai direto ao provedor.
#[tauri::command]
fn transcribe_audio(
    state: State<'_, SharedState>,
    audio_base64: String,
    mime_type: String,
    use_simulated: bool,
) -> Result<String, String> {
    if use_simulated {
        return Err(
            "o provedor simulado não transcreve voz; ative um perfil Google Gemini com a sua chave para falar com o agente"
                .to_owned(),
        );
    }
    with_core(&state, |core, _planner| {
        if core.kill_switch_on().map_err(|e| e.to_string())? {
            return Err("Kill Switch ligado: voz bloqueada".to_owned());
        }
        let provider = build_real_provider(core)?;
        provider
            .transcribe_audio(&audio_base64, &mime_type)
            .map_err(|e| e.to_string())
    })
}

/// Sintetiza a resposta em voz com o provedor ativo (Gemini TTS).
/// Falha aqui não trava o chat: a interface mostra o texto e avisa.
#[tauri::command]
fn synthesize_speech(
    state: State<'_, SharedState>,
    text: String,
    use_simulated: bool,
) -> Result<SpeechAudio, String> {
    if use_simulated {
        return Err(
            "o provedor simulado não fala; ative um perfil Google Gemini para ouvir as respostas"
                .to_owned(),
        );
    }
    with_core(&state, |core, _planner| {
        let provider = build_real_provider(core)?;
        provider.synthesize_speech(&text).map_err(|e| e.to_string())
    })
}

/// Reserva do mini navegador: abre o destino no navegador do aparelho
/// (ex.: quando o site bloqueia incorporação). Só https/http validado.
#[tauri::command]
fn open_external(app: tauri::AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let target = agentflow_tool_runtime::system_target(
        agentflow_tool_runtime::SYSTEM_OPEN_URL_ID,
        &serde_json::json!({ "url": url }),
    )
    .map_err(|e| e.to_string())?;
    app.opener()
        .open_url(&target, None::<&str>)
        .map_err(|e| e.to_string())
}

/// Busca web executada pelo núcleo para o painel do app (buscadores
/// bloqueiam iframe): Gemini com Google Search grounding, ou a busca
/// pública sem chave quando o provedor não é Gemini / simulado.
#[tauri::command]
fn web_search(
    state: State<'_, SharedState>,
    query: String,
    use_simulated: bool,
) -> Result<WebSearchResult, String> {
    let query = query.trim().to_owned();
    if query.is_empty() {
        return Err("consulta de busca vazia".to_owned());
    }
    if use_simulated {
        return agentflow_ai_provider::duckduckgo_search(&query).map_err(|e| e.to_string());
    }
    with_core(&state, |core, _planner| {
        if core.kill_switch_on().map_err(|e| e.to_string())? {
            return Err("Kill Switch ligado: busca bloqueada".to_owned());
        }
        let provider = build_real_provider(core)?;
        match provider.web_search(&query) {
            Ok(result) => Ok(result),
            // Grounding pode falhar por cota/modelo: reserva pública,
            // sem esconder que a origem mudou (campo engine).
            Err(_) => agentflow_ai_provider::duckduckgo_search(&query).map_err(|e| e.to_string()),
        }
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
        .map(
            |(id, name, objective, folder, schedule, enabled)| RoutineView {
                id: id.to_string(),
                name,
                objective,
                folder,
                schedule,
                enabled,
            },
        )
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
        core.create_routine(
            name.trim(),
            objective.trim(),
            folder.trim(),
            schedule.trim(),
        )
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

fn home_client(core: &AgentCore) -> Result<agentflow_smart_home::HomeAssistantClient, String> {
    let base_url = core
        .get_setting("home.base_url")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| agentflow_smart_home::HomeConfig::default().base_url);
    let token = get_secret(KEYRING_HOME_USER)
        .ok_or_else(|| "token do Home Assistant não configurado".to_owned())?;
    Ok(agentflow_smart_home::HomeAssistantClient::new(
        agentflow_smart_home::HomeConfig { base_url },
        token,
    ))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HomeConfigView {
    base_url: String,
    has_token: bool,
    version: Option<String>,
}

/// Configuração da casa (sem o token) e teste de conexão.
#[tauri::command]
fn get_home_config(state: State<'_, SharedState>) -> Result<HomeConfigView, String> {
    with_core(&state, |core, _planner| {
        let base_url = core
            .get_setting("home.base_url")
            .map_err(|e| e.to_string())?
            .unwrap_or_else(|| agentflow_smart_home::HomeConfig::default().base_url);
        let version = home_client(core)
            .and_then(|client| client.ping().map_err(|e| e.to_string()))
            .ok();
        Ok(HomeConfigView {
            has_token: get_secret(KEYRING_HOME_USER).is_some(),
            base_url,
            version,
        })
    })
}

/// Salva URL do Home Assistant e token (segredo verificado no aparelho).
#[tauri::command]
fn save_home_config(
    state: State<'_, SharedState>,
    base_url: String,
    token: Option<String>,
) -> Result<HomeConfigView, String> {
    if let Some(token) = token.filter(|token| !token.trim().is_empty()) {
        // Erro claro se não guardar/verificar: nunca salvar "sem token".
        set_secret(KEYRING_HOME_USER, token.trim())?;
    }
    with_core(&state, |core, planner| {
        core.set_setting("home.base_url", base_url.trim())
            .map_err(|e| e.to_string())?;
        if let Ok(client) = home_client(core) {
            planner.set_home(client);
        }
        Ok(HomeConfigView {
            base_url: base_url.trim().to_owned(),
            has_token: get_secret(KEYRING_HOME_USER).is_some(),
            version: home_client(core)
                .and_then(|client| client.ping().map_err(|e| e.to_string()))
                .ok(),
        })
    })
}

/// Dispositivos da casa com estado real.
#[tauri::command]
fn list_home_devices(
    state: State<'_, SharedState>,
) -> Result<Vec<agentflow_smart_home::Device>, String> {
    with_core(&state, |core, planner| {
        let client = home_client(core)?;
        let devices = client.list_devices().map_err(|e| e.to_string())?;
        planner.set_home(client);
        Ok(devices)
    })
}

/// Propõe ligar/desligar um dispositivo (aprovação humana em seguida).
#[tauri::command]
fn propose_home_action(
    state: State<'_, SharedState>,
    entity_id: String,
    on: bool,
) -> Result<PendingPlan, String> {
    with_core(&state, |core, planner| {
        planner.set_home(home_client(core)?);
        planner
            .propose_action(
                core,
                &format!("{} {}", if on { "Ligar" } else { "Desligar" }, entity_id),
                agentflow_smart_home::HOME_SET_ID,
                serde_json::json!({ "entity_id": entity_id, "on": on }),
                &entity_id,
            )
            .map_err(|e| e.to_string())
    })
}

/// Propõe ativar uma cena.
#[tauri::command]
fn propose_home_scene(
    state: State<'_, SharedState>,
    entity_id: String,
) -> Result<PendingPlan, String> {
    with_core(&state, |core, planner| {
        planner.set_home(home_client(core)?);
        planner
            .propose_action(
                core,
                &format!("Ativar cena {entity_id}"),
                agentflow_smart_home::HOME_SCENE_ID,
                serde_json::json!({ "entity_id": entity_id }),
                &entity_id,
            )
            .map_err(|e| e.to_string())
    })
}

fn load_gateway(core: &AgentCore) -> Result<agentflow_gateway::Gateway, String> {
    let devices: Vec<agentflow_gateway::PairedDevice> = core
        .get_setting("gateway.devices")
        .map_err(|e| e.to_string())?
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    let mut gateway = agentflow_gateway::Gateway::new(devices);
    let locked = core
        .get_setting("gateway.emergency_lock")
        .map_err(|e| e.to_string())?
        .is_some_and(|value| value == "on");
    gateway.set_emergency_lock(locked);
    Ok(gateway)
}

fn save_gateway(core: &AgentCore, gateway: &agentflow_gateway::Gateway) -> Result<(), String> {
    let raw = serde_json::to_string(gateway.devices()).map_err(|e| e.to_string())?;
    core.set_setting("gateway.devices", &raw)
        .map_err(|e| e.to_string())?;
    core.set_setting(
        "gateway.emergency_lock",
        if gateway.emergency_lock() {
            "on"
        } else {
            "off"
        },
    )
    .map_err(|e| e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GatewayView {
    devices: Vec<agentflow_gateway::PairedDevice>,
    emergency_lock: bool,
    broker_url: String,
}

fn gateway_view(core: &AgentCore) -> Result<GatewayView, String> {
    let gateway = load_gateway(core)?;
    Ok(GatewayView {
        devices: gateway.devices().to_vec(),
        emergency_lock: gateway.emergency_lock(),
        broker_url: core
            .get_setting("gateway.broker_url")
            .map_err(|e| e.to_string())?
            .unwrap_or_default(),
    })
}

#[tauri::command]
fn get_gateway(state: State<'_, SharedState>) -> Result<GatewayView, String> {
    with_core(&state, |core, _planner| gateway_view(core))
}

/// Pareia um dispositivo pela chave pública dele (confirmada pelo usuário).
#[tauri::command]
fn pair_device(
    state: State<'_, SharedState>,
    name: String,
    public_key_hex: String,
    allow_control: bool,
    allow_critical: bool,
) -> Result<GatewayView, String> {
    let key = public_key_hex.trim().to_lowercase();
    if key.len() != 64 || !key.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("chave pública inválida: esperados 64 caracteres hexadecimais".to_owned());
    }
    with_core(&state, |core, _planner| {
        let mut gateway = load_gateway(core)?;
        let mut scopes = vec![agentflow_gateway::Scope::HomeRead];
        if allow_control {
            scopes.push(agentflow_gateway::Scope::HomeControl);
        }
        if allow_critical {
            scopes.push(agentflow_gateway::Scope::HomeCritical);
        }
        gateway.pair(agentflow_gateway::PairedDevice {
            id: name.trim().to_lowercase().replace(' ', "-"),
            name: name.trim().to_owned(),
            public_key_hex: key,
            scopes,
            revoked: false,
        });
        save_gateway(core, &gateway)?;
        gateway_view(core)
    })
}

#[tauri::command]
fn revoke_device(state: State<'_, SharedState>, id: String) -> Result<GatewayView, String> {
    with_core(&state, |core, _planner| {
        let mut gateway = load_gateway(core)?;
        gateway.revoke(&id);
        save_gateway(core, &gateway)?;
        gateway_view(core)
    })
}

#[tauri::command]
fn set_emergency_lock(state: State<'_, SharedState>, on: bool) -> Result<GatewayView, String> {
    with_core(&state, |core, _planner| {
        let mut gateway = load_gateway(core)?;
        gateway.set_emergency_lock(on);
        save_gateway(core, &gateway)?;
        gateway_view(core)
    })
}

/// Busca comandos no broker (conexão de saída), verifica assinatura/escopo/
/// validade/anti-replay e transforma o primeiro válido em proposta local
/// aguardando aprovação. Sem broker configurado, erro claro.
#[tauri::command]
fn poll_remote_commands(
    state: State<'_, SharedState>,
    broker_url: String,
) -> Result<Option<PendingPlan>, String> {
    with_core(&state, |core, planner| {
        let url = broker_url.trim().to_owned();
        if url.is_empty() {
            return Err("configure a URL do broker (substituível/auto-hospedável)".to_owned());
        }
        core.set_setting("gateway.broker_url", &url)
            .map_err(|e| e.to_string())?;
        let mut gateway = load_gateway(core)?;
        let commands = gateway.poll_broker(&url).map_err(|e| e.to_string())?;
        for command in commands {
            match gateway.verify(&command) {
                Ok(()) => {
                    save_gateway(core, &gateway)?;
                    if let Ok(client) = home_client(core) {
                        planner.set_home(client);
                    }
                    let resource = command
                        .parameters
                        .get("entity_id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("casa")
                        .to_owned();
                    let plan = planner
                        .propose_action(
                            core,
                            &format!(
                                "Comando remoto de {}: {}",
                                command.device_id, command.tool_id
                            ),
                            &command.tool_id,
                            command.parameters.clone(),
                            &resource,
                        )
                        .map_err(|e| e.to_string())?;
                    return Ok(Some(plan));
                }
                Err(error) => {
                    let _ = core.record_audit(&agentflow_shared_contracts::AuditEvent {
                        id: uuid::Uuid::new_v4(),
                        occurred_at: chrono::Utc::now(),
                        actor: command.device_id.clone(),
                        action: command.tool_id.clone(),
                        resource: "remoto".to_owned(),
                        decision: "deny".to_owned(),
                        outcome: error.to_string(),
                    });
                }
            }
        }
        Ok(None)
    })
}

/// Estado real dos adaptadores de interoperabilidade.
#[tauri::command]
fn adapter_statuses() -> Vec<agentflow_interop::AdapterStatus> {
    agentflow_interop::adapter_statuses()
}

/// Exporta pacote de sync seletiva (memória e rotinas), sem segredos,
/// com checksum de integridade.
#[tauri::command]
fn export_sync(state: State<'_, SharedState>) -> Result<String, String> {
    with_core(&state, |core, _planner| {
        let memory: Vec<serde_json::Value> = core
            .list_memory()
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|(id, kind, text)| serde_json::json!({ "id": id.to_string(), "kind": kind, "text": text }))
            .collect();
        let routines: Vec<serde_json::Value> = core
            .list_routines()
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|(id, name, objective, folder, schedule, enabled)| {
                serde_json::json!({
                    "id": id.to_string(), "name": name, "objective": objective,
                    "folder": folder, "schedule": schedule, "enabled": enabled
                })
            })
            .collect();
        let mut data = serde_json::Map::new();
        data.insert("memory".to_owned(), serde_json::Value::Array(memory));
        data.insert("routines".to_owned(), serde_json::Value::Array(routines));
        let bundle = agentflow_plugins::build_sync_bundle(
            vec!["memory".to_owned(), "routines".to_owned()],
            data,
        );
        serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Banco local no diretório de dados do aplicativo. Se a abertura
            // falhar, o app abre mesmo assim e a tela mostra o núcleo como
            // indisponível — nunca finge estar pronto.
            let data_dir = app.path().app_data_dir().ok();
            if let Some(dir) = &data_dir {
                let _ = SECRETS_DIR.set(dir.join("secrets"));
            }
            let core = data_dir.and_then(|dir| {
                std::fs::create_dir_all(&dir).ok()?;
                AgentCore::open(&dir.join("agentflow.sqlite")).ok()
            });
            let mut planner = Planner::new();
            let handle = app.handle().clone();
            planner.set_system_executor(Box::new(move |tool_id, parameters| {
                use tauri_plugin_opener::OpenerExt;
                // Navegador/busca/mapas executam DENTRO do app, no mini
                // navegador: o usuário vê a página carregando na tela.
                // A interface abre o painel com este destino; abrir fora
                // é só a reserva (site que bloqueia incorporação).
                if tool_id == agentflow_tool_runtime::SYSTEM_WEB_SEARCH_ID {
                    // Buscadores bloqueiam iframe: a busca executa com
                    // resultados nativos no painel; sem consulta, abre
                    // a página inicial do mini navegador.
                    let external = agentflow_tool_runtime::system_target(tool_id, parameters)
                        .map_err(|e| e.to_string())?;
                    let query = parameters
                        .get("query")
                        .and_then(serde_json::Value::as_str)
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(str::to_owned);
                    return Ok(match query {
                        Some(query) => serde_json::json!({
                            "opened": external,
                            "embedUrl": external,
                            "externalUrl": external,
                            "title": format!("Busca · {query}"),
                            "mode": "search",
                            "query": query,
                            "verified": true,
                            "note": "buscando dentro do AGENTFLOW, com resultados na tela"
                        }),
                        None => serde_json::json!({
                            "opened": external,
                            "embedUrl": external,
                            "externalUrl": external,
                            "title": "Mini navegador",
                            "mode": "start",
                            "verified": true,
                            "note": "mini navegador aberto dentro do AGENTFLOW"
                        }),
                    });
                }
                if agentflow_tool_runtime::is_embeddable_tool(tool_id) {
                    let embed = agentflow_tool_runtime::embed_target(tool_id, parameters)
                        .map_err(|e| e.to_string())?;
                    return Ok(serde_json::json!({
                        "opened": embed.external_url,
                        "embedUrl": embed.url,
                        "externalUrl": embed.external_url,
                        "title": embed.title,
                        "mode": "mini-browser",
                        "verified": true,
                        "note": "executando no mini navegador dentro do AGENTFLOW"
                    }));
                }
                // Ligação/WhatsApp/e-mail: aplicativo de destino do aparelho.
                let target = agentflow_tool_runtime::system_target(tool_id, parameters)
                    .map_err(|e| e.to_string())?;
                handle
                    .opener()
                    .open_url(&target, None::<&str>)
                    .map_err(|e| e.to_string())?;
                Ok(serde_json::json!({
                    "opened": target,
                    "mode": "external-app",
                    "verified": true,
                    "note": "o sistema operacional aceitou abrir o aplicativo de destino"
                }))
            }));
            app.manage(Mutex::new(AppState { core, planner }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            foundation_status,
            get_provider_config,
            save_provider_config,
            list_provider_profiles,
            save_provider_profile,
            cleanup_keyless_duplicates,
            secret_storage_status,
            delete_provider_profile,
            set_active_provider,
            test_provider_profile,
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
            transcribe_audio,
            synthesize_speech,
            open_external,
            web_search,
            list_routines,
            create_routine,
            delete_routine,
            run_routine,
            list_tasks,
            notify,
            get_home_config,
            save_home_config,
            list_home_devices,
            propose_home_action,
            propose_home_scene,
            get_gateway,
            pair_device,
            revoke_device,
            set_emergency_lock,
            poll_remote_commands,
            adapter_statuses,
            export_sync
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar o AGENTFLOW Desktop");
}
