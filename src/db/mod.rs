mod txt;
use crate::error::Result;
use serde::{Deserialize, Serialize};
use surrealdb::{Surreal, engine::local::RocksDb};
pub use txt::Txt;

#[derive(Clone)]
pub struct Database {
    pub client: Surreal<surrealdb::engine::local::Db>,
}

impl Database {
    pub async fn new() -> Result<Self> {
        let client = Surreal::new::<RocksDb>("./seeking.db").await?;
        client.use_ns("seeking").use_db("seeking").await?;
        Ok(Self { client: client })
    }

    pub async fn store_transcript(&self, data: Transcript) -> Result<()> {
        self.client
            .query("CREATE transcript CONTENT $data")
            .bind(("data", data))
            .await?;
        Ok(())
    }

    pub async fn get_previous_transcripts(
        &self,
        guild_id: u64,
        channel_id: Option<u64>,
        limit: usize,
    ) -> Result<Vec<Transcript>> {
        let mut res = self
            .client
            .query("SELECT * FROM transcript WHERE guild_id = $guild_id AND channel_id = $channel_id ORDER BY started_at DESC LIMIT $limit")
            .bind(("guild_id", guild_id))
            .bind(("channel_id", channel_id))
            .bind(("limit", limit))
            .await?;
        let res: Vec<Transcript> = res.take(0)?;
        Ok(res)
    }

    pub async fn get_transcripts(&self) -> Result<Vec<Transcript>> {
        let mut res = self
            .client
            .query("SELECT * FROM transcript ORDER BY started_at DESC")
            .await?;
        let res: Vec<Transcript> = res.take(0)?;
        Ok(res)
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
