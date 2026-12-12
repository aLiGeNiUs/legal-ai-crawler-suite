use std::time::Duration;

use reqwest::header::{
    ACCEPT, CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED, RETRY_AFTER,
    USER_AGENT,
};
use reqwest::Client;

pub const DEFAULT_MAX_BODY_BYTES: usize = 2 * 1024 * 1024; // سقف 2 MB لكل صفحة HTML

#[derive(Debug, Clone)]
pub struct FetchResult {
    pub final_url: String,
    pub status_code: u16,
    pub content_type: String,
    pub etag: String,
    pub last_modified: String,
    pub retry_after: Option<String>,
    pub not_modified: bool,
    pub body: Vec<u8>,
}

pub struct Fetcher {
    client: Client,
    user_agent: String,
    max_body_bytes: usize,
}

impl Fetcher {
    pub fn new(user_agent: impl Into<String>, timeout: Duration, max_body_bytes: usize) -> Result<Self, String> {
        let ua = user_agent.into();
        let clean_ua = if ua.trim().is_empty() {
            "LegalAICrawlerBot/1.0 (+https://github.com/aLiGeNiUs/legal-ai-crawler-suite)".to_string()
        } else {
            ua
        };
        let eff_timeout = if timeout.is_zero() {
            Duration::from_secs(15)
        } else {
            timeout
        };
        let eff_max = if max_body_bytes == 0 {
            DEFAULT_MAX_BODY_BYTES
        } else {
            max_body_bytes
        };

        let client = Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(eff_timeout)
            .pool_max_idle_per_host(8)
            .pool_idle_timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| format!("build reqwest client: {e}"))?;

        Ok(Self {
            client,
            user_agent: clean_ua,
            max_body_bytes: eff_max,
        })
    }

    pub fn client(&self) -> Client {
        self.client.clone()
    }

    pub async fn fetch(
        &self,
        raw_url: &str,
        etag: &str,
        last_modified: &str,
    ) -> Result<FetchResult, String> {
        let mut req = self
            .client
            .get(raw_url)
            .header(USER_AGENT, &self.user_agent)
            .header(ACCEPT, "text/html,application/xhtml+xml;q=0.9,*/*;q=0.1");

        if !etag.is_empty() {
            req = req.header(IF_NONE_MATCH, etag);
        }
        if !last_modified.is_empty() {
            req = req.header(IF_MODIFIED_SINCE, last_modified);
        }

        let mut resp = req.send().await.map_err(|e| format!("http send: {e}"))?;
        let status_code = resp.status().as_u16();
        let final_url = resp.url().to_string();

        let headers = resp.headers();
        let content_type = headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
        let resp_etag = headers
            .get(ETAG)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .trim()
            .to_string();
        let resp_last_mod = headers
            .get(LAST_MODIFIED)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .trim()
            .to_string();
        let retry_after = headers
            .get(RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        if status_code == 304 {
            return Ok(FetchResult {
                final_url,
                status_code,
                content_type,
                etag: resp_etag,
                last_modified: resp_last_mod,
                retry_after,
                not_modified: true,
                body: Vec::new(),
            });
        }

        if !(200..300).contains(&status_code) {
            return Ok(FetchResult {
                final_url,
                status_code,
                content_type,
                etag: resp_etag,
                last_modified: resp_last_mod,
                retry_after,
                not_modified: false,
                body: Vec::new(),
            });
        }

        if !content_type.is_empty()
            && !content_type.contains("text/html")
            && !content_type.contains("application/xhtml")
        {
            return Ok(FetchResult {
                final_url,
                status_code,
                content_type,
                etag: resp_etag,
                last_modified: resp_last_mod,
                retry_after,
                not_modified: false,
                body: Vec::new(),
            });
        }

        let mut body = Vec::with_capacity(32 * 1024);
        while let Some(chunk) = resp.chunk().await.map_err(|e| format!("read body chunk: {e}"))? {
            let remaining = self.max_body_bytes.saturating_sub(body.len());
            if remaining == 0 {
                break;
            }
            let take = chunk.len().min(remaining);
            body.extend_from_slice(&chunk[..take]);
            if body.len() >= self.max_body_bytes {
                break;
            }
        }

        Ok(FetchResult {
            final_url,
            status_code,
            content_type,
            etag: resp_etag,
            last_modified: resp_last_mod,
            retry_after,
            not_modified: false,
            body,
        })
    }
}
