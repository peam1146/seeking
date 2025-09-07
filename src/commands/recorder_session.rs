use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{path::Path, path::PathBuf, sync::Arc};

use dashmap::DashMap;
use songbird::model::id::UserId;

// A minimal sink interface so we can mock writing in tests.
#[cfg_attr(test, mockall::automock)]
pub trait SampleSink: Send + Sync {
    fn send(&self, samples: &[i16]);
    fn close(&self);
}

#[cfg_attr(test, mockall::automock)]
pub trait SampleSinkFactory: Send + Sync {
    fn create_user_sink(
        &self,
        root_dir: &Path,
        user: UserId,
        username: &str,
        sample_rate: u32,
        channels: u16,
    ) -> Arc<dyn SampleSink>;

    fn create_main_sink(
        &self,
        root_dir: &Path,
        sample_rate: u32,
        channels: u16,
    ) -> Arc<dyn SampleSink>;
}

#[derive(Clone, Debug)]
pub struct User {
    pub id: UserId,
    pub name: String,
}

pub struct RecorderSession {
    root_dir: PathBuf,
    ssrc_to_user: DashMap<u32, User>,
    tracks: DashMap<UserId, Arc<dyn SampleSink>>,
    main_sink: Option<Arc<dyn SampleSink>>,
    sample_rate: u32,
    channels: u16,
    last_activity: DashMap<UserId, Instant>,
    silence_timeout_ms: AtomicU64,
    sink_factory: Arc<dyn SampleSinkFactory>,
}

impl RecorderSession {
    pub fn new(root_dir: PathBuf, sample_rate: u32, channels: u16, with_main_track: bool) -> Self {
        Self::new_with_factory(
            root_dir,
            sample_rate,
            channels,
            with_main_track,
            Arc::new(WavSinkFactory),
        )
    }

    pub fn new_with_factory(
        root_dir: PathBuf,
        sample_rate: u32,
        channels: u16,
        with_main_track: bool,
        sink_factory: Arc<dyn SampleSinkFactory>,
    ) -> Self {
        let main_sink = if with_main_track {
            Some(sink_factory.create_main_sink(&root_dir, sample_rate, channels))
        } else {
            None
        };

        Self {
            root_dir,
            ssrc_to_user: DashMap::new(),
            tracks: DashMap::new(),
            main_sink,
            sample_rate,
            channels,
            last_activity: DashMap::new(),
            // Default 1 seconds; configurable via set_silence_timeout.
            silence_timeout_ms: AtomicU64::new(1_000),
            sink_factory,
        }
    }

    pub fn map_ssrc(&self, ssrc: u32, user_id: UserId, username: impl Into<String>) {
        self.ssrc_to_user.insert(
            ssrc,
            User {
                id: user_id,
                name: username.into(),
            },
        );
    }

    // pub fn get_user(&self, ssrc: u32) -> Option<User> {
    //     self.ssrc_to_user.get(&ssrc).map(|e| e.value().clone())
    // }

    pub fn push_samples_to_main(&self, samples: &[i16]) {
        if let Some(main_sink) = &self.main_sink {
            main_sink.send(samples);
        }
    }

    pub fn get_or_create_track(&self, user: &UserId, username: &str) -> Arc<dyn SampleSink> {
        if let Some(h) = self.tracks.get(user) {
            return h.clone();
        }

        let sink = self.sink_factory.create_user_sink(
            &self.root_dir,
            *user,
            username,
            self.sample_rate,
            self.channels,
        );
        self.tracks.insert(*user, sink.clone());
        sink
    }

    pub fn push_samples_for_ssrc(&self, ssrc: u32, samples: &[i16]) {
        // Resolve SSRC -> UserId; if unknown (mapping not arrived yet), skip this chunk.
        self.push_samples_to_main(samples);
        if let Some(entry) = self.ssrc_to_user.get(&ssrc) {
            // Update last activity for silence tracking.
            self.last_activity.insert(entry.id, Instant::now());
            let sink = self.get_or_create_track(&entry.id, &entry.name);
            sink.send(samples);
        }
    }

