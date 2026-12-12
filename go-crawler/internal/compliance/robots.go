package compliance

import (
	"context"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"strings"
	"sync"
	"time"

	"github.com/temoto/robotstxt"
)

const (
	maxRobotsBodyBytes = 512 * 1024 // الحد الأقصى الموصى به في RFC 9309 (512 KB)
	defaultCacheTTL    = 6 * time.Hour
	errorCacheTTL      = 3 * time.Minute
)

// CheckResult نتيجة فحص الصلاحية القانونية للرابط قبل جلبه.
type CheckResult struct {
	Allowed    bool
	CrawlDelay time.Duration
	StatusCode int
	FromCache  bool
}

type robotsEntry struct {
	data       *robotstxt.RobotsData
	allowAll   bool
	denyAll    bool
	statusCode int
	expiresAt  time.Time
}

type inflightCall struct {
	done  chan struct{}
	entry *robotsEntry
	err   error
}

// RobotsCache كاش متزامن وآمن لقواعد robots.txt لكل نطاق.
type RobotsCache struct {
	userAgent  string
	httpClient *http.Client
	ttl        time.Duration
	strictMode bool

	mu       sync.RWMutex
	entries  map[string]*robotsEntry
	inflight map[string]*inflightCall
}

// NewRobotsCache ينشئ مدير فحص robots.txt مع تفعيل الوضع الصارم اختيارياً.
func NewRobotsCache(userAgent string, client *http.Client, ttl time.Duration, strictMode bool) *RobotsCache {
	if strings.TrimSpace(userAgent) == "" {
		userAgent = "LegalAICrawlerBot/1.0"
	}
	if client == nil {
		client = &http.Client{Timeout: 10 * time.Second}
	}
	if ttl <= 0 {
		ttl = defaultCacheTTL
	}
	return &RobotsCache{
		userAgent:  userAgent,
		httpClient: client,
		ttl:        ttl,
		strictMode: strictMode,
		entries:    make(map[string]*robotsEntry),
		inflight:   make(map[string]*inflightCall),
	}
}

// Check يفحص ما إذا كان مسموحاً للزاحف بزيارة الرابط ويعيد قيمة Crawl-delay إن وُجدت.
func (rc *RobotsCache) Check(ctx context.Context, rawURL string) (CheckResult, error) {
	parsed, err := url.Parse(rawURL)
	if err != nil {
		return CheckResult{}, fmt.Errorf("invalid URL %q: %w", rawURL, err)
	}
	if parsed.Scheme != "http" && parsed.Scheme != "https" {
		return CheckResult{Allowed: false}, fmt.Errorf("unsupported scheme %q", parsed.Scheme)
	}
	if parsed.Host == "" {
		return CheckResult{Allowed: false}, fmt.Errorf("missing host in URL %q", rawURL)
	}

	hostKey := strings.ToLower(parsed.Scheme) + "://" + strings.ToLower(parsed.Host)
	entry, fromCache, err := rc.getOrFetch(ctx, hostKey)
	if err != nil {
		return CheckResult{Allowed: !rc.strictMode}, err
	}

	return rc.evaluate(entry, parsed.RequestURI(), fromCache), nil
}

func (rc *RobotsCache) getOrFetch(ctx context.Context, hostKey string) (*robotsEntry, bool, error) {
	now := time.Now()

	// المسار السريع: قراءة من الكاش دون قفل كتابة
	rc.mu.RLock()
	if entry, ok := rc.entries[hostKey]; ok && now.Before(entry.expiresAt) {
		rc.mu.RUnlock()
		return entry, true, nil
	}
	rc.mu.RUnlock()

	// توحيد الطلبات المتزامنة لنفس النطاق (Singleflight)
	rc.mu.Lock()
	if entry, ok := rc.entries[hostKey]; ok && time.Now().Before(entry.expiresAt) {
		rc.mu.Unlock()
		return entry, true, nil
	}
	if call, exists := rc.inflight[hostKey]; exists {
		rc.mu.Unlock()
		select {
		case <-call.done:
			return call.entry, true, call.err
		case <-ctx.Done():
			return nil, false, ctx.Err()
		}
	}

	call := &inflightCall{done: make(chan struct{})}
	rc.inflight[hostKey] = call
	rc.mu.Unlock()

	entry, err := rc.fetchRobots(ctx, hostKey)

	rc.mu.Lock()
	call.entry = entry
	call.err = err
	if entry != nil {
		rc.entries[hostKey] = entry
	}
	delete(rc.inflight, hostKey)
	close(call.done) // يضمن رؤية جميع المنتظرين للقيم قبل الاستيقاظ
	rc.mu.Unlock()

	return entry, false, err
}

