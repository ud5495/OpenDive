//! Screen and audio capture scaffolding.
//!
//! Frames and audio live in memory only; nothing is written to disk. The
//! native capture backend (`xcap` / CoreGraphics / PipeWire) lands in Phase 1.

pub mod audio;
pub mod encode;
pub mod screen;
pub mod stream;

use std::sync::Arc;

/// A raw RGBA8 frame in canonical monitor space.
///
/// `data` is row-major RGBA, `width * height * 4` bytes. `ts` is milliseconds
/// since the Unix epoch; `monitor` identifies the canonical monitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawFrame {
    pub data: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
    pub ts: u64,
    pub monitor: u32,
}

/// A downscaled JPEG frame ready to send to a model or broadcast to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedFrame {
    pub jpeg: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
    pub ts: u64,
    pub monitor: u32,
}
