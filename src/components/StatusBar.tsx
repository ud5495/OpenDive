import { invoke } from "@tauri-apps/api/core";
import { useSessionStore } from "../stores/session";

interface Props {
  onToggleSettings: () => void;
  onToggleOverlay: () => void;
}

export function StatusBar({ onToggleSettings, onToggleOverlay }: Props) {
  const state = useSessionStore((s) => s.state);
  const sidecar = useSessionStore((s) => s.sidecar);
  const setState = useSessionStore((s) => s.setState);

  async function stop() {
    try {
      await invoke("stop_task");
    } catch {
      // Backend unavailable (e.g., plain browser dev); still reflect stopped state.
    }
    setState("interrupted");
  }

  return (
    <footer className="status-bar">
      <span className={`status-pill state-${state}`}>{state}</span>
      <span className={`status-pill sidecar-${sidecar}`}>sidecar: {sidecar}</span>
      <span className="spacer" />
      <button type="button" onClick={onToggleOverlay}>
        Overlay
      </button>
      <button type="button" onClick={onToggleSettings}>
        Settings
      </button>
      <button type="button" className="danger" onClick={stop} disabled={state === "idle"}>
        Stop
      </button>
    </footer>
  );
}
