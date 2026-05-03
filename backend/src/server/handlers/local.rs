use axum::{extract::Query, Json};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
pub struct LocalListQuery {
    pub path: String,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

pub async fn list(Query(q): Query<LocalListQuery>) -> Json<serde_json::Value> {
    let path = Path::new(&q.path);
    if !path.exists() || !path.is_dir() {
        return Json(serde_json::json!({"code": 1, "message": "Directory not found"}));
    }

    let mut entries = Vec::new();
    if let Ok(dir) = std::fs::read_dir(path) {
        for entry in dir.flatten() {
            let metadata = entry.metadata().ok();
            let is_dir = metadata.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let size = metadata.as_ref().map(|m| m.len()).unwrap_or(0);
            let modified = metadata
                .and_then(|m| m.modified().ok())
                .map(|t| {
                    chrono::DateTime::<chrono::Utc>::from(t)
                        .format("%Y-%m-%d %H:%M:%S")
                        .to_string()
                });

            entries.push(serde_json::json!({
                "name": entry.file_name().to_string_lossy(),
                "path": entry.path().to_string_lossy(),
                "is_dir": is_dir,
                "size": size,
                "modified": modified,
            }));
        }
    }

    // Sort: dirs first, then by name
    entries.sort_by(|a, b| {
        let a_dir = a["is_dir"].as_bool().unwrap_or(false);
        let b_dir = b["is_dir"].as_bool().unwrap_or(false);
        b_dir.cmp(&a_dir).then_with(|| {
            a["name"].as_str().unwrap_or("").cmp(b["name"].as_str().unwrap_or(""))
        })
    });

    let page = q.page.unwrap_or(1);
    let page_size = q.page_size.unwrap_or(100);
    let total = entries.len() as u32;
    let start = ((page - 1) * page_size) as usize;
    let entries: Vec<_> = entries.into_iter().skip(start).take(page_size as usize).collect();

    Json(serde_json::json!({
        "code": 0,
        "data": {
            "entries": entries,
            "total": total,
            "parent": path.parent().map(|p| p.to_string_lossy().to_string()),
        },
        "message": "ok"
    }))
}

pub async fn drives() -> Json<serde_json::Value> {
    let mut drives = Vec::new();

    #[cfg(windows)]
    {
        for letter in 'A'..='Z' {
            let path = format!("{letter}:\\");
            if Path::new(&path).exists() {
                drives.push(serde_json::json!({
                    "name": format!("{letter}:"),
                    "path": path,
                }));
            }
        }
    }

    #[cfg(not(windows))]
    {
        drives.push(serde_json::json!({
            "name": "/",
            "path": "/",
        }));
    }

    Json(serde_json::json!({"code": 0, "data": drives, "message": "ok"}))
}
