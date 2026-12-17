import { useActionsStore } from "../stores/actions";

const STATUS_LABEL: Record<string, string> = {
  executed: "executed",
  blocked: "blocked by policy",
  denied: "denied",
  failed: "failed",
};

export function HistoryPanel() {
  const history = useActionsStore((s) => s.history);

  return (
    <section className="panel history-panel">
      <h2>History</h2>
      {history.length === 0 ? (
        <p className="muted">No actions yet.</p>
      ) : (
        <ol className="history-list">
          {history.map((a) => (
            <li key={a.id} className={`history-item ${a.status}`}>
              <span className="time">{new Date(a.timestamp).toLocaleTimeString()}</span>
              <span className="name">{a.name}</span>
              <span className="summary">{a.summary}</span>
              <span className={`status ${a.status}`}>{STATUS_LABEL[a.status] ?? a.status}</span>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