    /// Set the silence timeout; when no packets are received for this duration, a user's
    /// current sink/file will be closed. On next packet, a new file will be opened.
    pub fn set_silence_timeout(&self, dur: Duration) {
        self.silence_timeout_ms
            .store(dur.as_millis() as u64, Ordering::SeqCst);
    }

    /// Should be called periodically (e.g., once per VoiceTick) to rotate files for users
    /// who have been silent longer than the configured timeout.
    pub fn on_tick(&self) {
        let timeout = Duration::from_millis(self.silence_timeout_ms.load(Ordering::SeqCst));
        if timeout.is_zero() {
            return;
        }
        let now = Instant::now();
        let mut to_close: Vec<UserId> = Vec::new();
        for entry in self.last_activity.iter() {
            let last = *entry.value();
            if now.duration_since(last) >= timeout {
                to_close.push(*entry.key());
            }
        }
        for uid in to_close {
            self.close_user(uid);
            let _ = self.last_activity.remove(&uid);
        }
    }

    pub fn close_user(&self, user: UserId) {
        if let Some((_, sink)) = self.tracks.remove(&user) {
            sink.close();
        }
    }

    pub fn close_all(&self) {
        // Remove all tracks, closing their sinks so writer threads exit.
        let keys: Vec<_> = self.tracks.iter().map(|e| *e.key()).collect();
        for key in keys {
            if let Some((_, sink)) = self.tracks.remove(&key) {
                sink.close();
            }
        }
        if let Some(sink) = &self.main_sink {
            sink.close();
        }
    }
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

// =============================
// Production sink implementation
// =============================

struct WavSinkFactory;

impl SampleSinkFactory for WavSinkFactory {
    fn create_user_sink(
        &self,
        root_dir: &Path,
        user: UserId,
        username: &str,
        sample_rate: u32,
        channels: u16,
    ) -> Arc<dyn SampleSink> {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let filename = if username.is_empty() {
            format!("user_{}_{}.wav", user.0, ts)
        } else {
            format!("user_{}_{}_{}.wav", user.0, sanitize(username), ts)
        };
        let path = root_dir.join(filename);
        ThreadedWavSink::new(path, sample_rate, channels)
    }

    fn create_main_sink(
        &self,
        root_dir: &Path,
        sample_rate: u32,
        channels: u16,
    ) -> Arc<dyn SampleSink> {
        let path = root_dir.join("main.wav");
        ThreadedWavSink::new(path, sample_rate, channels)
    }
}

enum Msg {
    Data(Vec<i16>),
    Close,
}

struct ThreadedWavSink {
    tx: std::sync::mpsc::Sender<Msg>,
}

impl ThreadedWavSink {
    fn new(path: PathBuf, sample_rate: u32, channels: u16) -> Arc<dyn SampleSink> {
        let (tx, rx) = std::sync::mpsc::channel::<Msg>();
        std::thread::spawn(move || {
            let display_path = path.display().to_string();
            let spec = hound::WavSpec {
                channels,
                sample_rate,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let mut writer = hound::WavWriter::create(path, spec).expect("create wav");
            while let Ok(msg) = rx.recv().as_ref() {
                match msg {
                    Msg::Data(chunk) => {
                        for s in chunk {
                            let _ = writer.write_sample(*s);
                        }
                    }
                    Msg::Close => break,
                }
            }
            println!("Finalizing ... {}", display_path);
            let _ = writer.flush();
            let _ = writer.finalize();
            println!("Finalized {}", display_path);
        });
        Arc::new(ThreadedWavSink { tx })
    }
}

impl SampleSink for ThreadedWavSink {
    fn send(&self, samples: &[i16]) {
        let _ = self.tx.send(Msg::Data(samples.to_vec()));
    }

    fn close(&self) {
        let _ = self.tx.send(Msg::Close);
    }
}

// =============================
// Tests
// =============================

#[cfg(test)]
mod tests {
    use super::*;
    fn make_user_id(id: u64) -> UserId {
        UserId(id)
    }

