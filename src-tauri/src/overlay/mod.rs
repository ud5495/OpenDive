//! Overlay annotation primitives and window specifications.

pub mod window;

use serde::{Deserialize, Serialize};

/// Drawing operations rendered by `src/components/Overlay.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum DrawOp {
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    Circle {
        cx: f64,
        cy: f64,
        r: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    Arrow {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    Text {
        x: f64,
        y: f64,
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    Path {
        points: Vec<[f64; 2]>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    Clear,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_ops_serialize_to_frontend_shape() {
        let rect = DrawOp::Rect {
            x: 10.0,
            y: 20.0,
            w: 100.0,
            h: 40.0,
            color: None,
        };
        let json = serde_json::to_value(&rect).unwrap();
        assert_eq!(json["kind"], "rect");
        assert_eq!(json["w"], 100.0);
        assert!(json.get("color").is_none());

        let clear = serde_json::to_value(DrawOp::Clear).unwrap();
        assert_eq!(clear["kind"], "clear");

        let path = DrawOp::Path {
            points: vec![[1.0, 2.0], [3.0, 4.0]],
            color: Some("#22d3ee".to_string()),
        };
        let json = serde_json::to_value(&path).unwrap();
        assert_eq!(json["points"][1][0], 3.0);
        assert_eq!(json["color"], "#22d3ee");
    }
}
