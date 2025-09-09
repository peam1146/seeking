use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use crate::commands::ClosedChunk;
use crate::db::{self, Transcript};
use crate::error::Result;
use crate::transcriber::{TranscribeContext, TranscriberTrait};

/// Message types for TranscribePool workers
enum Msg {
    Task(ClosedChunk),
    Shutdown,
}

#[serenity::async_trait]
pub trait TranscriptStore: Send + Sync + 'static {
    async fn store_transcript(&self, data: Transcript) -> Result<()>;
    async fn get_previous_transcripts(
        &self,
        guild_id: u64,
        channel_id: Option<u64>,
        limit: usize,
    ) -> Result<Vec<Transcript>>;
}

#[serenity::async_trait]
impl TranscriptStore for db::Database {
    async fn store_transcript(&self, data: Transcript) -> Result<()> {
        db::Database::store_transcript(self, data).await
    }
    async fn get_previous_transcripts(
        &self,
        guild_id: u64,
        channel_id: Option<u64>,
        limit: usize,
    ) -> Result<Vec<Transcript>> {
        db::Database::get_previous_transcripts(self, guild_id, channel_id, limit).await
    }
}

/// A minimal, non-generic trait to allow submitting `ClosedChunk` tasks.
/// This is used by event handlers (e.g., `Receiver`) to avoid carrying generics.
#[serenity::async_trait]
pub trait SubmitClosedChunk: Send + Sync + 'static {
    fn submit_chunk(&self, chunk: ClosedChunk) -> Result<()>;
}

#[serenity::async_trait]
impl<T, D> SubmitClosedChunk for TranscribePool<T, D>
where
    T: TranscriberTrait + Clone + 'static,
    D: TranscriptStore,
{
    fn submit_chunk(&self, chunk: ClosedChunk) -> Result<()> {
        // Delegate to the pool's submit() which is non-blocking (try_send)
        TranscribePool::<T, D>::submit(self, chunk)
    }
}

/// TranscribePool: multi-threaded pool consuming ClosedChunk tasks and writing results to DB
pub struct TranscribePool<T, D>
where
    T: TranscriberTrait + Clone + 'static,
    D: TranscriptStore,
{
    tx: std::sync::mpsc::Sender<Msg>,
    _marker: std::marker::PhantomData<(T, D)>,
}

impl<T, D> TranscribePool<T, D>
where
    T: TranscriberTrait + Clone + 'static,
    D: TranscriptStore,
{
    /// Create a new pool
    /// - workers: number of worker threads
    /// - transcriber: cloned into each worker
    /// - db: Arc to database clone per worker
    pub fn new(workers: usize, transcriber: T, db: Arc<D>) -> Arc<Self> {
        // Use an unbounded channel so submissions never get rejected; callers won't block.
        // This trades memory safety for guaranteed queuing. Consider adding backpressure later if needed.
        let (tx, rx_inner) = std::sync::mpsc::channel::<Msg>();
        let rx = Arc::new(Mutex::new(rx_inner));

        let mut worker_handles = Vec::with_capacity(workers);
        for idx in 0..workers {
            let rx_cloned: Arc<Mutex<std::sync::mpsc::Receiver<Msg>>> = rx.clone();
            let db_cloned = db.clone();
            let transcriber_cloned = transcriber.clone();

            let handle = thread::spawn(move || {
                // One Tokio runtime per worker (current-thread is fine)
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("create tokio runtime");

                loop {
                    // Acquire a task (hold the lock only for the recv call)
                    let msg = {
                        let guard = rx_cloned.lock().expect("lock rx");
                        // Blocking recv — only one worker will block; others stay idle until a message arrives
                        guard.recv()
                    };

                    match msg {
                        Ok(Msg::Task(chunk)) => {
                            let path_display = chunk.path.display().to_string();
                            tracing::info!(worker = idx, path = %path_display, "Start transcribing");
                            let started = Instant::now();

                            let transcriber_ref = transcriber_cloned.clone();
                            let db_ref = db_cloned.clone();
                            let path_for_async = path_display.clone();

                            let fut = async move {
                                let transcribe_context = db_ref
                                    .get_previous_transcripts(chunk.guild_id, chunk.channel_id, 10)
                                    .await
                                    .ok()
                                    .map(move |t| TranscribeContext {
                                        prev_transcripts: t
                                            .iter()
                                            .map(|t| t.text.clone())
                                            .collect::<Vec<_>>(),
                                        background: None,
                                    });
                                match transcriber_ref
                                    .transcribe_file_text(&chunk.path, transcribe_context)
                                    .await
                                {
                                    Ok(text) => {
                                        tracing::info!(worker = idx, path = %path_for_async, text = %text, "Transcribed");
                                        let record = Transcript {
                                            guild_id: chunk.guild_id,
                                            channel_id: chunk.channel_id,
                                            user_id: chunk.user_id,
                                            username: chunk.username,
                                            started_at: chunk.started_at as i64,
                                            ended_at: chunk.ended_at as i64,
                                            file_path: chunk.path.display().to_string(),
                                            text,
                                            created_at: chrono::Utc::now().timestamp(),
                                        };
                                        if let Err(e) = db_ref.store_transcript(record).await {
                                            tracing::error!(worker = idx, path = %path_for_async, error = %e, "DB store_transcript failed");
                                        }
                                    }
                                    Err(e) => {
                                        tracing::error!(worker = idx, path = %path_for_async, error = %e, "Transcription failed");
                                    }
                                }
                            };

                            rt.block_on(fut);

                            let dur = started.elapsed();
                            tracing::info!(worker = idx, path = %path_display, ms = %dur.as_millis(), "Finished transcribing");

                            // Optional: rate limit small sleep for API politeness
                            // thread::sleep(Duration::from_millis(0));
                        }
                        Ok(Msg::Shutdown) => {
                            tracing::info!(worker = idx, "Shutdown received");
                            break;
                        }
                        Err(_) => {
                            // Sender dropped; exit gracefully
                            tracing::info!(worker = idx, "Channel closed; worker exiting");
                            break;
                        }
                    }
                }
            });

            worker_handles.push(handle);
        }

        Arc::new(Self {
            tx,
            _marker: std::marker::PhantomData,
        })
    }

    /// Submit a ClosedChunk for transcription. Always queues unless the channel is disconnected.
    pub fn submit(&self, chunk: ClosedChunk) -> Result<()> {
        self.tx
            .send(Msg::Task(chunk))
            .map_err(|e| crate::error::Error::Message(format!("queue disconnected: {e}")))
    }
}

