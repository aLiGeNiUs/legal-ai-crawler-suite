use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use chrono::{DateTime, Utc};
use tokio::sync::Mutex;
use tokio::time::Instant;

#[derive(Debug, Clone)]
pub struct RateLimiterConfig {
    pub default_delay: Duration,
    pub max_backoff: Duration,
}

impl Default for RateLimiterConfig {
    fn default() -> Self {
        Self {
            default_delay: Duration::from_secs(1),
            max_backoff: Duration::from_secs(5 * 60),
        }
    }
}

struct HostBucket {
    current_delay: Duration,
    next_allowed: Instant,
    blocked_until: Instant,
    consecutive_backoffs: u32,
}

pub struct RateLimiter {
    cfg: RateLimiterConfig,
    hosts: RwLock<HashMap<String, Arc<Mutex<HostBucket>>>>,
}

impl RateLimiter {
    pub fn new(mut cfg: RateLimiterConfig) -> Self {
        if cfg.default_delay.is_zero() {
            cfg.default_delay = Duration::from_secs(1);
        }
        if cfg.max_backoff.is_zero() {
            cfg.max_backoff = Duration::from_secs(5 * 60);
        }
        Self {
            cfg,
            hosts: RwLock::new(HashMap::new()),
        }
    }

    fn get_or_create(&self, host: &str) -> Arc<Mutex<HostBucket>> {
        let key = host.trim().to_ascii_lowercase();
        if let Ok(read) = self.hosts.read() {
            if let Some(bucket) = read.get(&key) {
                return Arc::clone(bucket);
            }
        }

        let mut write = self.hosts.write().expect("ratelimiter hosts lock poisoned");
        Arc::clone(write.entry(key).or_insert_with(|| {
            let now = Instant::now();
            Arc::new(Mutex::new(HostBucket {
                current_delay: self.cfg.default_delay,
                next_allowed: now,
                blocked_until: now,
                consecutive_backoffs: 0,
            }))
        }))
    }

    /// يطبّق Crawl-delay القادم من robots.txt بشرط ألا يقل عن الحد الأدنى الافتراضي.
    pub async fn set_domain_delay(&self, host: &str, crawl_delay: Duration) {
        let effective = crawl_delay.max(self.cfg.default_delay);
        let bucket = self.get_or_create(host);
        let mut hb = bucket.lock().await;
        if hb.current_delay != effective {
            hb.current_delay = effective;
        }
    }

    /// ينتظر حتى يحين موعد الطلب القانوني التالي للنطاق دون إبقاء القفل محجوزاً أثناء النوم.
    pub async fn wait(&self, host: &str) {
        let bucket = self.get_or_create(host);
        loop {
            let sleep_target = {
                let mut hb = bucket.lock().await;
                let now = Instant::now();
                if hb.blocked_until > now {
                    (hb.blocked_until, false)
                } else if hb.next_allowed > now {
                    let target = hb.next_allowed;
                    hb.next_allowed = target + hb.current_delay;
                    (target, true)
                } else {
                    hb.next_allowed = now + hb.current_delay;
                    return;
                }
            };

            tokio::time::sleep_until(sleep_target.0).await;
            if sleep_target.1 {
                return;
            }
        }
    }

    /// يحدّث حالة النطاق بناءً على رمز الحالة وترويسة Retry-After.
    pub async fn report_response(
        &self,
        host: &str,
        status_code: u16,
        retry_after_header: Option<&str>,
    ) -> Option<Duration> {
        let bucket = self.get_or_create(host);
        let mut hb = bucket.lock().await;

        if status_code == 429 || status_code == 503 {
            let mut backoff = retry_after_header
                .and_then(parse_retry_after)
                .unwrap_or_else(|| {
                    let exp = hb.consecutive_backoffs.min(10);
                    let factor = 1u32 << exp;
                    hb.current_delay.saturating_mul(factor)
                });

            if backoff > self.cfg.max_backoff {
                backoff = self.cfg.max_backoff;
            }

            hb.consecutive_backoffs = hb.consecutive_backoffs.saturating_add(1);
            let until = Instant::now() + backoff;
            if until > hb.blocked_until {
                hb.blocked_until = until;
            }
            if until > hb.next_allowed {
                hb.next_allowed = until;
            }
            return Some(backoff);
        }

        if (200..400).contains(&status_code) {
            hb.consecutive_backoffs = 0;
        }
        None
    }

    pub fn active_domains(&self) -> usize {
        self.hosts.read().map(|m| m.len()).unwrap_or(0)
    }
}

fn parse_retry_after(header: &str) -> Option<Duration> {
    let trimmed = header.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(secs) = trimmed.parse::<u64>() {
        if secs > 0 {
            return Some(Duration::from_secs(secs));
        }
    }
    if let Ok(dt) = DateTime::parse_from_rfc2822(trimmed) {
        let delta = dt.with_timezone(&Utc).signed_duration_since(Utc::now());
        if let Ok(std_dur) = delta.to_std() {
            if !std_dur.is_zero() {
                return Some(std_dur);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_rate_limiter_retry_after_and_backoff() {
        let rl = RateLimiter::new(RateLimiterConfig {
            default_delay: Duration::from_millis(50),
            max_backoff: Duration::from_secs(5),
        });

        let b1 = rl.report_response("example.com", 429, Some("1")).await;
        assert_eq!(b1, Some(Duration::from_secs(1)));

        // التراجع الأسي عند غياب Retry-After
        let b2 = rl.report_response("example.com", 503, None).await;
        assert_eq!(b2, Some(Duration::from_millis(100)));

        // إعادة التصفير بعد استجابة 200 OK
        let b3 = rl.report_response("example.com", 200, None).await;
        assert_eq!(b3, None);
        assert_eq!(rl.active_domains(), 1);
    }
}