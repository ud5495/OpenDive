export function Onboarding() {
  return (
    <section className="panel onboarding">
      <h2>First-run checklist</h2>
      <ol>
        <li>
          <strong>Permissions</strong> — macOS: grant Screen Recording, Accessibility, and
          Microphone in System Settings → Privacy &amp; Security, then reopen the app.
        </li>
        <li>
          <strong>Model</strong> — open Settings, choose a profile, and set your API key env var
          (or point at a local Ollama server). See <code>docs/models.md</code>.
        </li>
        <li>
          <strong>Safety</strong> — <em>normal</em> shows a 3-second confirmation countdown and
          proceeds unless you click Deny. Choose <em>strict</em> to cancel on timeout.
        </li>
      </ol>
      <p className="muted">
        Screen frames and microphone audio stay in memory only. Cloud models receive what you send
        them; see <code>docs/guides/safety-guide.md</code>.
      </p>
    </section>
  );
}
