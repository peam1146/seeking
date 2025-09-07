mod commands;
mod config;
mod db;
mod error;
mod transcriber;
mod transcribe_pool;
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

use crate::commands::{join, leave, ping, register};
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
                Ok(commands::Data::new(db::Database::new().await?))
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
