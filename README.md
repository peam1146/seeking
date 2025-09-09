# Seeking

A Discord bot that records voice channels and transcribes the audio using OpenAI (Whisper Transcriptions API or Chat+Audio).

## Configuration

The bot requires a `config.yaml` file in the root directory with the following structure:

```yaml
discord_token: "your_discord_bot_token_here"
openai:
  api_key: "your_openai_api_key_here"
# base_url is optional; omit to use provider default
#  base_url: "https://your-provider-base-url"
transcriber:
  kind: Whisper   # or "Chat" (case-sensitive)
  model: whisper-1 # REQUIRED; for chat use a chat model, e.g. "google/gemini-2.5-flash"
```

You can copy the example configuration file and fill in your credentials:

```bash
cp config.yaml.example config.yaml
```

Notes:

- `transcriber.kind` selects which transcriber to use at runtime (case-sensitive):
  - `Whisper` uses the Whisper Transcriptions API.
  - `Chat` uses Chat Completions with audio input.
- `transcriber.model` is required and should match the selected kind.
- `openai.base_url` is optional; omit to use the provider default (e.g., OpenAI). Set it to a valid URL if using a proxy or compatible provider.

## Usage

1. Join a voice channel in Discord
2. Use the `/join` command to start recording
3. Use the `/leave` command to stop recording and transcribe the audio

## Commands

- `/join` - Join the voice channel and start recording
- `/leave` - Leave the voice channel and stop recording
- `/ping` - Test if the bot is responsive
- `/register` - Register the bot's slash commands

## Features

- Records audio from Discord voice channels
- Transcribes audio segments using OpenAI's Whisper API
- Stores transcriptions in a SurrealDB database
- Handles multiple users in the same voice channel
