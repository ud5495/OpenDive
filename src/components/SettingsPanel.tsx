import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useSettingsStore } from "../stores/settings";
import type { Settings } from "../types";

export function SettingsPanel() {
  const settings = useSettingsStore((s) => s.settings);
  const setSettings = useSettingsStore((s) => s.setSettings);
  const [saved, setSaved] = useState<boolean | null>(null);

  const setAgent = (patch: Partial<Settings["agent"]>) =>
    setSettings({ ...settings, agent: { ...settings.agent, ...patch } });
  const setConfirmation = (patch: Partial<Settings["agent"]["confirmation"]>) =>
    setAgent({ confirmation: { ...settings.agent.confirmation, ...patch } });
  const setCapture = (patch: Partial<Settings["capture"]>) =>
    setSettings({ ...settings, capture: { ...settings.capture, ...patch } });
  const setOverlay = (patch: Partial<Settings["overlay"]>) =>
    setSettings({ ...settings, overlay: { ...settings.overlay, ...patch } });

  async function save() {
    try {
      await invoke("save_settings", { settings });
      setSaved(true);
    } catch {
      setSaved(false);
    }
  }

  return (
    <section className="panel settings-panel">
      <h2>Settings</h2>

      <label>
        Model profile
        <select
          value={settings.model_profile}
          onChange={(e) => setSettings({ ...settings, model_profile: e.target.value })}
        >
          <option value="default">default</option>
          <option value="fastest">fastest</option>
          <option value="custom">custom</option>
        </select>
      </label>

      <label>
        Safety level
        <select
          value={settings.agent.safety_level}
          onChange={(e) =>
            setAgent({ safety_level: e.target.value as Settings["agent"]["safety_level"] })
          }
        >
          <option value="strict">strict</option>
          <option value="normal">normal</option>
          <option value="permissive">permissive</option>
        </select>
      </label>

      <label>
        Confirm countdown (seconds, 0 = wait)
        <input
          type="number"
          min={0}
          max={60}
          value={settings.agent.confirmation.timeout_seconds}
          onChange={(e) => setConfirmation({ timeout_seconds: Number(e.target.value) })}
        />
      </label>

      <label>
        On countdown timeout
        <select
          value={settings.agent.safety_level === "strict" ? "deny" : settings.agent.confirmation.timeout_action}
          disabled={settings.agent.safety_level === "strict"}
          onChange={(e) =>
            setConfirmation({ timeout_action: e.target.value as "allow" | "deny" })
          }
        >
          <option value="allow">proceed (Skydive-style)</option>
          <option value="deny">cancel</option>
        </select>
      </label>

      <label>
        Mouse speed
        <select
          value={settings.agent.mouse_speed}
          onChange={(e) =>
            setAgent({ mouse_speed: e.target.value as Settings["agent"]["mouse_speed"] })
          }
        >
          <option value="slow">slow</option>
          <option value="normal">normal</option>
          <option value="fast">fast</option>
        </select>
      </label>

      <label>
        Capture FPS
        <input
          type="number"
          min={5}
          max={15}
          value={settings.capture.fps}
          onChange={(e) => setCapture({ fps: Number(e.target.value) })}
        />
      </label>

      <label className="checkbox">
        <input
          type="checkbox"
          checked={settings.overlay.enabled}
          onChange={(e) => setOverlay({ enabled: e.target.checked })}
        />
        Show overlay
      </label>

      <div className="modal-actions">
        <button type="button" className="primary" onClick={() => void save()}>
          Save settings
        </button>
        {saved === true && <span className="muted">Saved</span>}
        {saved === false && <span className="muted">Backend unavailable</span>}
      </div>
    </section>
  );
}
