# Task 06 — Tests for Configurable Transcriber

## Description
Add tests to ensure the application selects the correct transcriber at runtime based on config and applies the `base_url` correctly. Keep tests deterministic and avoid network calls.

## Steps
1. Config parsing tests (unit):

   - Add tests for `AppConfig` parsing:
     - `openai.base_url` empty string → treated as `None`.
     - `transcriber.kind: whisper|chat` parses as expected (enum lowercased).
     - `transcriber.model` is required; omitting it should cause deserialization to fail.
2. Constructor tests (unit):
   - For `OpenAIWhisperTranscriber::from_parts(api_key, Some(base), model)` — ensure the client is created without panicking.
   - For `OpenAIFileTranscriber::from_parts(...)` — same.
   - Note: We cannot directly read back the base URL from `Client`, so the test focuses on “does not panic” and that the instance stores `model` string provided.
3. Runtime selection test (unit or integration-light):

   - Abstract the selection logic into a small helper function (pure Rust) that takes `api_key`, `base_url: Option<String>`, `kind: TranscriberKind`, and `model: String` and returns an enum `Selected { Whisper, Chat }` and the model string used.
   - Test both branches return the expected variant and echo the provided model string unchanged.
4. Optional: Integration smoke test behind `#[ignore]` feature flag to avoid running in CI by default:
   - Requires real API key; skip by default.

## Details
- Do not perform network calls in unit tests.
- Where needed, use dummy strings for `api_key` and `base_url`.
- Keep tests small and focused.

## Acceptance Criteria

- `cargo test` passes locally.
- Tests cover:
  - Config parsing for `base_url`, `transcriber.kind`, and required `transcriber.model` (missing model causes parse error).
  - `from_parts(...)` constructors do not panic and store the provided model.
  - Selection helper returns the expected variant for both modes and uses the provided model string.
- No network calls are made in unit tests.

## Dependencies
- Depends on Task 01 (config schema), Task 02 (constructors), and Task 03 (selection logic).

## Handoff
- Provide test names and locations in the PR description so reviewers can quickly find them.
