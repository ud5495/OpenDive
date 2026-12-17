//! Microphone capture scaffolding and energy-based voice activity detection.
//!
//! Phase 1 adds `cpal` capture with end-of-speech detection; audio chunks are
//! kept in memory only (never written to disk).

/// Mono 32-bit float PCM chunk.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioChunk {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub ts: u64,
}

pub trait AudioSource: Send {
    fn start(&mut self) -> Result<(), String>;
    fn stop(&mut self);
}

/// Root-mean-square amplitude of a chunk (0.0..=1.0 for normalized samples).
pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt()
}

/// Simple energy gate used as a first-pass VAD (threshold ~0.01–0.05).
pub fn has_voice(samples: &[f32], threshold: f32) -> bool {
    rms(samples) >= threshold
}

/// Placeholder capture backend until `cpal` lands in Phase 1.
pub struct SilentAudioSource {
    running: bool,
}

impl SilentAudioSource {
    pub fn new() -> Self {
        Self { running: false }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Default for SilentAudioSource {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioSource for SilentAudioSource {
    fn start(&mut self) -> Result<(), String> {
        self.running = true;
        Ok(())
    }

    fn stop(&mut self) {
        self.running = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rms_and_voice_gate() {
        assert_eq!(rms(&[]), 0.0);
        let silence = vec![0.0; 64];
        assert!(!has_voice(&silence, 0.02));
        let loud = vec![0.5; 64];
        assert!((rms(&loud) - 0.5).abs() < 1e-6);
        assert!(has_voice(&loud, 0.02));
    }

    #[test]
    fn silent_source_toggles() {
        let mut source = SilentAudioSource::new();
        assert!(!source.is_running());
        source.start().unwrap();
        assert!(source.is_running());
        source.stop();
        assert!(!source.is_running());
    }
}
