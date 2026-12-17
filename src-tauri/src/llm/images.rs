//! Provider image limits and encoding helpers.

use crate::capture::encode::{estimate_image_tokens, target_dimensions};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageLimits {
    pub max_dimension: u32,
    pub max_bytes: usize,
}

/// Conservative per-provider limits. Adapters can tighten these when a
/// provider publishes specific tile/byte rules.
pub fn limits_for(provider: &str) -> ImageLimits {
    match provider {
        "openai" => ImageLimits {
            max_dimension: 2048,
            max_bytes: 20 * 1024 * 1024,
        },
        "anthropic" => ImageLimits {
            max_dimension: 1568,
            max_bytes: 5 * 1024 * 1024,
        },
        "google" => ImageLimits {
            max_dimension: 2048,
            max_bytes: 20 * 1024 * 1024,
        },
        "ollama" => ImageLimits {
            max_dimension: 1280,
            max_bytes: 10 * 1024 * 1024,
        },
        _ => ImageLimits {
            max_dimension: 1280,
            max_bytes: 5 * 1024 * 1024,
        },
    }
}

/// Target dimensions for a frame sent to `provider` (never upscales).
pub fn prepare_dimensions(provider: &str, width: u32, height: u32) -> (u32, u32) {
    target_dimensions(width, height, limits_for(provider).max_dimension)
}

/// True if an already-encoded image satisfies the provider's limits.
pub fn fits(provider: &str, width: u32, height: u32, byte_len: usize) -> bool {
    let limits = limits_for(provider);
    width.max(height) <= limits.max_dimension && byte_len <= limits.max_bytes
}

pub fn estimate_tokens(width: u32, height: u32) -> u32 {
    estimate_image_tokens(width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_limits_are_applied() {
        assert_eq!(prepare_dimensions("anthropic", 3024, 1964), (1568, 1018));
        assert_eq!(prepare_dimensions("openai", 1920, 1080), (1920, 1080));
        assert_eq!(limits_for("ollama").max_dimension, 1280);
    }

    #[test]
    fn fits_checks_dimensions_and_bytes() {
        assert!(fits("openai", 1920, 1080, 400_000));
        assert!(!fits("ollama", 1920, 1080, 400_000));
        assert!(!fits("openai", 1000, 1000, 30 * 1024 * 1024));
    }
}
