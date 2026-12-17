//! Tauri IPC commands and emitted events.
//!
//! See `docs/api/tauri-commands.md` for the contract with the frontend.
//! Every command returns JSON-serializable data; errors are returned as
//! strings so the UI can show them directly.

use crate::agent::memory::{ActionRecord, History};
use crate::agent::{start_session, CancelToken, SessionPhase};
use crate::config::{self, ModelsConfig, UserConfig};
use crate::safety::audit::AuditLog;
use crate::safety::confirm::{ConfirmChoice, ConfirmResolution, ConfirmationBroker};
use crate::sidecar::{PingResult, SidecarSpec, SidecarSupervisor};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Debug, Clone, Serialize)]
pub struct SessionStatus {
    pub state: SessionPhase,
    pub sidecar: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct SessionStateEvent {
    state: SessionPhase,
    #[serde(skip_serializing_if = "Option::is_none")]
    session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct SidecarStatusEvent {
    state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct AgentMessageEvent {
    role: &'static str,
    text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StartTaskResult {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OkResult {
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RespondResult {
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditTail {
    pub entries: Vec<String>,
}

pub struct Inner {
    pub status: Mutex<SessionStatus>,
    pub history: Mutex<Vec<ActionRecord>>,
    pub prompt_history: Mutex<History>,
    pub cancel: CancelToken,
    pub sidecar: SidecarSupervisor,
    pub audit: AuditLog,
    pub confirmations: ConfirmationBroker,
}

/// Shared application state managed by Tauri.
#[derive(Clone)]
pub struct AppState {
    pub app: AppHandle,
    pub inner: Arc<Inner>,
}

impl AppState {
    pub fn new(app: AppHandle) -> Self {
        let resource_dir = app.path().resource_dir().ok();
        let spec = SidecarSpec::resolve(resource_dir.as_deref());
        let history_limit = config::load_user_config().agent.history_actions as usize;
        let inner = Inner {
            status: Mutex::new(SessionStatus {
                state: SessionPhase::Idle,
                sidecar: "unknown".to_string(),
                session_id: None,
            }),
            history: Mutex::new(Vec::new()),
            prompt_history: Mutex::new(History::from_max_actions(history_limit)),
            cancel: CancelToken::new(),
            sidecar: SidecarSupervisor::new(spec),
            audit: AuditLog::new(AuditLog::default_path()),
            confirmations: ConfirmationBroker::new(),
        };
        Self {
            app,
            inner: Arc::new(inner),
        }
    }
}

fn emit<T: Serialize + Clone>(app: &AppHandle, event: &str, payload: T) {
    if let Err(error) = app.emit(event, payload) {
        eprintln!("opendive: failed to emit {event}: {error}");
    }
}

fn update_status(state: &AppState, phase: SessionPhase, session_id: Option<String>) {
    let payload = SessionStateEvent {
        state: phase,
        session_id: session_id.clone(),
    };
    if let Ok(mut status) = state.inner.status.lock() {
        status.state = phase;
        status.session_id = session_id;
    }
    emit(&state.app, "session-state", payload);
}

#[tauri::command]
pub fn get_status(state: State<'_, AppState>) -> SessionStatus {
    state
        .inner
        .status
        .lock()
        .map(|status| status.clone())
        .unwrap_or(SessionStatus {
            state: SessionPhase::Idle,
            sidecar: "unknown".to_string(),
            session_id: None,
        })
}

#[tauri::command]
pub fn start_task(state: State<'_, AppState>, task: String) -> Result<StartTaskResult, String> {
    let start = start_session(&task, &state.inner.cancel)?;
    let task = task.trim().to_string();

    update_status(
        &state,
        SessionPhase::Planning,
        Some(start.session_id.clone()),
    );
    emit(
        &state.app,
        "agent-message",
        AgentMessageEvent {
            role: "user",
            text: task,
        },
    );
    // Phase 0 scaffold: the autonomous observe -> plan -> act loop is not wired
    // yet (Phase 1). Tell the user why nothing else happens and keep the
    // session stoppable through the stop button / hotkey.
    emit(
        &state.app,
        "agent-message",
        AgentMessageEvent {
            role: "assistant",
            text: "Task received. The autonomous agent loop is not implemented in this scaffold build yet."
                .to_string(),
        },
    );
    let _ = state.inner.audit.record(&format!(
        "action=start_task session_id={}",
        start.session_id
    ));

    Ok(StartTaskResult {
        session_id: start.session_id,
    })
}

#[tauri::command]
pub fn stop_task(state: State<'_, AppState>) -> OkResult {
    state.inner.cancel.cancel();
    update_status(&state, SessionPhase::Interrupted, None);
    let _ = state.inner.audit.record("action=stop_task result=ok");
    OkResult { ok: true }
}

#[tauri::command]
pub async fn ping_sidecar(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<PingResult, String> {
    emit(
        &app,
        "sidecar-status",
        SidecarStatusEvent {
            state: "starting".to_string(),
            message: None,
        },
    );
    let result = state.inner.sidecar.ping().await;
    let (state_label, message) = if result.pong {
        ("ready", result.version.clone())
    } else {
        ("failed", result.error.clone())
    };
    emit(
        &app,
        "sidecar-status",
        SidecarStatusEvent {
            state: state_label.to_string(),
            message,
        },
    );
    if let Ok(mut status) = state.inner.status.lock() {
        status.sidecar = state_label.to_string();
    }
    Ok(result)
}

#[tauri::command]
pub fn get_settings() -> UserConfig {
    config::load_user_config()
}

#[tauri::command]
pub fn save_settings(settings: UserConfig) -> Result<OkResult, String> {
    let mut settings = settings;
    settings.capture.fps = settings.capture.fps.clamp(5, 15);
    settings.capture.jpeg_quality = settings.capture.jpeg_quality.clamp(1, 100);
    settings.agent.max_steps = settings.agent.max_steps.max(1);
    config::save_user_config(&settings)?;
    Ok(OkResult { ok: true })
}

#[tauri::command]
pub fn get_models() -> Result<ModelsConfig, String> {
    config::load_models()
}

#[tauri::command]
pub fn get_history(state: State<'_, AppState>) -> Vec<ActionRecord> {
    state
        .inner
        .history
        .lock()
        .map(|history| history.clone())
        .unwrap_or_default()
}

#[tauri::command]
pub fn respond_confirmation(
    state: State<'_, AppState>,
    action_id: String,
    choice: ConfirmChoice,
) -> RespondResult {
    let Some(resolution) = state.inner.confirmations.respond(&action_id, choice) else {
        return RespondResult { ok: false };
    };
    let outcome = match resolution {
        ConfirmResolution::Allow => "allow",
        ConfirmResolution::Deny => "deny",
    };
    let choice_label = match choice {
        ConfirmChoice::Allow => "allow",
        ConfirmChoice::Deny => "deny",
        ConfirmChoice::AllowSession => "allow_session",
    };
    let _ = state.inner.audit.record(&format!(
        "action=confirm action_id={action_id} choice={choice_label} result={outcome}"
    ));
    RespondResult { ok: true }
}

#[tauri::command]
pub fn get_audit_tail(state: State<'_, AppState>, lines: Option<usize>) -> AuditTail {
    let limit = lines.unwrap_or(50).clamp(1, 500);
    AuditTail {
        entries: state.inner.audit.tail(limit),
    }
}
