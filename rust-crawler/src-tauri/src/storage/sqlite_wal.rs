use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("csv error: {0}")]
    Csv(#[from] csv::Error),
    #[error("database mutex poisoned")]
    LockPoisoned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageRecord {
    pub id: i64,
    pub url: String,
    pub host: String,
    pub title: String,
    pub description: String,
    pub clean_text: String,
    pub word_count: usize,
    pub status_code: u16,
    pub etag: String,
    pub last_modified: String,
    pub simhash_hex: String,
    pub ai_json: String,
    pub depth: usize,
    pub crawled_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct CacheValidators {
    pub etag: String,
    pub last_modified: String,
}

pub struct SqliteStore {
    conn: Mutex<Connection>,
    db_path: PathBuf,
}

impl SqliteStore {
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = db_path.as_ref();
        let actual_path = if path.as_os_str().is_empty() {
            PathBuf::from("data/crawler_rust.db")
        } else {
            path.to_path_buf()
        };

        if let Some(parent) = actual_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        let conn = Connection::open(&actual_path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=NORMAL;
            PRAGMA busy_timeout=5000;
            PRAGMA temp_store=MEMORY;
            PRAGMA cache_size=-16000;

            CREATE TABLE IF NOT EXISTS pages (
                id            INTEGER PRIMARY KEY AUTOINCREMENT,
                url           TEXT NOT NULL UNIQUE,
                host          TEXT NOT NULL,
                title         TEXT NOT NULL DEFAULT '',
                description   TEXT NOT NULL DEFAULT '',
                clean_text    TEXT NOT NULL DEFAULT '',
                word_count    INTEGER NOT NULL DEFAULT 0,
                status_code   INTEGER NOT NULL DEFAULT 0,
                etag          TEXT NOT NULL DEFAULT '',
                last_modified TEXT NOT NULL DEFAULT '',
                simhash_hex   TEXT NOT NULL DEFAULT '',
                ai_json       TEXT NOT NULL DEFAULT '',
                depth         INTEGER NOT NULL DEFAULT 0,
                crawled_at    TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_pages_host ON pages(host);
            CREATE INDEX IF NOT EXISTS idx_pages_crawled_at ON pages(crawled_at DESC);
            ",
        )?;

        Ok(Self {
            conn: Mutex::new(conn),
            db_path: actual_path,
        })
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    pub fn get_validators(&self, raw_url: &str) -> Result<CacheValidators, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let res = conn
            .query_row(
                "SELECT etag, last_modified FROM pages WHERE url = ?1",
                params![raw_url],
                |row| {
                    Ok(CacheValidators {
                        etag: row.get(0)?,
                        last_modified: row.get(1)?,
                    })
                },
            )
            .optional()?;
        Ok(res.unwrap_or_default())
    }

    pub fn upsert_page(&self, rec: &PageRecord) -> Result<(), StorageError> {
        let crawled_at = if rec.crawled_at.trim().is_empty() {
            Utc::now().to_rfc3339()
        } else {
            rec.crawled_at.clone()
        };

        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        conn.execute(
            "
            INSERT INTO pages (
                url, host, title, description, clean_text, word_count,
                status_code, etag, last_modified, simhash_hex, ai_json, depth, crawled_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
            ON CONFLICT(url) DO UPDATE SET
                title         = excluded.title,
                description   = excluded.description,
                clean_text    = excluded.clean_text,
                word_count    = excluded.word_count,
                status_code   = excluded.status_code,
                etag          = excluded.etag,
                last_modified = excluded.last_modified,
                simhash_hex   = excluded.simhash_hex,
                ai_json       = CASE WHEN excluded.ai_json != '' THEN excluded.ai_json ELSE pages.ai_json END,
                depth         = excluded.depth,
                crawled_at    = excluded.crawled_at
            ",
            params![
                rec.url,
                rec.host,
                rec.title,
                rec.description,
                rec.clean_text,
                rec.word_count as i64,
                rec.status_code as i64,
                rec.etag,
                rec.last_modified,
                rec.simhash_hex,
                rec.ai_json,
                rec.depth as i64,
                crawled_at,
            ],
        )?;
        Ok(())
    }

    pub fn list_recent_pages(&self, limit: usize) -> Result<Vec<PageRecord>, StorageError> {
        let clamped = if limit == 0 || limit > 1000 { 100 } else { limit } as i64;
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "
            SELECT id, url, host, title, description, clean_text, word_count,
                   status_code, etag, last_modified, simhash_hex, ai_json, depth, crawled_at
            FROM pages
            ORDER BY id DESC
            LIMIT ?1
            ",
        )?;

        let rows = stmt.query_map(params![clamped], map_page_row)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    fn list_all_pages(&self) -> Result<Vec<PageRecord>, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "
            SELECT id, url, host, title, description, clean_text, word_count,
                   status_code, etag, last_modified, simhash_hex, ai_json, depth, crawled_at
            FROM pages
            ORDER BY id ASC
            ",
        )?;

        let rows = stmt.query_map([], map_page_row)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn export_json(&self, out_path: impl AsRef<Path>) -> Result<(), StorageError> {
        let pages = self.list_all_pages()?;
        let file = File::create(out_path)?;
        serde_json::to_writer_pretty(file, &pages)?;
        Ok(())
    }

    pub fn export_csv(&self, out_path: impl AsRef<Path>) -> Result<(), StorageError> {
        let pages = self.list_all_pages()?;
        let mut file = File::create(out_path)?;
        // UTF-8 BOM لضمان عرض النص العربي بشكل سليم عند الفتح في Excel
        file.write_all(&[0xEF, 0xBB, 0xBF])?;

        let mut wtr = csv::Writer::from_writer(file);
        wtr.write_record([
            "ID",
            "URL",
            "Host",
            "Title",
            "WordCount",
            "StatusCode",
            "Depth",
            "SimHash",
            "CrawledAt",
            "AI_JSON",
        ])?;

        for p in pages {
            wtr.write_record([
                p.id.to_string(),
                p.url,
                p.host,
                p.title,
                p.word_count.to_string(),
                p.status_code.to_string(),
                p.depth.to_string(),
                p.simhash_hex,
                p.crawled_at,
                p.ai_json,
            ])?;
        }
        wtr.flush()?;
        Ok(())
    }
}

fn map_page_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PageRecord> {
    Ok(PageRecord {
        id: row.get(0)?,
        url: row.get(1)?,
        host: row.get(2)?,
        title: row.get(3)?,
        description: row.get(4)?,
        clean_text: row.get(5)?,
        word_count: row.get::<_, i64>(6)?.max(0) as usize,
        status_code: row.get::<_, i64>(7)?.clamp(0, 999) as u16,
        etag: row.get(8)?,
        last_modified: row.get(9)?,
        simhash_hex: row.get(10)?,
        ai_json: row.get(11)?,
        depth: row.get::<_, i64>(12)?.max(0) as usize,
        crawled_at: row.get(13)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sqlite_wal_upsert_validators_and_exports() {
        let nonce = Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("legal_crawler_rust_{}_{}", std::process::id(), nonce));
        let db_path = dir.join("test.db");
        let json_path = dir.join("out.json");
        let csv_path = dir.join("out.csv");

        let store = SqliteStore::open(&db_path).unwrap();
        let rec = PageRecord {
            id: 0,
            url: "https://example.com/ar".to_string(),
            host: "example.com".to_string(),
            title: "صفحة عربية للاختبار".to_string(),
            description: "وصف".to_string(),
            clean_text: "نص نظيف محفوظ في SQLite WAL".to_string(),
            word_count: 6,
            status_code: 200,
            etag: "\"v1-rust\"".to_string(),
            last_modified: "Sat, 12 Dec 2026 10:00:00 GMT".to_string(),
            simhash_hex: "0123456789abcdef".to_string(),
            ai_json: r#"{"language":"ar"}"#.to_string(),
            depth: 0,
            crawled_at: Utc::now().to_rfc3339(),
        };

        store.upsert_page(&rec).unwrap();

        let val = store.get_validators("https://example.com/ar").unwrap();
        assert_eq!(val.etag, "\"v1-rust\"");

        let recent = store.list_recent_pages(10).unwrap();
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].title, "صفحة عربية للاختبار");

        store.export_json(&json_path).unwrap();
        store.export_csv(&csv_path).unwrap();

        let csv_bytes = fs::read(&csv_path).unwrap();
        assert!(csv_bytes.starts_with(&[0xEF, 0xBB, 0xBF]));

        let _ = fs::remove_dir_all(&dir);
    }
}
