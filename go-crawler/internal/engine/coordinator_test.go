package engine

import (
	"context"
	"net/http"
	"net/http/httptest"
	"path/filepath"
	"testing"

	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/storage"
)

func TestCoordinatorEndToEndLegalCrawl(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/robots.txt":
			w.Header().Set("Content-Type", "text/plain")
			_, _ = w.Write([]byte("User-agent: *\nDisallow: /secret\n"))
		case "/":
			w.Header().Set("Content-Type", "text/html; charset=utf-8")
			w.Header().Set("ETag", `"v1-home"`)
			_, _ = w.Write([]byte(`
				<html><head><title>الصفحة الرئيسية</title></head>
				<body>
					<nav>قائمة جانبية يجب حذفها</nav>
					<article>
						<h1>مرحباً بالزاحف القانوني</h1>
						<p>هذا محتوى تقني نظيف لاختبار التنظيف التدفقي والامتثال الكامل.</p>
						<a href="/article-1">مقال 1</a>
						<a href="/secret">مسار محظور</a>
					</article>
					<script>var ignored = true;</script>
				</body></html>`))
		case "/article-1":
			w.Header().Set("Content-Type", "text/html; charset=utf-8")
			_, _ = w.Write([]byte(`
				<html><head><title>المقال الأول</title></head>
				<body><p>تفاصيل معمارية الزاحف الشبكي القانوني بلغة جو وتخزين SQLite WAL.</p></body></html>`))
		case "/secret":
			t.Errorf("crawler illegally visited disallowed /secret path")
			w.WriteHeader(http.StatusForbidden)
		default:
			w.WriteHeader(http.StatusNotFound)
		}
	}))
	defer srv.Close()

	dbPath := filepath.Join(t.TempDir(), "test_crawl.db")
	store, err := storage.NewSQLiteStore(dbPath)
	if err != nil {
		t.Fatalf("init store: %v", err)
	}
	defer store.Close()

	coord, err := NewCoordinator(CrawlConfig{
		SeedURLs:       []string{srv.URL + "/"},
		UserAgent:      "LegalAICrawlerBot/1.0",
		SameDomainOnly: true,
		StrictRobots:   true,
		EnableSimHash:  true,
		MaxPages:       10,
		MaxDepth:       2,
		Concurrency:    4,
		DelayMS:        200,
	}, store, nil, nil)
	if err != nil {
		t.Fatalf("new coordinator: %v", err)
	}

	if err := coord.Start(context.Background()); err != nil {
		t.Fatalf("start crawl: %v", err)
	}
	coord.Wait()

	stats := coord.Stats()
	if stats.Saved != 2 {
		t.Fatalf("expected 2 saved pages, got %d (stats=%+v)", stats.Saved, stats)
	}
	if stats.BlockedRobots != 1 {
		t.Fatalf("expected 1 robots-blocked URL (/secret), got %d", stats.BlockedRobots)
	}

	pages, err := store.ListRecentPages(10)
	if err != nil || len(pages) != 2 {
		t.Fatalf("expected 2 stored rows in SQLite WAL, got %d (err=%v)", len(pages), err)
	}
	t.Logf("End-to-End OK => Saved=%d | BlockedRobots=%d | BloomRAM=%.2f KB",
		stats.Saved, stats.BlockedRobots, stats.BloomRAMKB)
}