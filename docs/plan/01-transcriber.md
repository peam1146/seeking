# Task 01 — Implement Transcriber (OpenRouter via async-openai)

## Description
Implement `transcriber::Transcriber` to call OpenRouter (OpenAI-compatible) Transcriptions API using `async-openai`, with base `https://openrouter.ai/api/v1` and model `whisper-1`. Ensure it is `Clone` so it can be shared.

## Steps
1. Ensure `Transcriber` derives `Clone`.
2. Implement `Transcriber::from_api_key(api_key: &str) -> Self` using `OpenAIConfig::new().with_api_key(api_key).with_api_base("https://openrouter.ai/api/v1")`.
3. Implement `async fn transcribe_file_text<P: AsRef<Path>>(&self, path: P) -> Result<String>`
   - Build `CreateTranscriptionRequestArgs::default().file(path).model("whisper-1").response_format(AudioResponseFormat::Json).build()?`.
   - Call `self.client.audio().transcribe(req).await?`.
   - Return `Ok(resp.text)`.
4. Error handling: return `crate::error::Error::OpenAI` variants from failures.

## Details
- Crate: `async-openai = "0.29.x"` (already added)
- Compatibility: OpenRouter is OpenAI-compatible; the base URL must be set.
- Security: Never log API keys. Use config value (`config.openai.api_key`).

## Acceptance Criteria
- `Transcriber` is `Clone` and builds from `api_key`.
- Calling `transcribe_file_text` returns the transcript text for a small `.wav` or `.mp3` test file (manual or integration test).
- No secrets are logged; code compiles and passes clippy.

## Dependencies
- None (purely local implementation), but used by Task 04 and Task 06.

## Handoff
- Document function signatures and a minimal usage example in module docs.
- Provide a small example snippet for maintainers:
  ```rust
  let t = Transcriber::from_api_key("sk-or-...");
  let text = t.transcribe_file_text("/tmp/chunk.wav").await?;
  ```
