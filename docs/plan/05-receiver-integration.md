# Task 05 — Receiver Integration with TranscribePool

## Description
Wire `Receiver` to enqueue closed chunks to the `TranscribePool` during voice events. Keep event handling non-blocking.

## Steps
1. Extend `Receiver::new` to accept `Arc<TranscribePool>` (and drop DB param if pool already has it).
2. In `VoiceTick` handler:
   - Call `let chunks = session.on_tick_collect();`
   - For each chunk: `pool.submit(chunk)`; if full, log a warning.
3. In `ClientDisconnect` handler:
   - If `let Some(chunk) = session.close_user_collect(user_id)`: `pool.submit(chunk)`.
4. In `DriverDisconnect` handler:
   - For each chunk from `close_all_collect()`: `pool.submit(chunk)`.
5. Ensure no panics; all errors are logged.

## Details
- Do not block the event loop. No `.await` calls inside worker submission.
- Use structured logs (guild_id, user_id, path).

## Acceptance Criteria
- A test double for `TranscribePool` verifies that events cause appropriate submissions without blocking.
- Code compiles with new `RecorderSession` methods (Task 03).

## Dependencies
- Depends on Task 03 and Task 04.

## Handoff
- Provide example of creating `Receiver` with the pool.
- Note any config knobs (capacity) that operators may want to tune.
