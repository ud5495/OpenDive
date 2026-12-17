//! Prompt/context building and history budgeting for model calls.
//!
//! Adapters receive the system prompt and conversations separately; this
//! module builds the text context added to a turn-based request.

use crate::agent::memory::ActionRecord;
use std::sync::OnceLock;

pub const SYSTEM_PROMPT: &str = "You are OpenDive, a computer control agent. You see the user's screen and can act on their behalf. Prefer UI Automation elements over coordinate clicks. Never perform destructive actions without user confirmation. Use wait_until for slow apps.";

pub const DEFAULT_HISTORY_BUDGET_CHARS: usize = 6_000;

/// System prompt plus the normalized tool schema.
pub fn system_prompt() -> &'static str {
    static PROMPT: OnceLock<String> = OnceLock::new();
    PROMPT.get_or_init(|| {
        let tools = crate::llm::base::tool_catalog();
        let schema = serde_json::to_string(&tools).unwrap_or_else(|_| "{}".to_string());
        format!("{SYSTEM_PROMPT}\n\nAvailable tools (JSON schema):\n{schema}")
    })
}

pub struct PromptContext<'a> {
    pub task: &'a str,
    pub recent_actions: &'a [ActionRecord],
    pub screen_summary: Option<&'a str>,
    pub transcript: Option<&'a str>,
}

/// Build the text part of a turn request. Images are attached separately.
pub fn build_prompt(ctx: &PromptContext<'_>) -> String {
    let mut out = String::from(system_prompt());
    out.push_str("\n\nTask: ");
    out.push_str(ctx.task);
    out.push_str("\n\nRecent actions:");
    if ctx.recent_actions.is_empty() {
        out.push_str("\n- (none)");
    } else {
        for record in ctx.recent_actions {
            out.push_str(&format!(
                "\n- [{}] {}: {}",
                record.status.as_str(),
                record.name,
                record.summary
            ));
        }
    }
    if let Some(summary) = ctx.screen_summary {
        out.push_str("\n\nScreen summary: ");
        out.push_str(summary);
    }
    if let Some(transcript) = ctx.transcript {
        out.push_str("\n\nAudio/Transcript: ");
        out.push_str(transcript);
    }
    out
}

/// Rough token estimate for budgeting (not billing): ~4 chars per token.
pub fn estimate_tokens(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.chars().count().div_ceil(4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::memory::ActionStatus;

    #[test]
    fn prompt_contains_task_history_and_optional_sections() {
        let record = ActionRecord::new("shell", "ls -la", ActionStatus::Executed);
        let prompt = build_prompt(&PromptContext {
            task: "list files",
            recent_actions: &[record],
            screen_summary: None,
            transcript: Some("open the folder"),
        });
        assert!(prompt.contains("Task: list files"));
        assert!(prompt.contains("- [executed] shell: ls -la"));
        assert!(prompt.contains("Audio/Transcript: open the folder"));
        assert!(!prompt.contains("Screen summary:"));
        assert!(prompt.contains("\"click\""));
        assert!(prompt.contains("\"done\""));
    }

    #[test]
    fn empty_history_is_marked_none() {
        let prompt = build_prompt(&PromptContext {
            task: "do it",
            recent_actions: &[],
            screen_summary: Some("desktop"),
            transcript: None,
        });
        assert!(prompt.contains("Recent actions:\n- (none)"));
        assert!(prompt.contains("Screen summary: desktop"));
    }

    #[test]
    fn token_estimate_is_positive_for_text() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("abcd"), 1);
        assert_eq!(estimate_tokens("abcde"), 2);
    }
}
