use serde::Deserialize;

pub mod error;
pub use error::{Error, Result};

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub discord_token: String,
    pub openai: OpenAIConfig,
    pub transcriber: TranscriberConfig,
}

#[derive(Debug, Deserialize)]
pub struct OpenAIConfig {
    pub api_key: String,
    pub base_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TranscriberConfig {
    pub kind: TranscriberKind,
    pub model: String,
}

#[derive(Debug, Deserialize)]
pub enum TranscriberKind {
    Whisper,
    Chat,
}

impl AppConfig {
    pub fn load() -> Result<AppConfig> {
        let config = std::fs::read_to_string("config.yaml")?;
        let config = serde_yaml::from_str(&config)?;
        Ok(config)
    }
}
