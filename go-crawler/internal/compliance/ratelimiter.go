package compliance

import (
	"context"
	"math"
	"net/http"
	"strconv"
	"strings"
	"sync"
	"time"

	"golang.org/x/time/rate"
)

// RateLimiterConfig إعدادات التأدب القانوني لمحدد الوتيرة.
type RateLimiterConfig struct {
	DefaultDelay time.Duration // الحد الأدنى للتأخير بين طلبين لنفس النطاق
	Burst        int           // عدد الطلبات الفورية المسموحة (1 لأقصى التزام)
	MaxBackoff   time.Duration // أقصى مدة انتظار عند التراجع الأسي
}

type hostBucket struct {
	mu                  sync.Mutex
	limiter             *rate.Limiter
	currentDelay        time.Duration
	blockedUntil        time.Time
	consecutiveBackoffs int
}

// RateLimiter محدد وتيرة لكل نطاق مستقل مبني على خوارزمية Token Bucket.
type RateLimiter struct {
	cfg   RateLimiterConfig
	mu    sync.RWMutex
	hosts map[string]*hostBucket
}

// NewRateLimiter ينشئ محدد الوتيرة بالإعدادات القانونية الآمنة.
func NewRateLimiter(cfg RateLimiterConfig) *RateLimiter {
	if cfg.DefaultDelay <= 0 {
		cfg.DefaultDelay = 1 * time.Second
	}
	if cfg.Burst <= 0 {
		cfg.Burst = 1
	}
	if cfg.MaxBackoff <= 0 {
		cfg.MaxBackoff = 5 * time.Minute
	}
	return &RateLimiter{
		cfg:   cfg,
		hosts: make(map[string]*hostBucket),
	}
}

func (rl *RateLimiter) getOrCreate(host string) *hostBucket {
	key := strings.ToLower(strings.TrimSpace(host))

	rl.mu.RLock()
	hb, ok := rl.hosts[key]
	rl.mu.RUnlock()
	if ok {
		return hb
	}

	rl.mu.Lock()
	defer rl.mu.Unlock()
	if hb, ok = rl.hosts[key]; ok {
		return hb
	}
	hb = &hostBucket{
		limiter:      rate.NewLimiter(rate.Every(rl.cfg.DefaultDelay), rl.cfg.Burst),
		currentDelay: rl.cfg.DefaultDelay,
	}
	rl.hosts[key] = hb
	return hb
}

// SetDomainDelay يطبّق Crawl-delay القادم من robots.txt بشرط ألا يقل عن الحد الأدنى الافتراضي.
func (rl *RateLimiter) SetDomainDelay(host string, crawlDelay time.Duration) {
	effective := rl.cfg.DefaultDelay
	if crawlDelay > effective {
		effective = crawlDelay
	}

	hb := rl.getOrCreate(host)
	hb.mu.Lock()
	defer hb.mu.Unlock()

	if hb.currentDelay != effective {
		hb.currentDelay = effective
		hb.limiter.SetLimit(rate.Every(effective))
	}
}

// Wait ينتظر حتى يحين موعد الطلب القانوني التالي للنطاق مع احترام إلغاء السياق.
func (rl *RateLimiter) Wait(ctx context.Context, host string) error {
	hb := rl.getOrCreate(host)

	for {
		hb.mu.Lock()
		waitDuration := time.Until(hb.blockedUntil)
		hb.mu.Unlock()

		if waitDuration <= 0 {
			break
		}

		timer := time.NewTimer(waitDuration)
		select {
		case <-ctx.Done():
			timer.Stop()
			return ctx.Err()
		case <-timer.C:
		}
	}

	return hb.limiter.Wait(ctx)
}

// ReportResponse يحدّث حالة النطاق بناءً على رمز الحالة وترويسة Retry-After.
// يعيد مدة التراجع المطبّقة إذا تم تفعيل Backoff.
func (rl *RateLimiter) ReportResponse(host string, statusCode int, retryAfterHeader string) time.Duration {
	hb := rl.getOrCreate(host)
	hb.mu.Lock()
	defer hb.mu.Unlock()

	if statusCode == http.StatusTooManyRequests || statusCode == http.StatusServiceUnavailable {
		backoff := parseRetryAfter(retryAfterHeader)
		if backoff <= 0 {
			multiplier := math.Pow(2, float64(hb.consecutiveBackoffs))
			backoff = time.Duration(float64(hb.currentDelay) * multiplier)
		}
		if backoff > rl.cfg.MaxBackoff {
			backoff = rl.cfg.MaxBackoff
		}

		hb.consecutiveBackoffs++
		until := time.Now().Add(backoff)
		if until.After(hb.blockedUntil) {
			hb.blockedUntil = until
		}
		return backoff
	}

	if statusCode >= 200 && statusCode < 400 {
		hb.consecutiveBackoffs = 0
	}
	return 0
}

// ActiveDomains يعيد عدد النطاقات المُدارة حالياً.
func (rl *RateLimiter) ActiveDomains() int {
	rl.mu.RLock()
	defer rl.mu.RUnlock()
	return len(rl.hosts)
}

func parseRetryAfter(header string) time.Duration {
	v := strings.TrimSpace(header)
	if v == "" {
		return 0
	}
	if secs, err := strconv.Atoi(v); err == nil && secs > 0 {
		return time.Duration(secs) * time.Second
	}
	if t, err := http.ParseTime(v); err == nil {
		if d := time.Until(t); d > 0 {
			return d
		}
	}
	return 0
}