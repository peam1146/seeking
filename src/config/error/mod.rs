use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("failed to load config")]
    Load(#[from] std::io::Error),

    #[error("failed to parse config")]
    Parse(#[from] serde_yaml::Error),
}
