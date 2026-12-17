//! Input injection trait, key-combo parsing and animation timing.
//!
//! All coordinates passed to [`InputSink`] are canonical physical pixels; the
//! production backend converts them through [`crate::act::coords::CoordinateMapper`]
//! before injecting. Phase 1 adds the `enigo` backend, cancellable cursor
//! animation and synthetic-event tagging for takeover detection.

use crate::act::coords::Point;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Named(String),
}

pub trait InputSink: Send {
    fn click(&mut self, p: Point, button: Button, count: u8) -> Result<(), String>;
    fn type_text(&mut self, text: &str) -> Result<(), String>;
    fn key_combo(&mut self, keys: &[Key]) -> Result<(), String>;
    fn scroll(&mut self, p: Point, dy: i32, dx: i32) -> Result<(), String>;
    fn drag(&mut self, from: Point, to: Point, duration_ms: u64) -> Result<(), String>;
    fn cursor_pos(&self) -> Result<Point, String>;
}

/// Cursor animation duration by `agent.mouse_speed`.
pub fn animation_duration_ms(speed: &str) -> u64 {
    match speed {
        "slow" => 250,
        "fast" => 0,
        _ => 100,
    }
}

/// Parse combos like `"ctrl+shift+t"` or `"alt+tab"` into keys.
pub fn parse_combo(combo: &str) -> Result<Vec<Key>, String> {
    let parts: Vec<&str> = combo
        .split('+')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return Err("empty key combo".to_string());
    }
    let mut keys = Vec::with_capacity(parts.len());
    let last = parts.len() - 1;
    for (i, part) in parts.iter().enumerate() {
        let lower = part.to_ascii_lowercase();
        let key = match lower.as_str() {
            "ctrl" | "control" => Key::Named("ctrl".to_string()),
            "shift" => Key::Named("shift".to_string()),
            "alt" | "option" | "opt" => Key::Named("alt".to_string()),
            "meta" | "cmd" | "command" | "super" | "win" => Key::Named("meta".to_string()),
            "enter" | "return" => Key::Named("enter".to_string()),
            "esc" | "escape" => Key::Named("esc".to_string()),
            "space" | "tab" | "backspace" | "delete" | "up" | "down" | "left" | "right"
            | "home" | "end" | "pageup" | "pagedown" => Key::Named(lower.clone()),
            _ if i < last => return Err(format!("unsupported modifier: {part}")),
            _ if lower.chars().count() == 1 => Key::Char(lower.chars().next().unwrap_or_default()),
            _ => Key::Named(lower),
        };
        keys.push(key);
    }
    Ok(keys)
}

const NOT_IMPLEMENTED: &str = "native input injection lands in Phase 1 (enigo)";

/// Placeholder sink used until the `enigo` backend is wired.
pub struct NullInputSink {
    cursor: Point,
}

impl NullInputSink {
    pub fn new() -> Self {
        Self {
            cursor: Point::new(0.0, 0.0),
        }
    }
}

impl Default for NullInputSink {
    fn default() -> Self {
        Self::new()
    }
}

impl InputSink for NullInputSink {
    fn click(&mut self, _p: Point, _button: Button, _count: u8) -> Result<(), String> {
        Err(NOT_IMPLEMENTED.to_string())
    }

    fn type_text(&mut self, _text: &str) -> Result<(), String> {
        Err(NOT_IMPLEMENTED.to_string())
    }

    fn key_combo(&mut self, _keys: &[Key]) -> Result<(), String> {
        Err(NOT_IMPLEMENTED.to_string())
    }

    fn scroll(&mut self, _p: Point, _dy: i32, _dx: i32) -> Result<(), String> {
        Err(NOT_IMPLEMENTED.to_string())
    }

    fn drag(&mut self, _from: Point, _to: Point, _duration_ms: u64) -> Result<(), String> {
        Err(NOT_IMPLEMENTED.to_string())
    }

    fn cursor_pos(&self) -> Result<Point, String> {
        Ok(self.cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_duration_matches_speed() {
        assert_eq!(animation_duration_ms("slow"), 250);
        assert_eq!(animation_duration_ms("normal"), 100);
        assert_eq!(animation_duration_ms("fast"), 0);
        assert_eq!(animation_duration_ms("unknown"), 100);
    }

    #[test]
    fn parses_combos() {
        assert_eq!(
            parse_combo("ctrl+shift+t").unwrap(),
            vec![
                Key::Named("ctrl".to_string()),
                Key::Named("shift".to_string()),
                Key::Char('t')
            ]
        );
        assert_eq!(
            parse_combo("Alt+Tab").unwrap(),
            vec![Key::Named("alt".to_string()), Key::Named("tab".to_string())]
        );
        assert_eq!(
            parse_combo("Enter").unwrap(),
            vec![Key::Named("enter".to_string())]
        );
        assert!(parse_combo("").is_err());
        assert!(parse_combo("hyper+a").is_err());
    }

    #[test]
    fn null_sink_reports_unimplemented() {
        let mut sink = NullInputSink::new();
        assert!(sink.click(Point::new(1.0, 2.0), Button::Left, 1).is_err());
        assert_eq!(sink.cursor_pos().unwrap(), Point::new(0.0, 0.0));
    }
}
