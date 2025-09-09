# Transcriber Configuration Tasks

This work stream makes the transcriber configurable via `config.yaml`, including base URL and model, and switches the implementation at runtime between a Whisper-style transcriptions API and a chat+audio flow.

Primary outcomes:
- Configurable `base_url` and `model`.
- Runtime selection: `whisper` → `OpenAIWhisperTranscriber`; `chat` → `OpenAIFileTranscriber` (optionally rename to `OpenAIChatTranscriber`).
- Updated examples and README.

## Tasks
- 01-config-schema.md — Extend config schema (AppConfig, OpenAI, Transcriber)
- 02-transcriber-abstractions.md — Add from_parts constructors and optional rename
- 03-runtime-selection-main.md — Wire runtime selection in `main.rs`
- 04-config-example-and-readme.md — Update docs and `config.yaml.example`
- 05-rename-transcriber.md — Optional: rename `OpenAIFileTranscriber` to a general name
- 06-tests.md — Tests for configuration-based selection and base_url application

## Dependency Graph
- 01 → 02 → 03
- 04 depends on 03 for accurate documentation
- 05 independent (can be done before/after 02 with minimal churn)
- 06 depends on 01–03

See each task file for steps and acceptance criteria.
