use clap::Parser;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "quarkpcs", version, about = "夸克网盘客户端 · Web UI · 文件管理 · 自动备份")]
pub struct CliArgs {
    /// 配置文件路径 (默认: config/app.toml)
    #[arg(short, long, default_value = "config/app.toml")]
    pub config: String,

    /// 监听端口
    #[arg(long, env = "QUARKPCS_PORT")]
    pub port: Option<u16>,

    /// 监听地址
    #[arg(long, env = "QUARKPCS_HOST")]
    pub host: Option<String>,

    /// 夸克网盘 Cookie (留空则通过 Web UI 设置)
    #[arg(long, env = "QUARKPCS_COOKIE")]
    pub cookie: Option<String>,

    /// 数据库文件路径
    #[arg(long, env = "QUARKPCS_DB_PATH")]
    pub db_path: Option<String>,

    /// 下载目录
    #[arg(long, env = "QUARKPCS_DOWNLOAD_DIR")]
    pub download_dir: Option<String>,

    /// 不自动打开浏览器
    #[arg(long, default_value_t = false)]
    pub no_browser: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub quark: QuarkConfig,
    pub download: DownloadConfig,
    pub upload: UploadConfig,
    pub backup: BackupConfig,
    pub db: DbConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarkConfig {
    pub cookie: Option<String>,
    pub api_base_url: String,
    pub user_agent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadConfig {
    pub dir: String,
    pub max_concurrent: usize,
    pub chunk_size: usize,
    pub sub_chunks: usize,
    pub conflict_strategy: String,
    pub auto_resume: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadConfig {
    pub max_concurrent: usize,
    pub chunk_size: usize,
    pub conflict_strategy: String,
    pub auto_resume: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupConfig {
    pub default_poll_interval_secs: u64,
    pub debounce_secs: u64,
    pub auto_resume: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbConfig {
    pub path: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".into(),
                port: 18888,
                cors_origins: vec![],
            },
            quark: QuarkConfig {
                cookie: None,
                api_base_url: "https://drive-pc.quark.cn".into(),
                user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36"
                    .into(),
            },
            download: DownloadConfig {
                dir: "./downloads".into(),
                max_concurrent: 3,
                chunk_size: 8 * 1024 * 1024, // 8MB
                sub_chunks: 8,
                conflict_strategy: "overwrite".into(),
                auto_resume: true,
            },
            upload: UploadConfig {
                max_concurrent: 2,
                chunk_size: 4 * 1024 * 1024, // 4MB
                conflict_strategy: "overwrite".into(),
                auto_resume: true,
            },
            backup: BackupConfig {
                default_poll_interval_secs: 3600,
                debounce_secs: 5,
                auto_resume: false,
            },
            db: DbConfig {
                path: "data/quarkpcs.db".into(),
            },
        }
    }
}

impl AppConfig {
    pub fn load(
        cli: &CliArgs,
        base_dir: &PathBuf,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = base_dir.join(&cli.config);

        // Auto-create config from defaults if file doesn't exist
        let mut config = if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            toml::from_str(&content).unwrap_or_else(|e| {
                tracing::warn!("Failed to parse config, using defaults: {e}");
                AppConfig::default()
            })
        } else {
            // Create config directory and write default config
            let default_config = AppConfig::default();
            if let Some(parent) = config_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let toml_str = toml::to_string_pretty(&default_config)?;
            std::fs::write(&config_path, &toml_str)?;
            tracing::info!(
                "Created default config at: {}",
                config_path.display()
            );
            default_config
        };

        // CLI / env overrides
        if let Some(ref host) = cli.host {
            config.server.host = host.clone();
        }
        if let Some(port) = cli.port {
            config.server.port = port;
        }
        if let Some(ref cookie) = cli.cookie {
            if !cookie.is_empty() {
                config.quark.cookie = Some(cookie.clone());
            }
        }
        if let Some(ref db_path) = cli.db_path {
            config.db.path = db_path.clone();
        }
        if let Some(ref dir) = cli.download_dir {
            config.download.dir = dir.clone();
        }

        Ok(config)
    }

    pub fn default_config_toml() -> String {
        toml::to_string_pretty(&AppConfig::default()).unwrap_or_default()
    }
}
