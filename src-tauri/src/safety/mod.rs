//! Safety gate: policy classification, confirmations, rate limits, audits.

pub mod audit;
pub mod confirm;
pub mod policy;
pub mod rate_limit;

use serde_json::Value;

/// A normalized action request, e.g. `shell` with `{ "command": "..." }`.
#[derive(Debug, Clone)]
pub struct ActionRequest {
    pub name: String,
    pub params: Value,
}

impl ActionRequest {
    pub fn new(name: impl Into<String>, params: Value) -> Self {
        Self {
            name: name.into(),
            params,
        }
    }

    pub fn summary(&self) -> String {
        match self.name.as_str() {
            "shell" => self
                .params
                .get("command")
                .and_then(|v| v.as_str())
                .map(|c| format!("Run command: {c}"))
                .unwrap_or_else(|| "Run shell command".to_string()),
            "browser" => format!(
                "Browser: {}",
                self.params
                    .get("action")
                    .and_then(|v| v.as_str())
                    .unwrap_or("action")
            ),
            "file" => format!(
                "File: {} {}",
                self.params
                    .get("action")
                    .and_then(|v| v.as_str())
                    .unwrap_or("operation"),
                self.params
                    .get("src")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
            ),
            other => format!("Action: {other}"),
        }
    }
}

/// Result of classifying an action before execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Block(String),
    Confirm(String),
}

/// Safety gate entry point. Every action must pass through here (or directly
/// through [`policy::Policy::evaluate`]) before an executor is called.
pub fn gate(policy: &policy::Policy, action: &ActionRequest) -> Verdict {
    policy.evaluate(action)
}
