//! OpenDive — open-source, model-agnostic computer-use agent.
//!
//! `run()` builds the Tauri application, registers shared state and wires all
//! IPC commands. Platform backends (capture, input, model adapters) land phase
//! by phase; see `docs/codebase-map.md` for the full module map.

pub mod act;
pub mod agent;
pub mod capture;
pub mod commands;
pub mod config;
pub mod hotkeys;
pub mod llm;
pub mod overlay;
pub mod safety;
pub mod sidecar;
#[cfg(test)]
mod tests;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let state = commands::AppState::new(app.handle().clone());
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::start_task,
            commands::stop_task,
            commands::ping_sidecar,
            commands::get_settings,
            commands::save_settings,
            commands::get_models,
            commands::get_history,
            commands::respond_confirmation,
            commands::get_audit_tail,
        ])
        .run(tauri::generate_context!())
        .expect("error while running OpenDive");
}
