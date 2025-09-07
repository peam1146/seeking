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

#[derive(Clone)]
pub struct Receiver {
    session: Arc<RecorderSession>,
    last_tick_was_empty: Arc<AtomicBool>,
    serenity_context: serenity::Context,
}

impl Receiver {
    pub fn new(session: Arc<RecorderSession>, serenity_context: serenity::Context) -> Self {
        Self {
            session,
            last_tick_was_empty: Arc::new(AtomicBool::new(true)),
            serenity_context,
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
                // Rotate user files that have been silent too long.
                self.session.on_tick();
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
                            self.session.push_samples_for_ssrc(*ssrc, decoded_voice);
                        }
                    }
                }
            }
            Ctx::ClientDisconnect(ClientDisconnect { user_id, .. }) => {
                self.session.close_user(*user_id);
            }
            Ctx::DriverDisconnect(DisconnectData { .. }) => {
                self.session.close_all();
            }
            _ => {
                // We won't be registering this struct for any more event classes.
                unimplemented!()
            }
        }

        None
    }
}
