//! Clipboard read/write trait and placeholder backend.
//!
//! Phase 1 uses the platform clipboard (arboard or native APIs); the paste
//! fallback for Unicode typing saves, replaces, pastes and restores it.

pub trait Clipboard: Send {
    fn read(&mut self) -> Result<String, String>;
    fn write(&mut self, text: &str) -> Result<(), String>;
}

/// Placeholder until the native clipboard backend is wired.
pub struct UnavailableClipboard;

const NOT_IMPLEMENTED: &str = "clipboard backend lands in Phase 1";

impl Clipboard for UnavailableClipboard {
    fn read(&mut self) -> Result<String, String> {
        Err(NOT_IMPLEMENTED.to_string())
    }

    fn write(&mut self, _text: &str) -> Result<(), String> {
        Err(NOT_IMPLEMENTED.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_reports_unavailable() {
        let mut clip = UnavailableClipboard;
        assert!(clip.read().is_err());
        assert!(clip.write("hello").is_err());
    }
}
