use axum::{
    extract::{Path, Query, State},
    Json,
};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::backup::engine::BackupConfig;
use crate::server::state::AppState;

#[derive(Serialize)]
pub struct BackupConfigResponse {
    pub id: i64,
    pub name: String,
    pub local_path: String,
    pub remote_pdir_fid: String,
    pub direction: String,
    pub enabled: bool,
    pub watch_mode: String,
    pub poll_interval_secs: u64,
    pub conflict_strategy: String,
    pub include_patterns: Option<String>,
    pub exclude_patterns: Option<String>,
    pub max_file_size_bytes: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Deserialize)]
pub struct CreateBackupConfigBody {
    pub name: String,
    pub local_path: String,
    pub remote_pdir_fid: Option<String>,
    pub direction: Option<String>,
    pub watch_mode: Option<String>,
    pub poll_interval_secs: Option<u64>,
    pub conflict_strategy: Option<String>,
    pub include_patterns: Option<String>,
    pub exclude_patterns: Option<String>,
    pub max_file_size_bytes: Option<i64>,
}

#[derive(Deserialize, Default)]
pub struct HistoryQuery {
    pub config_id: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

pub async fn list_configs(State(state): State<AppState>) -> Json<serde_json::Value> {
    let mut configs = Vec::new();
    if let Ok(conn) = state.db.get() {
        let mut stmt = conn.prepare(
            "SELECT id, name, local_path, remote_pdir_fid, direction, enabled, watch_mode, \
            poll_interval_secs, conflict_strategy, include_patterns, exclude_patterns, \
            max_file_size_bytes, created_at, updated_at FROM backup_configs ORDER BY id"
        ).ok();

        if let Some(ref mut stmt) = stmt {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok(BackupConfigResponse {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    local_path: row.get(2)?,
                    remote_pdir_fid: row.get(3)?,
                    direction: row.get(4)?,
                    enabled: row.get::<_, i32>(5)? != 0,
                    watch_mode: row.get(6)?,
                    poll_interval_secs: row.get(7)?,
                    conflict_strategy: row.get(8)?,
                    include_patterns: row.get(9)?,
                    exclude_patterns: row.get(10)?,
                    max_file_size_bytes: row.get(11)?,
                    created_at: row.get(12)?,
                    updated_at: row.get(13)?,
                })
            }) {
                for row in rows.flatten() {
                    configs.push(serde_json::json!(row));
                }
            }
        }
    }

    Json(serde_json::json!({"code": 0, "data": configs, "message": "ok"}))
}

pub async fn create_config(
    State(state): State<AppState>,
    Json(body): Json<CreateBackupConfigBody>,
) -> Json<serde_json::Value> {
    let conn = match state.db.get() {
        Ok(c) => c,
        Err(e) => return Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    };

    let result = conn.execute(
        "INSERT INTO backup_configs (name, local_path, remote_pdir_fid, direction, enabled, watch_mode, \
        poll_interval_secs, conflict_strategy, include_patterns, exclude_patterns, max_file_size_bytes) \
        VALUES (?1, ?2, ?3, ?4, 1, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            body.name,
            body.local_path,
            body.remote_pdir_fid.as_deref().unwrap_or("0"),
            body.direction.as_deref().unwrap_or("upload"),
            body.watch_mode.as_deref().unwrap_or("realtime"),
            body.poll_interval_secs.unwrap_or(3600),
            body.conflict_strategy.as_deref().unwrap_or("overwrite"),
            body.include_patterns,
            body.exclude_patterns,
            body.max_file_size_bytes,
        ],
    );

    match result {
        Ok(_) => {
            let id = conn.last_insert_rowid();
            // Auto-start engine if watch_mode is realtime or poll
            let config = BackupConfig {
                id,
                name: body.name,
                local_path: body.local_path,
                remote_pdir_fid: body.remote_pdir_fid.unwrap_or_else(|| "0".into()),
                direction: body.direction.unwrap_or_else(|| "upload".into()),
                enabled: true,
                watch_mode: body.watch_mode.unwrap_or_else(|| "realtime".into()),
                poll_interval_secs: body.poll_interval_secs.unwrap_or(3600),
                conflict_strategy: body.conflict_strategy.unwrap_or_else(|| "overwrite".into()),
                include_patterns: body.include_patterns,
                exclude_patterns: body.exclude_patterns,
                max_file_size_bytes: body.max_file_size_bytes,
            };
            state.backup_supervisor.start_config(config).await.ok();
            Json(serde_json::json!({"code": 0, "data": {"id": id}, "message": "ok"}))
        }
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}

