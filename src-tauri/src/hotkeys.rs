//! Global hotkey parsing, panic-stop helpers and double-Esc tracking.
//!
//! Phase 1 registers global shortcuts through Tauri's global-shortcut plugin
//! and a raw-input listener for takeover detection; the kill switch runs on
//! its own task so it works even while the agent loop is busy.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hotkey {
    pub modifiers: Vec<String>,
    pub key: String,
}

/// Parse combos like `"Ctrl+Shift+Space"` (case-insensitive).
pub fn parse_hotkey(combo: &str) -> Result<Hotkey, String> {
    let parts: Vec<String> = combo
        .split('+')
        .map(|part| part.trim().to_ascii_lowercase())
        .filter(|part| !part.is_empty())
        .collect();
    let Some((key, modifier_parts)) = parts.split_last() else {
        return Err("empty hotkey".to_string());
    };
    let mut modifiers: Vec<String> = Vec::new();
    for part in modifier_parts {
        let normalized = match part.as_str() {
            "ctrl" | "control" => "ctrl",
            "shift" => "shift",
            "alt" | "option" => "alt",
            "meta" | "cmd" | "command" | "super" | "win" => "meta",
            other => return Err(format!("unsupported modifier: {other}")),
        };
        if !modifiers.iter().any(|m| m == normalized) {
            modifiers.push(normalized.to_string());
        }
    }
    Ok(Hotkey {
        modifiers,
        key: key.clone(),
    })
}

/// Detects `Esc Esc` within a time window; a third Esc starts a new pair.
#[derive(Debug, Clone)]
pub struct DoubleEscTracker {
    last_esc_ms: Option<u64>,
    window_ms: u64,
}

impl DoubleEscTracker {
    pub fn new(window_ms: u64) -> Self {
        Self {
            last_esc_ms: None,
            window_ms,
        }
    }

    /// Observe one Esc keypress; returns true when it completes a double-Esc.
    pub fn observe_escape(&mut self, now_ms: u64) -> bool {
        let is_double = self
            .last_esc_ms
            .is_some_and(|prev| now_ms >= prev && now_ms - prev <= self.window_ms);
        self.last_esc_ms = if is_double { None } else { Some(now_ms) };
        is_double
    }

    pub fn reset(&mut self) {
        self.last_esc_ms = None;
    }
}

impl Default for DoubleEscTracker {
    fn default() -> Self {
        Self::new(500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hotkeys() {
        let hk = parse_hotkey("Ctrl+Shift+Space").unwrap();
        assert_eq!(hk.modifiers, vec!["ctrl".to_string(), "shift".to_string()]);
        assert_eq!(hk.key, "space");

        let hk = parse_hotkey("Cmd+Option+esc").unwrap();
        assert_eq!(hk.modifiers, vec!["meta".to_string(), "alt".to_string()]);
        assert_eq!(hk.key, "esc");

        let dedup = parse_hotkey("ctrl+control+a").unwrap();
        assert_eq!(dedup.modifiers, vec!["ctrl".to_string()]);

        assert!(parse_hotkey("").is_err());
        assert!(parse_hotkey("hyper+a").is_err());
    }

    #[test]
    fn double_esc_requires_two_presses_within_window() {
        let mut tracker = DoubleEscTracker::new(500);
        assert!(!tracker.observe_escape(1_000));
        assert!(tracker.observe_escape(1_400));
        // A third press starts a fresh pair.
        assert!(!tracker.observe_escape(1_500));
        assert!(!tracker.observe_escape(2_500));
        assert!(tracker.observe_escape(2_600));
    }

    #[test]
    fn double_esc_resets() {
        let mut tracker = DoubleEscTracker::default();
        assert!(!tracker.observe_escape(100));
        tracker.reset();
        assert!(!tracker.observe_escape(200));
    }
}
