use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read/write config file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to serialize/deserialize config JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub language: String,
    pub user_agent: String,
    pub same_domain_only: bool,
    #[serde(default)]
    pub include_subdomains: bool,
    pub strict_robots: bool,
    #[serde(rename = "enableSimHash")]
    pub enable_simhash: bool,
    pub redact_pii: bool,
    pub max_pages: usize,
    pub max_depth: usize,
    pub concurrency: usize,
    pub delay_ms: u64,
    pub simhash_max_dist: u32,
    pub db_path: String,

    // إعدادات الذكاء الاصطناعي المحلي (Ollama)
    pub enable_ai: bool,
    pub ollama_endpoint: String,
    pub ollama_model: String,
    pub ai_prompt_goal: String,
    pub ai_max_input_char: usize,
    pub ai_timeout_sec: u64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            user_agent: "LegalAICrawlerBot/1.0 (+https://github.com/aLiGeNiUs/legal-ai-crawler-suite)".to_string(),
            same_domain_only: true,
            include_subdomains: false,
            strict_robots: true,
            enable_simhash: true,
            redact_pii: true,
            max_pages: 100,
            max_depth: 2,
            concurrency: 6,
            delay_ms: 1000,
            simhash_max_dist: 3,
            db_path: "data/crawler_rust.db".to_string(),

            enable_ai: false,
            ollama_endpoint: "http://127.0.0.1:11434".to_string(),
            ollama_model: "qwen2.5:3b".to_string(),
            ai_prompt_goal: "استخراج الملخص، الموضوع الرئيسي، الكلمات المفتاحية، والكيانات المهمة دون بيانات شخصية.".to_string(),
            ai_max_input_char: 4500,
            ai_timeout_sec: 45,
        }
    }
}

impl AppConfig {
    /// يضبط جميع الحقول ضمن الحدود الآمنة والقانونية.
    pub fn sanitize(&mut self) {
        let def = Self::default();
        if self.language.trim().is_empty() {
            self.language = def.language;
        }
        if self.user_agent.trim().is_empty() {
            self.user_agent = def.user_agent;
        }
        if self.max_pages == 0 {
            self.max_pages = def.max_pages;
        } else if self.max_pages > 200_000 {
            self.max_pages = 200_000;
        }
        if self.max_depth > 10 {
            self.max_depth = 10;
        }
        if self.concurrency == 0 {
            self.concurrency = def.concurrency;
        } else if self.concurrency > 128 {
            self.concurrency = 128;
        }
        if self.delay_ms < 200 {
            self.delay_ms = 200;
        }
        if self.simhash_max_dist > 16 {
            self.simhash_max_dist = def.simhash_max_dist;
        }
        if self.db_path.trim().is_empty() {
            self.db_path = def.db_path;
        }
        if self.ollama_endpoint.trim().is_empty() {
            self.ollama_endpoint = def.ollama_endpoint;
        }
        self.ollama_endpoint = self.ollama_endpoint.trim().trim_end_matches('/').to_string();
        if self.ollama_model.trim().is_empty() {
            self.ollama_model = def.ollama_model;
        }
        if !(500..=24_000).contains(&self.ai_max_input_char) {
            self.ai_max_input_char = def.ai_max_input_char;
        }
        if !(5..=300).contains(&self.ai_timeout_sec) {
            self.ai_timeout_sec = def.ai_timeout_sec;
        }
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path)?;
        let mut cfg: Self = serde_json::from_str(&raw)?;
        cfg.sanitize();
        Ok(cfg)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), ConfigError> {
        let mut sanitized = self.clone();
        sanitized.sanitize();
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let raw = serde_json::to_string_pretty(&sanitized)?;
        fs::write(path, raw)?;
        Ok(())
    }
}
