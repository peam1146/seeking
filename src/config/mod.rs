use serde::Deserialize;

pub mod error;
pub use error::{Error, Result};

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub discord_token: String,
    pub openai: OpenAIConfig,
}

#[derive(Debug, Deserialize)]
pub struct OpenAIConfig {
    pub api_key: String,
}

impl AppConfig {
    pub fn load() -> Result<AppConfig> {
        let config = std::fs::read_to_string("config.yaml")?;
        let config = serde_yaml::from_str(&config)?;
        Ok(config)
    }
}
