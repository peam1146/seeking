# Task 02 — Deterministic Filename + Factory Signature

## Description
Ensure the session knows the exact audio file path written by the sink by adding a `started_at` parameter to the sink factory and unifying filename creation via a helper.

## Steps
1. Add a helper in `recorder_session.rs` (or a small module) to compute filenames deterministically:
   - Inputs: `root_dir: &Path`, `user_id: UserId`, `username: &str`, `started_at: u64`.
   - Output: `PathBuf` (e.g., `user_{id}_{sanitized_username}_{started_at}.wav`).
2. Change `SampleSinkFactory::create_user_sink(...)` signature to include `started_at: u64`.
3. Update `WavSinkFactory::create_user_sink(...)` to compute the same path using the helper, and pass it to `ThreadedWavSink::new(path, ...)`.
4. Update `RecorderSession::get_or_create_track` to:
   - Compute `started_at` once when opening a new chunk.
   - Store `TrackMeta { path, username, started_at }` (see Task 03) using the helper.
   - Pass `started_at` into the factory.
5. Update tests (mock factory) to accept the extra parameter.

## Details
- This avoids fragile path guessing and guarantees the session and writer agree on the filename.
- Keep naming logic in one place (the helper) to prevent divergence.

## Acceptance Criteria
- All call sites compile after the signature change.
- A unit test verifies the helper formats paths deterministically and matches the path used by `WavSinkFactory`.
- No duplication of filename logic across modules.

## Dependencies
- None. Independent and can run in parallel with other tasks.

## Handoff
- Provide the helper function signature and examples.
- Note any updated tests and how to adapt new tests for downstream tasks.
