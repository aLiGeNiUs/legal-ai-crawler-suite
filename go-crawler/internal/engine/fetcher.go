package engine

import (
	"bytes"
	"context"
	"fmt"
	"io"
	"net"
	"net/http"
	"strings"
	"sync"
	"time"
)

const defaultMaxBodyBytes = 2 * 1024 * 1024 // حد أقصى 2 MB لكل صفحة HTML

// FetchResult نتيجة جلب صفحة ويب واحدة.
type FetchResult struct {
	FinalURL     string
	StatusCode   int
	ContentType  string
	ETag         string
	LastModified string
	RetryAfter   string
	NotModified  bool
	Body         []byte
}

// Fetcher محرك جلب HTTP/HTTPS منخفض الذاكرة.
type Fetcher struct {
	client       *http.Client
	userAgent    string
	maxBodyBytes int64
	bufPool      sync.Pool
}

// NewFetcher ينشئ محرك الجلب بهوية واضحة ومجمع اتصالات مُحسَّن.
func NewFetcher(userAgent string, timeout time.Duration, maxBodyBytes int64) *Fetcher {
	if strings.TrimSpace(userAgent) == "" {
		userAgent = "LegalAICrawlerBot/1.0 (+https://github.com/aLiGeNiUs/legal-ai-crawler-suite)"
	}
	if timeout <= 0 {
		timeout = 15 * time.Second
	}
	if maxBodyBytes <= 0 {
		maxBodyBytes = defaultMaxBodyBytes
	}

	transport := &http.Transport{
		Proxy: http.ProxyFromEnvironment,
		DialContext: (&net.Dialer{
			Timeout:   8 * time.Second,
			KeepAlive: 30 * time.Second,
		}).DialContext,
		MaxIdleConns:          256,
		MaxIdleConnsPerHost:   8,
		IdleConnTimeout:       60 * time.Second,
		TLSHandshakeTimeout:   8 * time.Second,
		ExpectContinueTimeout: 1 * time.Second,
		ForceAttemptHTTP2:     true,
	}

	return &Fetcher{
		client: &http.Client{
			Transport: transport,
			Timeout:   timeout,
		},
		userAgent:    userAgent,
		maxBodyBytes: maxBodyBytes,
		bufPool: sync.Pool{
			New: func() any {
				return bytes.NewBuffer(make([]byte, 0, 32*1024))
			},
		},
	}
}

// HTTPClient يعيد عميل HTTP لمشاركته مع كاش robots.txt.
func (f *Fetcher) HTTPClient() *http.Client {
	return f.client
}

// Fetch يجلب الرابط مع دعم الطلبات الشرطية ETag وIf-Modified-Since.
func (f *Fetcher) Fetch(ctx context.Context, rawURL, etag, lastModified string) (FetchResult, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, rawURL, nil)
	if err != nil {
		return FetchResult{}, fmt.Errorf("build request: %w", err)
	}
	req.Header.Set("User-Agent", f.userAgent)
	req.Header.Set("Accept", "text/html,application/xhtml+xml;q=0.9,*/*;q=0.1")
	if etag != "" {
		req.Header.Set("If-None-Match", etag)
	}
	if lastModified != "" {
		req.Header.Set("If-Modified-Since", lastModified)
	}

	resp, err := f.client.Do(req)
	if err != nil {
		return FetchResult{}, err
	}
	defer resp.Body.Close()

	res := FetchResult{
		FinalURL:     resp.Request.URL.String(),
		StatusCode:   resp.StatusCode,
		ContentType:  strings.ToLower(resp.Header.Get("Content-Type")),
		ETag:         strings.TrimSpace(resp.Header.Get("ETag")),
		LastModified: strings.TrimSpace(resp.Header.Get("Last-Modified")),
		RetryAfter:   strings.TrimSpace(resp.Header.Get("Retry-After")),
	}

	if resp.StatusCode == http.StatusNotModified {
		res.NotModified = true
		return res, nil
	}

	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		_, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 4096))
		return res, nil
	}

	// نقرأ النص فقط لصفحات HTML/XHTML لتفادي سحب ملفات ثنائية ضخمة
	if res.ContentType != "" &&
		!strings.Contains(res.ContentType, "text/html") &&
		!strings.Contains(res.ContentType, "application/xhtml") {
		_, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 4096))
		return res, nil
	}

	buf := f.bufPool.Get().(*bytes.Buffer)
	buf.Reset()
	defer f.bufPool.Put(buf)

	if _, err := io.Copy(buf, io.LimitReader(resp.Body, f.maxBodyBytes)); err != nil {
		return res, fmt.Errorf("read body: %w", err)
	}

	bodyCopy := make([]byte, buf.Len())
	copy(bodyCopy, buf.Bytes())
	res.Body = bodyCopy
	return res, nil
}