func (rc *RobotsCache) fetchRobots(ctx context.Context, hostKey string) (*robotsEntry, error) {
	robotsURL := hostKey + "/robots.txt"
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, robotsURL, nil)
	if err != nil {
		return nil, err
	}
	req.Header.Set("User-Agent", rc.userAgent)
	req.Header.Set("Accept", "text/plain,*/*;q=0.1")

	resp, err := rc.httpClient.Do(req)
	if err != nil {
		// في الوضع الصارم: منع مؤقت عند تعذّر الوصول لتفادي مخالفة قواعد غير مقروءة
		return &robotsEntry{
			denyAll:    rc.strictMode,
			allowAll:   !rc.strictMode,
			statusCode: 0,
			expiresAt:  time.Now().Add(errorCacheTTL),
		}, err
	}
	defer resp.Body.Close()

	// رموز 429 أو 5xx تعني ضغطاً على الخادم: إيقاف مؤقت عن النطاق
	if resp.StatusCode == http.StatusTooManyRequests || resp.StatusCode >= 500 {
		return &robotsEntry{
			denyAll:    true,
			statusCode: resp.StatusCode,
			expiresAt:  time.Now().Add(errorCacheTTL),
		}, nil
	}

	// رموز 4xx (باستثناء 429) تعني عدم وجود ملف robots.txt -> السماح وفق RFC 9309
	if resp.StatusCode >= 400 && resp.StatusCode < 500 {
		return &robotsEntry{
			allowAll:   true,
			statusCode: resp.StatusCode,
			expiresAt:  time.Now().Add(rc.ttl),
		}, nil
	}

	limited := io.LimitReader(resp.Body, maxRobotsBodyBytes)
	body, err := io.ReadAll(limited)
	if err != nil {
		return &robotsEntry{
			denyAll:    rc.strictMode,
			allowAll:   !rc.strictMode,
			statusCode: resp.StatusCode,
			expiresAt:  time.Now().Add(errorCacheTTL),
		}, err
	}

	data, err := robotstxt.FromStatusAndBytes(resp.StatusCode, body)
	if err != nil {
		return &robotsEntry{
			denyAll:    rc.strictMode,
			allowAll:   !rc.strictMode,
			statusCode: resp.StatusCode,
			expiresAt:  time.Now().Add(errorCacheTTL),
		}, err
	}

	return &robotsEntry{
		data:       data,
		statusCode: resp.StatusCode,
		expiresAt:  time.Now().Add(rc.ttl),
	}, nil
}

func (rc *RobotsCache) evaluate(entry *robotsEntry, requestURI string, fromCache bool) CheckResult {
	if entry == nil || entry.denyAll {
		return CheckResult{Allowed: false, StatusCode: statusOrZero(entry), FromCache: fromCache}
	}
	if entry.allowAll || entry.data == nil {
		return CheckResult{Allowed: true, StatusCode: entry.statusCode, FromCache: fromCache}
	}

	group := entry.data.FindGroup(rc.userAgent)
	return CheckResult{
		Allowed:    group.Test(requestURI),
		CrawlDelay: group.CrawlDelay,
		StatusCode: entry.statusCode,
		FromCache:  fromCache,
	}
}

func statusOrZero(entry *robotsEntry) int {
	if entry == nil {
		return 0
	}
	return entry.statusCode
}