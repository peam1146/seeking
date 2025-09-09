# Task 04 — Update config.yaml.example and README

## Description

Update `config.yaml.example` and README to document the configurable transcriber and how to switch between Whisper and Chat+Audio modes.

## Steps

1. Edit `config.yaml.example`:
   - Ensure it contains:
     - `openai.api_key`
     - `openai.base_url` (allow empty string for default)
     - `transcriber.kind` (enum: `whisper` or `chat`)
     - `transcriber.model` (required model string)
   - Add commented guidance for typical setups:
     - OpenAI: base_url empty or `https://api.openai.com/v1`
     - OpenRouter: `https://openrouter.ai/api/v1`
     - `transcriber.kind: whisper` → Whisper Transcriptions API; `chat` → Chat+Audio flow
   - Provide a minimal example:

     ```yaml
     discord_token: "..."
     openai:
       api_key: "..."
       base_url: "" # leave empty for provider default
     transcriber:
       kind: whisper # or "chat"
       model: whisper-1 # REQUIRED; for chat use a chat model, e.g. "google/gemini-2.5-flash"
     ```

2. Update README:
   - Add a “Transcriber configuration” section explaining the two modes, what each does, and when to choose them.
   - Provide example snippets of `config.yaml` for both modes.
   - State that API key must be kept secret and not logged.
   - Brief troubleshooting for wrong base URL or model name.

3. Verify that `AppConfig::load()` successfully parses `config.yaml.example`.

## Details

- Keep examples minimal and clearly commented.
- Do not log secrets, and do not include real tokens in examples.

## Acceptance Criteria

- `config.yaml.example` contains the documented keys and helpful comments using `transcriber.kind` and required `transcriber.model`.
- README has a clear section on how to choose the transcriber, set base URL, and pick a model.
- `AppConfig::load()` can parse the updated example without errors.

## Dependencies

- Depends on Task 01 (config schema fields exist) and Task 03 (final wiring) for accurate docs.

## Handoff

- Include screenshots or code snippets in the PR showing the example configurations and where logs indicate the chosen kind at runtime (without leaking secrets).
