# Task 07 — Tests and Mocks

## Description
Update and add tests to cover the new functionality with minimal flakiness.

## Steps
1. Update existing tests after the factory signature change (Task 02):
   - Update `MockSampleSinkFactory` to accept `started_at`.
   - Verify that a sink is created twice around `close_user` rotation.
2. Unit tests for `RecorderSession` (Task 03):
   - Verify `TrackMeta` insertion and removal.
   - Verify `close_user_collect` and `on_tick_collect` behaviors.
3. Unit tests for `TranscribePool` (Task 04):
   - Use a fake `Transcriber` returning fixed text and a fake `Database` that records inserts.
   - Validate concurrency and capacity behavior.
4. Integration smoke test (optional):
   - With a tiny WAV, exercise `Transcriber` against OpenRouter (behind a `#[ignore]` or feature flag).

## Details
- Avoid network in unit tests. Use fakes/mocks.
- Keep tests deterministic; no timing-sensitive asserts beyond small timeouts.

## Acceptance Criteria
- All tests compile and pass locally (excluding the optional ignored integration test).
- Coverage includes critical logic: rotation, chunk collection, and pooling.

## Dependencies
- Depends on Tasks 01–05 as relevant to test targets.

## Handoff
- Document how to run tests and how to bypass the optional integration test.
