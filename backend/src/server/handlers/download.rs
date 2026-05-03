use axum::{extract::{Query, State}, Json};
use serde::Deserialize;

use crate::server::state::AppState;

#[derive(Deserialize)]
pub struct StartDownloadBody {
    pub fid: String,
    pub local_dir: Option<String>,
    pub conflict: Option<String>,
}

#[derive(Deserialize)]
pub struct StartBatchBody {
    pub fids: Vec<String>,
    pub local_dir: Option<String>,
}

#[derive(Deserialize)]
pub struct TaskActionBody {
    pub task_id: u64,
}

#[derive(Deserialize, Default)]
pub struct TasksQuery {
    pub status: Option<String>,
    pub page: Option<u32>,
}

pub async fn start(
    State(state): State<AppState>,
    Json(body): Json<StartDownloadBody>,
) -> Json<serde_json::Value> {
    let local_dir = body.local_dir.unwrap_or_else(|| state.config.download.dir.clone());

    let remote_name = match state.quark.get_info(&body.fid).await {
        Ok(entry) => entry.name,
        Err(e) => return Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    };

    match state.transfer_manager
        .start_download(body.fid, remote_name, local_dir)
        .await
    {
        Ok(task_id) => Json(serde_json::json!({
            "code": 0,
            "data": { "task_id": task_id },
            "message": "ok"
        })),
        Err(e) => Json(serde_json::json!({"code": 1, "message": e})),
    }
}

pub async fn start_batch(
    State(state): State<AppState>,
    Json(body): Json<StartBatchBody>,
) -> Json<serde_json::Value> {
    let local_dir = body.local_dir.unwrap_or_else(|| state.config.download.dir.clone());
    let mut task_ids = Vec::new();

    for fid in &body.fids {
        match state.quark.get_info(fid).await {
            Ok(entry) => {
                match state.transfer_manager
                    .start_download(fid.clone(), entry.name, local_dir.clone())
                    .await
                {
                    Ok(id) => task_ids.push(id),
                    Err(_) => {}
                }
            }
            Err(_) => {}
        }
    }

    Json(serde_json::json!({
        "code": 0,
        "data": { "task_ids": task_ids },
        "message": "ok"
    }))
}

pub async fn pause(
    State(state): State<AppState>,
    Json(body): Json<TaskActionBody>,
) -> Json<serde_json::Value> {
    match state.transfer_manager.pause_task(body.task_id).await {
        Ok(()) => Json(serde_json::json!({"code": 0, "data": null, "message": "ok"})),
        Err(e) => Json(serde_json::json!({"code": 1, "message": e})),
    }
}

pub async fn resume(
    State(_state): State<AppState>,
    Json(_body): Json<TaskActionBody>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({"code": 0, "data": null, "message": "TODO"}))
}

pub async fn cancel(
    State(state): State<AppState>,
    Json(body): Json<TaskActionBody>,
) -> Json<serde_json::Value> {
    match state.transfer_manager.cancel_task(body.task_id).await {
        Ok(()) => Json(serde_json::json!({"code": 0, "data": null, "message": "ok"})),
        Err(e) => Json(serde_json::json!({"code": 1, "message": e})),
    }
}

pub async fn tasks(
    State(state): State<AppState>,
    Query(q): Query<TasksQuery>,
) -> Json<serde_json::Value> {
    use std::sync::atomic::Ordering;
    let tasks = state.transfer_manager
        .list_tasks(Some("download"), q.status.as_deref())
        .await;

    let task_list: Vec<serde_json::Value> = tasks.iter().map(|t| {
        serde_json::json!({
            "id": t.id,
            "remote_name": t.remote_name,
            "local_path": t.local_path,
            "status": t.status_str(),
            "percent": t.percent(),
            "file_size": t.file_size.load(Ordering::SeqCst),
            "transferred_bytes": t.transferred_bytes.load(Ordering::SeqCst),
            "created_at": t.created_at.to_rfc3339(),
        })
    }).collect();

    Json(serde_json::json!({"code": 0, "data": task_list, "message": "ok"}))
}

pub async fn progress(
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    use std::sync::atomic::Ordering;
    let tasks = state.transfer_manager
        .list_tasks(Some("download"), Some("running"))
        .await;

    let progress: Vec<serde_json::Value> = tasks.iter().map(|t| {
        serde_json::json!({
            "task_id": t.id,
            "remote_name": t.remote_name,
            "percent": t.percent(),
            "transferred_bytes": t.transferred_bytes.load(Ordering::SeqCst),
            "total_bytes": t.file_size.load(Ordering::SeqCst),
            "speed_bytes_per_sec": t.speed_bytes_per_sec.load(Ordering::SeqCst),
            "status": t.status_str(),
        })
    }).collect();

    Json(serde_json::json!({"code": 0, "data": progress, "message": "ok"}))
}
