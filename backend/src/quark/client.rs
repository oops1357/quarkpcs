use super::api::ApiClient;
use super::error::{QuarkApiError, Result};
use super::list::ListBuilder;
use super::types::{BreadcrumbItem, DownloadInfo, ListPage, QuarkEntry, UserInfo};

pub struct QuarkClientBuilder {
    cookie: Option<String>,
    api_base_url: Option<String>,
}

impl QuarkClientBuilder {
    pub fn new() -> Self {
        Self {
            cookie: None,
            api_base_url: None,
        }
    }

    pub fn cookie(mut self, cookie: impl Into<String>) -> Self {
        self.cookie = Some(cookie.into());
        self
    }

    pub fn api_base_url(mut self, url: impl Into<String>) -> Self {
        self.api_base_url = Some(url.into());
        self
    }

    pub fn build(self) -> Result<QuarkClient> {
        let api = ApiClient::new(self.cookie.as_deref(), self.api_base_url.as_deref())?;
        Ok(QuarkClient { api })
    }
}

#[derive(Clone)]
pub struct QuarkClient {
    pub(crate) api: ApiClient,
}

impl QuarkClient {
    pub fn builder() -> QuarkClientBuilder {
        QuarkClientBuilder::new()
    }

    pub fn api(&self) -> &ApiClient {
        &self.api
    }

    pub fn set_cookie(&self, cookie: &str) {
        self.api.set_cookie(cookie);
    }

    pub fn cookie(&self) -> String {
        self.api.cookie_str()
    }

    // ---- File list operations ----

    pub fn list(&self) -> ListBuilder {
        ListBuilder::new(&self.api)
    }

    pub async fn list_dir(
        &self,
        pdir_fid: &str,
        page: u32,
        page_size: u32,
        order_by: &str,
        order_dir: &str,
    ) -> Result<ListPage> {
        self.list()
            .pdir_fid(pdir_fid)
            .page(page)
            .page_size(page_size)
            .order_by(order_by)
            .order_dir(order_dir)
            .execute()
            .await
    }

    pub async fn search(
        &self,
        query: &str,
        pdir_fid: &str,
        page: u32,
        page_size: u32,
    ) -> Result<ListPage> {
        use std::collections::HashMap;
        let mut params = HashMap::new();
        params.insert("q", query.to_string());
        params.insert("pdir_fid", pdir_fid.to_string());
        params.insert("page", page.to_string());
        params.insert("page_size", page_size.to_string());

        let resp = self
            .api
            .get::<serde_json::Value>("/1/clouddrive/file/search", Some(&params))
            .await?;

        let data = resp.data.ok_or_else(|| {
            QuarkApiError::Parse("No data in search response".into())
        })?;

        let list: Vec<QuarkEntry> =
            serde_json::from_value(data.get("list").cloned().unwrap_or(serde_json::json!([])))?;

        let total = data
            .get("total")
            .and_then(|t| t.as_u64())
            .unwrap_or(list.len() as u64);

        Ok(ListPage {
            total,
            page,
            page_size,
            has_more: list.len() == page_size as usize,
            entries: list,
        })
    }

    pub async fn get_info(&self, fid: &str) -> Result<QuarkEntry> {
        use std::collections::HashMap;
        let mut params = HashMap::new();
        params.insert("fid", fid.to_string());

        let resp = self
            .api
            .get::<serde_json::Value>("/1/clouddrive/file/info", Some(&params))
            .await?;

        let data = resp.data.ok_or_else(|| {
            QuarkApiError::NotFound(format!("File not found: {fid}"))
        })?;

        // API returns { "list": [...] }, extract first entry
        if let Some(list) = data.get("list").and_then(|v| v.as_array()) {
            if let Some(first) = list.first() {
                return Ok(serde_json::from_value(first.clone())?);
            }
        }

        // Fallback: try deserializing data directly
        Ok(serde_json::from_value(data)?)
    }

