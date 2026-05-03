use std::sync::Arc;
use tokio::sync::broadcast;

use super::engine::BackupConfig;
use super::history::BackupHistoryRecorder;
use super::scanner::{FileEntry, ScanDiff};
use crate::db::DbPool;
use crate::quark::QuarkClient;
use crate::server::state::WsMessage;
use crate::transfer::manager::TransferManager;
use tracing::{info, warn};

pub struct BackupExecutor {
    config: BackupConfig,
    quark: QuarkClient,
    transfer_manager: Arc<TransferManager>,
    db: DbPool,
    ws_tx: broadcast::Sender<WsMessage>,
}

impl BackupExecutor {
    pub fn new(
        config: BackupConfig,
        quark: QuarkClient,
        transfer_manager: Arc<TransferManager>,
        db: DbPool,
        ws_tx: broadcast::Sender<WsMessage>,
    ) -> Self {
        Self {
            config,
            quark,
            transfer_manager,
            db,
            ws_tx,
        }
    }

    pub async fn execute_upload(
        &self,
        diff: ScanDiff,
    ) -> Result<(), String> {
        let mut recorder = BackupHistoryRecorder::new(self.db.clone(), self.config.id);
        let history_id = recorder.record_start("manual").await?;

        let total_files = diff.new_files.len() + diff.changed_files.len();
        let mut uploaded: u64 = 0;
        let mut failed: u64 = 0;
        let skipped = diff.unchanged.len() as u64 + diff.deleted_files.len() as u64;

        info!("Backup {history_id}: {} new, {} changed, {} skipped",
            diff.new_files.len(), diff.changed_files.len(), skipped);

        // Upload new files
        for entry in &diff.new_files {
            match self.upload_single(entry).await {
                Ok(()) => {
                    uploaded += 1;
                    recorder
                        .record_file(
                            &entry.relative_path,
                            &entry.absolute_path.to_string_lossy(),
                            entry.file_size as i64,
                            None,
                            "completed",
                        )
                        .await?;
                }
                Err(e) => {
                    failed += 1;
                    warn!("Failed to upload {}: {e}", entry.relative_path);
                    recorder
                        .record_file(
                            &entry.relative_path,
                            &entry.absolute_path.to_string_lossy(),
                            entry.file_size as i64,
                            None,
                            "failed",
                        )
                        .await?;
                }
            }

            // Broadcast progress
            let _ = self.ws_tx.send(WsMessage::BackupProgress {
                config_id: self.config.id,
                config_name: self.config.name.clone(),
                phase: "uploading".into(),
                files_scanned: total_files as u64,
                files_uploaded: uploaded,
                files_skipped: skipped,
                files_failed: failed,
                total_bytes: 0,
                transferred_bytes: 0,
            });
        }

        // Upload changed files
        for entry in &diff.changed_files {
            match self.upload_single(entry).await {
                Ok(()) => {
                    uploaded += 1;
                    recorder
                        .record_file(
                            &entry.relative_path,
                            &entry.absolute_path.to_string_lossy(),
                            entry.file_size as i64,
                            None,
                            "completed",
                        )
                        .await?;
                }
                Err(e) => {
                    failed += 1;
                    warn!("Failed to upload {}: {e}", entry.relative_path);
                }
            }
        }

        // Handle deleted files (remove from cloud if configured)
        for path in &diff.deleted_files {
            // Optionally delete remote copy
            info!("File deleted locally: {path}");
        }

        recorder.record_completion().await?;

        let _ = self.ws_tx.send(WsMessage::BackupState {
            config_id: self.config.id,
            history_id,
            status: "success".into(),
        });

        Ok(())
    }

    async fn upload_single(&self, entry: &FileEntry) -> Result<(), String> {
        // Spawn upload via transfer manager
        let task_id = self
            .transfer_manager
            .start_download(
                entry.relative_path.clone(),
                entry.relative_path.clone(),
                self.config.remote_pdir_fid.clone(),
            )
            .await
            .map_err(|e| e.to_string())?;

        // Note: In a full implementation, we'd track the task completion here
        // For now, schedule and return
        Ok(())
    }
}
