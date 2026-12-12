package engine

import (
	"bytes"
	"context"
	"fmt"
	"net/http"
	"net"
	"net/url"
	"strings"
	"sync"
	"sync/atomic"
	"time"

	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/cleaner"
	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/compliance"
	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/dedup"
	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/storage"
)

// CrawlConfig الإعدادات الكاملة لجلسة زحف قانوني واحدة.
type CrawlConfig struct {
	SeedURLs       []string `json:"seedUrls"`
	UserAgent      string   `json:"userAgent"`
	SameDomainOnly    bool     `json:"sameDomainOnly"`
	IncludeSubdomains bool     `json:"includeSubdomains"`
	StrictRobots   bool     `json:"strictRobots"`
	EnableSimHash  bool     `json:"enableSimHash"`
	MaxPages       int      `json:"maxPages"`
	MaxDepth       int      `json:"maxDepth"`
	Concurrency    int      `json:"concurrency"`
	DelayMS        int      `json:"delayMs"`
	SimHashMaxDist int      `json:"simhashMaxDist"`
	DBPath         string   `json:"dbPath"`
}

// CrawlStats لقطة الإحصاءات الحية لعرضها في الواجهة الرسومية.
type CrawlStats struct {
	Running          bool    `json:"running"`
	Queued           int     `json:"queued"`
	Visited          int64   `json:"visited"`
	Saved            int64   `json:"saved"`
	NotModified      int64   `json:"notModified"`
	BlockedRobots    int64   `json:"blockedRobots"`
	DuplicateURL     int64   `json:"duplicateUrl"`
	DuplicateContent int64   `json:"duplicateContent"`
	Errors           int64   `json:"errors"`
	Backoffs         int64   `json:"backoffs"`
	ActiveDomains    int     `json:"activeDomains"`
	BloomRAMKB       float64 `json:"bloomRamKb"`
	ElapsedSec       float64 `json:"elapsedSec"`
	CurrentRPS       float64 `json:"currentRps"`
	LastEvent        string  `json:"lastEvent"`
}

// AIProcessorHook خطّاف اختياري لمعالجة النص النظيف عبر الذكاء الاصطناعي المحلي (Ollama).
type AIProcessorHook func(ctx context.Context, pageURL, title, cleanText string) (string, error)

// Coordinator المنسّق المركزي لإدارة دورة حياة الزحف القانوني.
type Coordinator struct {
	cfg      CrawlConfig
	store    *storage.SQLiteStore
	robots   *compliance.RobotsCache
	limiter  *compliance.RateLimiter
	bloom    *dedup.BloomFilter
	simhash  *dedup.SimHashIndex
	frontier *Frontier
	fetcher  *Fetcher
	aiHook   AIProcessorHook
	onStats  func(CrawlStats)

	allowedHosts   map[string]bool
	subdomainRoots []string

	running          atomic.Bool
	visited          atomic.Int64
	saved            atomic.Int64
	notModified      atomic.Int64
	blockedRobots    atomic.Int64
	duplicateURL     atomic.Int64
	duplicateContent atomic.Int64
	errors           atomic.Int64
	backoffs         atomic.Int64

	eventMu   sync.RWMutex
	lastEvent string
	startedAt time.Time

	cancelMu sync.Mutex
	cancelFn context.CancelFunc
	doneCh   chan struct{}
}

