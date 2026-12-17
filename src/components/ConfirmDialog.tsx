import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { remainingSeconds, resolveTimeoutAction } from "../lib/confirm";
import { useActionsStore } from "../stores/actions";
import { useSettingsStore } from "../stores/settings";

type Choice = "allow" | "deny" | "allow_session";

export function ConfirmDialog() {
  const request = useActionsStore((s) => s.pendingConfirm);
  const setPendingConfirm = useActionsStore((s) => s.setPendingConfirm);
  const agent = useSettingsStore((s) => s.settings.agent);
  const [now, setNow] = useState(() => Date.now());

  const deadlineMs = request?.deadlineMs ?? 0;
  useEffect(() => {
    if (!request) return;
    setNow(Date.now());
    const timer = window.setInterval(() => setNow(Date.now()), 250);
    return () => window.clearInterval(timer);
  }, [request, deadlineMs]);

  if (!request) return null;

  const seconds = remainingSeconds(request.deadlineMs, now);
  const timeoutAction = resolveTimeoutAction(agent);

  async function choose(choice: Choice) {
    const current = request;
    if (!current) return;
    try {
      await invoke("respond_confirmation", { actionId: current.actionId, choice });
    } catch {
      // Backend unavailable; still close the modal.
    }
    setPendingConfirm(null);
  }

  return (
    <div className="modal-backdrop">
      <div className="modal confirm-dialog" role="dialog" aria-modal="true" aria-label="Confirm action">
        <h2>Confirm action</h2>
        <p className="confirm-summary">{request.summary}</p>
        <p className="muted">Class: {request.actionClass}</p>
        {request.timeoutSeconds > 0 ? (
          <p className={`countdown ${seconds === 0 ? "expired" : ""}`}>
            {seconds > 0
              ? `Proceeding in ${seconds}s unless you click Deny`
              : `Time's up — default: ${timeoutAction === "allow" ? "proceed" : "cancel"}`}
          </p>
        ) : (
          <p className="countdown">Waiting for your decision</p>
        )}
        <div className="modal-actions">
          <button type="button" className="danger" onClick={() => void choose("deny")}>
            Deny
          </button>
          <button type="button" onClick={() => void choose("allow_session")}>
            Allow always this session
          </button>
          <button type="button" className="primary" onClick={() => void choose("allow")}>
            Allow
          </button>
        </div>
      </div>
    </div>
  );
}
