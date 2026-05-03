use std::sync::Arc;
use tokio::sync::broadcast;

use crate::backup::engine::BackupSupervisor;
use crate::config::AppConfig;
use crate::db::DbPool;
use crate::quark::QuarkClient;
use crate::transfer::manager::TransferManager;

#[derive(Clone)]
pub struct AppState {
    pub quark: QuarkClient,
    pub transfer_manager: Arc<TransferManager>,
    pub backup_supervisor: Arc<BackupSupervisor>,
    pub db: DbPool,
    pub config: Arc<AppConfig>,
    pub ws_tx: broadcast::Sender<WsMessage>,
}

impl AppState {
    pub fn new(
        quark: QuarkClient,
        transfer_manager: Arc<TransferManager>,
        backup_supervisor: Arc<BackupSupervisor>,
        db: DbPool,
        config: Arc<AppConfig>,
    ) -> Self {
        let (ws_tx, _) = broadcast::channel(256);
        Self {
            quark,
            transfer_manager,
            backup_supervisor,
            db,
            config,
            ws_tx,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    #[serde(rename = "transfer_progress")]
    TransferProgress {
        task_type: String,
        task_id: u64,
        remote_name: String,
        percent: f64,
        transferred_bytes: u64,
        total_bytes: u64,
        speed_bytes_per_sec: u64,
        eta_seconds: u64,
        status: String,
    },
    #[serde(rename = "transfer_state")]
    TransferState {
        task_id: u64,
        status: String,
    },
    #[serde(rename = "transfer_error")]
    TransferError {
        task_id: u64,
        error: String,
    },
    #[serde(rename = "backup_progress")]
    BackupProgress {
        config_id: i64,
        config_name: String,
        phase: String,
        files_scanned: u64,
        files_uploaded: u64,
        files_skipped: u64,
        files_failed: u64,
        total_bytes: u64,
        transferred_bytes: u64,
    },
    #[serde(rename = "backup_state")]
    BackupState {
        config_id: i64,
        history_id: i64,
        status: String,
    },
    #[serde(rename = "heartbeat")]
    Heartbeat {
        timestamp: String,
    },
}