// NewCoordinator يبني المنسّق مع التحقق من سلامة الإعدادات الافتراضية.
func NewCoordinator(cfg CrawlConfig, store *storage.SQLiteStore, aiHook AIProcessorHook, onStats func(CrawlStats)) (*Coordinator, error) {
	if len(cfg.SeedURLs) == 0 {
		return nil, fmt.Errorf("at least one seed URL is required")
	}
	if store == nil {
		return nil, fmt.Errorf("sqlite store is required")
	}
	if strings.TrimSpace(cfg.UserAgent) == "" {
		cfg.UserAgent = "LegalAICrawlerBot/1.0 (+https://github.com/aLiGeNiUs/legal-ai-crawler-suite)"
	}
	if cfg.MaxPages <= 0 {
		cfg.MaxPages = 1000
	}
	if cfg.MaxDepth < 0 {
		cfg.MaxDepth = 2
	}
	if cfg.Concurrency <= 0 {
		cfg.Concurrency = 8
	}
	if cfg.Concurrency > 256 {
		cfg.Concurrency = 256
	}
	if cfg.DelayMS < 200 {
		cfg.DelayMS = 1000
	}
	if cfg.SimHashMaxDist <= 0 {
		cfg.SimHashMaxDist = 3
	}

	fetcher := NewFetcher(cfg.UserAgent, 15*time.Second, defaultMaxBodyBytes)
	robots := compliance.NewRobotsCache(cfg.UserAgent, fetcher.HTTPClient(), 6*time.Hour, cfg.StrictRobots)
	limiter := compliance.NewRateLimiter(compliance.RateLimiterConfig{
		DefaultDelay: time.Duration(cfg.DelayMS) * time.Millisecond,
		Burst:        1,
		MaxBackoff:   5 * time.Minute,
	})

	frontierCap := cfg.MaxPages * 5
	expectedItems := computeBloomCapacity(cfg.MaxPages, frontierCap)
	allowed, subdomainRoots := buildHostRules(cfg.SeedURLs)

	return &Coordinator{
		cfg:            cfg,
		store:          store,
		robots:         robots,
		limiter:        limiter,
		bloom:          dedup.NewBloomFilter(expectedItems, 0.001),
		simhash:        dedup.NewSimHashIndex(cfg.SimHashMaxDist),
		frontier:       NewFrontier(frontierCap),
		fetcher:        fetcher,
		aiHook:         aiHook,
		onStats:        onStats,
		allowedHosts:   allowed,
		subdomainRoots: subdomainRoots,
	}, nil
}

// Start يبدأ تشغيل الزحف في الخلفية بشكل غير حاجب.
func (c *Coordinator) Start(parentCtx context.Context) error {
	if !c.running.CompareAndSwap(false, true) {
		return fmt.Errorf("crawler is already running")
	}

	ctx, cancel := context.WithCancel(parentCtx)
	c.cancelMu.Lock()
	c.cancelFn = cancel
	c.doneCh = make(chan struct{})
	c.cancelMu.Unlock()

	c.startedAt = time.Now()
	c.setLastEvent("Starting legal crawl...")

	seeded := 0
	for _, raw := range c.cfg.SeedURLs {
		norm, ok := normalizeSeedURL(raw)
		if !ok {
			continue
		}
		if !c.bloom.TestAndAdd(norm) {
			if c.frontier.Push(FrontierItem{URL: norm, Depth: 0, Priority: 1.0}) {
				seeded++
			}
		}
	}
	if seeded == 0 {
		c.running.Store(false)
		cancel()
		close(c.doneCh)
		return fmt.Errorf("no valid http/https seed URLs found")
	}

	go func() {
		<-ctx.Done()
		c.frontier.Close()
	}()

	go c.runWorkers(ctx, cancel)
	return nil
}

// Stop يطلب إيقافاً آمناً وينتظر انتهاء المهام الجارية.
func (c *Coordinator) Stop() {
	c.cancelMu.Lock()
	cancel := c.cancelFn
	done := c.doneCh
	c.cancelMu.Unlock()

	if cancel != nil {
		cancel()
	}
	if done != nil {
		<-done
	}
}

// Wait ينتظر اكتمال جلسة الزحف.
func (c *Coordinator) Wait() {
	c.cancelMu.Lock()
	done := c.doneCh
	c.cancelMu.Unlock()
	if done != nil {
		<-done
	}
}

// Stats يعيد لقطة الإحصاءات الحالية.
func (c *Coordinator) Stats() CrawlStats {
	elapsed := 0.0
	if !c.startedAt.IsZero() {
		elapsed = time.Since(c.startedAt).Seconds()
	}
	visited := c.visited.Load()
	rps := 0.0
	if elapsed > 0.05 {
		rps = float64(visited) / elapsed
	}
	bStats := c.bloom.Stats()

	c.eventMu.RLock()
	ev := c.lastEvent
	c.eventMu.RUnlock()

	return CrawlStats{
		Running:          c.running.Load(),
		Queued:           c.frontier.Len(),
		Visited:          visited,
		Saved:            c.saved.Load(),
		NotModified:      c.notModified.Load(),
		BlockedRobots:    c.blockedRobots.Load(),
		DuplicateURL:     c.duplicateURL.Load(),
		DuplicateContent: c.duplicateContent.Load(),
		Errors:           c.errors.Load(),
		Backoffs:         c.backoffs.Load(),
		ActiveDomains:    c.limiter.ActiveDomains(),
		BloomRAMKB:       float64(bStats.MemoryBytes) / 1024.0,
		ElapsedSec:       elapsed,
		CurrentRPS:       rps,
		LastEvent:        ev,
	}
}

