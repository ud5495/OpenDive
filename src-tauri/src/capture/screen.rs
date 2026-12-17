//! Screen capture trait and placeholder backend.
//!
//! Phase 1 replaces [`NullScreenSource`] with an `xcap`-backed source and the
//! per-monitor overlay exclusion hooks. The trait is kept small so tests can
//! supply fake sources.

use crate::capture::EncodedFrame;
use tokio::sync::broadcast;

pub trait ScreenSource: Send + Sync {
    fn start(&mut self, fps: u32) -> Result<(), String>;
    fn latest_encoded(&self) -> Option<EncodedFrame>;
    fn subscribe(&self) -> broadcast::Receiver<EncodedFrame>;
    fn stop(&mut self);
}

/// A source that never produces frames. Used until native capture lands.
pub struct NullScreenSource {
    tx: broadcast::Sender<EncodedFrame>,
    running: bool,
    fps: u32,
}

impl NullScreenSource {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(16);
        Self {
            tx,
            running: false,
            fps: 0,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn fps(&self) -> u32 {
        self.fps
    }
}

impl Default for NullScreenSource {
    fn default() -> Self {
        Self::new()
    }
}

impl ScreenSource for NullScreenSource {
    fn start(&mut self, fps: u32) -> Result<(), String> {
        if fps == 0 {
            return Err("fps must be greater than zero".to_string());
        }
        self.running = true;
        self.fps = fps;
        Ok(())
    }

    fn latest_encoded(&self) -> Option<EncodedFrame> {
        None
    }

    fn subscribe(&self) -> broadcast::Receiver<EncodedFrame> {
        self.tx.subscribe()
    }

    fn stop(&mut self) {
        self.running = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_source_tracks_running_state() {
        let mut source = NullScreenSource::new();
        assert!(source.start(0).is_err());
        assert!(!source.is_running());
        source.start(10).unwrap();
        assert!(source.is_running());
        assert_eq!(source.fps(), 10);
        assert!(source.latest_encoded().is_none());
        source.stop();
        assert!(!source.is_running());
    }
}
