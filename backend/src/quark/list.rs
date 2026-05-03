use super::api::ApiClient;
use super::error::Result;
use super::types::{ListPage, QuarkEntry};
use std::collections::HashMap;

pub struct ListBuilder<'a> {
    api: &'a ApiClient,
    pdir_fid: String,
    page: u32,
    page_size: u32,
    order_by: String,
    order_dir: String,
}

impl<'a> ListBuilder<'a> {
    pub fn new(api: &'a ApiClient) -> Self {
        Self {
            api,
            pdir_fid: "0".into(),
            page: 1,
            page_size: 50,
            order_by: "updated_at".into(),
            order_dir: "desc".into(),
        }
    }

    pub fn pdir_fid(mut self, fid: impl Into<String>) -> Self {
        self.pdir_fid = fid.into();
        self
    }

    pub fn page(mut self, page: u32) -> Self {
        self.page = page;
        self
    }

    pub fn page_size(mut self, size: u32) -> Self {
        self.page_size = size.min(200);
        self
    }

    pub fn order_by(mut self, field: impl Into<String>) -> Self {
        self.order_by = field.into();
        self
    }

    pub fn order_dir(mut self, dir: impl Into<String>) -> Self {
        self.order_dir = dir.into();
        self
    }

    pub async fn execute(self) -> Result<ListPage> {
        let mut params = HashMap::new();
        params.insert("pdir_fid", self.pdir_fid.clone());
        params.insert("page", self.page.to_string());
        params.insert("page_size", self.page_size.to_string());
        params.insert("order_by", self.order_by);
        params.insert("order_dir", self.order_dir);

        let resp = self
            .api
            .get::<serde_json::Value>("/1/clouddrive/file/sort", Some(&params))
            .await?;

        let data = resp.data.unwrap_or_default();
        let list: Vec<QuarkEntry> =
            serde_json::from_value(data.get("list").cloned().unwrap_or(serde_json::json!([])))?;

        let total: u64 = data
            .get("total")
            .and_then(|t| t.as_u64())
            .unwrap_or(list.len() as u64);

        Ok(ListPage {
            total,
            page: self.page,
            page_size: self.page_size,
            has_more: list.len() == self.page_size as usize,
            entries: list,
        })
    }
}