func (c *Coordinator) runWorkers(ctx context.Context, cancel context.CancelFunc) {
	defer func() {
		c.running.Store(false)
		c.setLastEvent("Crawl finished")
		c.emitStats()
		cancel()
		close(c.doneCh)
	}()

	// بثّ إحصاءات دوري كل 400ms للواجهة الرسومية
	tickerDone := make(chan struct{})
	go func() {
		ticker := time.NewTicker(400 * time.Millisecond)
		defer ticker.Stop()
		for {
			select {
			case <-ticker.C:
				c.emitStats()
			case <-tickerDone:
				return
			}
		}
	}()

	var wg sync.WaitGroup
	for i := 0; i < c.cfg.Concurrency; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for {
				item, ok := c.frontier.Pop(ctx)
				if !ok {
					return
				}
				c.processItem(ctx, cancel, item)
				c.frontier.Done()
			}
		}()
	}

	wg.Wait()
	close(tickerDone)
}

func (c *Coordinator) processItem(ctx context.Context, cancel context.CancelFunc, item FrontierItem) {
	if c.visited.Load() >= int64(c.cfg.MaxPages) {
		cancel()
		return
	}

	parsedURL, err := url.Parse(item.URL)
	if err != nil || parsedURL.Host == "" {
		c.errors.Add(1)
		return
	}
	host := strings.ToLower(parsedURL.Host)

	// 1. فحص robots.txt القانوني
	robotsRes, err := c.robots.Check(ctx, item.URL)
	if err != nil || !robotsRes.Allowed {
		c.blockedRobots.Add(1)
		c.setLastEvent("Blocked by robots.txt: " + item.URL)
		return
	}
	if robotsRes.CrawlDelay > 0 {
		c.limiter.SetDomainDelay(host, robotsRes.CrawlDelay)
	}

	// 2. الالتزام بمعدل الطلبات (Token Bucket) لكل نطاق
	if err := c.limiter.Wait(ctx, host); err != nil {
		return
	}

	// التحقق الذري من سقف الصفحات قبل الإرسال
	if c.visited.Add(1) > int64(c.cfg.MaxPages) {
		c.visited.Add(-1)
		cancel()
		return
	}

	// 3. استرجاع ETag / Last-Modified للطلبات الشرطية
	validators, _ := c.store.GetValidators(item.URL)

	// 4. الجلب الفعلي
	fetchRes, err := c.fetcher.Fetch(ctx, item.URL, validators.ETag, validators.LastModified)
	if err != nil {
		c.errors.Add(1)
		c.setLastEvent("Fetch error: " + host)
		return
	}

	if backoff := c.limiter.ReportResponse(host, fetchRes.StatusCode, fetchRes.RetryAfter); backoff > 0 {
		c.backoffs.Add(1)
		c.setLastEvent(fmt.Sprintf("Backoff %s for %s (HTTP %d)", backoff.Round(time.Second), host, fetchRes.StatusCode))
		return
	}

	if fetchRes.NotModified {
		c.notModified.Add(1)
		c.setLastEvent("304 Not Modified: " + item.URL)
		return
	}
	if fetchRes.StatusCode != http.StatusOK || len(fetchRes.Body) == 0 {
		return
	}

	// 5. التنظيف التدفقي لـ HTML دون بناء شجرة DOM
	finalBase, err := url.Parse(fetchRes.FinalURL)
	if err != nil {
		finalBase = parsedURL
	}
	extracted, err := cleaner.CleanHTMLStream(bytes.NewReader(fetchRes.Body), finalBase)
	if err != nil {
		c.errors.Add(1)
		return
	}

	// 6. فحص التكرار الدلالي عبر SimHash قبل استدعاء الذكاء الاصطناعي أو الحفظ
	var fpHex string
	if c.cfg.EnableSimHash && extracted.WordCount >= 15 {
		isDup, fp, _ := c.simhash.CheckAndAdd(extracted.CleanText)
		fpHex = fmt.Sprintf("%016x", fp)
		if isDup {
			c.duplicateContent.Add(1)
			c.setLastEvent("SimHash duplicate skipped: " + item.URL)
			c.enqueueLinks(extracted.Links, item.Depth+1)
			return
		}
	}

	// 7. استدعاء الذكاء الاصطناعي المحلي اختيارياً إذا كان مفعلاً
	var aiJSON string
	if c.aiHook != nil && extracted.CleanText != "" {
		if out, err := c.aiHook(ctx, fetchRes.FinalURL, extracted.Title, extracted.CleanText); err == nil {
			aiJSON = out
		}
	}

	// 8. الحفظ في SQLite WAL
	rec := storage.PageRecord{
		URL:          fetchRes.FinalURL,
		Host:         host,
		Title:        extracted.Title,
		Description:  extracted.Description,
		CleanText:    extracted.CleanText,
		WordCount:    extracted.WordCount,
		StatusCode:   fetchRes.StatusCode,
		ETag:         fetchRes.ETag,
		LastModified: fetchRes.LastModified,
		SimHashHex:   fpHex,
		AIJSON:       aiJSON,
		Depth:        item.Depth,
		CrawledAt:    time.Now().UTC(),
	}
	if err := c.store.UpsertPage(rec); err != nil {
		c.errors.Add(1)
		return
	}

	c.saved.Add(1)
	c.setLastEvent("Saved: " + fetchRes.FinalURL)

	// 9. إضافة الروابط المكتشفة ضمن حدود العمق والنطاق
	c.enqueueLinks(extracted.Links, item.Depth+1)
}

