# Task 09 — Documentation Update

## Description
Update project documentation to reflect the new transcription pipeline and configuration.

## Steps
1. Update README:
   - Architecture diagram/overview of RecorderSession → Receiver → TranscribePool → DB.
   - Configuration: `config.yaml` (openai.api_key), and any pool knobs.
   - Quickstart: join, speak, leave; where to find recordings and transcripts.
2. Add example `config.yaml` snippet.
3. Add a short runbook for common issues (429s, full queue, missing audio files).

## Details
- Keep concise and actionable.
- Ensure no secrets are committed.

## Acceptance Criteria
- README changes render cleanly and give enough info to run end-to-end.
- `config.yaml` example matches the code.

## Dependencies
- After Tasks 01, 04–06.

## Handoff
- PR should include screenshots (optional) of logs and example transcript record.
