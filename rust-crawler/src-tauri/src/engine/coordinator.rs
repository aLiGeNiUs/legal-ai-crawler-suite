use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use url::Url;

use crate::ai::ollama_client::OllamaClient;
use crate::cleaner::streaming_html::clean_html_stream;
use crate::compliance::ratelimiter::{RateLimiter, RateLimiterConfig};
use crate::compliance::robots::RobotsCache;
use crate::dedup::bloom::BloomFilter;
use crate::dedup::simhash::SimHashIndex;
use crate::engine::fetcher::{Fetcher, DEFAULT_MAX_BODY_BYTES};
use crate::engine::frontier::{Frontier, FrontierItem};
use crate::storage::sqlite_wal::{PageRecord, SqliteStore};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrawlConfig {
    pub seed_urls: Vec<String>,
    pub user_agent: String,
    pub same_domain_only: bool,
    #[serde(default)]
    pub include_subdomains: bool,
    pub strict_robots: bool,
    #[serde(rename = "enableSimHash")]
    pub enable_simhash: bool,
    pub max_pages: usize,
    pub max_depth: usize,
    pub concurrency: usize,
    pub delay_ms: u64,
    pub simhash_max_dist: u32,
    pub db_path: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrawlStats {
    pub running: bool,
    pub queued: usize,
    pub visited: u64,
    pub saved: u64,
    pub not_modified: u64,
    pub blocked_robots: u64,
    pub duplicate_url: u64,
    pub duplicate_content: u64,
    pub errors: u64,
    pub backoffs: u64,
    pub active_domains: usize,
    pub bloom_ram_kb: f64,
    pub elapsed_sec: f64,
    pub current_rps: f64,
    pub last_event: String,
}

pub type StatsCallback = Arc<dyn Fn(CrawlStats) + Send + Sync>;

struct CoordinatorInner {
    cfg: CrawlConfig,
    store: Arc<SqliteStore>,
    robots: RobotsCache,
    limiter: RateLimiter,
    bloom: BloomFilter,
    simhash: SimHashIndex,
    frontier: Frontier,
    fetcher: Fetcher,
    ai_client: Option<Arc<OllamaClient>>,
    on_stats: Option<StatsCallback>,
    allowed_hosts: HashSet<String>,
    subdomain_roots: Vec<String>,

    running: AtomicBool,
    visited: AtomicU64,
    saved: AtomicU64,
    not_modified: AtomicU64,
    blocked_robots: AtomicU64,
    duplicate_url: AtomicU64,
    duplicate_content: AtomicU64,
    errors: AtomicU64,
    backoffs: AtomicU64,

    started_at: RwLock<Option<Instant>>,
    last_event: RwLock<String>,
    stop_tx: watch::Sender<bool>,
}

pub struct Coordinator {
    inner: Arc<CoordinatorInner>,
    task_handle: Mutex<Option<JoinHandle<()>>>,
}

impl Coordinator {
    pub fn new(
        mut cfg: CrawlConfig,
        store: Arc<SqliteStore>,
        ai_client: Option<Arc<OllamaClient>>,
        on_stats: Option<StatsCallback>,
    ) -> Result<Self, String> {
        if cfg.seed_urls.is_empty() {
            return Err("at least one seed URL is required".to_string());
        }
        if cfg.user_agent.trim().is_empty() {
            cfg.user_agent =
                "LegalAICrawlerBot/1.0 (+https://github.com/aLiGeNiUs/legal-ai-crawler-suite)"
                    .to_string();
        }
        if cfg.max_pages == 0 {
            cfg.max_pages = 1000;
        }
        if cfg.concurrency == 0 {
            cfg.concurrency = 6;
        }
        if cfg.concurrency > 256 {
            cfg.concurrency = 256;
        }
        if cfg.delay_ms < 200 {
            cfg.delay_ms = 200;
        }

        let fetcher = Fetcher::new(
            cfg.user_agent.clone(),
            Duration::from_secs(15),
            DEFAULT_MAX_BODY_BYTES,
        )?;
        let robots = RobotsCache::new(
            cfg.user_agent.clone(),
            fetcher.client(),
            Duration::from_secs(6 * 3600),
            cfg.strict_robots,
        );
        let limiter = RateLimiter::new(RateLimiterConfig {
            default_delay: Duration::from_millis(cfg.delay_ms),
            max_backoff: Duration::from_secs(5 * 60),
        });

        let frontier_cap = cfg.max_pages.saturating_mul(5);
        let expected_items = compute_bloom_capacity(cfg.max_pages, frontier_cap);
        let bloom = BloomFilter::new(expected_items, 0.001);
        let simhash = SimHashIndex::new(cfg.simhash_max_dist);
        let frontier = Frontier::new(frontier_cap);

        let (allowed_hosts, subdomain_roots) = build_host_rules(&cfg.seed_urls);

        let (stop_tx, _) = watch::channel(false);

        Ok(Self {
            inner: Arc::new(CoordinatorInner {
                cfg,
                store,
                robots,
                limiter,
                bloom,
                simhash,
                frontier,
                fetcher,
                ai_client,
                on_stats,
                allowed_hosts,
                subdomain_roots,
                running: AtomicBool::new(false),
                visited: AtomicU64::new(0),
                saved: AtomicU64::new(0),
                not_modified: AtomicU64::new(0),
                blocked_robots: AtomicU64::new(0),
                duplicate_url: AtomicU64::new(0),
                duplicate_content: AtomicU64::new(0),
                errors: AtomicU64::new(0),
                backoffs: AtomicU64::new(0),
                started_at: RwLock::new(None),
                last_event: RwLock::new(String::new()),
                stop_tx,
            }),
            task_handle: Mutex::new(None),
        })
    }

    pub fn start(&self) -> Result<(), String> {
        if self
            .inner
            .running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err("crawler is already running".to_string());
        }

        let _ = self.inner.stop_tx.send(false);
        if let Ok(mut started) = self.inner.started_at.write() {
            *started = Some(Instant::now());
        }
        self.inner.set_last_event("Starting legal crawl...");

        let mut seeded = 0usize;
        for raw in &self.inner.cfg.seed_urls {
            if let Some(norm) = normalize_seed_url(raw) {
                if !self.inner.bloom.test_and_add(&norm)
                    && self.inner.frontier.push(FrontierItem::new(norm, 0, 1.0))
                {
                    seeded += 1;
                }
            }
        }

        if seeded == 0 {
            self.inner.running.store(false, Ordering::SeqCst);
            return Err("no valid http/https seed URLs found".to_string());
        }

        let inner = Arc::clone(&self.inner);
        let handle = tokio::spawn(async move {
            inner.run_workers().await;
        });

        if let Ok(mut slot) = self.task_handle.lock() {
            *slot = Some(handle);
        }
        Ok(())
    }

    pub fn request_stop(&self) {
        let _ = self.inner.stop_tx.send(true);
        self.inner.frontier.close();
    }

    pub async fn stop(&self) {
        self.request_stop();
        self.wait().await;
    }

    pub async fn wait(&self) {
        let handle = self.task_handle.lock().ok().and_then(|mut h| h.take());
        if let Some(h) = handle {
            let _ = h.await;
        }
    }

    pub fn stats(&self) -> CrawlStats {
        self.inner.stats()
    }
}

