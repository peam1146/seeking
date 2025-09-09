mod commands;
mod config;
mod db;
mod error;
mod transcribe_pool;
mod transcriber;
use error::Result;

use poise::serenity_prelude as serenity;

use serenity::{
    async_trait,
    client::{Client, EventHandler},
    model::gateway::Ready,
    prelude::GatewayIntents,
};

use songbird::{
    Config, SerenityInit,
    driver::{Channels, DecodeMode, SampleRate},
};

use crate::transcribe_pool::TranscribePool;
use crate::transcriber::OpenAIWhisperTranscriber;
use crate::{
    commands::{join, leave, ping, register},
    transcriber::OpenAIChatTranscriber,
};
use std::sync::Arc;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _: serenity::Context, ready: Ready) {
        tracing::info!("{} is connected!", ready.user.name);
    }
}
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let config = config::AppConfig::load()?;

    // Configure the client with your Discord bot token in the environment.
    let token = config.discord_token.clone();

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![register(), join(), leave(), ping()],
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: Some("!".to_string()),
                ..Default::default()
            },
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;

                // Create transcriber from API key
                let api_key = config.openai.api_key.clone();
                let transcriber: Arc<dyn transcriber::TranscriberTrait> = match config
                    .transcriber
                    .kind
                {
                    config::TranscriberKind::Whisper => {
                        Arc::new(OpenAIWhisperTranscriber::from_parts(
                            &api_key,
                            config.openai.base_url.as_deref(),
                            &config.transcriber.model,
                        ))
                    }
                    config::TranscriberKind::Chat => Arc::new(OpenAIChatTranscriber::from_parts(
                        &api_key,
                        config.openai.base_url.as_deref(),
                        &config.transcriber.model,
                    )),
                };
                // let transcriber = MockTranscriber::default();

                // Initialize DB
                let db = Arc::new(db::Database::new().await?);

                // Create pool with reasonable defaults (2-4 workers)
                let pool = TranscribePool::new(2, transcriber, db.clone());

                Ok(commands::Data::new(pool))
            })
        })
        .build();

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILD_VOICE_STATES
        | GatewayIntents::non_privileged();

    // Configure Songbird to decode incoming voice packets as mono 48k PCM i16.
    let songbird_config = Config::default()
        .decode_mode(DecodeMode::Decode)
        .decode_channels(Channels::Mono)
        .decode_sample_rate(SampleRate::Hz48000);

    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .framework(framework)
        .register_songbird_from_config(songbird_config)
        .await
        .expect("Err creating client");

    client.start().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::db;
    use chrono::{FixedOffset, TimeZone, Utc};
    #[tokio::test]
    async fn get_transcribe() {
        let db = db::Database::new().await.unwrap();
        let transcripts = db.get_transcripts().await.unwrap();
        for transcript in transcripts.iter() {
            let dt_utc = Utc
                .timestamp_opt(transcript.started_at, 0)
                .single()
                .unwrap();
            let bangkok = FixedOffset::east_opt(7 * 3600).unwrap();
            let local_dt = dt_utc.with_timezone(&bangkok);
            println!(
                "{} {}: {}",
                transcript.username,
                local_dt.format("%Y-%m-%d %H:%M"),
                transcript.text
            );
        }
    }
}
