use std::{path::PathBuf, sync::Arc};

use dashmap::DashMap;
use songbird::model::id::UserId;

pub struct RecorderSession {
    root_dir: PathBuf,
    ssrc_to_user: DashMap<u32, UserId>,
    tracks: DashMap<UserId, Arc<TrackHandle>>,
    main_track: Option<Arc<TrackHandle>>,
    sample_rate: u32,
    channels: u16,
}

pub struct TrackHandle {
    tx: std::sync::mpsc::Sender<Vec<i16>>,
}

impl RecorderSession {
    pub fn new(root_dir: PathBuf, sample_rate: u32, channels: u16, with_main_track: bool) -> Self {
        let main_track = if with_main_track {
            let (tx, rx) = std::sync::mpsc::channel::<Vec<i16>>();
            let path = root_dir.join("main.wav");

            let display_path = path.clone();
            std::thread::spawn(move || {
                let display_path = display_path.display();
                let spec = hound::WavSpec {
                    channels,
                    sample_rate,
                    bits_per_sample: 16,
                    sample_format: hound::SampleFormat::Int,
                };

                let mut writer = hound::WavWriter::create(path, spec).expect("create wav");
                while let Ok(chunk) = rx.recv() {
                    for s in chunk {
                        let _ = writer.write_sample(s);
                    }
                }

                println!("Finalizing ... {}", display_path);
                let _ = writer.flush();
                let _ = writer.finalize();
                println!("Finalized {}", display_path);
            });

            Some(Arc::new(TrackHandle { tx: tx }))
        } else {
            None
        };

        Self {
            root_dir,
            ssrc_to_user: DashMap::new(),
            tracks: DashMap::new(),
            main_track: main_track,
            sample_rate,
            channels,
        }
    }

    pub fn map_ssrc(&self, ssrc: u32, user: UserId) {
        self.ssrc_to_user.insert(ssrc, user);
    }

    pub fn get_user_id(&self, ssrc: u32) -> Option<UserId> {
        self.ssrc_to_user.get(&ssrc).map(|e| e.value().clone())
    }

    pub fn push_samples_to_main(&self, samples: &[i16]) {
        if let Some(main_track) = &self.main_track {
            let _ = main_track.tx.send(samples.to_vec());
        }
    }

    pub fn get_or_create_track(&self, user: &UserId, username: &str) -> Arc<TrackHandle> {
        if let Some(h) = self.tracks.get(user) {
            return h.clone();
        }

        let (tx, rx) = std::sync::mpsc::channel::<Vec<i16>>();
        let filename = if username.is_empty() {
            format!("user_{}.wav", user.0)
        } else {
            format!("user_{}_{}.wav", user.0, sanitize(username))
        };
        let path = self.root_dir.join(filename);

        let spec = hound::WavSpec {
            channels: self.channels,
            sample_rate: self.sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let display_path = path.clone();
        std::thread::spawn(move || {
            let display_path = display_path.display();
            let mut writer = hound::WavWriter::create(path, spec).expect("create wav");
            while let Ok(chunk) = rx.recv() {
                for s in chunk {
                    let _ = writer.write_sample(s);
                }
            }

            println!("Finalizing ... {}", display_path);
            let _ = writer.flush();
            let _ = writer.finalize();
            println!("Finalized {}", display_path);
        });

        let handle = Arc::new(TrackHandle { tx });
        self.tracks.insert(user.clone(), handle.clone());
        handle
    }

    pub fn push_samples_for_ssrc(&self, ssrc: u32, samples: &[i16], username: &str) {
        // Resolve SSRC -> UserId; if unknown (mapping not arrived yet), skip this chunk.
        self.push_samples_to_main(samples);
        if let Some(user_ref) = self.ssrc_to_user.get(&ssrc) {
            let track = self.get_or_create_track(&user_ref, &username);
            let _ = track.tx.send(samples.to_vec());
        }
    }

    pub fn close_user(&self, user: UserId) {
        if let Some((_, handle)) = self.tracks.remove(&user) {
            let _ = handle.tx.send(vec![]);
        }
    }

    pub fn close_all(&self) {
        // Remove all tracks, dropping their senders so receiver threads exit.
        let keys: Vec<_> = self.tracks.iter().map(|e| *e.key()).collect();
        for key in keys {
            if let Some((_, handle)) = self.tracks.remove(&key) {
                let _ = handle.tx.send(Vec::new());
            }
        }
    }
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}
