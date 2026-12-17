//! Google Gemini adapter (Phase 1: generateContent streaming and Live API).

use crate::llm::base::Capability;
use crate::llm::{LlmError, ModelAdapter, TurnSession};

pub struct GeminiAdapter;

impl GeminiAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for GeminiAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelAdapter for GeminiAdapter {
    fn name(&self) -> &'static str {
        "google"
    }

    fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability::Vision,
            Capability::Tools,
            Capability::Streaming,
            Capability::Realtime,
            Capability::NativeAudio,
        ]
    }

    fn open_turn(&self, _model: &str) -> Result<Box<dyn TurnSession>, LlmError> {
        Err(LlmError::NotImplemented("google"))
    }
}
