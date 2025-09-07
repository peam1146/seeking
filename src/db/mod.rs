use crate::error::Result;
use serde::{Deserialize, Serialize};
use surrealdb::{Surreal, engine::local::Mem};

pub struct Database {
    pub client: Surreal<surrealdb::engine::local::Db>,
}

impl Database {
    pub async fn new() -> Result<Self> {
        let client = Surreal::new::<Mem>(()).await?;
        Ok(Self { client: client })
    }

    pub async fn store_transcript(&self, data: Transcript) -> Result<()> {
        self.client
            .query("CREATE transcript CONTENT $data")
            .bind(("data", data))
            .await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transcript {
    pub guild_id: u64,
    pub channel_id: Option<u64>,
    pub user_id: u64,
    pub username: String,
    pub started_at: i64,
    pub ended_at: i64,
    pub file_path: String,
    pub text: String,
    pub created_at: i64,
}
