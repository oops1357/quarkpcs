use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct TransferProgress {
    pub task_id: u64,
    pub task_type: String,
    pub remote_name: String,
    pub total_bytes: u64,
    pub transferred: Arc<AtomicU64>,
    pub speed: Arc<AtomicU64>,
}

impl TransferProgress {
    pub fn new(
        task_id: u64,
        task_type: &str,
        remote_name: &str,
        total_bytes: u64,
    ) -> Self {
        Self {
            task_id,
            task_type: task_type.into(),
            remote_name: remote_name.into(),
            total_bytes,
            transferred: Arc::new(AtomicU64::new(0)),
            speed: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn add_bytes(&self, bytes: u64) {
        self.transferred.fetch_add(bytes, Ordering::SeqCst);
    }

    pub fn update_speed(&self, bytes_per_sec: u64) {
        self.speed.store(bytes_per_sec, Ordering::SeqCst);
    }

    pub fn percent(&self) -> f64 {
        let done = self.transferred.load(Ordering::SeqCst);
        if self.total_bytes == 0 {
            return 0.0;
        }
        (done as f64 / self.total_bytes as f64) * 100.0
    }
}
