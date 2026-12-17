//! Configuration loading and saving.
//!
//! Repo defaults live in `config/models.yaml` and `config/safety.yaml`.
//! User overrides live in `~/.opendive/config.yaml`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelSpec {
    pub adapter: String,
    #[serde(default)]
    pub provider_model: String,
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default = "default_transport")]
    pub transport: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub latency_tier: Option<String>,
}

fn default_transport() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Pricing {
    #[serde(default)]
    pub input: f64,
    #[serde(default)]
    pub output: f64,
    #[serde(default)]
    pub image: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelsConfig {
    #[serde(default)]
    pub default_profile: String,
    #[serde(default)]
    pub profiles: HashMap<String, Profile>,
    #[serde(default)]
    pub models: HashMap<String, ModelSpec>,
    #[serde(default)]
    pub fallback_chain: Vec<String>,
    #[serde(default)]
    pub pricing: HashMap<String, Pricing>,
}

impl Default for ModelsConfig {
    fn default() -> Self {
        Self {
            default_profile: "default".to_string(),
            profiles: HashMap::new(),
            models: HashMap::new(),
            fallback_chain: Vec::new(),
            pricing: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum PatternRule {
    Args { args: Vec<String> },
    Regex { regex: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConfirmActions {
    #[serde(default)]
    pub shell: Vec<String>,
    #[serde(default)]
    pub browser: Vec<String>,
    #[serde(default)]
    pub file: Vec<String>,
    #[serde(default)]
    pub app: Vec<String>,
    #[serde(default, rename = "type")]
    pub typing: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    #[serde(default = "default_actions_per_minute")]
    pub actions_per_minute: u32,
    #[serde(default = "default_shell_per_minute")]
    pub max_shell_commands_per_minute: u32,
}

fn default_actions_per_minute() -> u32 {
    120
}

fn default_shell_per_minute() -> u32 {
    30
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            actions_per_minute: default_actions_per_minute(),
            max_shell_commands_per_minute: default_shell_per_minute(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeoutAction {
    #[default]
    Allow,
    Deny,
}

impl TimeoutAction {
    pub fn as_str(self) -> &'static str {
        match self {
            TimeoutAction::Allow => "allow",
            TimeoutAction::Deny => "deny",
        }
    }
}

fn default_timeout_seconds() -> u64 {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmationConfig {
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u64,
    #[serde(default)]
    pub timeout_action: TimeoutAction,
}

impl Default for ConfirmationConfig {
    fn default() -> Self {
        Self {
            timeout_seconds: default_timeout_seconds(),
            timeout_action: TimeoutAction::Allow,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SafetyConfig {
    #[serde(default)]
    pub blocked_patterns: Vec<PatternRule>,
    #[serde(default)]
    pub confirm_actions: ConfirmActions,
    #[serde(default)]
    pub rate_limit: RateLimitConfig,
    #[serde(default)]
    pub confirmation: ConfirmationConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SafetyLevel {
    Strict,
    #[default]
    Normal,
    Permissive,
}

impl SafetyLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            SafetyLevel::Strict => "strict",
            SafetyLevel::Normal => "normal",
            SafetyLevel::Permissive => "permissive",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureConfig {
    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default = "default_ring_frames")]
    pub ring_frames: u32,
    #[serde(default = "default_max_dim")]
    pub max_image_dimension: u32,
    #[serde(default = "default_jpeg_quality")]
    pub jpeg_quality: u8,
    #[serde(default = "default_monitor")]
    pub monitor: serde_json::Value,
    #[serde(default = "default_true")]
    pub include_cursor: bool,
}

fn default_fps() -> u32 {
    10
}
fn default_ring_frames() -> u32 {
    10
}
fn default_max_dim() -> u32 {
    1280
}
fn default_jpeg_quality() -> u8 {
    80
}
fn default_monitor() -> serde_json::Value {
    serde_json::Value::String("active".to_string())
}
fn default_true() -> bool {
    true
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            fps: default_fps(),
            ring_frames: default_ring_frames(),
            max_image_dimension: default_max_dim(),
            jpeg_quality: default_jpeg_quality(),
            monitor: default_monitor(),
            include_cursor: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    #[serde(default = "default_max_steps")]
    pub max_steps: u32,
    #[serde(default = "default_actions_per_plan")]
    pub actions_per_plan: u32,
    #[serde(default)]
    pub eager_execution: bool,
    #[serde(default = "default_history_actions")]
    pub history_actions: u32,
    #[serde(default = "default_budget")]
    pub session_budget_usd: f64,
    #[serde(default = "default_mouse_speed")]
    pub mouse_speed: String,
    #[serde(default)]
    pub safety_level: SafetyLevel,
    #[serde(default)]
    pub confirmation: ConfirmationConfig,
}

fn default_max_steps() -> u32 {
    50
}
fn default_actions_per_plan() -> u32 {
    1
}
fn default_history_actions() -> u32 {
    20
}
fn default_budget() -> f64 {
    2.0
}
fn default_mouse_speed() -> String {
    "normal".to_string()
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_steps: default_max_steps(),
            actions_per_plan: default_actions_per_plan(),
            eager_execution: false,
            history_actions: default_history_actions(),
            session_budget_usd: default_budget(),
            mouse_speed: default_mouse_speed(),
            safety_level: SafetyLevel::Normal,
            confirmation: ConfirmationConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_voice_mode")]
    pub mode: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_audio_mode")]
    pub audio_mode: String,
    #[serde(default = "default_stt_provider")]
    pub stt_provider: String,
}

fn default_voice_mode() -> String {
    "push_to_talk".to_string()
}
fn default_language() -> String {
    "en".to_string()
}
fn default_audio_mode() -> String {
    "auto".to_string()
}
fn default_stt_provider() -> String {
    "local".to_string()
}

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: default_voice_mode(),
            language: default_language(),
            audio_mode: default_audio_mode(),
            stt_provider: default_stt_provider(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub exclude_from_capture: bool,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            exclude_from_capture: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    #[serde(default = "default_toggle_hotkey")]
    pub toggle_session: String,
    #[serde(default = "default_panic_hotkey")]
    pub panic_stop: String,
    #[serde(default = "default_overlay_hotkey")]
    pub toggle_overlay: String,
    #[serde(default = "default_true")]
    pub double_esc_stop: bool,
}

fn default_toggle_hotkey() -> String {
    "Ctrl+Shift+Space".to_string()
}
fn default_panic_hotkey() -> String {
    "Ctrl+Shift+Escape".to_string()
}
fn default_overlay_hotkey() -> String {
    "Ctrl+Shift+O".to_string()
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            toggle_session: default_toggle_hotkey(),
            panic_stop: default_panic_hotkey(),
            toggle_overlay: default_overlay_hotkey(),
            double_esc_stop: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserConfig {
    #[serde(default = "default_browser_mode")]
    pub mode: String,
    #[serde(default = "default_browser_profile")]
    pub profile_dir: String,
}

fn default_browser_mode() -> String {
    "persistent_profile".to_string()
}
fn default_browser_profile() -> String {
    "~/.opendive/browser-profile".to_string()
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            mode: default_browser_mode(),
            profile_dir: default_browser_profile(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    #[serde(default)]
    pub capture: CaptureConfig,
    #[serde(default)]
    pub agent: AgentConfig,
    #[serde(default)]
    pub voice: VoiceConfig,
    #[serde(default = "default_profile_name")]
    pub model_profile: String,
    #[serde(default)]
    pub overlay: OverlayConfig,
    #[serde(default)]
    pub hotkeys: HotkeyConfig,
    #[serde(default)]
    pub browser: BrowserConfig,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            capture: CaptureConfig::default(),
            agent: AgentConfig::default(),
            voice: VoiceConfig::default(),
            model_profile: default_profile_name(),
            overlay: OverlayConfig::default(),
            hotkeys: HotkeyConfig::default(),
            browser: BrowserConfig::default(),
        }
    }
}

fn default_profile_name() -> String {
    "default".to_string()
}

pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("OPENDIVE_CONFIG_DIR") {
        return PathBuf::from(dir);
    }
    for candidate in ["config", "../config"] {
        let path = PathBuf::from(candidate);
        if path.is_dir() {
            return path;
        }
    }
    PathBuf::from("config")
}

pub fn load_models() -> Result<ModelsConfig, String> {
    let path = config_dir().join("models.yaml");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    serde_yaml::from_str(&text).map_err(|e| format!("invalid {}: {e}", path.display()))
}

pub fn load_safety() -> Result<SafetyConfig, String> {
    let path = config_dir().join("safety.yaml");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    serde_yaml::from_str(&text).map_err(|e| format!("invalid {}: {e}", path.display()))
}

pub fn opendive_home() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".opendive")
}

pub fn user_config_path() -> PathBuf {
    opendive_home().join("config.yaml")
}

pub fn load_user_config() -> UserConfig {
    load_user_config_from(&user_config_path())
}

pub fn load_user_config_from(path: &Path) -> UserConfig {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_yaml::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_user_config(config: &UserConfig) -> Result<(), String> {
    save_user_config_to(config, &user_config_path())
}

pub fn save_user_config_to(config: &UserConfig, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
    }
    let text = serde_yaml::to_string(config).map_err(|e| format!("failed to serialize: {e}"))?;
    std::fs::write(path, text).map_err(|e| format!("failed to write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_user_config_matches_skydive_style_confirmation() {
        let cfg = UserConfig::default();
        assert_eq!(cfg.capture.fps, 10);
        assert_eq!(cfg.agent.safety_level, SafetyLevel::Normal);
        assert_eq!(cfg.agent.confirmation.timeout_seconds, 3);
        assert_eq!(cfg.agent.confirmation.timeout_action, TimeoutAction::Allow);
        assert_eq!(cfg.model_profile, "default");
    }

    #[test]
    fn parses_models_yaml() {
        let yaml = r#"
default_profile: default
profiles:
  default: { model: a }
models:
  a:
    adapter: openai
    provider_model: "${OPENAI_DEFAULT_MODEL}"
    capabilities: [vision, tools, streaming]
fallback_chain: [a]
"#;
        let cfg: ModelsConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(cfg.default_profile, "default");
        assert_eq!(cfg.models["a"].adapter, "openai");
        assert_eq!(cfg.fallback_chain, vec!["a"]);
    }

    #[test]
    fn parses_safety_yaml() {
        let yaml = r#"
blocked_patterns:
  - args: ["rm", "-rf", "/"]
  - regex: "Remove-Item.*-Recurse.*-Force"
confirm_actions:
  shell: ["rm"]
rate_limit:
  actions_per_minute: 120
confirmation:
  timeout_seconds: 3
  timeout_action: allow
"#;
        let cfg: SafetyConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(cfg.blocked_patterns.len(), 2);
        assert_eq!(cfg.confirm_actions.shell, vec!["rm"]);
        assert_eq!(cfg.confirmation.timeout_action, TimeoutAction::Allow);
    }

    #[test]
    fn round_trips_user_config() {
        let dir = std::env::temp_dir().join(format!("opendive-test-{}", std::process::id()));
        let path = dir.join("config.yaml");
        let mut cfg = UserConfig::default();
        cfg.agent.mouse_speed = "slow".to_string();
        save_user_config_to(&cfg, &path).unwrap();
        let loaded = load_user_config_from(&path);
        assert_eq!(loaded.agent.mouse_speed, "slow");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