// =============================
// Tests
// =============================

#[cfg(test)]
mod tests {
    use crate::transcriber::TranscribeContext;

    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    #[derive(Clone, Default)]
    struct FakeTranscriber;

    #[serenity::async_trait]
    impl TranscriberTrait for FakeTranscriber {
        async fn transcribe_file_text(
            &self,
            path: &std::path::Path,
            _context: Option<TranscribeContext>,
        ) -> Result<String> {
            Ok(format!("TX:{}", path.display()))
        }
    }

    struct FakeDb {
        items: Mutex<Vec<Transcript>>,
        count: AtomicUsize,
    }

    impl FakeDb {
        fn new() -> Self {
            Self {
                items: Mutex::new(Vec::new()),
                count: AtomicUsize::new(0),
            }
        }
    }

    #[serenity::async_trait]
    impl TranscriptStore for FakeDb {
        async fn store_transcript(&self, data: Transcript) -> Result<()> {
            self.count.fetch_add(1, Ordering::SeqCst);
            self.items.lock().unwrap().push(data);
            Ok(())
        }

        async fn get_previous_transcripts(
            &self,
            guild_id: u64,
            channel_id: Option<u64>,
            limit: usize,
        ) -> Result<Vec<Transcript>> {
            let items = self.items.lock().unwrap();
            let mut res = items
                .iter()
                .filter(|t| t.guild_id == guild_id && t.channel_id == channel_id)
                .take(limit)
                .cloned()
                .collect::<Vec<_>>();
            res.reverse();
            Ok(res)
        }
    }

    fn make_chunk(i: u64) -> ClosedChunk {
        ClosedChunk {
            guild_id: 1,
            channel_id: Some(2),
            user_id: i,
            username: format!("u{i}"),
            started_at: i as u64,
            ended_at: i as u64 + 1,
            path: PathBuf::from(format!("/tmp/f{i}.wav")),
        }
    }
    #[test]
    fn queues_even_with_no_workers() {
        let transcriber = FakeTranscriber::default();
        let db = Arc::new(FakeDb::new());
        // No workers; unbounded queue should still accept submissions
        let pool = TranscribePool::<FakeTranscriber, FakeDb>::new(0, transcriber, db.clone());

        // Multiple submits should succeed
        pool.submit(make_chunk(1)).expect("first submit ok");
        pool.submit(make_chunk(2)).expect("second submit ok");
        pool.submit(make_chunk(3)).expect("third submit ok");

        // Ensure DB has not been written to since there are no workers
        let items = db.items.lock().unwrap();
        assert!(items.is_empty());
    }
}
