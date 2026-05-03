use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskResumeData {
    pub version: u8,
    pub task_type: String,
    pub remote_fid: String,
    pub remote_name: String,
    pub local_path: String,
    pub file_size: u64,
    pub completed_chunks: Vec<u32>,
    pub chunk_size: usize,
    pub total_chunks: u32,
    pub download_url: Option<String>,
    pub md5: Option<String>,
    pub created_at: String,
}

impl TaskResumeData {
    pub fn task_file_path(local_path: &str) -> String {
        format!("{local_path}.quarkpcs.task")
    }

    pub fn save(&self, local_path: &str) -> Result<(), std::io::Error> {
        let path = Self::task_file_path(local_path);
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, json)?;
        Ok(())
    }

    pub fn load(local_path: &str) -> Result<Option<Self>, std::io::Error> {
        let path = Self::task_file_path(local_path);
        if !Path::new(&path).exists() {
            return Ok(None);
        }
        let json = std::fs::read_to_string(&path)?;
        let data: Self = serde_json::from_str(&json)?;
        Ok(Some(data))
    }

    pub fn remove(local_path: &str) -> Result<(), std::io::Error> {
        let path = Self::task_file_path(local_path);
        if Path::new(&path).exists() {
            std::fs::remove_file(&path)?;
        }
        Ok(())
    }
}
