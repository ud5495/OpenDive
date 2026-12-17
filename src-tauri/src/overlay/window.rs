//! Per-monitor overlay window specifications.
//!
//! The overlay is click-through and excluded from screen capture where the
//! platform supports it (Windows `WDA_EXCLUDEFROMCAPTURE`, macOS
//! `NSWindow.sharingType = .none`, X11 best effort). Creating the transparent
//! always-on-top windows lands in Phase 3.

use crate::act::coords::MonitorInfo;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OverlayWindow {
    pub monitor_id: u32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub click_through: bool,
    pub exclude_from_capture: bool,
}

/// One overlay spec per monitor, aligned to canonical physical pixels.
pub fn specs_for_monitors(
    monitors: &[MonitorInfo],
    exclude_from_capture: bool,
) -> Vec<OverlayWindow> {
    monitors
        .iter()
        .map(|m| OverlayWindow {
            monitor_id: m.id,
            x: m.x,
            y: m.y,
            width: m.width,
            height: m.height,
            click_through: true,
            exclude_from_capture,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_one_click_through_spec_per_monitor() {
        let monitors = vec![
            MonitorInfo {
                id: 1,
                x: 0.0,
                y: 0.0,
                width: 1920.0,
                height: 1080.0,
                scale_factor: 1.0,
                platform_x: 0.0,
                platform_y: 0.0,
            },
            MonitorInfo {
                id: 2,
                x: 1920.0,
                y: 0.0,
                width: 2560.0,
                height: 1440.0,
                scale_factor: 1.5,
                platform_x: 1920.0,
                platform_y: 0.0,
            },
        ];
        let specs = specs_for_monitors(&monitors, true);
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[1].monitor_id, 2);
        assert_eq!(specs[1].width, 2560.0);
        assert!(specs
            .iter()
            .all(|s| s.click_through && s.exclude_from_capture));
    }
}
