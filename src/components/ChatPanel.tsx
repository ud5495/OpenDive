import { useState, type FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useSessionStore } from "../stores/session";

export function ChatPanel() {
  const [task, setTask] = useState("");
  const state = useSessionStore((s) => s.state);
  const messages = useSessionStore((s) => s.messages);
  const addMessage = useSessionStore((s) => s.addMessage);
  const setState = useSessionStore((s) => s.setState);

  const busy = state === "planning" || state === "acting" || state === "confirming";

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    const text = task.trim();
    if (!text || busy) return;
    setTask("");
    addMessage("user", text);
    try {
      const result = await invoke<{ session_id: string }>("start_task", { task: text });
      setState("planning", result.session_id);
    } catch (err) {
      addMessage("assistant", `Could not start task: ${String(err)}`);
    }
  }

  return (
    <section className="panel chat-panel">
      <h2>Task</h2>
      <div className="messages" aria-live="polite">
        {messages.length === 0 && (
          <p className="muted">Describe what you want done on your computer.</p>
        )}
        {messages.map((m) => (
          <div key={m.id} className={`message ${m.role}`}>
            <span className="role">{m.role === "user" ? "You" : "OpenDive"}</span>
            <span>{m.text}</span>
          </div>
        ))}
      </div>
      <form className="chat-form" onSubmit={onSubmit}>
        <input
          aria-label="Task"
          placeholder={busy ? "Agent is working…" : "Open Chrome and go to example.com"}
          value={task}
          onChange={(e) => setTask(e.target.value)}
          disabled={busy}
        />
        <button type="submit" disabled={busy || task.trim() === ""}>
          Start
        </button>
      </form>
    </section>
  );
}
