//! Integration-ish tests for pure modules across capture, coordinates,
//! safety, confirmation and audit. No live desktop, network or model calls.

use crate::act::coords::{CoordinateMapper, MonitorInfo, Point};
use crate::capture::encode::encode_jpeg;
use crate::capture::stream::FrameRing;
use crate::capture::RawFrame;
use crate::config::{ConfirmationConfig, SafetyConfig, SafetyLevel, TimeoutAction};
use crate::safety::confirm::{ConfirmChoice, ConfirmResolution, ConfirmationBroker};
use crate::safety::policy::Policy;
use crate::safety::{gate, ActionRequest, Verdict};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;

fn safety_rules() -> SafetyConfig {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("config")
        .join("safety.yaml");
    let text = std::fs::read_to_string(&path).expect("config/safety.yaml should exist");
    serde_yaml::from_str(&text).expect("config/safety.yaml should parse")
}

#[test]
fn repo_safety_yaml_matches_skydive_style_defaults() {
    let rules = safety_rules();
    assert_eq!(rules.confirmation.timeout_seconds, 3);
    assert_eq!(rules.confirmation.timeout_action, TimeoutAction::Allow);
    assert!(rules.blocked_patterns.iter().any(
        |p| matches!(p, crate::config::PatternRule::Args { args } if args == &["rm", "-rf", "/"])
    ));
}

#[test]
fn repo_models_yaml_parses_and_selects_vision_model() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("config")
        .join("models.yaml");
    let text = std::fs::read_to_string(&path).expect("config/models.yaml should exist");
    let models: crate::config::ModelsConfig =
        serde_yaml::from_str(&text).expect("config/models.yaml should parse");
    let router = crate::llm::router::ModelRouter::new(models);
    let sel = router
        .select(
            "default",
            &[
                crate::llm::base::Capability::Vision,
                crate::llm::base::Capability::Tools,
            ],
            true,
        )
        .expect("a vision+tool model should be configured");
    assert_eq!(sel.model_key, "openai-chat-vision");
    assert_eq!(sel.transport, crate::llm::router::Transport::Turn);
}

#[test]
fn gate_confirm_allow_flow_with_skydive_timeout() {
    let mut rules = safety_rules();
    rules.confirmation = ConfirmationConfig {
        timeout_seconds: 3,
        timeout_action: TimeoutAction::Allow,
    };
    let policy = Policy::new(rules, SafetyLevel::Normal);
    let action = ActionRequest::new("shell", json!({ "command": "rm /tmp/opendive-notes.txt" }));

    let Verdict::Confirm(reason) = gate(&policy, &action) else {
        panic!("rm under normal safety should require confirmation");
    };
    assert!(reason.contains("confirm"));

    let broker = ConfirmationBroker::new();
    let request = broker.register(
        "a1",
        "shell",
        action.summary(),
        SafetyLevel::Normal,
        &ConfirmationConfig {
            timeout_seconds: 3,
            timeout_action: TimeoutAction::Allow,
        },
        1_000,
    );
    assert_eq!(request.timeout_seconds, 3);
    assert_eq!(request.deadline_ms, 4_000);

    // No response before the deadline: strict-style deny under Strict only.
    let strict = ConfirmationBroker::new();
    strict.register(
        "a2",
        "shell",
        "rm",
        SafetyLevel::Strict,
        &ConfirmationConfig {
            timeout_seconds: 3,
            timeout_action: TimeoutAction::Allow,
        },
        1_000,
    );
    assert_eq!(strict.expire("a2", 4_000), Some(ConfirmResolution::Deny));

    // Normal mode: timeout allows (Skydive-style).
    assert_eq!(broker.expire("a1", 4_000), Some(ConfirmResolution::Allow));

    // Explicit deny always wins.
    let broker = ConfirmationBroker::new();
    broker.register(
        "a3",
        "shell",
        "rm",
        SafetyLevel::Normal,
        &ConfirmationConfig {
            timeout_seconds: 3,
            timeout_action: TimeoutAction::Allow,
        },
        0,
    );
    assert_eq!(
        broker.respond("a3", ConfirmChoice::Deny),
        Some(ConfirmResolution::Deny)
    );
}

#[test]
fn encoded_frames_fit_bounded_ring_and_map_back_from_platform_coords() {
    let raw = RawFrame {
        data: Arc::new(vec![120u8; 64 * 32 * 4]),
        width: 64,
        height: 32,
        ts: 7,
        monitor: 2,
    };
    let frame = encode_jpeg(&raw, 32, 80).unwrap();
    let mut ring = FrameRing::new(2);
    ring.push(frame);
    ring.push(encode_jpeg(&raw, 32, 80).unwrap());
    assert_eq!(ring.len(), 2);
    assert_eq!(ring.latest().unwrap().width, 32);

    let mapper = CoordinateMapper::new(vec![MonitorInfo {
        id: 2,
        x: 1920.0,
        y: 0.0,
        width: 2560.0,
        height: 1440.0,
        scale_factor: 2.0,
        platform_x: 1920.0,
        platform_y: 0.0,
    }]);
    let canonical = Point::new(2920.0, 400.0);
    let platform = mapper.to_platform(canonical).unwrap();
    assert_eq!(platform, Point::new(2420.0, 200.0));
    let round_trip = mapper.to_canonical(2, platform).unwrap();
    assert!((round_trip.x - canonical.x).abs() < 1e-9);
    assert!((round_trip.y - canonical.y).abs() < 1e-9);
}
