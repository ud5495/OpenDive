//! Model adapter traits and shared types.
//!
//! Two transports are supported:
//! - [`TurnSession`]: one request per loop iteration carrying the frame(s),
//!   history and tool schema; the adapter streams internally if it can and
//!   returns fully assembled text/tool calls.
//! - [`RealtimeSession`]: a persistent bidirectional session receiving sampled
//!   frames and audio chunks while actions run.
//!
//! Adapters advertise [`Capability`]s and the router picks a compatible model
//! with capability-aware fallback.

pub mod anthropic;
pub mod base;
pub mod gemini;
pub mod images;
pub mod ollama;
pub mod openai;
pub mod router;
pub mod stt;

use async_trait::async_trait;
use base::{Capability, ImagePart, Message, ToolCall, ToolSpec, Usage};

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("provider request failed: {0}")]
    Provider(String),
    #[error("model does not support {0}")]
    Unsupported(String),
    #[error("missing environment variable {0}")]
    MissingKey(String),
    #[error("adapter not implemented yet: {0}")]
    NotImplemented(&'static str),
    #[error("session budget exceeded")]
    BudgetExceeded,
}

#[derive(Debug, Clone)]
pub struct TurnRequest {
    pub model: String,
    pub system: String,
    pub messages: Vec<Message>,
    pub tools: Vec<ToolSpec>,
    pub max_output_tokens: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct TurnResponse {
    pub text: Option<String>,
    pub tool_calls: Vec<ToolCall>,
    pub usage: Usage,
}

#[async_trait]
pub trait TurnSession: Send {
    async fn plan(&mut self, request: TurnRequest) -> Result<TurnResponse, LlmError>;
}

#[derive(Debug, Clone, PartialEq)]
pub enum RealtimeEvent {
    TextDelta(String),
    ToolCall(ToolCall),
    AudioDelta(Vec<u8>),
    TurnComplete,
}

#[async_trait]
pub trait RealtimeSession: Send {
    async fn send_image(&mut self, image: ImagePart) -> Result<(), LlmError>;
    async fn send_audio(&mut self, pcm16: &[u8]) -> Result<(), LlmError>;
    async fn send_text(&mut self, text: &str) -> Result<(), LlmError>;
    async fn next_event(&mut self) -> Result<RealtimeEvent, LlmError>;
    async fn close(&mut self) -> Result<(), LlmError>;
}

/// A provider adapter. `model` arguments are provider-specific model IDs
/// resolved from `config/models.yaml` (`provider_model`, with env expansion).
pub trait ModelAdapter: Send + Sync {
    fn name(&self) -> &'static str;
    fn capabilities(&self) -> Vec<Capability>;
    fn open_turn(&self, model: &str) -> Result<Box<dyn TurnSession>, LlmError>;
    fn open_realtime(&self, _model: &str) -> Result<Box<dyn RealtimeSession>, LlmError> {
        Err(LlmError::Unsupported("realtime".to_string()))
    }
}

/// Construct an adapter by its `config/models.yaml` `adapter` name.
pub fn adapter_for(adapter: &str) -> Option<Box<dyn ModelAdapter>> {
    match adapter {
        "openai" => Some(Box::new(openai::OpenAiAdapter::new())),
        "anthropic" => Some(Box::new(anthropic::AnthropicAdapter::new())),
        "google" => Some(Box::new(gemini::GeminiAdapter::new())),
        "ollama" => Some(Box::new(ollama::OllamaAdapter::new())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapters_register_with_expected_capabilities() {
        let openai = adapter_for("openai").unwrap();
        assert_eq!(openai.name(), "openai");
        assert!(openai.capabilities().contains(&Capability::Vision));

        let gemini = adapter_for("google").unwrap();
        assert!(gemini.capabilities().contains(&Capability::Realtime));
        assert!(gemini.capabilities().contains(&Capability::NativeAudio));

        let ollama = adapter_for("ollama").unwrap();
        assert!(ollama.capabilities().contains(&Capability::Tools));
        assert!(!ollama.capabilities().contains(&Capability::Realtime));

        assert!(adapter_for("unknown").is_none());
    }

    #[test]
    fn openai_turn_session_opens_and_stubs_report_not_implemented() {
        let openai = adapter_for("openai").unwrap();
        assert!(openai.open_turn("test-model").is_ok());
        assert!(matches!(
            openai.open_turn("   "),
            Err(LlmError::Provider(_))
        ));
        let err = openai.open_realtime("test-model").err().unwrap();
        assert!(matches!(err, LlmError::Unsupported(_)));

        for name in ["anthropic", "google", "ollama"] {
            let adapter = adapter_for(name).unwrap();
            let err = adapter.open_turn("test-model").err().unwrap();
            assert!(matches!(err, LlmError::NotImplemented(_)));
        }
    }
}
