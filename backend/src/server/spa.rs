use axum::{
    body::Body,
    http::{header, StatusCode, Uri},
    response::Response,
};

fn mime_type(path: &str) -> &'static str {
    let ext = std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match ext {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css",
        "js" => "application/javascript",
        "mjs" => "application/javascript",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "eot" => "application/vnd.ms-fontobject",
        _ => "application/octet-stream",
    }
}

// ============================================================
// Release mode: embedded frontend via rust-embed
// ============================================================

#[cfg(frontend_embedded)]
mod embedded {
    use rust_embed::RustEmbed;
    #[derive(RustEmbed)]
    #[folder = "../frontend/dist/"]
    pub struct FrontendAssets;
}

#[cfg(frontend_embedded)]
fn serve_asset(path: &str) -> Option<Response> {
    use embedded::FrontendAssets;
    if let Some(content) = FrontendAssets::get(path) {
        let mime = mime_type(path);
        let body = Body::from(content.data.into_owned());
        return Some(
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime)
                .header(header::CACHE_CONTROL, "public, max-age=3600")
                .body(body)
                .unwrap(),
        );
    }
    None
}

#[cfg(frontend_embedded)]
fn serve_index_html() -> Option<Response> {
    use embedded::FrontendAssets;
    if let Some(content) = FrontendAssets::get("index.html") {
        let body = Body::from(content.data.into_owned());
        return Some(
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                .body(body)
                .unwrap(),
        );
    }
    None
}

// ============================================================
// Fallback: frontend not embedded (dev mode or build without frontend)
// ============================================================

#[cfg(not(frontend_embedded))]
fn serve_asset(_path: &str) -> Option<Response> {
    None
}

#[cfg(not(frontend_embedded))]
fn serve_index_html() -> Option<Response> {
    // Try dev path as fallback
    let dev_index = std::path::Path::new("../frontend/dist/index.html");
    if dev_index.exists() {
        let body = Body::from(std::fs::read(dev_index).unwrap_or_default());
        return Some(
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                .body(body)
                .unwrap(),
        );
    }
    None
}

// ============================================================
// Public handler
// ============================================================

pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    // Try exact asset match
    if let Some(resp) = serve_asset(path) {
        return resp;
    }

    // SPA fallback: serve index.html for client-side routing
    if let Some(resp) = serve_index_html() {
        return resp;
    }

    // Ultimate fallback: API-only mode page
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::from(API_ONLY_PAGE))
        .unwrap()
}

const API_ONLY_PAGE: &str = r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>QuarkPCS</title>
<style>
  body { font-family: -apple-system, sans-serif; max-width: 600px; margin: 80px auto; padding: 20px; text-align: center; }
  h1 { color: #409eff; }
  code { background: #f5f5f5; padding: 4px 8px; border-radius: 4px; }
  p { color: #606266; line-height: 1.8; }
</style>
</head>
<body>
<h1>QuarkPCS</h1>
<p>API server is running.</p>
<p>Frontend not built — run <code>cd frontend && npm install && npm run build</code> then rebuild backend.</p>
<p>Or set cookie via API: <code>POST /api/v1/system/auth</code></p>
</body>
</html>
"#;
