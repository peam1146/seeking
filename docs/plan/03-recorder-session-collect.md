# Task 03 — RecorderSession Chunk Collection API

## Description
Add per-user `TrackMeta` tracking and expose collection APIs that return metadata for closed chunks (rather than doing transcription inline). Keep `RecorderSession` synchronous.

## Steps
1. Add `current_tracks: DashMap<UserId, TrackMeta>` to `RecorderSession`.
   - `TrackMeta { path: PathBuf, username: String, started_at: i64 }`.
2. When creating a new user sink in `get_or_create_track`, create and insert `TrackMeta` using the filename helper (Task 02).
3. Implement:
   - `fn close_user_collect(&self, user: UserId) -> Option<ClosedChunk>`
   - `fn on_tick_collect(&self) -> Vec<ClosedChunk>` (rotate by silence timeout)
   - `fn close_all_collect(&self) -> Vec<ClosedChunk>`
   - `ClosedChunk { guild_id: u64, channel_id: Option<u64>, user_id: u64, username: String, started_at: i64, ended_at: i64, path: PathBuf }`
4. Make existing `close_user`/`close_all` delegate to the new `*_collect` internally for backward compatibility, or replace usage sites (preferred).

## Details
- `ended_at` and `created_at` are computed at collection time.
- `guild_id` and `channel_id` should be stored in the session at construction time.

## Acceptance Criteria
- Unit tests validate that:
  - Opening a track sets `TrackMeta`.
  - `close_user_collect` returns a `ClosedChunk` with correct path and times.
  - `on_tick_collect` returns chunks for users silent beyond timeout.
- Code compiles and existing tests are updated.

## Dependencies
- Depends on Task 02 (shared filename helper and factory signature update).

## Handoff
- Provide the `ClosedChunk` struct definition and method signatures.
- Document where callers should enqueue collected chunks (see Task 05).
