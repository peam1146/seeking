# Task 08 — Logging & Observability

## Description
Add structured logs and basic timing to aid debugging and operations.

## Steps
1. Add `tracing` logs on:
   - Opening/closing user sinks (user_id, path).
   - `RecorderSession` rotations and chunk collections (counts, durations).
   - Pool submission decisions (accept/reject/full).
   - Pool worker start/stop; each job start/finish with elapsed.
2. Avoid logging secrets (API keys, raw text if sensitive).
3. Optional: emit metrics-like counters via logs for chunk counts and failures.

## Details
- Use `tracing::info!`, `tracing::warn!`, `tracing::error!` with fields.
- Consider adding a span for each chunk through pool processing.

## Acceptance Criteria
- Logs appear at key transitions and include useful context fields.
- No sensitive data is logged.

## Dependencies
- Can run in parallel; some hooks land after core code exists.

## Handoff
- Provide a short guide with example log lines for common flows.
