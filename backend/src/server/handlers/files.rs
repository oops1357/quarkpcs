use axum::{
    extract::{Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::server::state::AppState;

#[derive(Deserialize, Default)]
pub struct ListQuery {
    pub pdir_fid: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub pdir_fid: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Deserialize)]
pub struct InfoQuery {
    pub fid: String,
}

#[derive(Deserialize)]
pub struct BreadcrumbQuery {
    pub fid: String,
}

#[derive(Deserialize)]
pub struct MkdirBody {
    pub pdir_fid: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct RenameBody {
    pub fid: String,
    pub new_name: String,
}

#[derive(Deserialize)]
pub struct DeleteBody {
    pub fids: Vec<String>,
}

#[derive(Deserialize)]
pub struct MoveBody {
    pub fids: Vec<String>,
    pub target_pdir_fid: String,
}

pub async fn list(
    State(state): State<AppState>,
    Query(q): Query<ListQuery>,
) -> Json<serde_json::Value> {
    let pdir_fid = q.pdir_fid.as_deref().unwrap_or("0");
    let page = q.page.unwrap_or(1);
    let page_size = q.page_size.unwrap_or(50).min(200);
    let order_by = q.order_by.as_deref().unwrap_or("updated_at");
    let order_dir = q.order_dir.as_deref().unwrap_or("desc");

    match state.quark.list_dir(pdir_fid, page, page_size, order_by, order_dir).await {
        Ok(page) => Json(serde_json::json!({
            "code": 0,
            "data": {
                "entries": page.entries,
                "total": page.total,
                "page": page.page,
                "page_size": page.page_size,
                "has_more": page.has_more,
            },
            "message": "ok"
        })),
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}

pub async fn search(
    State(state): State<AppState>,
    Query(q): Query<SearchQuery>,
) -> Json<serde_json::Value> {
    let pdir_fid = q.pdir_fid.unwrap_or_else(|| "0".to_string());
    let page = q.page.unwrap_or(1);
    let page_size = q.page_size.unwrap_or(50).min(200);

    match state.quark.search(&q.query, &pdir_fid, page, page_size).await {
        Ok(page) => Json(serde_json::json!({
            "code": 0,
            "data": {
                "entries": page.entries,
                "total": page.total,
                "page": page.page,
                "page_size": page.page_size,
                "has_more": page.has_more,
            },
            "message": "ok"
        })),
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}

pub async fn info(
    State(state): State<AppState>,
    Query(q): Query<InfoQuery>,
) -> Json<serde_json::Value> {
    match state.quark.get_info(&q.fid).await {
        Ok(entry) => Json(serde_json::json!({"code": 0, "data": entry, "message": "ok"})),
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}

pub async fn breadcrumb(
    State(state): State<AppState>,
    Query(q): Query<BreadcrumbQuery>,
) -> Json<serde_json::Value> {
    match state.quark.get_breadcrumb(&q.fid).await {
        Ok(path) => Json(serde_json::json!({"code": 0, "data": path, "message": "ok"})),
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}

pub async fn mkdir(
    State(state): State<AppState>,
    Json(body): Json<MkdirBody>,
) -> Json<serde_json::Value> {
    match state.quark.create_folder(&body.pdir_fid, &body.name).await {
        Ok(entry) => Json(serde_json::json!({"code": 0, "data": entry, "message": "ok"})),
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}

pub async fn rename(
    State(state): State<AppState>,
    Json(body): Json<RenameBody>,
) -> Json<serde_json::Value> {
    match state.quark.rename(&body.fid, &body.new_name).await {
        Ok(()) => Json(serde_json::json!({"code": 0, "data": null, "message": "ok"})),
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}

pub async fn delete(
    State(state): State<AppState>,
    Json(body): Json<DeleteBody>,
) -> Json<serde_json::Value> {
    let fids: Vec<&str> = body.fids.iter().map(|s| s.as_str()).collect();
    match state.quark.delete(&fids).await {
        Ok(()) => Json(serde_json::json!({"code": 0, "data": null, "message": "ok"})),
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}

pub async fn move_items(
    State(state): State<AppState>,
    Json(body): Json<MoveBody>,
) -> Json<serde_json::Value> {
    let fids: Vec<&str> = body.fids.iter().map(|s| s.as_str()).collect();
    match state.quark.move_items(&fids, &body.target_pdir_fid).await {
        Ok(()) => Json(serde_json::json!({"code": 0, "data": null, "message": "ok"})),
        Err(e) => Json(serde_json::json!({"code": 1, "message": format!("{e}")})),
    }
}
