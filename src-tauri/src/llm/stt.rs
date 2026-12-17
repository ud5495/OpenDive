//! Speech-to-text selection and native-audio fallback decisions.

use crate::llm::LlmError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SttProvider {
    Local,
    WhisperApi,
}

impl SttProvider {
    pub fn from_name(name: &str) -> Result<Self, LlmError> {
        match name {
            "local" => Ok(SttProvider::Local),
            "whisper_api" => Ok(SttProvider::WhisperApi),
            other => Err(LlmError::Unsupported(format!("stt provider: {other}"))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            SttProvider::Local => "local",
            SttProvider::WhisperApi => "whisper_api",
        }
    }
}

/// Decide whether audio should go to the model natively or through STT.
///
/// `audio_mode` is `auto` | `native` | `stt`. Native streaming is used only
/// when the selected model advertises `native_audio`; otherwise transcripts
/// are produced by STT. `native` therefore falls back to STT rather than
/// failing when the capability is absent.
pub fn use_native_audio(audio_mode: &str, has_native_audio: bool) -> bool {
    match audio_mode {
        "stt" => false,
        "auto" | "native" => has_native_audio,
        _ => has_native_audio,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_names_parse() {
        assert_eq!(SttProvider::from_name("local").unwrap(), SttProvider::Local);
        assert_eq!(
            SttProvider::from_name("whisper_api").unwrap(),
            SttProvider::WhisperApi
        );
        assert!(SttProvider::from_name("other").is_err());
        assert_eq!(SttProvider::Local.as_str(), "local");
    }

    #[test]
    fn native_audio_is_capability_aware() {
        assert!(use_native_audio("auto", true));
        assert!(!use_native_audio("auto", false));
        assert!(!use_native_audio("stt", true));
        assert!(!use_native_audio("native", false));
        assert!(use_native_audio("native", true));
    }
}
