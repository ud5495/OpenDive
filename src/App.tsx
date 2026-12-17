import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ChatPanel } from "./components/ChatPanel";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { HistoryPanel } from "./components/HistoryPanel";
import { Onboarding } from "./components/Onboarding";
import { Overlay } from "./components/Overlay";
import { SettingsPanel } from "./components/SettingsPanel";
import { StatusBar } from "./components/StatusBar";
import { useActionsStore } from "./stores/actions";
import { useSessionStore } from "./stores/session";
import { useSettingsStore } from "./stores/settings";
import type { ActionRecord, AgentStatus, ConfirmRequest, DrawOp, Settings } from "./types";

function App() {
  const [showSettings, setShowSettings] = useState(false);
  const [overlayVisible, setOverlayVisible] = useState(true);
  const [overlayOps, setOverlayOps] = useState<DrawOp[]>([]);

  const setState = useSessionStore((s) => s.setState);
  const setSidecar = useSessionStore((s) => s.setSidecar);
  const addMessage = useSessionStore((s) => s.addMessage);
  const setSettings = useSettingsStore((s) => s.setSettings);
  const addAction = useActionsStore((s) => s.addAction);
  const setHistory = useActionsStore((s) => s.setHistory);
  const setPendingConfirm = useActionsStore((s) => s.setPendingConfirm);

  useEffect(() => {
    let active = true;
    const unlisteners: Array<() => void> = [];

    async function subscribe<T>(event: string, handler: (payload: T) => void) {
      try {
        const unlisten = await listen<T>(event, (e) => handler(e.payload));
        if (active) {
          unlisteners.push(unlisten);
        } else {
          unlisten();
        }
      } catch {
        // Not running inside Tauri (plain browser preview): skip events.
      }
    }

    async function setup() {
      try {
        const status = await invoke<AgentStatus>("get_status");
        if (active) {
          setState(status.state, status.session_id ?? null);
          setSidecar(status.sidecar);
        }
        const ping = await invoke<{ pong: boolean }>("ping_sidecar");
        if (active) setSidecar(ping.pong ? "ready" : "failed");
        const settings = await invoke<Settings>("get_settings");
        if (active) setSettings(settings);
        const history = await invoke<ActionRecord[]>("get_history");
        if (active) setHistory(history);
      } catch {
        // Backend unavailable (plain browser preview).
      }

      await subscribe<{ state: AgentStatus["state"]; session_id?: string }>(
        "session-state",
        (payload) => setState(payload.state, payload.session_id ?? null),
      );
      await subscribe<ActionRecord>("action", (payload) => addAction(payload));
      await subscribe<ConfirmRequest>("confirm-request", (payload) => setPendingConfirm(payload));
      await subscribe<{ ops: DrawOp[] }>("overlay-draw", (payload) => setOverlayOps(payload.ops));
      await subscribe<{ visible: boolean }>("overlay-mode", (payload) =>
        setOverlayVisible(payload.visible),
      );
      await subscribe<{ state: string }>("sidecar-status", (payload) =>
        setSidecar(payload.state),
      );
      await subscribe<{ role: "assistant" | "user"; text: string }>("agent-message", (payload) =>
        addMessage(payload.role, payload.text),
      );
    }

    void setup();

    return () => {
      active = false;
      for (const unlisten of unlisteners) {
        unlisten();
      }
    };
  }, [
    addAction,
    addMessage,
    setHistory,
    setPendingConfirm,
    setSettings,
    setSidecar,
    setState,
  ]);

  return (
    <div className="app">
      <header className="app-header">
        <h1>OpenDive</h1>
        <span className="muted">open-source computer-use agent</span>
      </header>
      <main className="layout">
        <ChatPanel />
        <div className="side">
          {showSettings ? <SettingsPanel /> : <Onboarding />}
          <HistoryPanel />
        </div>
      </main>
      <StatusBar
        onToggleSettings={() => setShowSettings((v) => !v)}
        onToggleOverlay={() => setOverlayVisible((v) => !v)}
      />
      <ConfirmDialog />
      <Overlay visible={overlayVisible} ops={overlayOps} />
    </div>
  );
}

export default App;
