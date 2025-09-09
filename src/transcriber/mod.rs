mod openai_chat;
mod openai_whisper;

pub use openai_chat::OpenAIChatTranscriber;
pub use openai_whisper::OpenAIWhisperTranscriber;

use crate::error::Result;

use std::path::Path;

#[derive(Clone, Debug)]
pub struct TranscribeContext {
    pub prev_transcripts: Vec<String>,
    pub background: Option<String>,
}

#[serenity::async_trait]
pub trait TranscriberTrait: Send + Sync {
    async fn transcribe_file_text(
        &self,
        path: &Path,
        context: Option<TranscribeContext>,
    ) -> Result<String>;
}

#[serenity::async_trait]
impl TranscriberTrait for std::sync::Arc<dyn TranscriberTrait> {
    async fn transcribe_file_text(
        &self,
        path: &Path,
        context: Option<TranscribeContext>,
    ) -> Result<String> {
        self.as_ref().transcribe_file_text(path, context).await
    }
}