impl CoordinatorInner {
    fn stats(&self) -> CrawlStats {
        let elapsed_sec = self
            .started_at
            .read()
            .ok()
            .and_then(|t| *t)
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(0.0);

        let visited = self.visited.load(Ordering::Relaxed);
        let current_rps = if elapsed_sec > 0.05 {
            visited as f64 / elapsed_sec
        } else {
            0.0
        };
        let b_stats = self.bloom.stats();
        let last_event = self
            .last_event
            .read()
            .map(|s| s.clone())
            .unwrap_or_default();

        CrawlStats {
            running: self.running.load(Ordering::Acquire),
            queued: self.frontier.len(),
            visited,
            saved: self.saved.load(Ordering::Relaxed),
            not_modified: self.not_modified.load(Ordering::Relaxed),
            blocked_robots: self.blocked_robots.load(Ordering::Relaxed),
            duplicate_url: self.duplicate_url.load(Ordering::Relaxed),
            duplicate_content: self.duplicate_content.load(Ordering::Relaxed),
            errors: self.errors.load(Ordering::Relaxed),
            backoffs: self.backoffs.load(Ordering::Relaxed),
            active_domains: self.limiter.active_domains(),
            bloom_ram_kb: b_stats.memory_bytes as f64 / 1024.0,
            elapsed_sec,
            current_rps,
            last_event,
        }
    }

