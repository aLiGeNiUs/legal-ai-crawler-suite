use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use reqwest::Client;
use tokio::sync::{Notify, RwLock};
use url::Url;

const MAX_ROBOTS_BODY_BYTES: usize = 512 * 1024; // الحد الأقصى في RFC 9309
const DEFAULT_CACHE_TTL: Duration = Duration::from_secs(6 * 60 * 60);
const ERROR_CACHE_TTL: Duration = Duration::from_secs(3 * 60);

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub allowed: bool,
    pub crawl_delay: Option<Duration>,
    pub status_code: u16,
    pub from_cache: bool,
}

#[derive(Debug, Clone)]
struct Rule {
    allow: bool,
    pattern: String,
}

#[derive(Debug, Clone, Default)]
struct RuleGroup {
    agents: Vec<String>,
    rules: Vec<Rule>,
    crawl_delay: Option<Duration>,
}

#[derive(Debug, Clone)]
struct RobotsData {
    groups: Vec<RuleGroup>,
}

impl RobotsData {
    fn parse(body: &str) -> Self {
        let mut groups: Vec<RuleGroup> = Vec::new();
        let mut current = RuleGroup::default();
        let mut saw_rule = false;

        for raw_line in body.lines() {
            let line = match raw_line.split_once('#') {
                Some((before, _)) => before.trim(),
                None => raw_line.trim(),
            };
            if line.is_empty() {
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once(':') else {
                continue;
            };
            let key = raw_key.trim().to_ascii_lowercase();
            let val = raw_val.trim();

            match key.as_str() {
                "user-agent" => {
                    if saw_rule {
                        if !current.agents.is_empty() {
                            groups.push(current);
                        }
                        current = RuleGroup::default();
                        saw_rule = false;
                    }
                    if !val.is_empty() {
                        current.agents.push(val.to_ascii_lowercase());
                    }
                }
                "allow" => {
                    saw_rule = true;
                    if !val.is_empty() {
                        current.rules.push(Rule {
                            allow: true,
                            pattern: val.to_string(),
                        });
                    }
                }
                "disallow" => {
                    saw_rule = true;
                    // قاعدة Disallow فارغة تعني السماح بكل شيء وفق RFC 9309
                    if !val.is_empty() {
                        current.rules.push(Rule {
                            allow: false,
                            pattern: val.to_string(),
                        });
                    }
                }
                "crawl-delay" => {
                    saw_rule = true;
                    if let Ok(secs) = val.parse::<f64>() {
                        if secs.is_finite() && secs >= 0.0 {
                            current.crawl_delay = Some(Duration::from_secs_f64(secs.min(3600.0)));
                        }
                    }
                }
                _ => {}
            }
        }

        if !current.agents.is_empty() {
            groups.push(current);
        }

        Self { groups }
    }

    fn evaluate(&self, user_agent: &str, request_uri: &str) -> (bool, Option<Duration>) {
        let product = extract_product_token(user_agent);

        let mut best_group: Option<&RuleGroup> = None;
        let mut best_agent_len: usize = 0;
        let mut wildcard_group: Option<&RuleGroup> = None;

        for group in &self.groups {
            for agent in &group.agents {
                if agent == "*" {
                    if wildcard_group.is_none() {
                        wildcard_group = Some(group);
                    }
                } else if product.starts_with(agent.as_str()) && agent.len() > best_agent_len {
                    best_agent_len = agent.len();
                    best_group = Some(group);
                }
            }
        }

        let Some(group) = best_group.or(wildcard_group) else {
            return (true, None);
        };

        let mut best_rule: Option<&Rule> = None;
        for rule in &group.rules {
            if matches_robots_pattern(request_uri, &rule.pattern) {
                match best_rule {
                    None => best_rule = Some(rule),
                    Some(prev) => {
                        let cur_len = rule.pattern.len();
                        let prev_len = prev.pattern.len();
                        if cur_len > prev_len || (cur_len == prev_len && rule.allow && !prev.allow)
                        {
                            best_rule = Some(rule);
                        }
                    }
                }
            }
        }

        let allowed = best_rule.map(|r| r.allow).unwrap_or(true);
        (allowed, group.crawl_delay)
    }
}

fn extract_product_token(user_agent: &str) -> String {
    let trimmed = user_agent.trim();
    let token = trimmed
        .split(|c: char| c == '/' || c.is_whitespace() || c == '(')
        .next()
        .unwrap_or(trimmed);
    token.to_ascii_lowercase()
}

/// مطابقة خطية سريعة O(n*m) بلا تراجع أسي تدعم '*' و'$' وفق RFC 9309.
fn matches_robots_pattern(path: &str, pattern: &str) -> bool {
    let (core, anchored_end) = match pattern.strip_suffix('$') {
        Some(stripped) => (stripped, true),
        None => (pattern, false),
    };

    let p = core.as_bytes();
    let s = path.as_bytes();
    let (mut pi, mut si) = (0usize, 0usize);
    let mut star_pi: Option<usize> = None;
    let mut star_si: usize = 0;

    while si < s.len() {
        if pi < p.len() && p[pi] == b'*' {
            star_pi = Some(pi);
            pi += 1;
            star_si = si;
        } else if pi < p.len() && p[pi] == s[si] {
            pi += 1;
            si += 1;
        } else if !anchored_end && pi == p.len() {
            // تطابق البادئة بالكامل يكفي في حال عدم وجود '$'
            return true;
        } else if let Some(sp) = star_pi {
            pi = sp + 1;
            star_si += 1;
            si = star_si;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }

    pi == p.len()
}

#[derive(Debug, Clone)]
struct RobotsEntry {
    data: Option<RobotsData>,
    allow_all: bool,
    deny_all: bool,
    status_code: u16,
    expires_at: Instant,
}

pub struct RobotsCache {
    user_agent: String,
    http_client: Client,
    ttl: Duration,
    strict_mode: bool,
    entries: RwLock<HashMap<String, RobotsEntry>>,
    inflight: RwLock<HashMap<String, Arc<Notify>>>,
}

impl RobotsCache {
    pub fn new(
        user_agent: impl Into<String>,
        http_client: Client,
        ttl: Duration,
        strict_mode: bool,
    ) -> Self {
        let ua = user_agent.into();
        let clean_ua = if ua.trim().is_empty() {
            "LegalAICrawlerBot/1.0".to_string()
        } else {
            ua
        };
        let effective_ttl = if ttl.is_zero() { DEFAULT_CACHE_TTL } else { ttl };
        Self {
            user_agent: clean_ua,
            http_client,
            ttl: effective_ttl,
            strict_mode,
            entries: RwLock::new(HashMap::new()),
            inflight: RwLock::new(HashMap::new()),
        }
    }

    pub async fn check(&self, raw_url: &str) -> Result<CheckResult, String> {
        let parsed = Url::parse(raw_url).map_err(|e| format!("invalid URL {raw_url:?}: {e}"))?;
        let scheme = parsed.scheme();
        if scheme != "http" && scheme != "https" {
            return Err(format!("unsupported scheme {scheme:?}"));
        }
        let host = parsed
            .host_str()
            .ok_or_else(|| format!("missing host in URL {raw_url:?}"))?;

        let host_key = match parsed.port() {
            Some(port) => format!("{scheme}://{}:{port}", host.to_ascii_lowercase()),
            None => format!("{scheme}://{}", host.to_ascii_lowercase()),
        };

        let mut request_uri = parsed.path().to_string();
        if request_uri.is_empty() {
            request_uri.push('/');
        }
        if let Some(q) = parsed.query() {
            request_uri.push('?');
            request_uri.push_str(q);
        }

        let (entry, from_cache) = self.get_or_fetch(&host_key).await;
        Ok(self.evaluate_entry(&entry, &request_uri, from_cache))
    }

    async fn get_or_fetch(&self, host_key: &str) -> (RobotsEntry, bool) {
        loop {
            // 1. المسار السريع: قراءة من الكاش دون حجز قفل الكتابة
            {
                let entries = self.entries.read().await;
                if let Some(entry) = entries.get(host_key) {
                    if Instant::now() < entry.expires_at {
                        return (entry.clone(), true);
                    }
                }
            }

            // 2. توحيد الطلبات المتزامنة لنفس النطاق (Singleflight)
            let wait_notify = {
                let mut inflight = self.inflight.write().await;
                if let Some(existing) = inflight.get(host_key) {
                    Some(Arc::clone(existing))
                } else {
                    let notify = Arc::new(Notify::new());
                    inflight.insert(host_key.to_string(), notify);
                    None
                }
            };

            if let Some(notify) = wait_notify {
                notify.notified().await;
                continue;
            }

            // 3. نحن المهمة الوحيدة التي تجلب /robots.txt لهذا النطاق
            let entry = self.fetch_robots(host_key).await;
            {
                let mut entries = self.entries.write().await;
                entries.insert(host_key.to_string(), entry.clone());
            }
            {
                let mut inflight = self.inflight.write().await;
                if let Some(notify) = inflight.remove(host_key) {
                    notify.notify_waiters();
                }
            }
            return (entry, false);
        }
    }

    async fn fetch_robots(&self, host_key: &str) -> RobotsEntry {
        let robots_url = format!("{host_key}/robots.txt");
        let resp = match self
            .http_client
            .get(&robots_url)
            .header("User-Agent", &self.user_agent)
            .header("Accept", "text/plain,*/*;q=0.1")
            .send()
            .await
        {
            Ok(r) => r,
            Err(_) => {
                return RobotsEntry {
                    data: None,
                    allow_all: !self.strict_mode,
                    deny_all: self.strict_mode,
                    status_code: 0,
                    expires_at: Instant::now() + ERROR_CACHE_TTL,
                };
            }
        };

        let status = resp.status().as_u16();

        // رموز 429 أو 5xx تعني ضغطاً على الخادم -> إيقاف مؤقت عن النطاق
        if status == 429 || status >= 500 {
            return RobotsEntry {
                data: None,
                allow_all: false,
                deny_all: true,
                status_code: status,
                expires_at: Instant::now() + ERROR_CACHE_TTL,
            };
        }

        // رموز 4xx (عدا 429) تعني عدم وجود robots.txt -> السماح وفق RFC 9309
        if (400..500).contains(&status) {
            return RobotsEntry {
                data: None,
                allow_all: true,
                deny_all: false,
                status_code: status,
                expires_at: Instant::now() + self.ttl,
            };
        }

        let mut buf = Vec::with_capacity(4096);
        let mut resp = resp;
        while let Ok(Some(chunk)) = resp.chunk().await {
            let remaining = MAX_ROBOTS_BODY_BYTES.saturating_sub(buf.len());
            if remaining == 0 {
                break;
            }
            let take = chunk.len().min(remaining);
            buf.extend_from_slice(&chunk[..take]);
            if buf.len() >= MAX_ROBOTS_BODY_BYTES {
                break;
            }
        }

        let text = String::from_utf8_lossy(&buf);
        let parsed = RobotsData::parse(&text);
        RobotsEntry {
            data: Some(parsed),
            allow_all: false,
            deny_all: false,
            status_code: status,
            expires_at: Instant::now() + self.ttl,
        }
    }

    fn evaluate_entry(&self, entry: &RobotsEntry, request_uri: &str, from_cache: bool) -> CheckResult {
        if entry.deny_all {
            return CheckResult {
                allowed: false,
                crawl_delay: None,
                status_code: entry.status_code,
                from_cache,
            };
        }
        if entry.allow_all {
            return CheckResult {
                allowed: true,
                crawl_delay: None,
                status_code: entry.status_code,
                from_cache,
            };
        }
        if let Some(ref data) = entry.data {
            let (allowed, crawl_delay) = data.evaluate(&self.user_agent, request_uri);
            return CheckResult {
                allowed,
                crawl_delay,
                status_code: entry.status_code,
                from_cache,
            };
        }
        CheckResult {
            allowed: true,
            crawl_delay: None,
            status_code: entry.status_code,
            from_cache,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn test_rfc9309_longest_match_and_wildcards() {
        let body = "\
User-agent: *
Disallow: /admin/
Allow: /admin/public/
Disallow: /*.pdf$
Crawl-delay: 1.5
";
        let data = RobotsData::parse(body);

        let (ok_pub, delay) = data.evaluate("LegalAICrawlerBot/1.0", "/admin/public/info");
        assert!(ok_pub);
        assert_eq!(delay, Some(Duration::from_millis(1500)));

        let (ok_priv, _) = data.evaluate("LegalAICrawlerBot/1.0", "/admin/secret");
        assert!(!ok_priv);

        let (ok_pdf, _) = data.evaluate("LegalAICrawlerBot/1.0", "/docs/report.pdf");
        assert!(!ok_pdf);

        let (ok_pdf_qs, _) = data.evaluate("LegalAICrawlerBot/1.0", "/docs/report.pdf?v=2");
        assert!(ok_pdf_qs);
    }

    #[tokio::test]
    async fn test_robots_cache_and_single_fetch() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_srv = Arc::clone(&calls);

        let server_task = tokio::spawn(async move {
            for _ in 0..2 {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let mut req_buf = [0u8; 1024];
                let _ = socket.read(&mut req_buf).await;
                calls_srv.fetch_add(1, Ordering::SeqCst);

                let robots_txt = "User-agent: LegalAICrawlerBot\nDisallow: /private/\nAllow: /public/\nCrawl-delay: 2\n";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    robots_txt.len(),
                    robots_txt
                );
                let _ = socket.write_all(resp.as_bytes()).await;
            }
        });

        let client = Client::builder().timeout(Duration::from_secs(5)).build().unwrap();
        let cache = RobotsCache::new("LegalAICrawlerBot/1.0", client, Duration::from_secs(3600), true);

        let base = format!("http://{addr}");
        let res1 = cache.check(&format!("{base}/public/news?id=10")).await.unwrap();
        assert!(res1.allowed);
        assert_eq!(res1.crawl_delay, Some(Duration::from_secs(2)));
        assert!(!res1.from_cache);

        let res2 = cache.check(&format!("{base}/private/admin")).await.unwrap();
        assert!(!res2.allowed);
        assert!(res2.from_cache);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        server_task.abort();
    }
}