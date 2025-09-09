# Task 02 — Transcriber Abstractions (constructors)

## Description
Introduce flexible constructors for both transcribers to accept API key, optional base URL, and model. This keeps selection logic simple in `main.rs` and avoids duplicating client setup code.

Applies to:
- `OpenAIWhisperTranscriber`
- `OpenAIFileTranscriber` (optionally renamed later to `OpenAIChatTranscriber`)

## Steps
1. Add a new constructor to each transcriber:
   - `pub fn from_parts(api_key: &str, base_url: Option<&str>, model: &str) -> Self`
   - If `base_url` is `Some`, call `with_api_base(base_url)` on the `OpenAIConfig`. If `None`, omit it (provider default).
   - Use the provided `model` string as-is.
2. Remove legacy constructors and signatures:
   - Remove or deprecate the existing `from_api_key(...)` constructors.
   - Update all call sites to exclusively use `from_parts(...)`.
3. Ensure no secrets are logged. Do not print API keys or raw request bodies.

## Details
- `OpenAIConfig::new().with_api_key(api_key)` and optionally `.with_api_base(base)`.
- No defaults here; callers provide an explicit `model` string (see Task 01/03).

## Acceptance Criteria
- Code compiles.
- Both transcribers expose only the `from_parts(...)` constructor for new initialization.
- All call sites are updated to use `from_parts(...)`.
- Base URL is set only when provided.

## Dependencies
- Depends on Task 01 (config keys available), but can be implemented in parallel.

## Handoff
- Provide code snippets for Task 03 to call `from_parts(api_key, base_url.as_deref(), model)` when wiring up in `main.rs`.
