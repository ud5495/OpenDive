//! Coordinate conversion between canonical physical pixels and platform input
//! coordinates.
//!
//! Canonical space: physical pixels in the virtual desktop bounding box,
//! origin at the top-left of the primary monitor. Tools, captures and overlay
//! annotations all speak canonical space; only this module converts to/from
//! platform spaces.
//!
//! Per-monitor model:
//! - `x, y, width, height`: canonical physical-pixel rectangle.
//! - `scale_factor`: canonical pixels per platform coordinate unit (e.g., 2.0
//!   on a Retina display where platform coordinates are points; 1.0 on Windows
//!   where platform coordinates are physical pixels).
//! - `platform_x, platform_y`: origin of the monitor in platform coordinates.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonitorInfo {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
    pub platform_x: f64,
    pub platform_y: f64,
}

impl MonitorInfo {
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.x < self.x + self.width && p.y >= self.y && p.y < self.y + self.height
    }
}

#[derive(Debug, Clone)]
pub struct CoordinateMapper {
    monitors: Vec<MonitorInfo>,
}

impl CoordinateMapper {
    pub fn new(monitors: Vec<MonitorInfo>) -> Self {
        Self { monitors }
    }

    pub fn monitors(&self) -> &[MonitorInfo] {
        &self.monitors
    }

    pub fn monitor_at(&self, p: Point) -> Option<&MonitorInfo> {
        self.monitors.iter().find(|m| m.contains(p))
    }

    pub fn monitor_by_id(&self, id: u32) -> Option<&MonitorInfo> {
        self.monitors.iter().find(|m| m.id == id)
    }

    /// Convert a canonical physical-pixel point to platform input coordinates.
    pub fn to_platform(&self, p: Point) -> Option<Point> {
        let m = self.monitor_at(p)?;
        let scale = if m.scale_factor > 0.0 {
            m.scale_factor
        } else {
            1.0
        };
        Some(Point {
            x: m.platform_x + (p.x - m.x) / scale,
            y: m.platform_y + (p.y - m.y) / scale,
        })
    }

    /// Convert a platform input coordinate on `monitor_id` back to canonical space.
    pub fn to_canonical(&self, monitor_id: u32, p: Point) -> Option<Point> {
        let m = self.monitor_by_id(monitor_id)?;
        let scale = if m.scale_factor > 0.0 {
            m.scale_factor
        } else {
            1.0
        };
        Some(Point {
            x: m.x + (p.x - m.platform_x) * scale,
            y: m.y + (p.y - m.platform_y) * scale,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: Point, b: Point) {
        assert!((a.x - b.x).abs() < 1e-6, "x: {} vs {}", a.x, b.x);
        assert!((a.y - b.y).abs() < 1e-6, "y: {} vs {}", a.y, b.y);
    }

    #[test]
    fn windows_physical_pixels_identity() {
        let mapper = CoordinateMapper::new(vec![MonitorInfo {
            id: 1,
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
            scale_factor: 1.0,
            platform_x: 0.0,
            platform_y: 0.0,
        }]);
        let p = Point::new(400.0, 300.0);
        approx(mapper.to_platform(p).unwrap(), p);
        approx(mapper.to_canonical(1, p).unwrap(), p);
    }

    #[test]
    fn retina_scales_to_points() {
        let mapper = CoordinateMapper::new(vec![MonitorInfo {
            id: 1,
            x: 0.0,
            y: 0.0,
            width: 3024.0,
            height: 1964.0,
            scale_factor: 2.0,
            platform_x: 0.0,
            platform_y: 0.0,
        }]);
        let platform = mapper.to_platform(Point::new(1000.0, 500.0)).unwrap();
        approx(platform, Point::new(500.0, 250.0));
        approx(
            mapper.to_canonical(1, platform).unwrap(),
            Point::new(1000.0, 500.0),
        );
    }

    #[test]
    fn mixed_dpi_dual_monitor_with_vertical_offset() {
        let mapper = CoordinateMapper::new(vec![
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
                y: -200.0,
                width: 2560.0,
                height: 1440.0,
                scale_factor: 2.0,
                platform_x: 1920.0,
                platform_y: -100.0,
            },
        ]);
        let canonical = Point::new(2920.0, 200.0);
        let platform = mapper.to_platform(canonical).unwrap();
        approx(platform, Point::new(2420.0, 100.0));
        approx(mapper.to_canonical(2, platform).unwrap(), canonical);
    }

    #[test]
    fn point_outside_monitors_is_none() {
        let mapper = CoordinateMapper::new(vec![MonitorInfo {
            id: 1,
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
            scale_factor: 1.0,
            platform_x: 0.0,
            platform_y: 0.0,
        }]);
        assert!(mapper.to_platform(Point::new(200.0, 50.0)).is_none());
        assert!(mapper.to_canonical(99, Point::new(0.0, 0.0)).is_none());
    }
}