    fn set_last_event(&self, msg: impl Into<String>) {
        if let Ok(mut ev) = self.last_event.write() {
            *ev = msg.into();
        }
    }

    fn emit_stats(&self) {
        if let Some(ref cb) = self.on_stats {
            cb(self.stats());
        }
    }

    fn trigger_stop(&self) {
        let _ = self.stop_tx.send(true);
        self.frontier.close();
    }

    async fn run_workers(self: Arc<Self>) {
        let (ticker_stop_tx, mut ticker_stop_rx) = watch::channel(false);
        let inner_ticker = Arc::clone(&self);
        let ticker_task = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(400));
            loop {
                tokio::select! {
                    _ = interval.tick() => {
                        inner_ticker.emit_stats();
                    }
                    _ = wait_for_true(&mut ticker_stop_rx) => {
                        break;
                    }
                }
            }
        });

        let mut handles = Vec::with_capacity(self.cfg.concurrency);
        for _ in 0..self.cfg.concurrency {
            let worker_inner = Arc::clone(&self);
            let mut stop_rx = self.stop_tx.subscribe();
            handles.push(tokio::spawn(async move {
                loop {
                    if *stop_rx.borrow() {
                        break;
                    }
                    let maybe_item = tokio::select! {
                        _ = wait_for_true(&mut stop_rx) => None,
                        item = worker_inner.frontier.pop() => item,
                    };
                    let Some(item) = maybe_item else {
                        break;
                    };
                    worker_inner.process_item(item, &mut stop_rx).await;
                    worker_inner.frontier.done();
                }
            }));
        }

        for h in handles {
            let _ = h.await;
        }

        let _ = ticker_stop_tx.send(true);
        let _ = ticker_task.await;

        self.running.store(false, Ordering::Release);
        self.set_last_event("Crawl finished");
        self.emit_stats();
    }

    async fn process_item(&self, item: FrontierItem, stop_rx: &mut watch::Receiver<bool>) {
        if *stop_rx.borrow() || self.visited.load(Ordering::Relaxed) >= self.cfg.max_pages as u64 {
            self.trigger_stop();
            return;
        }

        let Ok(parsed_url) = Url::parse(&item.url) else {
            self.errors.fetch_add(1, Ordering::Relaxed);
            return;
        };
        let Some(host_str) = parsed_url.host_str() else {
            self.errors.fetch_add(1, Ordering::Relaxed);
            return;
        };
        let host = host_str.to_ascii_lowercase();

        // 1. فحص robots.txt القانوني (RFC 9309)
        let robots_res = tokio::select! {
            _ = wait_for_true(stop_rx) => return,
            res = self.robots.check(&item.url) => res,
        };
        let Ok(robots_check) = robots_res else {
            self.blocked_robots.fetch_add(1, Ordering::Relaxed);
            self.set_last_event(format!("Blocked by robots.txt: {}", item.url));
            return;
        };
        if !robots_check.allowed {
            self.blocked_robots.fetch_add(1, Ordering::Relaxed);
            self.set_last_event(format!("Blocked by robots.txt: {}", item.url));
            return;
        }
        if let Some(delay) = robots_check.crawl_delay {
            self.limiter.set_domain_delay(&host, delay).await;
        }

        // 2. الالتزام بمعدل الطلبات (Token Bucket) لكل نطاق
        tokio::select! {
            _ = wait_for_true(stop_rx) => return,
            _ = self.limiter.wait(&host) => {}
        }

        // التحقق الذري من سقف الصفحات قبل إرسال الطلب
        let prev = self.visited.fetch_add(1, Ordering::AcqRel);
        if prev >= self.cfg.max_pages as u64 {
            self.visited.fetch_sub(1, Ordering::AcqRel);
            self.trigger_stop();
            return;
        }

        // 3. استرجاع ETag / Last-Modified للطلبات الشرطية
        let validators = self.store.get_validators(&item.url).unwrap_or_default();

        // 4. الجلب الفعلي
        let fetch_outcome = tokio::select! {
            _ = wait_for_true(stop_rx) => return,
            res = self.fetcher.fetch(&item.url, &validators.etag, &validators.last_modified) => res,
        };
        let Ok(fetch_res) = fetch_outcome else {
            self.errors.fetch_add(1, Ordering::Relaxed);
            self.set_last_event(format!("Fetch error: {host}"));
            return;
        };

        if let Some(backoff) = self
            .limiter
            .report_response(&host, fetch_res.status_code, fetch_res.retry_after.as_deref())
            .await
        {
            self.backoffs.fetch_add(1, Ordering::Relaxed);
            self.set_last_event(format!(
                "Backoff {}s for {host} (HTTP {})",
                backoff.as_secs(),
                fetch_res.status_code
            ));
            return;
        }

        if fetch_res.not_modified {
            self.not_modified.fetch_add(1, Ordering::Relaxed);
            self.set_last_event(format!("304 Not Modified: {}", item.url));
            return;
        }
        if fetch_res.status_code != 200 || fetch_res.body.is_empty() {
            return;
        }

        // 5. التنظيف التدفقي لـ HTML عبر lol_html دون بناء شجرة DOM
        let final_base = Url::parse(&fetch_res.final_url).unwrap_or(parsed_url);
        let Ok(extracted) = clean_html_stream(&fetch_res.body, Some(&final_base)) else {
            self.errors.fetch_add(1, Ordering::Relaxed);
            return;
        };

        // 6. فحص التكرار الدلالي عبر SimHash قبل استدعاء الذكاء الاصطناعي أو الحفظ
        let mut fp_hex = String::new();
        if self.cfg.enable_simhash && extracted.word_count >= 15 {
            let (is_dup, fp, _) = self.simhash.check_and_add(&extracted.clean_text);
            fp_hex = format!("{fp:016x}");
            if is_dup {
                self.duplicate_content.fetch_add(1, Ordering::Relaxed);
                self.set_last_event(format!("SimHash duplicate skipped: {}", item.url));
                self.enqueue_links(&extracted.links, item.depth + 1);
                return;
            }
        }

        // 7. الاستخراج المهيكل عبر Ollama المحلي إذا كان مفعلاً
        let mut ai_json = String::new();
        if let Some(ref ai_client) = self.ai_client {
            if !extracted.clean_text.is_empty() {
                let ai_res = tokio::select! {
                    _ = wait_for_true(stop_rx) => return,
                    res = ai_client.extract_structured(&fetch_res.final_url, &extracted.title, &extracted.clean_text) => res,
                };
                if let Ok((_, canonical)) = ai_res {
                    ai_json = canonical;
                }
            }
        }

        // 8. الحفظ في SQLite WAL
        let rec = PageRecord {
            id: 0,
            url: fetch_res.final_url.clone(),
            host,
            title: extracted.title,
            description: extracted.description,
            clean_text: extracted.clean_text,
            word_count: extracted.word_count,
            status_code: fetch_res.status_code,
            etag: fetch_res.etag,
            last_modified: fetch_res.last_modified,
            simhash_hex: fp_hex,
            ai_json,
            depth: item.depth,
            crawled_at: Utc::now().to_rfc3339(),
        };

        if self.store.upsert_page(&rec).is_err() {
            self.errors.fetch_add(1, Ordering::Relaxed);
            return;
        }

        self.saved.fetch_add(1, Ordering::Relaxed);
        self.set_last_event(format!("Saved: {}", fetch_res.final_url));

        // 9. إضافة الروابط المكتشفة ضمن حدود العمق والنطاق
        self.enqueue_links(&extracted.links, item.depth + 1);
    }

    fn enqueue_links(&self, links: &[String], next_depth: usize) {
        if next_depth > self.cfg.max_depth {
            return;
        }
        for link in links {
            if self.cfg.same_domain_only {
                let Ok(u) = Url::parse(link) else {
                    continue;
                };
                let Some(h) = u.host_str() else {
                    continue;
                };
                if !is_host_allowed(
                    h,
                    &self.allowed_hosts,
                    &self.subdomain_roots,
                    self.cfg.include_subdomains,
                ) {
                    continue;
                }
            }
            if self.bloom.test_and_add(link) {
                self.duplicate_url.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            self.frontier.push(FrontierItem::new(
                link.clone(),
                next_depth,
                1.0 / (next_depth as f64 + 1.0),
            ));
        }
    }
}

