use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use poise::serenity_prelude as serenity;

use serenity::async_trait;
use songbird::{
    Event, EventContext, EventHandler as VoiceEventHandler,
    events::context_data::DisconnectData,
    model::payload::{ClientDisconnect, Speaking},
};

use crate::commands::recorder_session::RecorderSession;
use crate::transcribe_pool::SubmitClosedChunk;

#[derive(Clone)]
pub struct Receiver {
    session: Arc<RecorderSession>,
    last_tick_was_empty: Arc<AtomicBool>,
    serenity_context: serenity::Context,
    pool: Option<Arc<dyn SubmitClosedChunk>>, // Optional to allow wiring in a later task
}

impl Receiver {
    pub fn new(session: Arc<RecorderSession>, serenity_context: serenity::Context) -> Self {
        Self {
            session,
            last_tick_was_empty: Arc::new(AtomicBool::new(true)),
            serenity_context,
            pool: None,
        }
    }

    pub fn new_with_pool(
        session: Arc<RecorderSession>,
        serenity_context: serenity::Context,
        pool: Arc<dyn SubmitClosedChunk>,
    ) -> Self {
        Self {
            session,
            last_tick_was_empty: Arc::new(AtomicBool::new(true)),
            serenity_context,
            pool: Some(pool),
        }
    }
}

#[async_trait]
impl VoiceEventHandler for Receiver {
    async fn act(&self, ctx: &EventContext<'_>) -> Option<Event> {
        use EventContext as Ctx;
        match ctx {
            Ctx::SpeakingStateUpdate(Speaking {
                speaking,
                ssrc,
                user_id,
                ..
            }) => {
                // Discord voice calls use RTP, where every sender uses a randomly allocated
                // *Synchronisation Source* (SSRC) to allow receivers to tell which audio
                // stream a received packet belongs to. As this number is not derived from
                // the sender's user_id, only Discord Voice Gateway messages like this one
                // inform us about which random SSRC a user has been allocated. Future voice
                // packets will contain *only* the SSRC.
                //
                // You can implement logic here so that you can differentiate users'
                // SSRCs and map the SSRC to the User ID and maintain this state.
                // Using this map, you can map the `ssrc` in `voice_packet`
                // to the user ID and handle their audio packets separately.
                tracing::info!(
                    "Speaking state update: user {:?} has SSRC {:?}, using {:?}",
                    user_id,
                    ssrc,
                    speaking,
                );

                if let Some(uid) = user_id {
                    // Resolve a display name from cache; fall back to HTTP once if needed.
                    let serenity_uid = serenity::model::id::UserId::new(uid.0);
                    let name = self
                        .serenity_context
                        .cache
                        .user(serenity_uid)
                        .map(|u| u.name.clone())
                        .unwrap_or(
                            self.serenity_context
                                .http
                                .get_user(serenity_uid)
                                .await
                                .map(|u| u.name.clone())
                                .unwrap_or_default(),
                        );

                    self.session.map_ssrc(*ssrc, *uid, name);
                }
            }
            Ctx::VoiceTick(tick) => {
                // Rotate user files that have been silent too long and collect closed chunks.
                let chunks = self.session.on_tick_collect();
                if !chunks.is_empty() {
                    for chunk in chunks {
                        if let Some(pool) = &self.pool {
                            let path_display = chunk.path.display().to_string();
                            let guild_id = chunk.guild_id;
                            let user_id = chunk.user_id;
                            if let Err(e) = pool.submit_chunk(chunk) {
                                tracing::warn!(
                                    guild_id = guild_id,
                                    user_id = user_id,
                                    path = %path_display,
                                    error = %e,
                                    "Transcribe pool submit failed (tick)"
                                );
                            }
                        } else {
                            tracing::debug!(
                                "No transcribe pool configured; dropping closed chunk on tick"
                            );
                        }
                    }
                }
                let speaking = tick.speaking.len();
                let total_participants = tick.speaking.len() + tick.silent.len();
                let last_tick_was_empty = self.last_tick_was_empty.load(Ordering::SeqCst);

                if speaking == 0 && !last_tick_was_empty {
                    tracing::info!("No speakers");
                    self.last_tick_was_empty.store(true, Ordering::SeqCst);
                } else if speaking != 0 {
                    self.last_tick_was_empty.store(false, Ordering::SeqCst);
                    tracing::info!("Voice tick ({speaking}/{total_participants} live):");

                    // Forward samples to session per-SSRC.
                    for (ssrc, data) in &tick.speaking {
                        if let Some(decoded_voice) = data.decoded_voice.as_ref() {
                            tracing::info!("decoded_voice len: {}", decoded_voice.len());
                            self.session.push_samples_for_ssrc(*ssrc, decoded_voice);
                        }
                    }
                }
            }
            Ctx::ClientDisconnect(ClientDisconnect { user_id, .. }) => {
                // Close and collect this user's chunk and submit to pool.
                if let Some(chunk) = self.session.close_user_collect(*user_id) {
                    if let Some(pool) = &self.pool {
                        let path_display = chunk.path.display().to_string();
                        let guild_id = chunk.guild_id;
                        let uid = chunk.user_id;
                        if let Err(e) = pool.submit_chunk(chunk) {
                            tracing::warn!(
                                guild_id = guild_id,
                                user_id = uid,
                                path = %path_display,
                                error = %e,
                                "Transcribe pool submit failed (client disconnect)"
                            );
                        }
                    } else {
                        tracing::debug!(
                            "No transcribe pool configured; dropping closed chunk on client disconnect"
                        );
                    }
                }
            }
            Ctx::DriverDisconnect(DisconnectData { .. }) => {
                // Close all and submit all resulting chunks to pool.
                let chunks = self.session.close_all_collect();
                for chunk in chunks {
                    if let Some(pool) = &self.pool {
                        let path_display = chunk.path.display().to_string();
                        let guild_id = chunk.guild_id;
                        let uid = chunk.user_id;
                        if let Err(e) = pool.submit_chunk(chunk) {
                            tracing::warn!(
                                guild_id = guild_id,
                                user_id = uid,
                                path = %path_display,
                                error = %e,
                                "Transcribe pool submit failed (driver disconnect)"
                            );
                        }
                    } else {
                        tracing::debug!(
                            "No transcribe pool configured; dropping closed chunks on driver disconnect"
                        );
                    }
                }
            }
            _ => {
                // We won't be registering this struct for any more event classes.
                unimplemented!()
            }
        }

        None
    }
}
