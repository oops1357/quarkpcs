use super::error::{QuarkApiError, Result};
use super::types::QuarkResponse;
use reqwest::header;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::debug;

const API_BASE: &str = "https://drive-pc.quark.cn";

#[derive(Clone)]
pub struct ApiClient {
    http: reqwest::Client,
    api_base: String,
    cookie: Arc<dashmap::DashMap<String, String>>,
}

impl ApiClient {
    pub fn new(cookie: Option<&str>, api_base: Option<&str>) -> Result<Self> {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            header::USER_AGENT,
            header::HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            ),
        );
        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json, text/plain, */*"),
        );

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .cookie_store(true)
            .build()?;

        let cookie_map = dashmap::DashMap::new();
        if let Some(c) = cookie {
            for part in c.split(';') {
                let part = part.trim();
                if let Some((k, v)) = part.split_once('=') {
                    cookie_map.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }

        Ok(Self {
            http,
            api_base: api_base.unwrap_or(API_BASE).trim_end_matches('/').to_string(),
            cookie: Arc::new(cookie_map),
        })
    }

    pub fn set_cookie(&self, cookie: &str) {
        self.cookie.clear();
        for part in cookie.split(';') {
            let part = part.trim();
            if let Some((k, v)) = part.split_once('=') {
                self.cookie.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }

    pub fn get_cookie(&self) -> String {
        self.cookie
            .iter()
            .map(|kv| format!("{}={}", kv.key(), kv.value()))
            .collect::<Vec<_>>()
            .join("; ")
    }

    pub fn cookie_str(&self) -> String {
        self.get_cookie()
    }

    pub async fn get<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        params: Option<&HashMap<&str, String>>,
    ) -> Result<QuarkResponse<T>> {
        let mut req = self.http.get(format!("{}{}", self.api_base, path));
        req = req.header(header::COOKIE, self.cookie_str());

        if let Some(params) = params {
            req = req.query(params);
        }

        let resp = req.send().await?;
        self.handle_response(resp).await
    }

    pub async fn post<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        body: Option<&serde_json::Value>,
        params: Option<&HashMap<&str, String>>,
    ) -> Result<QuarkResponse<T>> {
        let mut req = self.http.post(format!("{}{}", self.api_base, path));
        req = req
            .header(header::COOKIE, self.cookie_str())
            .header(header::CONTENT_TYPE, "application/json");

        if let Some(params) = params {
            req = req.query(params);
        }
        if let Some(b) = body {
            req = req.json(b);
        }

        let resp = req.send().await?;
        self.handle_response(resp).await
    }

    pub async fn post_form<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        form: reqwest::multipart::Form,
    ) -> Result<QuarkResponse<T>> {
        let resp = self
            .http
            .post(url)
            .header(header::COOKIE, self.cookie_str())
            .multipart(form)
            .send()
            .await?;

        self.handle_response(resp).await
    }

    async fn handle_response<T: serde::de::DeserializeOwned>(
        &self,
        resp: reqwest::Response,
    ) -> Result<QuarkResponse<T>> {
        let status = resp.status();

        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(QuarkApiError::Auth("Cookie expired or invalid".into()));
        }

        let text = resp.text().await?;
        debug!("API response [{}]: {}", status, &text[..text.len().min(500)]);

        if !status.is_success() {
            return Err(QuarkApiError::Api {
                code: status.as_u16() as i32,
                message: text,
            });
        }

        let parsed: QuarkResponse<T> = serde_json::from_str(&text)?;

        if parsed.code != 0 && parsed.code != 200 {
            return Err(QuarkApiError::Api {
                code: parsed.code,
                message: parsed.message.unwrap_or_default(),
            });
        }

        Ok(parsed)
    }

    pub fn http_client(&self) -> &reqwest::Client {
        &self.http
    }
}
