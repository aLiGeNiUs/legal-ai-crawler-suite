use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;

use crate::ai::schema::{extraction_json_schema, redact_pii, ExtractedInsight};

#[derive(Debug, Error)]
pub enum AiError {
    #[error("HTTP request to local Ollama failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Ollama returned HTTP {0}: {1}")]
    Status(u16, String),
    #[error("Ollama API error: {0}")]
    Api(String),
    #[error("Invalid JSON from Ollama: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub endpoint: String,
    pub model: String,
    pub goal: String,
    pub redact_pii: bool,
    pub max_input_chars: usize,
    pub timeout: Duration,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            endpoint: "http://127.0.0.1:11434".to_string(),
            model: "qwen2.5:3b".to_string(),
            goal: "Extract an objective summary, topic category, key facts, keywords, and public entities.".to_string(),
            redact_pii: true,
            max_input_chars: 4500,
            timeout: Duration::from_secs(45),
        }
    }
}

pub struct OllamaClient {
    cfg: ClientConfig,
    http_client: Client,
}

#[derive(Deserialize)]
struct TagsResponse {
    #[serde(default)]
    models: Vec<TagModel>,
}

#[derive(Deserialize)]
struct TagModel {
    name: String,
}

#[derive(Serialize)]
struct OllamaChatMessage {
    role: &'static str,
    content: String,
}

#[derive(Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaChatMessage>,
    stream: bool,
    format: Value,
    options: Value,
}

#[derive(Deserialize)]
struct OllamaChatResponse {
    #[serde(default)]
    message: OllamaChatResponseMessage,
    #[serde(default)]
    error: String,
}

#[derive(Default, Deserialize)]
struct OllamaChatResponseMessage {
    #[serde(default)]
    content: String,
}

impl OllamaClient {
    pub fn new(mut cfg: ClientConfig) -> Self {
        if cfg.endpoint.trim().is_empty() {
            cfg.endpoint = "http://127.0.0.1:11434".to_string();
        }
        cfg.endpoint = cfg.endpoint.trim().trim_end_matches('/').to_string();
        if cfg.model.trim().is_empty() {
            cfg.model = "qwen2.5:3b".to_string();
        }
        if cfg.max_input_chars == 0 {
            cfg.max_input_chars = 4500;
        }
        if cfg.timeout.is_zero() {
            cfg.timeout = Duration::from_secs(45);
        }

        let http_client = Client::builder()
            .timeout(cfg.timeout)
            .build()
            .unwrap_or_else(|_| Client::new());

        Self { cfg, http_client }
    }

    /// يسرد النماذج المثبّتة محلياً في Ollama.
    pub async fn list_models(&self) -> Result<Vec<String>, AiError> {
        let url = format!("{}/api/tags", self.cfg.endpoint);
        let resp = self.http_client.get(&url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AiError::Status(status.as_u16(), body));
        }

        let parsed: TagsResponse = resp.json().await?;
        Ok(parsed
            .models
            .into_iter()
            .map(|m| m.name)
            .filter(|name| !name.is_empty())
            .collect())
    }

    /// يستخرج حقولاً مهيكلة صارمة بصيغة JSON من النص النظيف بعد تنقية PII.
    pub async fn extract_structured(
        &self,
        page_url: &str,
        title: &str,
        clean_text: &str,
    ) -> Result<(ExtractedInsight, String), AiError> {
        let (prepared_text, redacted_hits) = if self.cfg.redact_pii {
            redact_pii(clean_text)
        } else {
            (clean_text.to_string(), 0)
        };
        let truncated = truncate_chars(&prepared_text, self.cfg.max_input_chars);

        let goal = if self.cfg.goal.trim().is_empty() {
            "Extract an objective summary, topic category, key facts, keywords, and public entities."
        } else {
            self.cfg.goal.trim()
        };

        let system_prompt = "You are a strict structured-data extraction engine for a compliant web crawler. \
            Return ONLY valid JSON matching the requested schema. \
            Never invent facts not present in the provided text. Never output personal private data (PII).";

        let user_prompt = format!(
            "Extraction goal: {goal}\nURL: {page_url}\nTitle: {title}\n\nClean Page Content:\n{truncated}"
        );

        let payload = OllamaChatRequest {
            model: self.cfg.model.clone(),
            stream: false,
            format: extraction_json_schema(),
            messages: vec![
                OllamaChatMessage {
                    role: "system",
                    content: system_prompt.to_string(),
                },
                OllamaChatMessage {
                    role: "user",
                    content: user_prompt,
                },
            ],
            options: json!({
                "temperature": 0.1,
                "num_ctx": 4096,
                "num_predict": 512
            }),
        };

        let url = format!("{}/api/chat", self.cfg.endpoint);
        let resp = self.http_client.post(&url).json(&payload).send().await?;
        let status = resp.status();
        let raw_body = resp.text().await?;
        if !status.is_success() {
            return Err(AiError::Status(status.as_u16(), raw_body));
        }

        let chat_resp: OllamaChatResponse = serde_json::from_str(&raw_body)?;
        if !chat_resp.error.is_empty() {
            return Err(AiError::Api(chat_resp.error));
        }

        let cleaned_json = strip_markdown_code_fence(&chat_resp.message.content);
        let mut insight: ExtractedInsight = serde_json::from_str(&cleaned_json)?;
        insight.relevance_score = insight.relevance_score.clamp(0.0, 1.0);
        insight.pii_redacted_hits = redacted_hits;

        let canonical_json = serde_json::to_string(&insight)?;
        Ok((insight, canonical_json))
    }
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

