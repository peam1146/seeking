# Transcription Integration Plan

This plan breaks the work into many small, concurrent tasks to integrate chunked audio transcription with a dedicated worker pool and database persistence.

- Primary goal: Transcribe each finalized per-user audio chunk and persist it to SurrealDB.
- Architecture: Keep `RecorderSession` synchronous; collect closed chunk metadata; enqueue tasks to a threaded `TranscribePool` that calls OpenRouter (via `async-openai`) and writes to DB.

## Dependency Graph (high-level)
- 01 Transcriber (OpenRouter) → required by 04 Pool and 06 Wiring
- 02 Sink Filename Helper + started_at → required by 03 RecorderSession Collect
- 03 RecorderSession Collect API → required by 05 Receiver Integration
- 04 TranscribePool → required by 05 Receiver Integration and 06 Wiring
- 05 Receiver Integration → required by 06 Wiring
- 06 Main Wiring → requires 01, 04, 05
- 07 Tests → depends on all touched areas
- 08 Logging → can be done anytime, but best after core paths exist
- 09 Docs Update → finalize after wiring and tests

See individual task files in this folder for details, steps, acceptance criteria, dependencies, and handoff notes.
