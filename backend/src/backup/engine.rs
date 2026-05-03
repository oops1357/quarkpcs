use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use super::history::BackupHistoryRecorder;
use crate::db::DbPool;

#[derive(Debug, Clone)]
pub struct BackupConfig {
    pub id: i64,
    pub name: String,
    pub local_path: String,
    pub remote_pdir_fid: String,
    pub direction: String, // "upload" or "download"
    pub enabled: bool,
    pub watch_mode: String, // "realtime", "poll", "manual"
    pub poll_interval_secs: u64,
    pub conflict_strategy: String,
    pub include_patterns: Option<String>,
    pub exclude_patterns: Option<String>,
    pub max_file_size_bytes: Option<i64>,
}

pub struct BackupSupervisor {
    engines: RwLock<HashMap<i64, BackupEngineHandle>>,
    db: DbPool,
}

struct BackupEngineHandle {
    cancel_token: tokio_util::sync::CancellationToken,
}

impl BackupSupervisor {
    pub fn new(db: DbPool) -> Self {
        Self {
            engines: RwLock::new(HashMap::new()),
            db,
        }
    }

    pub async fn start_config(&self, config: BackupConfig) -> Result<(), String> {
        let cancel = tokio_util::sync::CancellationToken::new();
        let cancel_child = cancel.clone();

        let db = self.db.clone();
        tokio::spawn(async move {
            let recorder = BackupHistoryRecorder::new(db, config.id);
            recorder.record_start("manual").await.ok();

            // Main engine loop: wait for trigger or cancellation
            loop {
                tokio::select! {
                    _ = cancel_child.cancelled() => {
                        break;
                    }
                    _ = tokio::time::sleep(tokio::time::Duration::from_secs(3600)) => {
                        // Poll interval tick (placeholder)
                    }
                }
            }
        });

        self.engines
            .write()
            .await
            .insert(config.id, BackupEngineHandle { cancel_token: cancel });
        Ok(())
    }

    pub async fn stop_config(&self, config_id: i64) {
        if let Some(handle) = self.engines.write().await.remove(&config_id) {
            handle.cancel_token.cancel();
        }
    }

    pub async fn is_running(&self, config_id: i64) -> bool {
        self.engines.read().await.contains_key(&config_id)
    }

    pub async fn running_configs(&self) -> Vec<i64> {
        self.engines.read().await.keys().copied().collect()
    }
}
