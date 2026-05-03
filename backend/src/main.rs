use clap::Parser;
use std::path::PathBuf;
use std::sync::Arc;
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod db;
mod quark;
mod transfer;
mod backup;
mod server;

use config::{AppConfig, CliArgs};

/// exe所在目录
fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// 打开浏览器
fn open_browser(url: &str) {
    let url = url.to_string();
    std::thread::spawn(move || {
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("cmd")
                .args(["/c", "start", &url])
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open").arg(&url).spawn();
        }
        #[cfg(target_os = "linux")]
        {
            let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
        }
    });
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "quarkpcs=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cli = CliArgs::parse();

    // Switch to exe directory so relative paths work
    let base_dir = exe_dir();
    let _ = std::env::set_current_dir(&base_dir);

    // Load config (auto-create if missing)
    let config = Arc::new(AppConfig::load(&cli, &base_dir)?);

    // Ensure required directories exist
    let _ = std::fs::create_dir_all(&config.download.dir);
    if let Some(parent) = PathBuf::from(&config.db.path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    // Initialize database (migrations are embedded at build time)
    let db_path = PathBuf::from(&config.db.path);
    let db_pool = db::create_pool(&db_path)?;
    db::run_migrations(&db_pool)?;

    // Initialize Quark client
    let quark_client = quark::QuarkClient::builder()
        .cookie(config.quark.cookie.as_deref().unwrap_or(""))
        .api_base_url(&config.quark.api_base_url)
        .build()?;

    // Load saved cookie from DB as fallback
    if config.quark.cookie.is_none() || config.quark.cookie.as_deref() == Some("") {
        if let Ok(conn) = db_pool.get() {
            if let Ok(cookie) = conn.query_row(
                "SELECT cookie FROM auth_state WHERE id=1 AND is_valid=1",
                [],
                |row| row.get::<_, String>(0),
            ) {
                quark_client.set_cookie(&cookie);
                tracing::info!("Loaded saved cookie from database");
            }
        }
    }

    // Create WebSocket broadcast channel (single channel for all modules)
    let (ws_tx, _ws_rx) = tokio::sync::broadcast::channel(256);

    // Create transfer manager (shares the WS channel)
    let transfer_manager = Arc::new(transfer::manager::TransferManager::new(
        quark_client.clone(),
        ws_tx.clone(),
        config.download.dir.clone(),
        config.download.max_concurrent,
        config.upload.max_concurrent,
    ));

    // Create backup supervisor
    let backup_supervisor = Arc::new(backup::engine::BackupSupervisor::new(db_pool.clone()));

    // Build AppState with the same WS channel
    let app_state = server::AppState::new(
        quark_client,
        transfer_manager,
        backup_supervisor,
        db_pool,
        config.clone(),
        ws_tx,   // <-- shared channel
    );

    let router = server::create_router(app_state);

    let addr: SocketAddr = format!("{}:{}", config.server.host, config.server.port).parse()?;
    let url = format!("http://localhost:{}/", config.server.port);

    println!();
    println!("  +==========================================+");
    println!("  |        QuarkPCS  v{}                   |", env!("CARGO_PKG_VERSION"));
    println!("  |  Web UI, File Mgmt, Auto Backup          |");
    println!("  +------------------------------------------+");
    println!("  |  Web UI:  {:<30} |", url);
    println!("  |  API:     {:<30} |", format!("{}/api/v1", url));
    println!("  +==========================================+");
    println!();

    tracing::info!("Starting server on http://{}", addr);

    if !cli.no_browser {
        open_browser(&url);
    }

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router).await?;

    Ok(())
}
