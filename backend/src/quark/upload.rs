use super::api::ApiClient;
use super::client::QuarkClient;
use super::error::{QuarkApiError, Result};
use super::types::QuarkEntry;
use sha2::{Digest, Sha256};
use std::path::Path;
use tracing::{debug, info};

pub struct UploadPreflight {
    pub file_name: String,
    pub file_size: u64,
    pub md5: String,
    pub sha1: String,
    pub fast_transfer: bool,
    pub upload_url: Option<String>,
    pub session_id: Option<String>,
    pub chunk_indices: Option<Vec<u32>>,
}

impl QuarkClient {
    pub async fn upload_file(
        &self,
        local_path: &Path,
        pdir_fid: &str,
        conflict: &str,
        file_name: Option<&str>,
    ) -> Result<QuarkEntry> {
        if !local_path.exists() {
            return Err(QuarkApiError::Parse(format!(
                "File not found: {}",
                local_path.display()
            )));
        }

        let metadata = std::fs::metadata(local_path)?;
        let file_size = metadata.len();
        let name = file_name
            .unwrap_or_else(|| {
                local_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown")
            })
            .to_string();

        // Compute hashes for fast-transfer check
        let file_bytes = std::fs::read(local_path)?;
        let md5 = format!("{:x}", md5::compute(&file_bytes));
        let file_sha1 = {
            let mut hasher = Sha256::new();
            hasher.update(&file_bytes);
            format!("{:x}", hasher.finalize())
        };

        // Preflight request
        let preflight_body = serde_json::json!({
            "name": name,
            "pdir_fid": pdir_fid,
            "size": file_size,
            "md5": md5,
            "sha1": file_sha1,
            "conflict_strategy": conflict,
        });

        use std::collections::HashMap;
        let mut params = HashMap::new();
        params.insert("pdir_fid", pdir_fid.to_string());

        let resp = self
            .api
            .post::<serde_json::Value>(
                "/1/clouddrive/file",
                Some(&preflight_body),
                Some(&params),
            )
            .await?;

        let data = resp.data.ok_or_else(|| {
            QuarkApiError::Parse("No upload response data".into())
        })?;

        // Check if fast-transfer matched
        if data.get("fast_transfer").and_then(|v| v.as_bool()).unwrap_or(false) {
            info!("Fast-transfer: {name}");
            return Ok(QuarkEntry {
                fid: data["fid"].as_str().unwrap_or("").into(),
                parent_fid: pdir_fid.into(),
                name,
                is_dir: false,
                size: file_size,
                md5: Some(md5),
                content_type: None,
                created_at: None,
                updated_at: None,
            });
        }

        // Get upload URL for chunked upload
        let upload_url = data["upload_url"]
            .as_str()
            .ok_or_else(|| QuarkApiError::Parse("No upload URL".into()))?
            .to_string();

        let session_id = data["session_id"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_default();

        // For small files, do single upload
        if file_size < 4 * 1024 * 1024 {
            let form = reqwest::multipart::Form::new()
                .part("file", reqwest::multipart::Part::bytes(file_bytes)
                    .file_name(name.clone()));

            let resp = self
                .api
                .post_form::<serde_json::Value>(&upload_url, form)
                .await?;

            info!("Uploaded: {name}");
            return Ok(QuarkEntry {
                fid: resp
                    .data
                    .and_then(|d| d["fid"].as_str().map(|s| s.to_string()))
                    .unwrap_or_default(),
                parent_fid: pdir_fid.into(),
                name,
                is_dir: false,
                size: file_size,
                md5: Some(md5),
                content_type: None,
                created_at: None,
                updated_at: None,
            });
        }

        // Chunked upload for larger files
        self.upload_chunked(&upload_url, &file_bytes, &name, file_size)
            .await?;

        info!("Chunked upload complete: {name}");
        Ok(QuarkEntry {
            fid: data["fid"].as_str().unwrap_or("").into(),
            parent_fid: pdir_fid.into(),
            name,
            is_dir: false,
            size: file_size,
            md5: Some(md5),
            content_type: None,
            created_at: None,
            updated_at: None,
        })
    }

    async fn upload_chunked(
        &self,
        upload_url: &str,
        file_bytes: &[u8],
        file_name: &str,
        file_size: u64,
    ) -> Result<()> {
        let chunk_size: usize = 4 * 1024 * 1024; // 4MB chunks
        let total_chunks = ((file_size as usize + chunk_size - 1) / chunk_size) as u32;

        for i in 0..total_chunks {
            let start = i as usize * chunk_size;
            let end = std::cmp::min(start + chunk_size, file_bytes.len());
            let chunk = &file_bytes[start..end];

            let form = reqwest::multipart::Form::new().part(
                "file",
                reqwest::multipart::Part::bytes(chunk.to_vec())
                    .file_name(format!("{}.part{}", file_name, i)),
            );

            let chunk_url = format!("{upload_url}&chunk={i}&chunks={total_chunks}");
            self.api
                .post_form::<serde_json::Value>(&chunk_url, form)
                .await?;

            debug!("Uploaded chunk {}/{}", i + 1, total_chunks);
        }

        Ok(())
    }
}
