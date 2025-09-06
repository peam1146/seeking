use thiserror::Error;

use crate::config;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("config error: {0}")]
    ConfigError(#[from] config::Error),

    #[error("serenity error: {0}")]
    SerenityError(#[from] serenity::Error),
}
