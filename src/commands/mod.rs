mod receiver;
mod recorder_session;

pub use recorder_session::ClosedChunk;
use std::sync::Arc;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use dashmap::DashMap;
use poise::command;
use poise::serenity_prelude as serenity;
use receiver::Receiver;

use serenity::prelude::Mentionable;

use serenity::model::id::GuildId;
use songbird::CoreEvent;

pub struct Data {
    recorder_sessions: DashMap<GuildId, Arc<recorder_session::RecorderSession>>,
    pool: Arc<dyn crate::transcribe_pool::SubmitClosedChunk>,
}

impl Data {
    pub fn new(pool: Arc<dyn crate::transcribe_pool::SubmitClosedChunk>) -> Self {
        Self {
            recorder_sessions: DashMap::new(),
            pool,
        }
    }
}

type PoiseError = Box<dyn std::error::Error + Send + Sync>;
type PoiseResult<T> = std::result::Result<T, PoiseError>;

type PoiseContext<'a> = poise::Context<'a, Data, PoiseError>;

#[command(prefix_command)]
pub async fn register(
    ctx: PoiseContext<'_>,
) -> std::result::Result<(), Box<dyn std::error::Error + Send + Sync>> {
    poise::builtins::register_application_commands_buttons(ctx).await?;
    ctx.reply("Registered").await?;
    Ok(())
}
#[command(slash_command)]
pub async fn join(ctx: PoiseContext<'_>) -> PoiseResult<()> {
    let guild_id = ctx.guild_id().unwrap();

    let manager = {
        let serenity_context = ctx.serenity_context();
        songbird::get(&serenity_context)
            .await
            .expect("Songbird Voice client placed in at initialisation.")
            .clone()
    };

    // Create a recording session for this guild if not already present.
    if ctx.data().recorder_sessions.contains_key(&guild_id) {
        check_msg(ctx.say("Already recording in this guild").await);
        return Ok(());
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let root_dir = PathBuf::from(format!("records/{}_{}", guild_id, ts));
    let _ = fs::create_dir_all(&root_dir);
    let session = Arc::new(recorder_session::RecorderSession::new_with_factory(
        root_dir,
        48_000,
        1,
        true,
        Arc::new(recorder_session::WavSinkFactory),
        guild_id.get(),
        None,
    ));
    ctx.data()
        .recorder_sessions
        .insert(guild_id, session.clone());

    // Some events relating to voice receive fire *while joining*.
    // We must make sure that any event handlers are installed before we attempt to join.
    {
        let handler_lock = manager.get_or_insert(guild_id);
        let mut handler = handler_lock.lock().await;

        let evt_receiver = Receiver::new_with_pool(
            session.clone(),
            ctx.serenity_context().clone(),
            ctx.data().pool.clone(),
        );

        handler.add_global_event(CoreEvent::SpeakingStateUpdate.into(), evt_receiver.clone());
        handler.add_global_event(CoreEvent::ClientDisconnect.into(), evt_receiver.clone());
        handler.add_global_event(CoreEvent::DriverDisconnect.into(), evt_receiver.clone());
        handler.add_global_event(CoreEvent::VoiceTick.into(), evt_receiver);
    }

    let channel_id = {
        let serenity_context = ctx.serenity_context();
        let guild = serenity_context.cache.guild(guild_id).unwrap();
        guild.voice_states.get(&ctx.author().id).unwrap().channel_id
    };

    if let Some(channel_id) = channel_id {
        if let Ok(_) = manager.join(guild_id, channel_id).await {
            check_msg(ctx.say(format!("Joined {}", channel_id.mention())).await);
        } else {
            // Although we failed to join, we need to clear out existing event handlers on the call.
            _ = manager.remove(guild_id).await;

            check_msg(ctx.say("Error joining the channel").await);
            // Clean up the session if join failed.
            let _ = ctx.data().recorder_sessions.remove(&guild_id);
        }
    } else {
        check_msg(ctx.say("You are not in a voice channel").await);
        // Clean up the session if not in a voice channel.
        let _ = ctx.data().recorder_sessions.remove(&guild_id);
    }

    Ok(())
}

#[command(slash_command)]
pub async fn leave(ctx: PoiseContext<'_>) -> PoiseResult<()> {
    let guild_id = ctx.guild_id().unwrap();

    let manager = songbird::get(ctx.serenity_context())
        .await
        .expect("Songbird Voice client placed in at initialisation.")
        .clone();

    let has_handler = manager.get(guild_id).is_some();

    if has_handler {
        if let Err(e) = manager.remove(guild_id).await {
            check_msg(ctx.say(format!("Failed: {:?}", e)).await);
        }

        check_msg(ctx.say("Left voice channel").await);
        // Finalize and remove the recording session for this guild.
        if let Some((_, session)) = ctx.data().recorder_sessions.remove(&guild_id) {
            session.close_all();
        }
    } else {
        check_msg(ctx.say("Not in a voice channel").await);
    }

    Ok(())
}

#[command(slash_command, prefix_command)]
pub async fn ping(ctx: PoiseContext<'_>) -> PoiseResult<()> {
    ctx.say("Pong!").await?;
    Ok(())
}

/// Checks that a message successfully sent; if not, then logs why to stdout.
fn check_msg<'a>(result: std::result::Result<poise::ReplyHandle<'a>, serenity::Error>) {
    if let Err(why) = result {
        tracing::error!("Error sending message: {:?}", why);
    }
}
