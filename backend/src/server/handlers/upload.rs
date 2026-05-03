use axum::{extract::{Query, State}, Json};
use serde::Deserialize;

use crate::server::state::AppState;

#[derive(Deserialize)]
pub struct StartUploadBody {
    pub local_paths: Vec<String>,
    pub pdir_fid: Option<String>,
    pub conflict: Option<String>,
}

#[derive(Deserialize)]
pub struct TaskActionBody {
    pub task_id: u64,
}

#[derive(Deserialize, Default)]
pub struct TasksQuery {
    pub status: Option<String>,
}

pub async fn start(
    State(state): State<AppState>,
    Json(body): Json<StartUploadBody>,
) -> Json<serde_json::Value> {
    let pdir_fid = body.pdir_fid.unwrap_or_else(|| "0".to_string());
    let conflict = body.conflict.unwrap_or_else(|| "overwrite".to_string());
    let mut results = Vec::new();

    for path in &body.local_paths {
        let p = std::path::Path::new(path);
        match state.quark.upload_file(p, &pdir_fid, &conflict, None).await {
            Ok(entry) => {
                results.push(serde_json::json!({
                    "path": path,
                    "status": "completed",
                    "fid": entry.fid,
                    "name": entry.name,
                }));
            }
            Err(e) => {
                results.push(serde_json::json!({
                    "path": path,
                    "status": "failed",
                    "error": format!("{e}"),
                }));
            }
        }
    }

    Json(serde_json::json!({
        "code": 0,
        "data": { "results": results },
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
    Json(serde_json::json!({"code": 0, "data": null, "message": "ok"}))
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
        .list_tasks(Some("upload"), q.status.as_deref())
        .await;

    let task_list: Vec<serde_json::Value> = tasks.iter().map(|t| {
        serde_json::json!({
            "id": t.id,
            "remote_name": t.remote_name,
            "status": t.status_str(),
            "percent": t.percent(),
            "file_size": t.file_size.load(Ordering::SeqCst),
        })
    }).collect();

    Json(serde_json::json!({"code": 0, "data": task_list, "message": "ok"}))
}

pub async fn progress(
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    use std::sync::atomic::Ordering;
    let tasks = state.transfer_manager
        .list_tasks(Some("upload"), Some("running"))
        .await;

    let progress: Vec<serde_json::Value> = tasks.iter().map(|t| {
        serde_json::json!({
            "task_id": t.id,
            "remote_name": t.remote_name,
            "percent": t.percent(),
            "transferred_bytes": t.transferred_bytes.load(Ordering::SeqCst),
            "total_bytes": t.file_size.load(Ordering::SeqCst),
            "status": t.status_str(),
        })
    }).collect();

    Json(serde_json::json!({"code": 0, "data": progress, "message": "ok"}))
}