    #[test]
    fn push_samples_for_ssrc_sends_to_user_and_main() {
        let root = PathBuf::from("/tmp/test_records");
        let user = make_user_id(123);

        // Mocks
        let mut mock_user_sink = MockSampleSink::new();
        mock_user_sink.expect_send().times(1).return_const(());
        let user_sink: Arc<dyn SampleSink> = Arc::new(mock_user_sink);

        let mut mock_main_sink = MockSampleSink::new();
        mock_main_sink.expect_send().times(1).return_const(());
        let main_sink: Arc<dyn SampleSink> = Arc::new(mock_main_sink);

        let mut factory = MockSampleSinkFactory::new();
        factory
            .expect_create_main_sink()
            .returning(move |_, _, _| main_sink.clone());
        factory
            .expect_create_user_sink()
            .withf(move |_, u, name, _, _| *u == user && name == "alice")
            .returning(move |_, _, _, _, _| user_sink.clone());

        let session = RecorderSession::new_with_factory(root, 48_000, 1, true, Arc::new(factory));
        session.map_ssrc(42, user, "alice");

        session.push_samples_for_ssrc(42, &[1, 2, 3]);
    }

    #[test]
    fn get_or_create_track_cached_and_close_user_rotates() {
        let root = PathBuf::from("/tmp/test_records");
        let user = make_user_id(999);

        // Create sinks and record calls
        let user_calls = Arc::new(std::sync::Mutex::new(0usize));
        let user_calls_clone = user_calls.clone();

        let mut mock_user_sink = MockSampleSink::new();
        mock_user_sink.expect_send().times(2).returning(move |_| {
            *user_calls_clone.lock().unwrap() += 1;
        });
        mock_user_sink.expect_close().times(1).return_const(());
        let user_sink: Arc<dyn SampleSink> = Arc::new(mock_user_sink);

        let mut mock_main_sink = MockSampleSink::new();
        mock_main_sink.expect_send().return_const(());
        let main_sink: Arc<dyn SampleSink> = Arc::new(mock_main_sink);

        let mut factory = MockSampleSinkFactory::new();
        // main sink once
        factory
            .expect_create_main_sink()
            .times(1)
            .returning(move |_, _, _| main_sink.clone());
        // user sink twice: before and after close_user
        let user_sink_clone1 = user_sink.clone();
        // let user_sink_clone2 = user_sink.clone();
        factory
            .expect_create_user_sink()
            .times(2)
            .returning(move |_, _, _, _, _| {
                // Return clones so session can hold independent Arcs (the same mock)
                user_sink_clone1.clone()
            });

        let session = RecorderSession::new_with_factory(root, 48_000, 1, true, Arc::new(factory));
        session.map_ssrc(7, user, "alice");

        // First write uses first sink
        session.push_samples_for_ssrc(7, &[1, 2, 3]);
        // Close triggers close() on sink and removal
        session.close_user(user);
        // Second write creates another sink (mock), increments send
        session.push_samples_for_ssrc(7, &[4, 5]);

        assert_eq!(*user_calls.lock().unwrap(), 2);
    }

    #[test]
    fn close_all_closes_everything() {
        let root = PathBuf::from("/tmp/test_records");
        let user = make_user_id(1);

        let mut mock_user_sink = MockSampleSink::new();
        mock_user_sink.expect_send().times(1).return_const(());
        mock_user_sink.expect_close().times(1).return_const(());
        let user_sink: Arc<dyn SampleSink> = Arc::new(mock_user_sink);

        let mut mock_main_sink = MockSampleSink::new();
        mock_main_sink.expect_send().times(1).return_const(());
        mock_main_sink.expect_close().times(1).return_const(());
        let main_sink: Arc<dyn SampleSink> = Arc::new(mock_main_sink);

        let mut factory = MockSampleSinkFactory::new();
        factory
            .expect_create_main_sink()
            .times(1)
            .returning(move |_, _, _| main_sink.clone());
        factory
            .expect_create_user_sink()
            .times(1)
            .returning(move |_, _, _, _, _| user_sink.clone());

        let session = RecorderSession::new_with_factory(root, 48_000, 1, true, Arc::new(factory));
        session.map_ssrc(1, user, "u");
        session.push_samples_for_ssrc(1, &[1]);

        session.close_all();
    }
}
