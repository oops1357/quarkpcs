use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};

use crate::server::state::AppState;

#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub code: i32,
    pub data: T,
    pub message: String,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self { code: 0, data, message: "ok".into() }
    }
}

#[derive(Serialize)]
pub struct ApiError {
    pub code: i32,
    pub message: String,
}

impl ApiError {
    pub fn new(code: i32, message: impl Into<String>) -> Json<serde_json::Value> {
        Json(serde_json::json!({
            "code": code,
            "message": message.into(),
            "data": null,
        }))
    }
}

#[derive(Serialize)]
pub struct SystemInfo {
    pub version: String,
    pub uptime_secs: u64,
    pub build: String,
}

pub async fn info() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "code": 0,
        "data": {
            "version": env!("CARGO_PKG_VERSION"),
            "build": "dev",
            "name": "quarkpcs",
        },
        "message": "ok"
    }))
}

#[derive(Deserialize)]
pub struct SetAuthBody {
    pub cookie: String,
}

pub async fn set_auth(
    State(state): State<AppState>,
    Json(body): Json<SetAuthBody>,
) -> Json<serde_json::Value> {
    state.quark.set_cookie(&body.cookie);

    // Validate the cookie
    match state.quark.validate_auth().await {
        Ok(user) => {
            // Save to DB
            if let Ok(conn) = state.db.get() {
                conn.execute(
                    "INSERT OR REPLACE INTO auth_state (id, cookie, is_valid, checked_at, updated_at) VALUES (1, ?1, 1, datetime('now'), datetime('now'))",
                    rusqlite::params![body.cookie],
                ).ok();
            }
            Json(serde_json::json!({
                "code": 0,
                "data": {
                    "valid": true,
                    "nick_name": user.nick_name,
                    "total_size": user.total_size,
                    "used_size": user.used_size,
                },
                "message": "ok"
            }))
        }
        Err(e) => {
            if let Ok(conn) = state.db.get() {
                conn.execute(
                    "INSERT OR REPLACE INTO auth_state (id, cookie, is_valid, checked_at, updated_at) VALUES (1, ?1, 0, datetime('now'), datetime('now'))",
                    rusqlite::params![body.cookie],
                ).ok();
            }
            Json(serde_json::json!({
                "code": 1,
                "data": { "valid": false },
                "message": format!("{e}")
            }))
        }
    }
}

pub async fn auth_status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let has_cookie = !state.quark.cookie().is_empty();
    if !has_cookie {
        return Json(serde_json::json!({
            "code": 0,
            "data": { "valid": false, "reason": "no_cookie" },
            "message": "ok"
        }));
    }

    match state.quark.validate_auth().await {
        Ok(user) => Json(serde_json::json!({
            "code": 0,
            "data": {
                "valid": true,
                "nick_name": user.nick_name,
                "total_size": user.total_size,
                "used_size": user.used_size,
            },
            "message": "ok"
        })),
        Err(_) => Json(serde_json::json!({
            "code": 0,
            "data": { "valid": false, "reason": "invalid" },
            "message": "ok"
        })),
    }
}

pub async fn get_settings(State(state): State<AppState>) -> Json<serde_json::Value> {
    let mut settings = serde_json::Map::new();
    if let Ok(conn) = state.db.get() {
        let mut stmt = conn.prepare("SELECT key, value FROM settings").ok();
        if let Some(ref mut stmt) = stmt {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            }) {
                for row in rows.flatten() {
                    settings.insert(row.0, serde_json::Value::String(row.1));
                }
            }
        }
    }
    Json(serde_json::json!({
        "code": 0,
        "data": settings,
        "message": "ok"
    }))
}

#[derive(Deserialize)]
pub struct UpdateSettingsBody {
    pub settings: std::collections::HashMap<String, String>,
}

pub async fn update_settings(
    State(state): State<AppState>,
    Json(body): Json<UpdateSettingsBody>,
) -> Json<serde_json::Value> {
    if let Ok(conn) = state.db.get() {
        for (k, v) in &body.settings {
            conn.execute(
                "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))",
                rusqlite::params![k, v],
            ).ok();
        }
    }
    Json(serde_json::json!({"code": 0, "data": null, "message": "ok"}))
}
