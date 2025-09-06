use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use poise::serenity_prelude as serenity;

use serenity::async_trait;
use songbird::{
    Event, EventContext, EventHandler as VoiceEventHandler,
    model::payload::{ClientDisconnect, Speaking},
    packet::Packet,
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
                println!(
                    "Speaking state update: user {:?} has SSRC {:?}, using {:?}",
                    user_id, ssrc, speaking,
                );

                if let Some(user) = user_id {
                    self.session.map_ssrc(*ssrc, *user);
                }
            }
            Ctx::VoiceTick(tick) => {
                let speaking = tick.speaking.len();
                let last_tick_was_empty = self.last_tick_was_empty.load(Ordering::SeqCst);

                if speaking == 0 && !last_tick_was_empty {
                    println!("No speakers");
                    self.last_tick_was_empty.store(true, Ordering::SeqCst);
                } else if speaking != 0 {
                    self.last_tick_was_empty.store(false, Ordering::SeqCst);
                    // println!("Voice tick ({speaking}/{total_participants} live):");

                    // Forward samples to session per-SSRC.
                    for (ssrc, data) in &tick.speaking {
                        if let Some(decoded_voice) = data.decoded_voice.as_ref() {
                            let user_id = self.session.get_user_id(*ssrc).unwrap();
                            let username = self
                                .serenity_context
                                .cache
                                .user(user_id.0)
                                .map(|u| u.name.clone())
                                .unwrap_or(
                                    self.serenity_context
                                        .http
                                        .get_user(user_id.0.into())
                                        .await
                                        .map(|u| u.name)
                                        .unwrap_or_default(),
                                );
                            println!("User {}: is speaking", username);
                            self.session
                                .push_samples_for_ssrc(*ssrc, decoded_voice, &username);
                        }
                    }
                }
            }
            Ctx::RtpPacket(packet) => {
                // An event which fires for every received audio packet,
                // containing the decoded data.
                let rtp = packet.rtp();
                println!(
                    "Received voice packet from SSRC {}, sequence {}, timestamp {} -- {}B long",
                    rtp.get_ssrc(),
                    rtp.get_sequence().0,
                    rtp.get_timestamp().0,
                    rtp.payload().len()
                );
            }
            Ctx::RtcpPacket(data) => {
                // An event which fires for every received rtcp packet,
                // containing the call statistics and reporting information.
                println!("RTCP packet received: {:?}", data.packet);
            }
            Ctx::ClientDisconnect(ClientDisconnect { user_id, .. }) => {
                self.session.close_user(*user_id);
            }
            _ => {
                // We won't be registering this struct for any more event classes.
                unimplemented!()
            }
        }

        None
    }
}
