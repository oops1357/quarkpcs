use serde::{Deserialize, Serialize};

pub type Fid = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarkEntry {
    pub fid: Fid,
    pub parent_fid: Fid,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub md5: Option<String>,
    pub content_type: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPage {
    pub entries: Vec<QuarkEntry>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub has_more: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadSession {
    pub session_id: String,
    pub chunk_size: u64,
    pub chunks: Vec<u32>,
    pub upload_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadInfo {
    pub download_url: String,
    pub file_name: String,
    pub file_size: u64,
    pub md5: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub user_id: Option<String>,
    pub nick_name: Option<String>,
    pub avatar_url: Option<String>,
    pub total_size: Option<u64>,
    pub used_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbItem {
    pub fid: Fid,
    pub name: String,
}

/// Generic Quark API response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarkResponse<T> {
    pub code: i32,
    pub message: Option<String>,
    pub data: Option<T>,
    #[serde(default)]
    pub total: Option<u64>,
}
