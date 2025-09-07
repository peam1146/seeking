use crate::error::Result;
use async_openai::{
    Client,
    config::OpenAIConfig,
    types::{
        AudioResponseFormat, CreateChatCompletionRequest, CreateCompletionRequest,
        CreateTranscriptionRequestArgs,
    },
};
use std::path::Path;
use async_trait::async_trait;

#[derive(Clone)]
pub struct OpenAIWhisperTranscriber {
    client: Client<OpenAIConfig>,
    model: String,
}

#[async_trait]
pub trait TranscriberTrait: Clone + Send + Sync {
    async fn transcribe_file_text<P: AsRef<Path> + Send>(&self, path: P) -> Result<String>;
}

impl OpenAIWhisperTranscriber {
    /// Create a transcriber configured for OpenRouter using a provided API key.
    /// Defaults:
    /// - API base: https://openrouter.ai/api/v1
    /// - model: whisper-1
    pub fn from_api_key(api_key: &str) -> Self {
        let config = OpenAIConfig::new()
            .with_api_key(api_key)
            .with_api_base("https://openrouter.ai/api/v1");
        let client = Client::with_config(config);
        Self {
            client,
            model: "whisper-1".to_string(),
        }
    }
}

#[async_trait]
impl TranscriberTrait for OpenAIWhisperTranscriber {
    /// Transcribe a local audio file to plain text.
    /// Supports formats accepted by OpenAI Whisper (wav, mp3, m4a, mp4, webm, etc.).
    async fn transcribe_file_text<P: AsRef<Path> + Send>(&self, path: P) -> Result<String> {
        let req = CreateTranscriptionRequestArgs::default()
            .file(path.as_ref())
            .model(&self.model)
            .response_format(AudioResponseFormat::Json)
            .build()?;

        let resp = self.client.audio().transcribe(req).await?;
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
            .with_api_base("https://api.openai.com/v1");
        let client = Client::with_config(config);
        Self {
            client,
            model: "whisper-1".to_string(),
        }
    }
}

#[async_trait]
impl TranscriberTrait for OpenAIFileTranscriber {
    /// Transcribe a local audio file to plain text.
    /// Supports formats accepted by OpenAI Whisper (wav, mp3, m4a, mp4, webm, etc.).
    async fn transcribe_file_text<P: AsRef<Path> + Send>(&self, path: P) -> Result<String> {
        // let req = CreateChatCompletionRequest::default()
        //     .model(&self.model)
        //     .response_format(AudioResponseFormat::Json)
        //     .build()?;
        //
        // let resp = self.client.chat().create(request);
        // Ok(resp.text)
        todo!()
    }
}