func (c *Coordinator) enqueueLinks(links []string, nextDepth int) {
	if nextDepth > c.cfg.MaxDepth {
		return
	}
	for _, link := range links {
		if c.cfg.SameDomainOnly {
			u, err := url.Parse(link)
			if err != nil || !isHostAllowed(u.Hostname(), c.allowedHosts, c.subdomainRoots, c.cfg.IncludeSubdomains) {
				continue
			}
		}
		if c.bloom.TestAndAdd(link) {
			c.duplicateURL.Add(1)
			continue
		}
		c.frontier.Push(FrontierItem{
			URL:      link,
			Depth:    nextDepth,
			Priority: 1.0 / float64(nextDepth+1),
		})
	}
}

func (c *Coordinator) setLastEvent(msg string) {
	c.eventMu.Lock()
	c.lastEvent = msg
	c.eventMu.Unlock()
}

func (c *Coordinator) emitStats() {
	if c.onStats != nil {
		c.onStats(c.Stats())
	}
}

func computeBloomCapacity(maxPages, frontierCap int) uint64 {
	if maxPages < 0 {
		maxPages = 0
	}
	if frontierCap < 0 {
		frontierCap = 0
	}
	total := uint64(maxPages) + uint64(frontierCap)
	withHeadroom := (total * 5) / 4
	if withHeadroom < 10_000 {
		return 10_000
	}
	return withHeadroom
}

func normalizeHost(rawHost string) string {
	return strings.TrimSuffix(strings.ToLower(strings.TrimSpace(rawHost)), ".")
}

func isIPHost(host string) bool {
	return net.ParseIP(host) != nil || strings.Contains(host, ":")
}

func buildHostRules(seedURLs []string) (map[string]bool, []string) {
	allowed := make(map[string]bool)
	rootsSet := make(map[string]struct{})
	for _, raw := range seedURLs {
		norm, ok := normalizeSeedURL(raw)
		if !ok {
			continue
		}
		u, err := url.Parse(norm)
		if err != nil {
			continue
		}
		h := normalizeHost(u.Hostname())
		if h == "" {
			continue
		}
		allowed[h] = true
		if !isIPHost(h) && strings.Contains(h, ".") {
			root := h
			if stripped, found := strings.CutPrefix(h, "www."); found && strings.Contains(stripped, ".") {
				root = stripped
			}
			rootsSet[root] = struct{}{}
		}
	}
	roots := make([]string, 0, len(rootsSet))
	for r := range rootsSet {
		roots = append(roots, r)
	}
	return allowed, roots
}

func isHostAllowed(rawHost string, allowed map[string]bool, roots []string, includeSubdomains bool) bool {
	candidate := normalizeHost(rawHost)
	if candidate == "" {
		return false
	}
	if allowed[candidate] {
		return true
	}
	if !includeSubdomains {
		return false
	}
	for _, root := range roots {
		if candidate == root || strings.HasSuffix(candidate, "."+root) {
			return true
		}
	}
	return false
}

func normalizeSeedURL(raw string) (string, bool) {
	s := strings.TrimSpace(raw)
	if s == "" {
		return "", false
	}
	if !strings.HasPrefix(s, "http://") && !strings.HasPrefix(s, "https://") {
		s = "https://" + s
	}
	u, err := url.Parse(s)
	if err != nil || u.Host == "" {
		return "", false
	}
	u.Fragment = ""
	u.Scheme = strings.ToLower(u.Scheme)
	u.Host = strings.ToLower(u.Host)
	return u.String(), true
}