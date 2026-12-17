//! Downscale, JPEG encoding and token estimation for captured frames.

use crate::capture::{EncodedFrame, RawFrame};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ExtendedColorType, ImageEncoder, RgbaImage};
use std::sync::Arc;

#[derive(Debug, thiserror::Error)]
pub enum EncodeError {
    #[error("invalid frame: expected {expected} RGBA bytes, got {actual}")]
    InvalidFrame { expected: usize, actual: usize },
    #[error("image encoding failed: {0}")]
    Image(String),
}

/// Longest-edge bound preserving aspect ratio. Never upscales.
pub fn target_dimensions(width: u32, height: u32, max_dim: u32) -> (u32, u32) {
    if width == 0 || height == 0 || max_dim == 0 || width.max(height) <= max_dim {
        return (width, height);
    }
    let max_dim_f = max_dim as f64;
    if width >= height {
        let h = ((height as f64) * max_dim_f / (width as f64)).round() as u32;
        (max_dim, h.max(1))
    } else {
        let w = ((width as f64) * max_dim_f / (height as f64)).round() as u32;
        (w.max(1), max_dim)
    }
}

/// Rough provider-agnostic image token estimate (512px tiles at ~170 tokens).
pub fn estimate_image_tokens(width: u32, height: u32) -> u32 {
    if width == 0 || height == 0 {
        return 0;
    }
    width.div_ceil(512) * height.div_ceil(512) * 170
}

/// Downscale (if needed) and JPEG-encode an RGBA frame.
pub fn encode_jpeg(raw: &RawFrame, max_dim: u32, quality: u8) -> Result<EncodedFrame, EncodeError> {
    let expected = raw.width as usize * raw.height as usize * 4;
    if raw.width == 0 || raw.height == 0 || raw.data.len() != expected {
        return Err(EncodeError::InvalidFrame {
            expected,
            actual: raw.data.len(),
        });
    }

    let rgba = RgbaImage::from_raw(raw.width, raw.height, raw.data.as_ref().clone()).ok_or(
        EncodeError::InvalidFrame {
            expected,
            actual: raw.data.len(),
        },
    )?;
    let (target_w, target_h) = target_dimensions(raw.width, raw.height, max_dim);
    let rgb = image::DynamicImage::ImageRgba8(rgba).to_rgb8();
    let rgb = if (target_w, target_h) != (raw.width, raw.height) {
        image::imageops::resize(&rgb, target_w, target_h, FilterType::Triangle)
    } else {
        rgb
    };

    let mut jpeg = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut jpeg, quality.clamp(1, 100));
    encoder
        .write_image(rgb.as_raw(), target_w, target_h, ExtendedColorType::Rgb8)
        .map_err(|e| EncodeError::Image(e.to_string()))?;

    Ok(EncodedFrame {
        jpeg: Arc::new(jpeg),
        width: target_w,
        height: target_h,
        ts: raw.ts,
        monitor: raw.monitor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_dimensions_preserves_aspect_and_never_upscales() {
        assert_eq!(target_dimensions(1920, 1080, 1280), (1280, 720));
        assert_eq!(target_dimensions(1080, 1920, 1280), (720, 1280));
        assert_eq!(target_dimensions(800, 600, 1280), (800, 600));
        assert_eq!(target_dimensions(3840, 100, 1280), (1280, 33));
        assert_eq!(target_dimensions(0, 100, 1280), (0, 100));
    }

    #[test]
    fn estimates_image_tokens_in_tiles() {
        assert_eq!(estimate_image_tokens(0, 0), 0);
        assert_eq!(estimate_image_tokens(512, 512), 170);
        assert_eq!(estimate_image_tokens(1280, 720), 1020);
    }

    fn solid_rgba(width: u32, height: u32) -> RawFrame {
        let mut data = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..width * height {
            data.extend_from_slice(&[10, 20, 30, 255]);
        }
        RawFrame {
            data: Arc::new(data),
            width,
            height,
            ts: 42,
            monitor: 1,
        }
    }

    #[test]
    fn encodes_jpeg_and_downscales() {
        let raw = solid_rgba(64, 32);
        let encoded = encode_jpeg(&raw, 32, 80).unwrap();
        assert_eq!((encoded.width, encoded.height), (32, 16));
        assert_eq!(encoded.ts, 42);
        assert_eq!(encoded.monitor, 1);
        assert!(encoded.jpeg.starts_with(&[0xFF, 0xD8]));
        assert!(encoded.jpeg.ends_with(&[0xFF, 0xD9]));
    }

    #[test]
    fn rejects_bad_frame_data() {
        let raw = RawFrame {
            data: Arc::new(vec![0; 3]),
            width: 2,
            height: 2,
            ts: 0,
            monitor: 0,
        };
        assert!(matches!(
            encode_jpeg(&raw, 1280, 80),
            Err(EncodeError::InvalidFrame { .. })
        ));
    }
}