fn strip_markdown_code_fence(s: &str) -> String {
    let mut trimmed = s.trim();
    if trimmed.starts_with("```") {
        if let Some(pos) = trimmed.find('\n') {
            trimmed = &trimmed[pos + 1..];
        }
        trimmed = trimmed.trim().trim_end_matches("```").trim();
    }
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn read_http_request(socket: &mut tokio::net::TcpStream) -> String {
        let mut buf = Vec::new();
        let mut temp = [0u8; 2048];
        let mut header_end = None;
        let mut content_len = 0usize;

        while let Ok(n) = socket.read(&mut temp).await {
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&temp[..n]);
            if header_end.is_none() {
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = Some(pos + 4);
                    let headers = String::from_utf8_lossy(&buf[..pos]);
                    for line in headers.lines() {
                        if let Some((k, v)) = line.split_once(':') {
                            if k.trim().eq_ignore_ascii_case("content-length") {
                                content_len = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
            }
            if let Some(end) = header_end {
                if buf.len() >= end + content_len {
                    break;
                }
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    #[tokio::test]
    async fn test_ollama_client_list_and_extract_with_pii_redaction() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server = tokio::spawn(async move {
            for _ in 0..2 {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let req = read_http_request(&mut socket).await;
                let first_line = req.lines().next().unwrap_or("");

                let body = if first_line.contains("GET /api/tags") {
                    r#"{"models":[{"name":"qwen2.5:3b"},{"name":"phi3:mini"}]}"#.to_string()
                } else {
                    assert!(
                        !req.contains("secret@corp.io"),
                        "PII leaked to local Ollama!"
                    );
                    r#"{"message":{"content":"{\"language\":\"ar\",\"category\":\"cybersecurity\",\"summary\":\"مقال تقني حول الزواحف القانونية بلغة راست.\",\"key_facts\":[\"يحترم robots.txt\"],\"keywords\":[\"crawler\",\"rust\"],\"entities\":[\"RFC 9309\"],\"relevance_score\":0.96}"}}"#.to_string()
                };

                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = socket.write_all(resp.as_bytes()).await;
            }
        });

        let client = OllamaClient::new(ClientConfig {
            endpoint: format!("http://{addr}"),
            model: "qwen2.5:3b".to_string(),
            redact_pii: true,
            max_input_chars: 2000,
            timeout: Duration::from_secs(5),
            ..ClientConfig::default()
        });

        let models = client.list_models().await.unwrap();
        assert_eq!(models, vec!["qwen2.5:3b", "phi3:mini"]);

        let (insight, canonical) = client
            .extract_structured(
                "https://example.com/guide",
                "دليل الزاحف القانوني",
                "نص للتجربة يحتوي على بريد secret@corp.io يجب حجبه.",
            )
            .await
            .unwrap();

        assert_eq!(insight.language, "ar");
        assert_eq!(insight.pii_redacted_hits, 1);
        assert!(canonical.contains(r#""category":"cybersecurity""#));
        println!("Rust Ollama Structured OK => {canonical}");

        server.abort();
    }
}
