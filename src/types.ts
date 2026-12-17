export type SessionState =
  | "idle"
  | "listening"
  | "planning"
  | "acting"
  | "confirming"
  | "interrupted"
  | "done";

export interface ConfirmationSettings {
  timeout_seconds: number;
  timeout_action: "allow" | "deny";
}

export interface Settings {
  capture: {
    fps: number;
    ring_frames: number;
    max_image_dimension: number;
    jpeg_quality: number;
    monitor: "active" | "all" | number;
    include_cursor: boolean;
  };
  agent: {
    max_steps: number;
    actions_per_plan: number;
    eager_execution: boolean;
    history_actions: number;
    session_budget_usd: number;
    mouse_speed: "slow" | "normal" | "fast";
    safety_level: "strict" | "normal" | "permissive";
    confirmation: ConfirmationSettings;
  };
  voice: {
    enabled: boolean;
    mode: "push_to_talk" | "continuous";
    language: string;
    audio_mode: "auto" | "native" | "stt";
    stt_provider: "local" | "whisper_api";
  };
  model_profile: string;
  overlay: {
    enabled: boolean;
    exclude_from_capture: boolean;
  };
  hotkeys: {
    toggle_session: string;
    panic_stop: string;
    toggle_overlay: string;
    double_esc_stop: boolean;
  };
  browser: {
    mode: "persistent_profile" | "attach_existing_chrome";
    profile_dir: string;
  };
}

export interface ActionRecord {
  id: string;
  name: string;
  summary: string;
  status: "executed" | "blocked" | "denied" | "failed";
  timestamp: number;
}

export interface ConfirmRequest {
  actionId: string;
  summary: string;
  actionClass: string;
  timeoutSeconds: number;
  timeoutAction: "allow" | "deny";
  deadlineMs: number;
}

export interface ChatMessage {
  id: string;
  role: "user" | "assistant";
  text: string;
}

export type DrawOp =
  | { kind: "rect"; x: number; y: number; w: number; h: number; color?: string }
  | { kind: "circle"; cx: number; cy: number; r: number; color?: string }
  | { kind: "arrow"; x1: number; y1: number; x2: number; y2: number; color?: string }
  | { kind: "text"; x: number; y: number; text: string; color?: string }
  | { kind: "path"; points: [number, number][]; color?: string }
  | { kind: "clear" };

export interface AgentStatus {
  state: SessionState;
  sidecar: string;
  session_id?: string;
}
