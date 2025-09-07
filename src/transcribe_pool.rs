use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use crate::commands::ClosedChunk;
use crate::db::{self, Transcript};
use crate::error::Result;
use crate::transcriber::TranscriberTrait;

/// Message types for TranscribePool workers
enum Msg {
    Task(ClosedChunk),
    Shutdown,
}

pub trait TranscriptStore: Send + Sync + 'static {
    async fn store_transcript(&self, data: Transcript) -> Result<()>;
}

impl TranscriptStore for db::Database {
    async fn store_transcript(&self, data: Transcript) -> Result<()> {
        db::Database::store_transcript(self, data).await
    }
}

/// A minimal, non-generic trait to allow submitting `ClosedChunk` tasks.
/// This is used by event handlers (e.g., `Receiver`) to avoid carrying generics.
pub trait SubmitClosedChunk: Send + Sync + 'static {
    fn submit_chunk(&self, chunk: ClosedChunk) -> Result<()>;
}

impl<T, D> SubmitClosedChunk for TranscribePool<T, D>
where
    T: TranscriberTrait + 'static,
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
    T: TranscriberTrait + 'static,
    D: TranscriptStore,
{
    tx: std::sync::mpsc::Sender<Msg>,
    rx: Arc<Mutex<std::sync::mpsc::Receiver<Msg>>>,
    workers: Mutex<Vec<std::thread::JoinHandle<()>>>,
    _marker: std::marker::PhantomData<(T, D)>,
}

impl<T, D> TranscribePool<T, D>
where
    T: TranscriberTrait + 'static,
    D: TranscriptStore,
{
    /// Create a new pool
    /// - workers: number of worker threads
    /// - capacity: (deprecated) previously used for bounded queues; now unbounded queue is used so this value is ignored
    /// - transcriber: cloned into each worker
    /// - db: Arc to database clone per worker
    pub fn new(workers: usize, capacity: usize, transcriber: T, db: Arc<D>) -> Arc<Self> {
        // Use an unbounded channel so submissions never get rejected; callers won't block.
        // This trades memory safety for guaranteed queuing. Consider adding backpressure later if needed.
        let (tx, rx_inner) = std::sync::mpsc::channel::<Msg>();
        let rx = Arc::new(Mutex::new(rx_inner));

        let mut worker_handles = Vec::with_capacity(workers);
        for idx in 0..workers {
            let rx_cloned = rx.clone();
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
                                match transcriber_ref.transcribe_file_text(&chunk.path).await {
                                    Ok(text) => {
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
            rx: rx.clone(), // Keep a clone of the channel Receiver in the pool
            workers: Mutex::new(worker_handles),
            _marker: std::marker::PhantomData,
        })
    }

    /// Submit a ClosedChunk for transcription. Always queues unless the channel is disconnected.
    pub fn submit(&self, chunk: ClosedChunk) -> Result<()> {
        self.tx
            .send(Msg::Task(chunk))
            .map_err(|e| crate::error::Error::Message(format!("queue disconnected: {e}")))
    }

    /// Clean shutdown: send Shutdown to each worker and join.
    pub fn shutdown(self: Arc<Self>) {
        // Send shutdown to each worker
        let worker_count = self.workers.lock().unwrap().len();
        for _ in 0..worker_count {
            let _ = self.tx.send(Msg::Shutdown);
        }
        // Take handles and join
        let mut guard = self.workers.lock().unwrap();
        let handles: Vec<std::thread::JoinHandle<()>> = std::mem::take(&mut *guard);
        drop(guard);
        for h in handles {
            let _ = h.join();
        }
    }
}

// =============================
// Tests
// =============================

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
        time::Duration,
    };

    #[derive(Clone, Default)]
    struct FakeTranscriber;

    impl TranscriberTrait for FakeTranscriber {
        async fn transcribe_file_text<P: AsRef<std::path::Path> + Send>(
            &self,
            path: P,
        ) -> Result<String> {
            Ok(format!("TX:{}", path.as_ref().display()))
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

    impl TranscriptStore for FakeDb {
        async fn store_transcript(&self, data: Transcript) -> Result<()> {
            self.count.fetch_add(1, Ordering::SeqCst);
            self.items.lock().unwrap().push(data);
            Ok(())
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
    fn processes_tasks_with_capacity_and_shutdown() {
        let transcriber = FakeTranscriber::default();
        let db = Arc::new(FakeDb::new());

        // Single worker to make ordering deterministic
        let pool = TranscribePool::<FakeTranscriber, FakeDb>::new(1, 2, transcriber, db.clone());

        // Submit within capacity
        pool.submit(make_chunk(1)).unwrap();
        pool.submit(make_chunk(2)).unwrap();

        // This third submit may fail if capacity still full; allow worker to dequeue at least one
        std::thread::sleep(Duration::from_millis(10));
        let _ = pool.submit(make_chunk(3));

        // Shutdown and join
        pool.shutdown();

        // Verify items processed in order for single worker
        let items = db.items.lock().unwrap().clone();
        assert!(!items.is_empty());
        for (idx, t) in items.iter().enumerate() {
            assert_eq!(t.user_id as usize, idx + 1);
            assert!(t.text.starts_with("TX:"));
        }
    }

    #[test]
    fn queues_even_with_no_workers() {
        let transcriber = FakeTranscriber::default();
        let db = Arc::new(FakeDb::new());
        // No workers; unbounded queue should still accept submissions
        let pool = TranscribePool::<FakeTranscriber, FakeDb>::new(0, 1, transcriber, db.clone());

        // Multiple submits should succeed
        pool.submit(make_chunk(1)).expect("first submit ok");
        pool.submit(make_chunk(2)).expect("second submit ok");
        pool.submit(make_chunk(3)).expect("third submit ok");

        // Shutdown (no workers); nothing processed
        pool.shutdown();

        // Ensure DB has not been written to since there are no workers
        let items = db.items.lock().unwrap();
        assert!(items.is_empty());
    }
}
