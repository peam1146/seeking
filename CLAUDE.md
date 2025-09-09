# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview from README.md
A Discord bot that records voice channels and transcribes the audio using OpenAI's Whisper API. Features: records audio from Discord voice channels, transcribes audio segments using OpenAI's Whisper API. Usage: Use `/join` to start recording, `/leave` to stop recording and transcribe the audio.

## Commands
- Build: `cargo build`
- Run: `cargo run`
- Lint: `cargo clippy -- -D warnings`
- Format: `cargo fmt`
- Type check: `cargo check`
- Run tests: `cargo test`
- Run single test: `cargo test &lt;test_name&gt; -- --nocapture`

## Architecture
The bot is structured around a Serenity-based Discord client in `src/main.rs`, which initializes a `TranscribePool` (from `src/transcribe_pool.rs`) for asynchronous processing of audio chunks using transcriber implementations like `OpenAIWhisperTranscriber` or `OpenAIFileTranscriber` (in `src/transcriber/mod.rs`). Audio is captured via Songbird in commands such as receiver (`src/commands/receiver.rs`), where voice packets are chunked into files and submitted to the pool for transcription. Transcriptions are stored in SurrealDB (`src/db/mod.rs`) with RocksDB backend. Configuration including OpenAI API keys is handled in `src/config/mod.rs`. Errors are managed with `thiserror` across modules, and logging uses `tracing`.