async fn wait_for_true(rx: &mut watch::Receiver<bool>) {
    while !*rx.borrow() {
        if rx.changed().await.is_err() {
            break;
        }
    }
}

pub(crate) fn compute_bloom_capacity(max_pages: usize, frontier_cap: usize) -> u64 {
    let total = (max_pages as u64).saturating_add(frontier_cap as u64);
    let with_headroom = total.saturating_mul(5) / 4;
    with_headroom.max(10_000)
}

fn normalize_host(raw_host: &str) -> String {
    raw_host.trim().trim_end_matches('.').to_ascii_lowercase()
}

fn is_ip_host(host: &str) -> bool {
    host.parse::<std::net::IpAddr>().is_ok() || host.contains(':')
}

fn build_host_rules(seed_urls: &[String]) -> (HashSet<String>, Vec<String>) {
    let mut allowed_hosts = HashSet::new();
    let mut roots_set = HashSet::new();
    for raw in seed_urls {
        if let Some(norm) = normalize_seed_url(raw) {
            if let Ok(u) = Url::parse(&norm) {
                if let Some(host) = u.host_str() {
                    let h = normalize_host(host);
                    if h.is_empty() {
                        continue;
                    }
                    allowed_hosts.insert(h.clone());
                    if !is_ip_host(&h) && h.contains('.') {
                        let root = match h.strip_prefix("www.") {
                            Some(stripped) if stripped.contains('.') => stripped.to_string(),
                            _ => h.clone(),
                        };
                        roots_set.insert(root);
                    }
                }
            }
        }
    }
    let mut subdomain_roots: Vec<String> = roots_set.into_iter().collect();
    subdomain_roots.sort();
    (allowed_hosts, subdomain_roots)
}

