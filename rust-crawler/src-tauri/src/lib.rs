pub mod ai;
pub mod cleaner;
pub mod compliance;
pub mod config;
pub mod dedup;
pub mod engine;
pub mod storage;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Utc;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tauri_plugin_dialog::DialogExt;

use crate::ai::ollama_client::{ClientConfig, OllamaClient};
use crate::config::AppConfig;
use crate::engine::coordinator::{Coordinator, CrawlConfig, CrawlStats, StatsCallback};
use crate::storage::sqlite_wal::{PageRecord, SqliteStore};

const DEFAULT_CONFIG_FILE: &str = "data/config_rust.json";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub edition: String,
    pub rust_engine: String,
    pub os: String,
    pub arch: String,
    pub num_cpu: usize,
    pub memory_mode: String,
}

struct InnerState {
    config_path: PathBuf,
    cfg: AppConfig,
    store: Option<Arc<SqliteStore>>,
    store_path: String,
    coord: Option<Arc<Coordinator>>,
}

pub struct AppState {
    inner: Mutex<InnerState>,
}

impl AppState {
    fn new() -> Self {
        let config_path = PathBuf::from(DEFAULT_CONFIG_FILE);
        let cfg = AppConfig::load(&config_path).unwrap_or_default();
        let store = SqliteStore::open(&cfg.db_path).ok().map(Arc::new);
        let store_path = cfg.db_path.clone();

        Self {
            inner: Mutex::new(InnerState {
                config_path,
                cfg,
                store,
                store_path,
                coord: None,
            }),
        }
    }

    fn ensure_store(&self, db_path: &str) -> Result<Arc<SqliteStore>, String> {
        let mut st = self
            .inner
            .lock()
            .map_err(|_| "application state lock poisoned".to_string())?;
        ensure_store_locked(&mut st, db_path)
    }

    fn request_stop(&self) {
        if let Ok(st) = self.inner.lock() {
            if let Some(ref coord) = st.coord {
                coord.request_stop();
            }
        }
    }
}

fn ensure_store_locked(st: &mut InnerState, db_path: &str) -> Result<Arc<SqliteStore>, String> {
    let clean_path = if db_path.trim().is_empty() {
        AppConfig::default().db_path
    } else {
        db_path.trim().to_string()
    };

    if let Some(ref existing) = st.store {
        if st.store_path == clean_path {
            return Ok(Arc::clone(existing));
        }
    }

    let opened = Arc::new(
        SqliteStore::open(&clean_path).map_err(|e| format!("open sqlite wal: {e}"))?,
    );
    st.store = Some(Arc::clone(&opened));
    st.store_path = clean_path;
    Ok(opened)
}

#[tauri::command]
fn get_app_status() -> AppStatus {
    let num_cpu = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);

    AppStatus {
        edition: "Rust Edition (Tauri v2)".to_string(),
        rust_engine: "Tokio + lol_html (Zero-GC)".to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        num_cpu,
        memory_mode: "Deterministic RAII (No GC)".to_string(),
    }
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    let st = state
        .inner
        .lock()
        .map_err(|_| "application state lock poisoned".to_string())?;
    Ok(st.cfg.clone())
}

#[tauri::command]
fn save_config(mut cfg: AppConfig, state: State<'_, AppState>) -> Result<(), String> {
    cfg.sanitize();
    let mut st = state
        .inner
        .lock()
        .map_err(|_| "application state lock poisoned".to_string())?;

    if let Some(ref coord) = st.coord {
        if coord.stats().running {
            return Err("cannot change configuration while crawler is running".to_string());
        }
    }

    cfg.save(&st.config_path)
        .map_err(|e| format!("save config: {e}"))?;
    let db_path = cfg.db_path.clone();
    st.cfg = cfg;
    ensure_store_locked(&mut st, &db_path)?;
    Ok(())
}

#[tauri::command]
async fn start_crawl(
    seed_text: String,
    mut cfg: AppConfig,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    cfg.sanitize();

    let seeds: Vec<String> = seed_text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.to_string())
        .collect();
    if seeds.is_empty() {
        return Err("please enter at least one valid seed URL".to_string());
    }

    let coord = {
        let mut st = state
            .inner
            .lock()
            .map_err(|_| "application state lock poisoned".to_string())?;

        if let Some(ref existing) = st.coord {
            if existing.stats().running {
                return Err("crawler is already running".to_string());
            }
        }

        let _ = cfg.save(&st.config_path);
        let db_path = cfg.db_path.clone();
        st.cfg = cfg.clone();

        let store = ensure_store_locked(&mut st, &db_path)?;

        let ai_client = if cfg.enable_ai {
            Some(Arc::new(OllamaClient::new(ClientConfig {
                endpoint: cfg.ollama_endpoint.clone(),
                model: cfg.ollama_model.clone(),
                goal: cfg.ai_prompt_goal.clone(),
                redact_pii: cfg.redact_pii,
                max_input_chars: cfg.ai_max_input_char,
                timeout: Duration::from_secs(cfg.ai_timeout_sec),
            })))
        } else {
            None
        };

        let crawl_cfg = CrawlConfig {
            seed_urls: seeds,
            user_agent: cfg.user_agent.clone(),
            same_domain_only: cfg.same_domain_only,
            include_subdomains: cfg.include_subdomains,
            strict_robots: cfg.strict_robots,
            enable_simhash: cfg.enable_simhash,
            max_pages: cfg.max_pages,
            max_depth: cfg.max_depth,
            concurrency: cfg.concurrency,
            delay_ms: cfg.delay_ms,
            simhash_max_dist: cfg.simhash_max_dist,
            db_path: cfg.db_path.clone(),
        };

        let app_emitter = app.clone();
        let on_stats: StatsCallback = Arc::new(move |stats: CrawlStats| {
            let _ = app_emitter.emit("crawler:stats", &stats);
        });

        let created = Arc::new(Coordinator::new(
            crawl_cfg,
            store,
            ai_client,
            Some(on_stats),
        )?);
        st.coord = Some(Arc::clone(&created));
        created
    };

    coord.start()
}

