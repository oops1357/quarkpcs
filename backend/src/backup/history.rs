use crate::db::DbPool;
use rusqlite::params;
use tracing::info;

#[derive(Debug, Clone)]
pub struct BackupHistoryRecord {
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

#[derive(Debug, Clone)]
pub struct BackupFileRecord {
    pub id: i64,
    pub config_id: i64,
    pub history_id: Option<i64>,
    pub local_path: String,
    pub relative_path: String,
    pub remote_fid: Option<String>,
    pub remote_name: Option<String>,
    pub file_size: i64,
    pub file_md5: Option<String>,
    pub status: String,
    pub error_message: Option<String>,
    pub uploaded_at: Option<String>,
}

pub struct BackupHistoryRecorder {
    db: DbPool,
    config_id: i64,
    current_history_id: Option<i64>,
}

impl BackupHistoryRecorder {
    pub fn new(db: DbPool, config_id: i64) -> Self {
        Self {
            db,
            config_id,
            current_history_id: None,
        }
    }

    pub async fn record_start(&mut self, trigger: &str) -> Result<i64, String> {
        let conn = self.db.get().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO backup_history (config_id, status, trigger, started_at) VALUES (?1, 'running', ?2, datetime('now'))",
            params![self.config_id, trigger],
        )
        .map_err(|e| e.to_string())?;

        let id = conn.last_insert_rowid();
        self.current_history_id = Some(id);
        info!("Backup history {id} started for config {}", self.config_id);
        Ok(id)
    }

    pub async fn record_completion(&self) -> Result<(), String> {
        let conn = self.db.get().map_err(|e| e.to_string())?;
        if let Some(hid) = self.current_history_id {
            conn.execute(
                "UPDATE backup_history SET status='success', finished_at=datetime('now') WHERE id=?1",
                params![hid],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub async fn record_file(
        &self,
        relative_path: &str,
        local_path: &str,
        file_size: i64,
        file_md5: Option<&str>,
        status: &str,
    ) -> Result<i64, String> {
        let conn = self.db.get().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO backup_files (config_id, history_id, local_path, relative_path, file_size, file_md5, status, uploaded_at) \
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, CASE WHEN ?7='completed' THEN datetime('now') ELSE NULL END)",
            params![self.config_id, self.current_history_id, local_path, relative_path, file_size, file_md5, status],
        )
        .map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }
}
