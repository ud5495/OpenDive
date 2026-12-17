//! Confirmation resolution with Skydive-style timeout semantics.
//!
//! Default: a visible countdown; if no response, the action proceeds.
//! Under `Strict` (or explicit `timeout_action: deny`), timeout cancels.
//! Clicking Deny always cancels immediately.
//!
//! The Rust side owns the deadline; the frontend only renders the countdown
//! and sends user choices back through `respond_confirmation`.

use crate::config::{ConfirmationConfig, SafetyLevel, TimeoutAction};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfirmChoice {
    Allow,
    Deny,
    AllowSession,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmResolution {
    Allow,
    Deny,
}

/// Effective timeout behavior for a safety level.
pub fn effective_timeout_action(level: SafetyLevel, configured: TimeoutAction) -> TimeoutAction {
    if level == SafetyLevel::Strict {
        TimeoutAction::Deny
    } else {
        configured
    }
}

/// Resolve a confirmation outcome: explicit choice wins; otherwise timeout.
pub fn resolve(
    level: SafetyLevel,
    configured: TimeoutAction,
    explicit: Option<ConfirmChoice>,
) -> ConfirmResolution {
    match explicit {
        Some(ConfirmChoice::Allow) | Some(ConfirmChoice::AllowSession) => ConfirmResolution::Allow,
        Some(ConfirmChoice::Deny) => ConfirmResolution::Deny,
        None => match effective_timeout_action(level, configured) {
            TimeoutAction::Allow => ConfirmResolution::Allow,
            TimeoutAction::Deny => ConfirmResolution::Deny,
        },
    }
}

/// Payload emitted with the `confirm-request` event (camelCase for the UI).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmRequest {
    pub action_id: String,
    pub summary: String,
    pub action_class: String,
    pub timeout_seconds: u64,
    /// Effective timeout behavior (strict safety always reports `deny`).
    pub timeout_action: TimeoutAction,
    /// Unix epoch milliseconds; `0` means wait indefinitely.
    pub deadline_ms: u64,
}

struct PendingConfirm {
    request: ConfirmRequest,
    level: SafetyLevel,
    configured: TimeoutAction,
}

/// Tracks pending confirmations and resolves them by user choice or timeout.
#[derive(Default)]
pub struct ConfirmationBroker {
    pending: Mutex<HashMap<String, PendingConfirm>>,
    session_allowed: Mutex<HashSet<String>>,
}

