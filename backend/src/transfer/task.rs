use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Pending,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug)]
pub struct TransferTask {
    pub id: u64,
    pub task_type: String, // "download" or "upload"
    pub remote_fid: String,
    pub remote_name: String,
    pub local_path: String,
    pub file_size: AtomicU64,
    pub transferred_bytes: AtomicU64,
    pub speed_bytes_per_sec: AtomicU64,
    pub status: RwLock<TaskStatus>,
    pub error: RwLock<Option<String>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub started_at: RwLock<Option<chrono::DateTime<chrono::Utc>>>,
    pub finished_at: RwLock<Option<chrono::DateTime<chrono::Utc>>>,
}

impl TransferTask {
    pub fn new(
        id: u64,
        task_type: &str,
        remote_fid: &str,
        remote_name: &str,
        local_path: &str,
    ) -> Self {
        Self {
            id,
            task_type: task_type.to_string(),
            remote_fid: remote_fid.to_string(),
            remote_name: remote_name.to_string(),
            local_path: local_path.to_string(),
            file_size: AtomicU64::new(0),
            transferred_bytes: AtomicU64::new(0),
            speed_bytes_per_sec: AtomicU64::new(0),
            status: RwLock::new(TaskStatus::Pending),
            error: RwLock::new(None),
            created_at: chrono::Utc::now(),
            started_at: RwLock::new(None),
            finished_at: RwLock::new(None),
        }
    }

    pub fn set_file_size(&self, size: u64) {
        self.file_size.store(size, Ordering::SeqCst);
    }

    pub fn set_transferred(&self, bytes: u64) {
        self.transferred_bytes.store(bytes, Ordering::SeqCst);
    }

    pub fn add_transferred(&self, bytes: u64) {
        self.transferred_bytes.fetch_add(bytes, Ordering::SeqCst);
    }

    pub fn set_speed(&self, bytes_per_sec: u64) {
        self.speed_bytes_per_sec.store(bytes_per_sec, Ordering::SeqCst);
    }

    pub fn set_status(&self, status: TaskStatus) {
        let mut s = self.status.write().unwrap();
        if *s == TaskStatus::Running && status == TaskStatus::Running {
            return;
        }
        *s = status;
    }

    pub fn set_error(&self, error: String) {
        *self.error.write().unwrap() = Some(error);
    }

    pub fn status_str(&self) -> String {
        match *self.status.read().unwrap() {
            TaskStatus::Pending => "pending".into(),
            TaskStatus::Running => "running".into(),
            TaskStatus::Paused => "paused".into(),
            TaskStatus::Completed => "completed".into(),
            TaskStatus::Failed => "failed".into(),
            TaskStatus::Cancelled => "cancelled".into(),
        }
    }

    pub fn percent(&self) -> f64 {
        let total = self.file_size.load(Ordering::SeqCst);
        if total == 0 {
            return 0.0;
        }
        (self.transferred_bytes.load(Ordering::SeqCst) as f64 / total as f64) * 100.0
    }
}
