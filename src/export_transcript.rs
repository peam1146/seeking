mod commands;
mod config;
mod db;
mod error;
mod transcribe_pool;
mod transcriber;

use crate::error::Result;
use chrono::{FixedOffset, TimeZone, Utc};
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() -> Result<()> {
    let db = db::Database::new().await?;
    let transcripts = db.get_transcripts().await?;
    // create file for save transcript
    let mut file = tokio::fs::File::create("transcripts.txt").await?;

    for transcript in transcripts.iter() {
        let dt_utc = Utc
            .timestamp_opt(transcript.started_at, 0)
            .single()
            .unwrap();
        let bangkok = FixedOffset::east_opt(7 * 3600).unwrap();
        let local_dt = dt_utc.with_timezone(&bangkok);
        file.write_all(
            format!(
                "{}: {}\n\n",
                local_dt.format("%Y-%m-%d %H:%M"),
                transcript.text
            )
            .as_bytes(),
        )
        .await?;
    }
    Ok(())
}
