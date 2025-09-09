# Task 01 — Extend Config Schema (base_url, transcriber.kind)

## Description
Add configuration keys to select the transcriber at runtime, set the API base URL, and choose a required model string.

- `openai.base_url` (optional string): e.g., `https://openrouter.ai/api/v1` or left blank to use provider default.
- `transcriber.kind` (string enum): `whisper` to use the Whisper Transcriptions API (`OpenAIWhisperTranscriber`), or `chat` to use the Chat+Audio flow (`OpenAIFileTranscriber`).
- `transcriber.model` (string, required): model identifier used by the selected kind (e.g., `whisper-1` for whisper; `google/gemini-2.5-flash` for chat).

Note: `transcriber.model` is required to be explicit about which model to use per provider.

## Steps
1. Update `src/config/mod.rs`:
   - Add `base_url: Option<String>` to `OpenAIConfig`.
   - Add a new `TranscriberConfig` to `AppConfig`:
     - `transcriber: TranscriberConfig` where `TranscriberConfig { kind: TranscriberKind, model: String }`
     - `TranscriberKind` is an enum with values `Whisper` and `Chat` (serde rename_all = "lowercase").
     - Provide a default for `kind` (e.g., `Whisper`).
2. Update `AppConfig::load()` if needed to keep behavior unchanged.
3. Add basic validation:
   - If `base_url` is an empty string, treat it as `None`.
   - No secrets logged.

## Details
- Update `config.yaml.example` to include:

  ```yaml
  openai:
    api_key: "..."
    base_url: "" # leave empty for provider default
  transcriber:
    kind: whisper # or "chat"
    model: whisper-1 # REQUIRED; for chat use a chat model, e.g. "google/gemini-2.5-flash"
  ```

- Do not break existing behavior when keys are omitted (provide sensible defaults with `#[serde(default)]`).

## Acceptance Criteria
- Code compiles; `AppConfig` exposes `openai.base_url: Option<String>` and `transcriber { kind, model: String }` via `TranscriberConfig`.
- `AppConfig::load()` successfully parses `config.yaml.example` with `transcriber.kind: whisper` and `transcriber.kind: chat`, and a required `transcriber.model`.
- Empty `base_url` is treated as `None`.

## Dependencies
- None.

## Handoff
- Provide a short summary of the new fields to developers working on Task 02 (constructors) and Task 03 (main wiring).