    pub async fn get_breadcrumb(&self, fid: &str) -> Result<Vec<BreadcrumbItem>> {
        let mut path = Vec::new();
        let mut current_fid = fid.to_string();

        loop {
            let entry = self.get_info(&current_fid).await?;
            path.push(BreadcrumbItem {
                fid: current_fid.clone(),
                name: entry.name.clone(),
            });
            if entry.parent_fid == "0" || entry.parent_fid == current_fid {
                path.push(BreadcrumbItem {
                    fid: "0".into(),
                    name: "根目录".into(),
                });
                break;
            }
            current_fid = entry.parent_fid;
        }

        path.reverse();
        Ok(path)
    }

    pub async fn create_folder(&self, pdir_fid: &str, name: &str) -> Result<QuarkEntry> {
        use std::collections::HashMap;
        let mut params = HashMap::new();
        params.insert("pdir_fid", pdir_fid.to_string());

        let body = serde_json::json!({
            "name": name,
            "pdir_fid": pdir_fid,
        });

        let resp = self
            .api
            .post::<serde_json::Value>("/1/clouddrive/file", Some(&body), Some(&params))
            .await?;

        let data = resp.data.ok_or_else(|| {
            QuarkApiError::Parse("Failed to create folder".into())
        })?;

        // Try extracting from "list" or deserialize directly
        if let Some(list) = data.get("list").and_then(|v| v.as_array()) {
            if let Some(first) = list.first() {
                return Ok(serde_json::from_value(first.clone())?);
            }
        }

        Ok(serde_json::from_value(data)?)
    }

    pub async fn rename(&self, fid: &str, new_name: &str) -> Result<()> {
        let body = serde_json::json!({
            "fid": fid,
            "name": new_name,
        });
        self.api
            .post::<serde_json::Value>("/1/clouddrive/file/rename", Some(&body), None)
            .await?;
        Ok(())
    }

    pub async fn delete(&self, fids: &[&str]) -> Result<()> {
        let body = serde_json::json!({ "fids": fids });
        self.api
            .post::<serde_json::Value>("/1/clouddrive/file/delete", Some(&body), None)
            .await?;
        Ok(())
    }

    pub async fn move_items(&self, fids: &[&str], target_pdir_fid: &str) -> Result<()> {
        let body = serde_json::json!({
            "fids": fids,
            "to_pdir_fid": target_pdir_fid,
        });
        self.api
            .post::<serde_json::Value>("/1/clouddrive/file/move", Some(&body), None)
            .await?;
        Ok(())
    }

    pub async fn get_download_info(&self, fid: &str) -> Result<DownloadInfo> {
        let body = serde_json::json!({ "fids": [fid] });
        let resp = self
            .api
            .post::<serde_json::Value>("/1/clouddrive/file/download", Some(&body), None)
            .await?;

        let data = resp
            .data
            .ok_or_else(|| QuarkApiError::Parse("No download data".into()))?;

        let items = data
            .get("list")
            .and_then(|l| l.as_array())
            .ok_or_else(|| QuarkApiError::Parse("No download list".into()))?;

        let item = items
            .first()
            .ok_or_else(|| QuarkApiError::NotFound("No download URL".into()))?;

        Ok(DownloadInfo {
            download_url: item["download_url"].as_str().unwrap_or("").to_string(),
            file_name: item["file_name"].as_str().unwrap_or("unknown").to_string(),
            file_size: item["file_size"].as_u64().unwrap_or(0),
            md5: item["md5"].as_str().map(|s| s.to_string()),
        })
    }

    pub async fn validate_auth(&self) -> Result<UserInfo> {
        let resp = self
            .api
            .get::<serde_json::Value>("/account/info", None)
            .await?;

        let data = resp
            .data
            .ok_or_else(|| QuarkApiError::Auth("Cannot get account info".into()))?;

        Ok(UserInfo {
            user_id: data["user_id"].as_str().map(|s| s.to_string()),
            nick_name: data["nick_name"].as_str().map(|s| s.to_string()),
            avatar_url: data["avatar_url"].as_str().map(|s| s.to_string()),
            total_size: data["total_size"].as_u64(),
            used_size: data["used_size"].as_u64(),
        })
    }
}
