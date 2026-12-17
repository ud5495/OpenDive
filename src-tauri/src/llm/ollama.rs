//! Local Ollama adapter (Phase 1: `/api/chat` with images + tools).

use crate::llm::base::Capability;
use crate::llm::{LlmError, ModelAdapter, TurnSession};

pub struct OllamaAdapter;

impl OllamaAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for OllamaAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelAdapter for OllamaAdapter {
    fn name(&self) -> &'static str {
        "ollama"
    }

    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::Vision, Capability::Tools]
    }

    fn open_turn(&self, _model: &str) -> Result<Box<dyn TurnSession>, LlmError> {
        Err(LlmError::NotImplemented("ollama"))
    }
}