impl ConfirmationBroker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a pending confirmation and return the request to show the user.
    pub fn register(
        &self,
        action_id: impl Into<String>,
        action_class: impl Into<String>,
        summary: impl Into<String>,
        level: SafetyLevel,
        config: &ConfirmationConfig,
        now_ms: u64,
    ) -> ConfirmRequest {
        let effective = effective_timeout_action(level, config.timeout_action);
        let deadline_ms = if config.timeout_seconds == 0 {
            0
        } else {
            now_ms.saturating_add(config.timeout_seconds.saturating_mul(1000))
        };
        let request = ConfirmRequest {
            action_id: action_id.into(),
            summary: summary.into(),
            action_class: action_class.into(),
            timeout_seconds: config.timeout_seconds,
            timeout_action: effective,
            deadline_ms,
        };
        if let Ok(mut pending) = self.pending.lock() {
            pending.insert(
                request.action_id.clone(),
                PendingConfirm {
                    request: request.clone(),
                    level,
                    configured: config.timeout_action,
                },
            );
        }
        request
    }

    /// Convenience wrapper around [`Self::register`] using the current clock.
    #[allow(clippy::too_many_arguments)]
    pub fn register_now(
        &self,
        action_id: impl Into<String>,
        action_class: impl Into<String>,
        summary: impl Into<String>,
        level: SafetyLevel,
        config: &ConfirmationConfig,
    ) -> ConfirmRequest {
        self.register(
            action_id,
            action_class,
            summary,
            level,
            config,
            now_millis(),
        )
    }

    /// Resolve a pending confirmation with an explicit user choice.
    pub fn respond(&self, action_id: &str, choice: ConfirmChoice) -> Option<ConfirmResolution> {
        let entry = {
            let mut pending = self.pending.lock().ok()?;
            pending.remove(action_id)?
        };
        if choice == ConfirmChoice::AllowSession {
            if let Ok(mut allowed) = self.session_allowed.lock() {
                allowed.insert(entry.request.action_class.clone());
            }
        }
        Some(resolve(entry.level, entry.configured, Some(choice)))
    }

    /// Resolve a pending confirmation if its deadline has passed without a reply.
    pub fn expire(&self, action_id: &str, now_ms: u64) -> Option<ConfirmResolution> {
        let entry = {
            let mut pending = self.pending.lock().ok()?;
            let due = pending
                .get(action_id)
                .is_some_and(|p| p.request.deadline_ms != 0 && now_ms >= p.request.deadline_ms);
            if due {
                pending.remove(action_id)
            } else {
                None
            }
        }?;
        Some(resolve(entry.level, entry.configured, None))
    }

    /// True if the user chose "allow for this session" for `action_class`.
    pub fn is_session_allowed(&self, action_class: &str) -> bool {
        self.session_allowed
            .lock()
            .map(|allowed| allowed.contains(action_class))
            .unwrap_or(false)
    }

    /// IDs of confirmations still awaiting a decision.
    pub fn pending_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .pending
            .lock()
            .map(|pending| pending.keys().cloned().collect())
            .unwrap_or_default();
        ids.sort();
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(seconds: u64, action: TimeoutAction) -> ConfirmationConfig {
        ConfirmationConfig {
            timeout_seconds: seconds,
            timeout_action: action,
        }
    }

    #[test]
    fn skydive_style_default_proceeds_on_timeout() {
        assert_eq!(
            resolve(SafetyLevel::Normal, TimeoutAction::Allow, None),
            ConfirmResolution::Allow
        );
        assert_eq!(
            resolve(SafetyLevel::Permissive, TimeoutAction::Allow, None),
            ConfirmResolution::Allow
        );
    }

    #[test]
    fn strict_denies_on_timeout_even_if_configured_allow() {
        assert_eq!(
            resolve(SafetyLevel::Strict, TimeoutAction::Allow, None),
            ConfirmResolution::Deny
        );
    }

    #[test]
    fn explicit_deny_always_denies() {
        assert_eq!(
            resolve(
                SafetyLevel::Normal,
                TimeoutAction::Allow,
                Some(ConfirmChoice::Deny)
            ),
            ConfirmResolution::Deny
        );
    }

    #[test]
    fn explicit_allow_session_allows() {
        assert_eq!(
            resolve(
                SafetyLevel::Strict,
                TimeoutAction::Deny,
                Some(ConfirmChoice::AllowSession)
            ),
            ConfirmResolution::Allow
        );
    }

    #[test]
    fn configured_deny_cancels_under_normal() {
        assert_eq!(
            resolve(SafetyLevel::Normal, TimeoutAction::Deny, None),
            ConfirmResolution::Deny
        );
    }

    #[test]
    fn broker_payload_is_camel_case_and_uses_effective_timeout() {
        let broker = ConfirmationBroker::new();
        let req = broker.register(
            "a1",
            "shell",
            "Run command: rm /tmp/x",
            SafetyLevel::Strict,
            &config(3, TimeoutAction::Allow),
            1_000,
        );
        assert_eq!(req.deadline_ms, 4_000);
        assert_eq!(req.timeout_action, TimeoutAction::Deny);
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["actionId"], "a1");
        assert_eq!(json["actionClass"], "shell");
        assert_eq!(json["timeoutSeconds"], 3);
        assert_eq!(json["timeoutAction"], "deny");
        assert_eq!(json["deadlineMs"], 4_000);
    }

    #[test]
    fn broker_resolves_explicit_choices() {
        let broker = ConfirmationBroker::new();
        broker.register(
            "a1",
            "shell",
            "rm",
            SafetyLevel::Normal,
            &config(3, TimeoutAction::Allow),
            0,
        );
        assert_eq!(
            broker.respond("a1", ConfirmChoice::Deny),
            Some(ConfirmResolution::Deny)
        );
        assert!(broker.respond("a1", ConfirmChoice::Allow).is_none());

        broker.register(
            "a2",
            "shell",
            "rm",
            SafetyLevel::Normal,
            &config(3, TimeoutAction::Allow),
            0,
        );
        assert_eq!(
            broker.respond("a2", ConfirmChoice::AllowSession),
            Some(ConfirmResolution::Allow)
        );
        assert!(broker.is_session_allowed("shell"));
        assert!(!broker.is_session_allowed("file"));
    }

    #[test]
    fn broker_expires_with_skydive_default_or_strict_deny() {
        let broker = ConfirmationBroker::new();
        broker.register(
            "normal",
            "shell",
            "rm",
            SafetyLevel::Normal,
            &config(3, TimeoutAction::Allow),
            1_000,
        );
        broker.register(
            "strict",
            "shell",
            "rm",
            SafetyLevel::Strict,
            &config(3, TimeoutAction::Allow),
            1_000,
        );
        // Not yet due.
        assert!(broker.expire("normal", 3_999).is_none());
        assert_eq!(
            broker.expire("normal", 4_000),
            Some(ConfirmResolution::Allow)
        );
        assert_eq!(
            broker.expire("strict", 4_000),
            Some(ConfirmResolution::Deny)
        );
        assert!(broker.pending_ids().is_empty());
    }

    #[test]
    fn zero_seconds_waits_indefinitely() {
        let broker = ConfirmationBroker::new();
        let req = broker.register(
            "wait",
            "shell",
            "rm",
            SafetyLevel::Strict,
            &config(0, TimeoutAction::Deny),
            0,
        );
        assert_eq!(req.deadline_ms, 0);
        assert!(broker.expire("wait", u64::MAX).is_none());
        assert_eq!(broker.pending_ids(), vec!["wait".to_string()]);
    }
}
