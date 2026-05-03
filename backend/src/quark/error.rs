use std::fmt;

#[derive(Debug)]
pub enum QuarkApiError {
    Network(reqwest::Error),
    Json(serde_json::Error),
    Api { code: i32, message: String },
    Auth(String),
    NotFound(String),
    Parse(String),
    Io(std::io::Error),
}

impl fmt::Display for QuarkApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuarkApiError::Network(e) => write!(f, "Network error: {e}"),
            QuarkApiError::Json(e) => write!(f, "JSON parse error: {e}"),
            QuarkApiError::Api { code, message } => write!(f, "API error [{code}]: {message}"),
            QuarkApiError::Auth(m) => write!(f, "Auth error: {m}"),
            QuarkApiError::NotFound(m) => write!(f, "Not found: {m}"),
            QuarkApiError::Parse(m) => write!(f, "Parse error: {m}"),
            QuarkApiError::Io(e) => write!(f, "IO error: {e}"),
        }
    }
}

impl std::error::Error for QuarkApiError {}

impl From<reqwest::Error> for QuarkApiError {
    fn from(e: reqwest::Error) -> Self {
        QuarkApiError::Network(e)
    }
}

impl From<serde_json::Error> for QuarkApiError {
    fn from(e: serde_json::Error) -> Self {
        QuarkApiError::Json(e)
    }
}

impl From<std::io::Error> for QuarkApiError {
    fn from(e: std::io::Error) -> Self {
        QuarkApiError::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, QuarkApiError>;
