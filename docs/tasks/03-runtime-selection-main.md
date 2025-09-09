# Task 03 — Runtime Selection in `main.rs`

## Description

Wire the transcriber selection at runtime using values from `config.yaml`:

- `openai.base_url` (optional)
- `transcriber.kind` (enum: `whisper` or `chat`)
- `transcriber.model` (required model string)

Behavior:

- If `transcriber.kind == whisper`, instantiate `OpenAIWhisperTranscriber`.
- If `transcriber.kind == chat`, instantiate `OpenAIFileTranscriber` (chat+audio flow).
- Use the required `transcriber.model` from config directly.
- Pass `base_url` when present; otherwise use provider default.
- Keep the downstream interface the same by wrapping the pool as `Arc<dyn SubmitClosedChunk>`.

## Steps

1. Read config as usual in `main.rs` (already done):

   - `let api_key = config.openai.api_key.clone();`
   - `let base_url = match config.openai.base_url.as_deref() { Some("") | None => None, Some(s) => Some(s) };`
   - `let kind = config.transcriber.kind; // enum`
   - `let model = config.transcriber.model.clone(); // String`

2. Select transcriber implementation:

   - Whisper path:

     ```rust
     let transcriber = OpenAIWhisperTranscriber::from_parts(&api_key, base_url, &model);
     ```

   - Chat path:

     ```rust
     let transcriber = OpenAIFileTranscriber::from_parts(&api_key, base_url, &model);
     ```

3. Construct the pool with the chosen transcriber:

   ```rust
   let pool = TranscribePool::new(2, transcriber, db.clone());
   ```

4. Keep the rest of the wiring unchanged and pass `pool` into `commands::Data::new(pool, db)` or current signature as applicable.

5. Add a startup info log (no secrets) indicating chosen kind, model, and base URL:

   ```rust
   tracing::info!(kind = ?kind, model = %model, base_url = base_url.unwrap_or("<default>"), "transcriber configured");
   ```

## Details

- Do not log the API key.
- Avoid panics if `base_url` is empty: treat empty string as `None`.
- Keep worker count fixed (2) for now; tuning can be a follow-up.

## Acceptance Criteria

- Running with `transcriber.kind: whisper` uses `OpenAIWhisperTranscriber` and the exact `transcriber.model` string.
- Running with `transcriber.kind: chat` uses `OpenAIFileTranscriber` and the exact `transcriber.model` string.
- If `openai.base_url` is a non-empty string, requests are directed to that base; if empty or omitted, provider defaults are used.
- No secrets are logged.
- Application compiles and starts successfully.

## Dependencies

- Depends on Task 01 (config keys) and Task 02 (constructors).

## Handoff

- Provide example code snippets in your PR description and reference the updated `config.yaml.example` from Task 04.
