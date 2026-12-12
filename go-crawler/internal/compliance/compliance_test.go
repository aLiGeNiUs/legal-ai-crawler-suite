package compliance

import (
	"context"
	"net/http"
	"net/http/httptest"
	"testing"
	"time"
)

func TestRobotsCacheAndRateLimiter(t *testing.T) {
	robotsCalls := 0
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/robots.txt" {
			robotsCalls++
			w.Header().Set("Content-Type", "text/plain")
			_, _ = w.Write([]byte("User-agent: LegalAICrawlerBot\nDisallow: /private/\nAllow: /public/\nCrawl-delay: 2\n"))
			return
		}
		w.WriteHeader(http.StatusOK)
	}))
	defer server.Close()

	cache := NewRobotsCache("LegalAICrawlerBot/1.0", server.Client(), time.Hour, true)
	ctx := context.Background()

	// 1. التحقق من السماح وقراءة Crawl-delay
	res1, err := cache.Check(ctx, server.URL+"/public/news?id=10")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if !res1.Allowed {
		t.Fatalf("expected /public/news to be allowed")
	}
	if res1.CrawlDelay != 2*time.Second {
		t.Fatalf("expected Crawl-delay 2s, got %v", res1.CrawlDelay)
	}

	// 2. التحقق من الحظر واستخدام الكاش (بدون طلب شبكة ثانٍ)
	res2, err := cache.Check(ctx, server.URL+"/private/admin")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if res2.Allowed {
		t.Fatalf("expected /private/admin to be disallowed")
	}
	if !res2.FromCache || robotsCalls != 1 {
		t.Fatalf("expected cached robots.txt (calls=%d)", robotsCalls)
	}

	// 3. التحقق من Token Bucket وRetry-After لرمز 429
	limiter := NewRateLimiter(RateLimiterConfig{
		DefaultDelay: 50 * time.Millisecond,
		Burst:        1,
		MaxBackoff:   5 * time.Second,
	})
	backoff := limiter.ReportResponse("example.com", http.StatusTooManyRequests, "1")
	if backoff != 1*time.Second {
		t.Fatalf("expected 1s backoff from Retry-After, got %v", backoff)
	}
}