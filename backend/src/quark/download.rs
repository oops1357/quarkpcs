use super::client::QuarkClient;
use super::error::{QuarkApiError, Result};
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;
use tracing::{debug, info};

impl QuarkClient {
    pub async fn download_file(
        &self,
        fid: &str,
        local_path: &Path,
        resume: bool,
    ) -> Result<()> {
        let info = self.get_download_info(fid).await?;

        if info.download_url.is_empty() {
            return Err(QuarkApiError::Parse("Empty download URL".into()));
        }

        if let Some(parent) = local_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let mut file = if resume && local_path.exists() {
            let existing_size = tokio::fs::metadata(local_path).await?.len();
            if existing_size >= info.file_size {
                return Ok(()); // already complete
            }
            tokio::fs::OpenOptions::new()
                .append(true)
                .open(local_path)
                .await?
        } else {
            tokio::fs::File::create(local_path).await?
        };

        let resp = self
            .api
            .http_client()
            .get(&info.download_url)
            .send()
            .await?;

        let bytes = resp.bytes().await?;
        file.write_all(&bytes).await?;
        file.flush().await?;

        info!("Downloaded {} -> {}", info.file_name, local_path.display());
        Ok(())
    }

    pub async fn download_file_streaming(
        &self,
        url: &str,
        local_path: &PathBuf,
        file_size: u64,
        chunk_size: usize,
    ) -> Result<()> {
        let client = self.api.http_client();

        let mut file = tokio::fs::File::create(local_path).await?;
        let mut downloaded: u64 = 0;
        let mut chunk_idx: u32 = 0;

        while downloaded < file_size {
            let start = chunk_idx as u64 * chunk_size as u64;
            let end = std::cmp::min(start + chunk_size as u64 - 1, file_size - 1);

            let resp = client
                .get(url)
                .header("Range", format!("bytes={start}-{end}"))
                .send()
                .await?;

            let bytes = resp.bytes().await?;
            file.write_all(&bytes).await?;
            downloaded += bytes.len() as u64;
            chunk_idx += 1;

            debug!(
                "Chunk {chunk_idx}: {}/{} bytes ({:.1}%)",
                downloaded,
                file_size,
                (downloaded as f64 / file_size as f64) * 100.0
            );
        }

        file.flush().await?;
        Ok(())
    }
}