pub async fn update_config(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<CreateBackupConfigBody>,
) -> Json<serde_json::Value> {
    let conn = match state.db.get() {
        Ok(c) => c,
        Err(e) => return Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    };

    conn.execute(
        "UPDATE backup_configs SET name=?1, local_path=?2, remote_pdir_fid=?3, direction=?4, \
        watch_mode=?5, poll_interval_secs=?6, conflict_strategy=?7, include_patterns=?8, \
        exclude_patterns=?9, max_file_size_bytes=?10, updated_at=datetime('now') WHERE id=?11",
        params![
            body.name,
            body.local_path,
            body.remote_pdir_fid.as_deref().unwrap_or("0"),
            body.direction.as_deref().unwrap_or("upload"),
            body.watch_mode.as_deref().unwrap_or("realtime"),
            body.poll_interval_secs.unwrap_or(3600),
            body.conflict_strategy.as_deref().unwrap_or("overwrite"),
            body.include_patterns,
            body.exclude_patterns,
            body.max_file_size_bytes,
            id,
        ],
    ).ok();

    Json(serde_json::json!({"code": 0, "data": null, "message": "ok"}))
}

pub async fn delete_config(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<serde_json::Value> {
    state.backup_supervisor.stop_config(id).await;
    if let Ok(conn) = state.db.get() {
        conn.execute("DELETE FROM backup_configs WHERE id=?1", params![id]).ok();
    }
    Json(serde_json::json!({"code": 0, "data": null, "message": "ok"}))
}

pub async fn trigger(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({"code": 0, "data": {"config_id": id}, "message": "Backup triggered"}))
}

pub async fn enable(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<serde_json::Value> {
    if let Ok(conn) = state.db.get() {
        conn.execute("UPDATE backup_configs SET enabled=1 WHERE id=?1", params![id]).ok();
    }
    Json(serde_json::json!({"code": 0, "data": null, "message": "ok"}))
}

pub async fn disable(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<serde_json::Value> {
    state.backup_supervisor.stop_config(id).await;
    if let Ok(conn) = state.db.get() {
        conn.execute("UPDATE backup_configs SET enabled=0 WHERE id=?1", params![id]).ok();
    }
    Json(serde_json::json!({"code": 0, "data": null, "message": "ok"}))
}

pub async fn history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> Json<serde_json::Value> {
    let page = q.page.unwrap_or(1);
    let page_size = q.page_size.unwrap_or(20);
    let offset = (page - 1) * page_size;
    let mut results = Vec::new();

    if let Ok(conn) = state.db.get() {
        let sql = if q.config_id.is_some() {
            "SELECT * FROM backup_history WHERE config_id=?1 ORDER BY started_at DESC LIMIT ?2 OFFSET ?3"
        } else {
            "SELECT * FROM backup_history ORDER BY started_at DESC LIMIT ?1 OFFSET ?2"
        };

        let mut stmt = conn.prepare(sql).ok();
        if let Some(ref mut stmt) = stmt {
            let rows = if let Some(cid) = q.config_id {
                stmt.query_map(params![cid, page_size, offset], |_| Ok(())).ok()
            } else {
                stmt.query_map(params![page_size, offset], |_| Ok(())).ok()
            };
        }
    }

    Json(serde_json::json!({"code": 0, "data": results, "message": "ok"}))
}

pub async fn history_files(
    State(state): State<AppState>,
    Path(_history_id): Path<i64>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({"code": 0, "data": [], "message": "ok"}))
}

pub async fn status(
    State(_state): State<AppState>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "code": 0,
        "data": {
            "running_configs": [],
        },
        "message": "ok"
    }))
}
