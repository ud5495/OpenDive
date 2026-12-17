//! Action history, step counting and bounded prompt memory.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActionStatus {
    Executed,
    Blocked,
    Denied,
    Failed,
}

impl ActionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ActionStatus::Executed => "executed",
            ActionStatus::Blocked => "blocked",
            ActionStatus::Denied => "denied",
            ActionStatus::Failed => "failed",
        }
    }
}

/// One attempted action, shown in the History panel and sent to the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionRecord {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub status: ActionStatus,
    pub timestamp: u64,
}

impl ActionRecord {
    pub fn new(name: impl Into<String>, summary: impl Into<String>, status: ActionStatus) -> Self {
        use crate::safety::confirm::now_millis;
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let seq = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let now = now_millis();
        Self {
            id: format!("act-{now}-{seq}"),
            name: name.into(),
            summary: summary.into(),
            status,
            timestamp: now,
        }
    }
}

/// Bounded action history. The newest records are kept; oldest are evicted.
#[derive(Debug, Clone)]
pub struct History {
    records: VecDeque<ActionRecord>,
    max_actions: usize,
    max_chars: usize,
}

impl History {
    pub fn new(max_actions: usize, max_chars: usize) -> Self {
        Self {
            records: VecDeque::new(),
            max_actions: max_actions.max(1),
            max_chars: max_chars.max(1),
        }
    }

    /// Default history bound from `agent.history_actions` (default 20).
    pub fn from_max_actions(max_actions: usize) -> Self {
        Self::new(max_actions, 8_000)
    }

    pub fn max_chars(&self) -> usize {
        self.max_chars
    }

    pub fn push(&mut self, record: ActionRecord) {
        self.records.push_back(record);
        while self.records.len() > self.max_actions {
            self.records.pop_front();
        }
    }

    pub fn records(&self) -> &VecDeque<ActionRecord> {
        &self.records
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Executed steps only (blocked/denied attempts do not use a step).
    pub fn step_count(&self) -> usize {
        self.records
            .iter()
            .filter(|r| r.status == ActionStatus::Executed)
            .count()
    }

    /// Most recent records that fit in `budget_chars`, newest first.
    /// A single record larger than the remaining budget is skipped.
    pub fn budgeted_recent(&self, budget_chars: usize) -> Vec<&ActionRecord> {
        let mut out = Vec::new();
        let mut used = 0usize;
        for record in self.records.iter().rev() {
            let cost = record.name.len() + record.summary.len() + 24;
            if used + cost > budget_chars {
                continue;
            }
            used += cost;
            out.push(record);
        }
        out
    }

    /// Compact lines for the prompt, chronological, token-budgeted.
    pub fn prompt_lines(&self, budget_chars: usize) -> Vec<String> {
        let mut recent = self.budgeted_recent(budget_chars);
        recent.reverse();
        recent
            .into_iter()
            .map(|r| format!("- [{}] {}: {}", r.status.as_str(), r.name, r.summary))
            .collect()
    }

    /// Serialize the prompt-relevant history size for diagnostics.
    pub fn prompt_chars(&self, budget_chars: usize) -> usize {
        self.prompt_lines(budget_chars)
            .iter()
            .map(|line| line.len() + 1)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(name: &str, summary: &str, status: ActionStatus) -> ActionRecord {
        ActionRecord::new(name, summary, status)
    }

    #[test]
    fn evicts_oldest_beyond_capacity() {
        let mut history = History::new(2, 1_000);
        history.push(record("shell", "one", ActionStatus::Executed));
        history.push(record("shell", "two", ActionStatus::Blocked));
        history.push(record("shell", "three", ActionStatus::Executed));
        assert_eq!(history.len(), 2);
        let summaries: Vec<&str> = history
            .records()
            .iter()
            .map(|r| r.summary.as_str())
            .collect();
        assert_eq!(summaries, vec!["two", "three"]);
    }

    #[test]
    fn step_count_only_counts_executed() {
        let mut history = History::from_max_actions(10);
        history.push(record("shell", "ls", ActionStatus::Executed));
        history.push(record("shell", "rm -rf /", ActionStatus::Blocked));
        history.push(record("shell", "rm x", ActionStatus::Denied));
        history.push(record("click", "x=1 y=2", ActionStatus::Executed));
        assert_eq!(history.step_count(), 2);
    }

    #[test]
    fn budgeted_recent_is_newest_first_and_bounded() {
        let mut history = History::new(10, 1_000);
        history.push(record("shell", "aaaa", ActionStatus::Executed));
        history.push(record("shell", "bbbb", ActionStatus::Executed));
        history.push(record("shell", "cccc", ActionStatus::Executed));
        // Each record costs 5 + 4 + 24 = 33 chars.
        let recent = history.budgeted_recent(70);
        let summaries: Vec<&str> = recent.iter().map(|r| r.summary.as_str()).collect();
        assert_eq!(summaries, vec!["cccc", "bbbb"]);

        let lines = history.prompt_lines(70);
        assert_eq!(
            lines,
            vec!["- [executed] shell: bbbb", "- [executed] shell: cccc"]
        );
    }

    #[test]
    fn record_ids_are_unique_and_json_matches_ui() {
        let a = record("shell", "ls", ActionStatus::Executed);
        let b = record("shell", "ls", ActionStatus::Executed);
        assert_ne!(a.id, b.id);
        let json = serde_json::to_value(&a).unwrap();
        assert_eq!(json["status"], "executed");
        assert!(json["timestamp"].as_u64().unwrap() > 0);
    }
}
