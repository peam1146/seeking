# Task 04 — TranscribePool (Threaded Worker + Bounded Queue)

## Description
Implement a multi-threaded pool that consumes closed-chunk tasks from a bounded channel, calls the `Transcriber`, and writes results to DB. Each worker owns a small Tokio runtime to run async code.

## Steps
1. Define message enum:
   - `Msg::Task(ClosedChunk)`
   - `Msg::Shutdown`
2. `TranscribePool` struct:
   - `tx: std::sync::mpsc::Sender<Msg>` (bounded via `sync_channel(capacity)`)
   - `workers: Vec<std::thread::JoinHandle<()>>`
   - Holds `transcriber: Transcriber` and `db: Arc<Database>` clones inside worker closures.
3. Worker loop:
   - Create a `tokio::runtime::Runtime` per worker (current-thread runtime is fine).
   - `recv()`; match message.
   - On `Task(chunk)`: `runtime.block_on(async { let text = transcriber.transcribe_file_text(&chunk.path).await?; db.store_transcript(Transcript{...}).await?; })`
   - Optional: sleep a configurable delay for rate limiting.
4. API:
   - `fn new(workers: usize, capacity: usize, transcriber: Transcriber, db: Arc<Database>) -> Arc<Self>`
   - `fn submit(&self, chunk: ClosedChunk) -> Result<()>` (non-blocking, returns Err if full)
   - `fn shutdown(self)` (send Shutdown to each worker and join)
5. Logging: add info logs before/after each job with file path and durations.

## Details
- Concurrency control = number of workers.
- Backpressure = channel capacity; caller decides to drop/defer on full.
- Robustness: catch and log errors; do not panic on API failures.

## Acceptance Criteria
- Unit test with a fake transcriber and fake DB verifies ordering and that tasks are processed.
- Pool accepts/rejects when full as designed.
- Clean shutdown joins all workers.

## Dependencies
- Depends on Task 01 (Transcriber) and Task 03 (ClosedChunk type).

## Handoff
- Provide usage example and notes on tuning `workers` and `capacity`.
- Document expected error handling and logging conventions.
