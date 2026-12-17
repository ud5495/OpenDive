//! Agent session state, cancellation, and the start/stop scaffolding.
//!
//! Phase 0 wires task start/stop and session-state emission. The full
//! observe -> plan -> act loop (confirmations, capture, model calls, overlays)
//! lands in Phase 1; see `plan.md` §8.3 for the target loop.

use crate::safety::confirm::now_millis;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionPhase {
    Idle,
    Listening,
    Planning,
    Acting,
    Confirming,
    Interrupted,
    Done,
}

impl SessionPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            SessionPhase::Idle => "idle",
            SessionPhase::Listening => "listening",
            SessionPhase::Planning => "planning",
            SessionPhase::Acting => "acting",
            SessionPhase::Confirming => "confirming",
            SessionPhase::Interrupted => "interrupted",
            SessionPhase::Done => "done",
        }
    }
}

/// Cooperative cancellation flag shared by the loop, executors and animations.
#[derive(Clone, Debug, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    /// Request cancellation. Safe to call from any thread or the kill switch.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    /// Clear the flag before starting a new session.
    pub fn reset(&self) {
        self.flag.store(false, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStart {
    pub session_id: String,
    pub phase: SessionPhase,
}

static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

/// Validate a task, reset cancellation and allocate a session id.
///
/// The Phase 1 loop will run from here; Phase 0 only transitions state and
/// stores the task in the chat transcript.
pub fn start_session(task: &str, cancel: &CancelToken) -> Result<SessionStart, String> {
    let task = task.trim();
    if task.is_empty() {
        return Err("task must not be empty".to_string());
    }
    cancel.reset();
    let seq = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    Ok(SessionStart {
        session_id: format!("sess-{}-{seq}", now_millis()),
        phase: SessionPhase::Planning,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_token_round_trip() {
        let token = CancelToken::new();
        assert!(!token.is_cancelled());
        token.cancel();
        assert!(token.is_cancelled());
        token.reset();
        assert!(!token.is_cancelled());

        let clone = token.clone();
        clone.cancel();
        assert!(token.is_cancelled(), "clones share the same flag");
    }

    #[test]
    fn start_session_rejects_empty_task() {
        let token = CancelToken::new();
        token.cancel();
        assert!(start_session("   ", &token).is_err());
        // A rejected start does not reset an in-flight cancellation.
        assert!(token.is_cancelled());
    }

    #[test]
    fn start_session_allocates_unique_ids_and_resets_cancel() {
        let token = CancelToken::new();
        token.cancel();
        let a = start_session("open browser", &token).unwrap();
        let b = start_session("open browser", &token).unwrap();
        assert_ne!(a.session_id, b.session_id);
        assert_eq!(a.phase, SessionPhase::Planning);
        assert!(!token.is_cancelled());
    }
}