fn is_host_allowed(
    raw_host: &str,
    allowed_hosts: &HashSet<String>,
    subdomain_roots: &[String],
    include_subdomains: bool,
) -> bool {
    let candidate = normalize_host(raw_host);
    if candidate.is_empty() {
        return false;
    }
    if allowed_hosts.contains(&candidate) {
        return true;
    }
    if !include_subdomains {
        return false;
    }
    subdomain_roots.iter().any(|root| {
        candidate == *root
            || candidate
                .strip_suffix(root.as_str())
                .map(|prefix| prefix.ends_with('.'))
                .unwrap_or(false)
    })
}

fn normalize_seed_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let mut parsed = Url::parse(&candidate).ok()?;
    parsed.host_str()?;
    parsed.set_fragment(None);
    Some(parsed.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn test_coordinator_end_to_end_legal_crawl() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let visited_secret = Arc::new(AtomicBool::new(false));
        let secret_flag = Arc::clone(&visited_secret);

        let server_task = tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let flag = Arc::clone(&secret_flag);
                tokio::spawn(async move {
                    let mut buf = [0u8; 2048];
                    let n = socket.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let path = req
                        .lines()
                        .next()
                        .and_then(|l| l.split_whitespace().nth(1))
                        .unwrap_or("/");

                    let (status, ctype, extra_hdr, body) = match path {
                        "/robots.txt" => (
                            "200 OK",
                            "text/plain",
                            "",
                            "User-agent: *\nDisallow: /secret\n",
                        ),
                        "/" => (
                            "200 OK",
                            "text/html; charset=utf-8",
                            "ETag: \"v1-home\"\r\n",
                            r#"<html><head><title>الصفحة الرئيسية</title></head>
                            <body>
                                <nav>قائمة جانبية يجب حذفها</nav>
                                <article>
                                    <h1>مرحباً بالزاحف القانوني</h1>
                                    <p>هذا محتوى تقني نظيف لاختبار التنظيف التدفقي والامتثال الكامل بلغة راست.</p>
                                    <a href="/article-1">مقال 1</a>
                                    <a href="/secret">مسار محظور</a>
                                </article>
                                <script>var ignored = true;</script>
                            </body></html>"#,
                        ),
                        "/article-1" => (
                            "200 OK",
                            "text/html; charset=utf-8",
                            "",
                            r#"<html><head><title>المقال الأول</title></head>
                            <body><p>تفاصيل معمارية الزاحف الشبكي القانوني بلغة راست وتخزين SQLite WAL.</p></body></html>"#,
                        ),
                        "/secret" => {
                            flag.store(true, Ordering::SeqCst);
                            ("403 Forbidden", "text/plain", "", "Forbidden")
                        }
                        _ => ("404 Not Found", "text/plain", "", "Not Found"),
                    };

                    let resp = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\n{extra_hdr}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = socket.write_all(resp.as_bytes()).await;
                });
            }
        });

        let nonce = Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("legal_crawl_e2e_{}_{}", std::process::id(), nonce));
        let db_path = dir.join("e2e.db");
        let store = Arc::new(SqliteStore::open(&db_path).unwrap());

        let coord = Coordinator::new(
            CrawlConfig {
                seed_urls: vec![format!("http://{addr}/")],
                user_agent: "LegalAICrawlerBot/1.0".to_string(),
                same_domain_only: true,
                include_subdomains: false,
                strict_robots: true,
                enable_simhash: true,
                max_pages: 10,
                max_depth: 2,
                concurrency: 4,
                delay_ms: 200,
                simhash_max_dist: 3,
                db_path: db_path.to_string_lossy().into_owned(),
            },
            Arc::clone(&store),
            None,
            None,
        )
        .unwrap();

        coord.start().unwrap();
        coord.wait().await;

        let stats = coord.stats();
        assert!(!visited_secret.load(Ordering::SeqCst), "crawler visited disallowed /secret");
        assert_eq!(stats.saved, 2, "expected 2 saved pages, stats={stats:?}");
        assert_eq!(stats.blocked_robots, 1, "expected 1 robots-blocked URL, stats={stats:?}");

        let pages = store.list_recent_pages(10).unwrap();
        assert_eq!(pages.len(), 2);
        println!(
            "Rust End-to-End OK => Saved={} | BlockedRobots={} | BloomRAM={:.2} KB",
            stats.saved, stats.blocked_robots, stats.bloom_ram_kb
        );

        server_task.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_subdomain_host_matching_rules() {
        let seeds = vec![
            "https://www.uobasrah.edu.iq/".to_string(),
            "http://127.0.0.1:8080/".to_string(),
        ];
        let (allowed, roots) = build_host_rules(&seeds);

        // وضع النطاق المطابق فقط
        assert!(is_host_allowed("www.uobasrah.edu.iq", &allowed, &roots, false));
        assert!(!is_host_allowed("library.uobasrah.edu.iq", &allowed, &roots, false));
        assert!(!is_host_allowed("uobasrah.edu.iq", &allowed, &roots, false));

        // وضع تضمين النطاقات الفرعية (*.domain)
        assert!(is_host_allowed("uobasrah.edu.iq", &allowed, &roots, true));
        assert!(is_host_allowed("library.uobasrah.edu.iq", &allowed, &roots, true));
        assert!(is_host_allowed("en.sustainability.uobasrah.edu.iq", &allowed, &roots, true));
        assert!(!is_host_allowed("myuobasrah.edu.iq", &allowed, &roots, true));
        assert!(!is_host_allowed("uobasrah.edu.iq.evil.com", &allowed, &roots, true));
        assert!(is_host_allowed("127.0.0.1", &allowed, &roots, true));
        assert!(!is_host_allowed("evil.127.0.0.1", &allowed, &roots, true));
    }

    #[test]
    fn test_dynamic_bloom_capacity_scaling() {
        assert_eq!(compute_bloom_capacity(100, 500), 10_000);
        assert_eq!(compute_bloom_capacity(3_000, 15_000), 22_500);
        assert_eq!(compute_bloom_capacity(10_000, 50_000), 75_000);
    }
}
