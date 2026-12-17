//! OpenAI adapter (Phase 1: Chat Completions / Responses, SSE streaming).

use crate::llm::base::Capability;
use crate::llm::{LlmError, ModelAdapter, TurnSession};

pub struct OpenAiAdapter;

impl OpenAiAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for OpenAiAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelAdapter for OpenAiAdapter {
    fn name(&self) -> &'static str {
        "openai"
    }

    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::Vision, Capability::Tools, Capability::Streaming]
    }

    fn open_turn(&self, _model: &str) -> Result<Box<dyn TurnSession>, LlmError> {
        Err(LlmError::NotImplemented("openai"))
    }
}
