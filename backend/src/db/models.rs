use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthState {
    pub id: i32,
    pub cookie: String,
    pub is_valid: bool,
    pub checked_at: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    pub value: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupConfigRow {
    pub id: i64,
    pub name: String,
    pub local_path: String,
    pub remote_pdir_fid: String,
    pub direction: String,
    pub enabled: bool,
    pub watch_mode: String,
    pub poll_interval_secs: i64,
    pub conflict_strategy: String,
    pub include_patterns: Option<String>,
    pub exclude_patterns: Option<String>,
    pub max_file_size_bytes: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupHistoryRow {
    pub id: i64,
    pub config_id: i64,
    pub status: String,
    pub trigger: String,
    pub files_scanned: i64,
    pub files_uploaded: i64,
    pub files_skipped: i64,
    pub files_failed: i64,
    pub total_bytes: i64,
    pub transferred_bytes: i64,
    pub error_message: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferTaskRow {
    pub id: i64,
    pub task_type: String,
    pub status: String,
    pub local_path: String,
    pub remote_fid: String,
    pub remote_name: String,
    pub remote_pdir_fid: Option<String>,
    pub file_size: i64,
    pub transferred_bytes: i64,
    pub chunk_count: Option<i64>,
    pub completed_chunks: Option<String>,
    pub resume_data: Option<String>,
    pub speed_bytes_per_sec: i64,
    pub error_message: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
}
