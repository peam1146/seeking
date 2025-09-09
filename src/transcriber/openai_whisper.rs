use std::path::Path;

use crate::{
    error::Result,
    transcriber::{TranscribeContext, TranscriberTrait},
};

use async_openai::{
    Client,
    config::OpenAIConfig,
    types::{AudioResponseFormat, CreateTranscriptionRequestArgs},
};

#[derive(Clone)]
pub struct OpenAIWhisperTranscriber {
    client: Client<OpenAIConfig>,
    model: String,
}

impl OpenAIWhisperTranscriber {
    pub fn from_parts(api_key: &str, base_url: Option<&str>, model: &str) -> Self {
        let mut config = OpenAIConfig::new().with_api_key(api_key);
        if let Some(base_url) = base_url {
            config = config.with_api_base(base_url);
        }
        let client = Client::with_config(config);
        Self {
            client,
            model: model.to_string(),
        }
    }
}

#[serenity::async_trait]
impl TranscriberTrait for OpenAIWhisperTranscriber {
    /// Transcribe a local audio file to plain text.
    /// Supports formats accepted by OpenAI Whisper (wav, mp3, m4a, mp4, webm, etc.).
    async fn transcribe_file_text(
        &self,
        path: &Path,
        _context: Option<TranscribeContext>,
    ) -> Result<String> {
        let req = CreateTranscriptionRequestArgs::default()
            .file(path)
            .model(&self.model)
            .response_format(AudioResponseFormat::Json)
            .build()?;

        tracing::info!("Transcribing {}", path.display());

        let resp = self.client.audio().transcribe(req).await?;
        tracing::info!("Transcribed {} {}", path.display(), resp.text);
        Ok(resp.text)
    }
}