#[tauri::command]
async fn stop_crawl(state: State<'_, AppState>) -> Result<(), String> {
    let coord = {
        let st = state
            .inner
            .lock()
            .map_err(|_| "application state lock poisoned".to_string())?;
        st.coord.clone()
    };

    if let Some(c) = coord {
        c.stop().await;
    }
    Ok(())
}

#[tauri::command]
fn get_stats(state: State<'_, AppState>) -> Result<CrawlStats, String> {
    let st = state
        .inner
        .lock()
        .map_err(|_| "application state lock poisoned".to_string())?;
    Ok(st
        .coord
        .as_ref()
        .map(|c| c.stats())
        .unwrap_or_default())
}

#[tauri::command]
async fn list_ollama_models(endpoint: String) -> Result<Vec<String>, String> {
    let client = OllamaClient::new(ClientConfig {
        endpoint,
        timeout: Duration::from_secs(8),
        ..ClientConfig::default()
    });
    client.list_models().await.map_err(|e| e.to_string())
}

#[tauri::command]
fn list_recent_pages(limit: usize, state: State<'_, AppState>) -> Result<Vec<PageRecord>, String> {
    let db_path = {
        let st = state
            .inner
            .lock()
            .map_err(|_| "application state lock poisoned".to_string())?;
        st.cfg.db_path.clone()
    };
    let store = state.ensure_store(&db_path)?;
    store.list_recent_pages(limit).map_err(|e| e.to_string())
}

async fn pick_save_path(
    app: &AppHandle,
    title: &str,
    default_name: &str,
    filter_name: &str,
    ext: &str,
) -> Result<Option<PathBuf>, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title(title)
        .set_file_name(default_name)
        .add_filter(filter_name, &[ext])
        .save_file(move |file_path| {
            let _ = tx.send(file_path);
        });

    let picked = rx.await.map_err(|_| "save dialog canceled".to_string())?;
    let Some(fp) = picked else {
        return Ok(None);
    };
    let mut path = fp.into_path().map_err(|e| format!("invalid save path: {e}"))?;
    if path.extension().is_none() {
        path.set_extension(ext);
    }
    Ok(Some(path))
}

#[tauri::command]
async fn export_json(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let db_path = {
        let st = state
            .inner
            .lock()
            .map_err(|_| "application state lock poisoned".to_string())?;
        st.cfg.db_path.clone()
    };
    let store = state.ensure_store(&db_path)?;

    let default_name = format!("crawl_export_{}.json", Utc::now().format("%Y%m%d_%H%M%S"));
    let Some(out_path) = pick_save_path(
        &app,
        "Export Crawled Data (JSON)",
        &default_name,
        "JSON Files",
        "json",
    )
    .await?
    else {
        return Ok(String::new());
    };

    store.export_json(&out_path).map_err(|e| e.to_string())?;
    Ok(out_path.to_string_lossy().into_owned())
}

#[tauri::command]
async fn export_csv(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let db_path = {
        let st = state
            .inner
            .lock()
            .map_err(|_| "application state lock poisoned".to_string())?;
        st.cfg.db_path.clone()
    };
    let store = state.ensure_store(&db_path)?;

    let default_name = format!("crawl_export_{}.csv", Utc::now().format("%Y%m%d_%H%M%S"));
    let Some(out_path) = pick_save_path(
        &app,
        "Export Crawled Data (CSV)",
        &default_name,
        "CSV Files",
        "csv",
    )
    .await?
    else {
        return Ok(String::new());
    };

    store.export_csv(&out_path).map_err(|e| e.to_string())?;
    Ok(out_path.to_string_lossy().into_owned())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            get_app_status,
            get_config,
            save_config,
            start_crawl,
            stop_crawl,
            get_stats,
            list_ollama_models,
            list_recent_pages,
            export_json,
            export_csv
        ])
        .build(tauri::generate_context!())
        .expect("error while building Legal AI Crawler Studio (Rust Edition)");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            if let Some(state) = app_handle.try_state::<AppState>() {
                state.request_stop();
            }
        }
    });
}
