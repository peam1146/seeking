# Task 06 — Main Wiring (Config → Transcriber → Pool → Receiver)

## Description
Use `config.openai.api_key` to create a `Transcriber`, set up a `TranscribePool`, and pass it down so `Receiver` can enqueue tasks.

## Steps
1. In `main.rs`:
   - Read `let api_key = config.openai.api_key.clone();`
   - Create `let transcriber = transcriber::Transcriber::from_api_key(&api_key);`
   - Initialize DB: `let db = Arc::new(db::Database::new().await?);`
   - Create pool: `let pool = TranscribePool::new(workers = 2..4, capacity = 100, transcriber.clone(), db.clone());`
2. In `commands::Data`:
   - Require `transcriber: Transcriber` (cloneable) and `db: Arc<Database>`.
3. In `commands::join` when building `Receiver`:
   - Pass `pool.clone()` into `Receiver::new`.
4. Ensure lifetime: pool lives as long as the bot client; shut down gracefully on process exit if needed.

## Details
- Environment variables are not used; secrets come from `config.yaml`.
- Provide reasonable defaults for workers/capacity; they can be config’d later if desired.

## Acceptance Criteria
- The application compiles and runs using `config.yaml` only.
- On joining a voice channel, the `Receiver` is constructed with the pool and no runtime errors occur.

## Dependencies
- Depends on Task 01, Task 04, Task 05.

## Handoff
- Document the new config usage in README and example `config.yaml`.
- Provide troubleshooting notes if pool cannot be constructed.
