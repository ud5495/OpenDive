//! Anthropic adapter (Phase 1: Messages API, SSE streaming, tool use).

use crate::llm::base::Capability;
use crate::llm::{LlmError, ModelAdapter, TurnSession};

pub struct AnthropicAdapter;

impl AnthropicAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for AnthropicAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelAdapter for AnthropicAdapter {
    fn name(&self) -> &'static str {
        "anthropic"
    }

    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::Vision, Capability::Tools, Capability::Streaming]
    }

    fn open_turn(&self, _model: &str) -> Result<Box<dyn TurnSession>, LlmError> {
        Err(LlmError::NotImplemented("anthropic"))
    }
}
