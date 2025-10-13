use serde::{Deserialize, Serialize};

use crate::db::Transcript;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Txt();

impl Txt {
    // implement store_transcript and get_previous_transcripts
    pub async fn store_transcript(&self, data: Transcript) -> crate::error::Result<()> {
        Ok(())
    }
    pub async fn get_previous_transcripts(
        &self,
        guild_id: u64,
        channel_id: Option<u64>,
        limit: usize,
    ) -> crate::error::Result<Vec<Transcript>> {
        Ok(vec![])
    }
}
