use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{RwLock, Semaphore, broadcast};

use super::progress::TransferProgress;
use super::task::{TaskStatus, TransferTask};
use crate::quark::QuarkClient;
use crate::server::state::WsMessage;

pub type TaskId = u64;

pub struct TransferManager {
    tasks: RwLock<HashMap<TaskId, Arc<TransferTask>>>,
    next_id: RwLock<TaskId>,
    download_semaphore: Arc<Semaphore>,
    upload_semaphore: Arc<Semaphore>,
    ws_tx: broadcast::Sender<WsMessage>,
    quark: QuarkClient,
    download_dir: String,
    max_concurrent_downloads: usize,
    max_concurrent_uploads: usize,
}

impl TransferManager {
    pub fn new(
        quark: QuarkClient,
        ws_tx: broadcast::Sender<WsMessage>,
        download_dir: String,
        max_concurrent_downloads: usize,
        max_concurrent_uploads: usize,
    ) -> Self {
        Self {
            tasks: RwLock::new(HashMap::new()),
            next_id: RwLock::new(1),
            download_semaphore: Arc::new(Semaphore::new(max_concurrent_downloads)),
            upload_semaphore: Arc::new(Semaphore::new(max_concurrent_uploads)),
            ws_tx,
            quark,
            download_dir,
            max_concurrent_downloads,
            max_concurrent_uploads,
        }
    }

    pub async fn next_id(&self) -> TaskId {
        let mut id = self.next_id.write().await;
        let next = *id;
        *id += 1;
        next
    }

    pub async fn add_task(&self, task: TransferTask) -> Arc<TransferTask> {
        let id = task.id;
        let arc = Arc::new(task);
        self.tasks.write().await.insert(id, arc.clone());
        arc
    }

    pub async fn get_task(&self, id: TaskId) -> Option<Arc<TransferTask>> {
        self.tasks.read().await.get(&id).cloned()
    }

    pub async fn list_tasks(
        &self,
        task_type: Option<&str>,
        status: Option<&str>,
    ) -> Vec<Arc<TransferTask>> {
        let tasks = self.tasks.read().await;
        let mut result: Vec<_> = tasks.values().cloned().collect();

        if let Some(t) = task_type {
            result.retain(|task| task.task_type == t);
        }
        if let Some(s) = status {
            result.retain(|task| task.status_str() == s);
        }

        // Sort by created_at descending
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        result
    }

    pub async fn start_download(
        &self,
        fid: String,
        remote_name: String,
        local_dir: String,
    ) -> Result<TaskId, String> {
        let id = self.next_id().await;
        let local_path = format!("{local_dir}/{remote_name}");

        let task = TransferTask::new(id, "download", &fid, &remote_name, &local_path);
        let task = self.add_task(task).await;

        let quark = self.quark.clone();
        let ws_tx = self.ws_tx.clone();
        let semaphore = self.download_semaphore.clone();
        let task_clone = task.clone();

        tokio::spawn(async move {
            let _permit = semaphore.acquire().await.unwrap();
            task_clone.set_status(TaskStatus::Running);

            // Get download info
            match quark.get_download_info(&fid).await {
                Ok(info) => {
                    task_clone.set_file_size(info.file_size);

                    let local_path_std = std::path::PathBuf::from(&local_path);
                    match quark
                        .download_file(&fid, &local_path_std, false)
                        .await
                    {
                        Ok(()) => {
                            task_clone.set_status(TaskStatus::Completed);
                            let _ = ws_tx.send(WsMessage::TransferState {
                                task_id: id,
                                status: "completed".into(),
                            });
                        }
                        Err(e) => {
                            task_clone.set_status(TaskStatus::Failed);
                            task_clone.set_error(format!("{e}"));
                            let _ = ws_tx.send(WsMessage::TransferError {
                                task_id: id,
                                error: format!("{e}"),
                            });
                        }
                    }
                }
                Err(e) => {
                    task_clone.set_status(TaskStatus::Failed);
                    task_clone.set_error(format!("{e}"));
                    let _ = ws_tx.send(WsMessage::TransferError {
                        task_id: id,
                        error: format!("{e}"),
                    });
                }
            }
        });

        Ok(id)
    }

    pub async fn pause_task(&self, id: TaskId) -> Result<(), String> {
        match self.get_task(id).await {
            Some(task) => {
                task.set_status(TaskStatus::Paused);
                Ok(())
            }
            None => Err("Task not found".into()),
        }
    }

    pub async fn cancel_task(&self, id: TaskId) -> Result<(), String> {
        match self.get_task(id).await {
            Some(task) => {
                task.set_status(TaskStatus::Cancelled);
                Ok(())
            }
            None => Err("Task not found".into()),
        }
    }
}
