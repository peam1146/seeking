use thiserror::Error;

use crate::config;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("config error: {0}")]
    ConfigError(#[from] config::Error),

    #[error("serenity error: {0}")]
    SerenityError(#[from] serenity::Error),

    #[error("surrealdb error: {0}")]
    Surreal(#[from] surrealdb::Error),

    #[error("openai error: {0}")]
    OpenAI(#[from] async_openai::error::OpenAIError),

    #[error("{0}")]
    Message(String),

    #[error("io error: {0}")]
    IoError(#[from] std::io::Error),
}
