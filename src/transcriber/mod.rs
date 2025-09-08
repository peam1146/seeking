use crate::error::Result;
use async_openai::{
    Client,
    config::OpenAIConfig,
    types::{
        AudioResponseFormat, ChatCompletionRequestMessage,
        ChatCompletionRequestMessageContentPartAudio, ChatCompletionRequestUserMessage,
        ChatCompletionRequestUserMessageContent, ChatCompletionRequestUserMessageContentPart,
        CreateChatCompletionRequestArgs, CreateTranscriptionRequestArgs, InputAudio,
        InputAudioFormat,
    },
};
use base64::Engine;

use std::path::Path;

const PROMPT: &str = r#"
You are a professional transcriber.

<audio file>

Transcribe the speech in each audio file. Follow the style guide when transcribing:
- For English words, if it is a common word, then spell it using lowercase (e.g. oscillator). If it is a proper noun, capitalize it properly (e.g. Google Chrome). If it's an API name or part of computer code, use verbatim capitalization (e.g. getElementById).
- For Thai text, do not add a space between words. Only add spaces between sentences or when there is obvious pausing.
- Add spaces between Thai words and foreign words.
- For English sentences, add punctuation marks as appropriate. For example, add periods at the end of sentences (or a question mark if the speaker is asking a question), and add commas and hyphens where it should be used. Sometimes our speakers are not fluent in English, so please fix the disfluency (such as "um"'s and "uh"'s, stuttering and stammering). Also fix minor grammatical mistakes, for example, "everyone like" should be "everyone likes." (Only fix minor mistakes though!)
- For English sentences, capitalize the first word of the sentence so it is easier to read.
- For technical terms, in general, spell it in English (e.g. canvas, vertex, scene). Only transliterate it to Thai if it is a very common word and commonly spelled in Thai (e.g. ลิงก์, เคส, อัพเกรด, โปรแกรมเมอร์).
- Remove filler words like "umm" and "ah". Also fix the transcript when the speaker corrects themselves or repeats themselves due to stuttering.
- At the end of the audio file there may be beeping sound, do not include it in the transcript.
- If there is no speech, return an empty string for the transcript.

Transcribe the following audio files.`
"#;

#[derive(Clone)]
pub struct OpenAIWhisperTranscriber {
    client: Client<OpenAIConfig>,
    model: String,
}

pub trait TranscriberTrait: Clone + Send + Sync {
    async fn transcribe_file_text<P: AsRef<Path> + Send>(&self, path: P) -> Result<String>;
}

impl OpenAIWhisperTranscriber {
    /// Create a transcriber configured for OpenRouter using a provided API key.
    /// Defaults:
    /// - API base: https://openrouter.ai/api/v1
    /// - model: whisper-1
    pub fn from_api_key(api_key: &str) -> Self {
        let config = OpenAIConfig::new().with_api_key(api_key);
        // .with_api_base("https://openrouter.ai/api/v1");
        let client = Client::with_config(config);
        Self {
            client,
            model: "whisper-1".to_string(),
        }
    }
}

impl TranscriberTrait for OpenAIWhisperTranscriber {
    /// Transcribe a local audio file to plain text.
    /// Supports formats accepted by OpenAI Whisper (wav, mp3, m4a, mp4, webm, etc.).
    async fn transcribe_file_text<P: AsRef<Path> + Send>(&self, path: P) -> Result<String> {
        let req = CreateTranscriptionRequestArgs::default()
            .file(path.as_ref())
            .model(&self.model)
            .response_format(AudioResponseFormat::Json)
            .build()?;

        tracing::info!("Transcribing {}", path.as_ref().display());

        let resp = self.client.audio().transcribe(req).await?;
        tracing::info!("Transcribed {} {}", path.as_ref().display(), resp.text);
        Ok(resp.text)
    }
}

#[derive(Clone)]
pub struct OpenAIFileTranscriber {
    client: Client<OpenAIConfig>,
    model: String,
}

impl OpenAIFileTranscriber {
    pub fn from_api_key(api_key: &str) -> Self {
        let config = OpenAIConfig::new()
            .with_api_key(api_key)
            .with_api_base("https://openrouter.ai/api/v1");
        let client = Client::with_config(config);
        Self {
            client,
            model: "google/gemini-2.5-flash".to_string(),
        }
    }
}

impl TranscriberTrait for OpenAIFileTranscriber {
    /// Transcribe a local audio file to plain text.
    /// Supports formats accepted by OpenAI Whisper (wav, mp3, m4a, mp4, webm, etc.).
    async fn transcribe_file_text<P: AsRef<Path> + Send>(&self, path: P) -> Result<String> {
        let audio_data = tokio::fs::read(path).await?;
        let audio_base64 = base64::engine::general_purpose::STANDARD.encode(&audio_data);
        let chat_completion_request_message = [
            ChatCompletionRequestMessage::User(ChatCompletionRequestUserMessage {
                content: ChatCompletionRequestUserMessageContent::Text(PROMPT.to_string()),
                ..Default::default()
            }),
            ChatCompletionRequestMessage::User(ChatCompletionRequestUserMessage {
                content: ChatCompletionRequestUserMessageContent::Array(vec![
                    ChatCompletionRequestUserMessageContentPart::InputAudio(
                        ChatCompletionRequestMessageContentPartAudio {
                            input_audio: InputAudio {
                                data: audio_base64,
                                format: InputAudioFormat::Wav,
                            },
                        },
                    ),
                ]),
                ..Default::default()
            }),
        ];

        let req = CreateChatCompletionRequestArgs::default()
            .messages(chat_completion_request_message)
            .model(&self.model)
            .build()?;
        let reps = self.client.chat().create(req).await?;
        let content = reps.choices[0].message.content.clone().unwrap_or_default();
        Ok(content)
    }
}
