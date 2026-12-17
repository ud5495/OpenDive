import type { Settings } from "../types";

export const DEFAULT_SETTINGS: Settings = {
  capture: {
    fps: 10,
    ring_frames: 10,
    max_image_dimension: 1280,
    jpeg_quality: 80,
    monitor: "active",
    include_cursor: true,
  },
  agent: {
    max_steps: 50,
    actions_per_plan: 1,
    eager_execution: false,
    history_actions: 20,
    session_budget_usd: 2,
    mouse_speed: "normal",
    safety_level: "normal",
    confirmation: {
      timeout_seconds: 3,
      timeout_action: "allow",
    },
  },
  voice: {
    enabled: true,
    mode: "push_to_talk",
    language: "en",
    audio_mode: "auto",
    stt_provider: "local",
  },
  model_profile: "default",
  overlay: {
    enabled: true,
    exclude_from_capture: true,
  },
  hotkeys: {
    toggle_session: "Ctrl+Shift+Space",
    panic_stop: "Ctrl+Shift+Escape",
    toggle_overlay: "Ctrl+Shift+O",
    double_esc_stop: true,
  },
  browser: {
    mode: "persistent_profile",
    profile_dir: "~/.opendive/browser-profile",
  },
};
