# Models & Providers

OpenDive is model-agnostic. Pick a profile in Settings; adapters normalize provider APIs and the router selects a transport automatically.

## Profiles & tiers

`config/models.yaml` defines logical profiles. The UI exposes tiers like Skydive's **Default** and **Fastest**:

- `default` → a capable vision + tools model.
- `fastest` → a lower-latency/more expensive profile you choose.
- `custom` → any entry you add.

Provider model names are **not hardcoded** to stale IDs. Entries use environment placeholders (`${OPENAI_DEFAULT_MODEL}` etc.) or the provider's `/models` discovery where available. Capabilities are probed/validated on first use.

```yaml
default_profile: default

profiles:
  default:
    model: openai-chat-vision
  fastest:
    model: openai-fast-vision

models:
  openai-chat-vision:
    adapter: openai
    provider_model: "${OPENAI_DEFAULT_MODEL}"
    api_key_env: OPENAI_API_KEY
    transport: auto            # auto | turn | realtime
    capabilities: [vision, tools, streaming]
    latency_tier: default
  openai-fast-vision:
    adapter: openai
    provider_model: "${OPENAI_FAST_MODEL}"
    api_key_env: OPENAI_API_KEY
    transport: auto
    capabilities: [vision, tools, streaming]
    latency_tier: fastest
  claude:
    adapter: anthropic
    provider_model: "${ANTHROPIC_MODEL}"
    api_key_env: ANTHROPIC_API_KEY
    transport: turn
    capabilities: [vision, tools, streaming]
    latency_tier: default
  gemini:
    adapter: google
    provider_model: "${GEMINI_MODEL}"
    api_key_env: GEMINI_API_KEY
    transport: auto
    capabilities: [vision, tools, streaming, realtime, native_audio]
    latency_tier: default
  local:
    adapter: ollama
    provider_model: "${OLLAMA_VISION_MODEL}"
    base_url: http://localhost:11434
    transport: turn
    capabilities: [vision, tools]
    latency_tier: local

fallback_chain: [openai-chat-vision, claude, gemini, local]
```

## Transports

| Transport | When used | Behavior |
|---|---|---|
| `turn` | Any tool-calling vision chat API | Sends latest encoded frame(s) + history + text/transcript per loop iteration; streams tool-call deltas |
| `realtime` | Providers with persistent live sessions (vision + tools + streaming audio) | Persistent WebSocket stream; frames/audio sent while actions run; Skydive-style continuous perception |
| `auto` | Default | Router uses realtime when the adapter supports it and the user enabled it; otherwise turn |

Audio: adapters with `native_audio` receive mic audio directly; others use STT (`local` whisper or cloud Whisper) and receive transcripts.

**Fallback** is capability-aware: a text-only model is skipped for vision tasks; a model without `native_audio` falls back to STT; failures walk `fallback_chain`.

## API keys

- Set environment variables named in each profile's `api_key_env` (e.g., `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`).
- Or store keys via Settings, which uses the OS secure store/keychain (never plaintext in config or logs).
- Keys are never written to the audit log or included in crash reports.

## Local models

- **Ollama:** install Ollama, pull a vision-capable model, set `provider_model` accordingly, and ensure the model supports tool calls. Set `OLLAMA_VISION_MODEL` in your env or config.
- **vLLM:** expose an OpenAI-compatible endpoint; use the `openai` adapter with a custom `base_url`.
- Local models may be slower or weaker at screen grounding; prefer accessibility-tree tools (`uia`, `click_element`) over coordinate clicks.

## Cost & budget

- Token/image usage and estimated cost are tracked per session from `pricing` in `models.yaml` (placeholders by default — fill in current provider pricing for accurate estimates).
- Set `agent.session_budget_usd` in Settings; the loop stops and warns when the cap is reached.
- Image costs depend on frame resolution/count; tune `capture.fps`, `max_image_dimension`, and `jpeg_quality`.

## Privacy

Cloud profiles send screen frames, audio/transcripts, and action context to that provider. Use `local` for fully local processing. See [`guides/safety-guide.md`](guides/safety-guide.md).

## Adding a provider

See [`guides/plugin-guide.md`](guides/plugin-guide.md#add-a-model-adapter).
