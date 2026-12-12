package storage

import (
	"database/sql"
	"encoding/csv"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"time"

	_ "modernc.org/sqlite"
)

// PageRecord سجل صفحة محفوظة في قاعدة البيانات.
type PageRecord struct {
	ID           int64     `json:"id"`
	URL          string    `json:"url"`
	Host         string    `json:"host"`
	Title        string    `json:"title"`
	Description  string    `json:"description"`
	CleanText    string    `json:"cleanText"`
	WordCount    int       `json:"wordCount"`
	StatusCode   int       `json:"statusCode"`
	ETag         string    `json:"etag"`
	LastModified string    `json:"lastModified"`
	SimHashHex   string    `json:"simhashHex"`
	AIJSON       string    `json:"aiJson"`
	Depth        int       `json:"depth"`
	CrawledAt    time.Time `json:"crawledAt"`
}

// CacheValidators ترويسات التحقق الشرطي المخزّنة مسبقاً للرابط.
type CacheValidators struct {
	ETag         string
	LastModified string
}

// SQLiteStore مخزن SQLite مهيأ بوضع WAL للأداء العالي والمتزامن.
type SQLiteStore struct {
	db     *sql.DB
	dbPath string
}

// NewSQLiteStore يفتح أو ينشئ قاعدة البيانات ويفعّل وضع WAL.
func NewSQLiteStore(dbPath string) (*SQLiteStore, error) {
	if dbPath == "" {
		dbPath = "crawler_data.db"
	}
	dir := filepath.Dir(dbPath)
	if dir != "" && dir != "." {
		if err := os.MkdirAll(dir, 0o755); err != nil {
			return nil, fmt.Errorf("create db directory: %w", err)
		}
	}

	db, err := sql.Open("sqlite", dbPath)
	if err != nil {
		return nil, fmt.Errorf("open sqlite: %w", err)
	}

	// ضبط اتصال كتابة واحد مع WAL يمنع أخطاء SQLITE_BUSY تحت التزامن العالي
	db.SetMaxOpenConns(1)
	db.SetMaxIdleConns(1)

	pragmas := []string{
		"PRAGMA journal_mode=WAL;",
		"PRAGMA synchronous=NORMAL;",
		"PRAGMA busy_timeout=5000;",
		"PRAGMA temp_store=MEMORY;",
		"PRAGMA cache_size=-16000;", // 16 MB cache
	}
	for _, p := range pragmas {
		if _, err := db.Exec(p); err != nil {
			_ = db.Close()
			return nil, fmt.Errorf("apply pragma %q: %w", p, err)
		}
	}

	schema := `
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
	`
	if _, err := db.Exec(schema); err != nil {
		_ = db.Close()
		return nil, fmt.Errorf("init schema: %w", err)
	}

	return &SQLiteStore{db: db, dbPath: dbPath}, nil
}

// Close يغلق القاعدة بأمان.
func (s *SQLiteStore) Close() error {
	if s == nil || s.db == nil {
		return nil
	}
	return s.db.Close()
}

// GetValidators يسترجع ETag وLast-Modified لرابط محفوظ مسبقاً لتفعيل الطلبات الشرطية.
func (s *SQLiteStore) GetValidators(rawURL string) (CacheValidators, error) {
	var v CacheValidators
	err := s.db.QueryRow(
		`SELECT etag, last_modified FROM pages WHERE url = ?`,
		rawURL,
	).Scan(&v.ETag, &v.LastModified)
	if errors.Is(err, sql.ErrNoRows) {
		return CacheValidators{}, nil
	}
	return v, err
}

// UpsertPage يحفظ أو يحدّث سجل الصفحة.
func (s *SQLiteStore) UpsertPage(rec PageRecord) error {
	if rec.CrawledAt.IsZero() {
		rec.CrawledAt = time.Now().UTC()
	}
	_, err := s.db.Exec(`
		INSERT INTO pages (
			url, host, title, description, clean_text, word_count,
			status_code, etag, last_modified, simhash_hex, ai_json, depth, crawled_at
		) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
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
	`,
		rec.URL, rec.Host, rec.Title, rec.Description, rec.CleanText, rec.WordCount,
		rec.StatusCode, rec.ETag, rec.LastModified, rec.SimHashHex, rec.AIJSON, rec.Depth,
		rec.CrawledAt.UTC().Format(time.RFC3339),
	)
	return err
}

// ListRecentPages يعيد أحدث الصفحات المحفوظة لعرضها في الواجهة الرسومية.
func (s *SQLiteStore) ListRecentPages(limit int) ([]PageRecord, error) {
	if limit <= 0 || limit > 1000 {
		limit = 100
	}
	rows, err := s.db.Query(`
		SELECT id, url, host, title, description, clean_text, word_count,
		       status_code, etag, last_modified, simhash_hex, ai_json, depth, crawled_at
		FROM pages
		ORDER BY id DESC
		LIMIT ?
	`, limit)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	var result []PageRecord
	for rows.Next() {
		var rec PageRecord
		var ts string
		if err := rows.Scan(
			&rec.ID, &rec.URL, &rec.Host, &rec.Title, &rec.Description, &rec.CleanText,
			&rec.WordCount, &rec.StatusCode, &rec.ETag, &rec.LastModified,
			&rec.SimHashHex, &rec.AIJSON, &rec.Depth, &ts,
		); err != nil {
			return nil, err
		}
		if parsed, err := time.Parse(time.RFC3339, ts); err == nil {
			rec.CrawledAt = parsed
		}
		result = append(result, rec)
	}
	return result, rows.Err()
}

// ExportJSON يصدّر جميع الصفحات المحفوظة إلى ملف JSON منسّق.
func (s *SQLiteStore) ExportJSON(outPath string) error {
	pages, err := s.listAllPages()
	if err != nil {
		return err
	}
	f, err := os.Create(outPath)
	if err != nil {
		return err
	}
	defer f.Close()

	enc := json.NewEncoder(f)
	enc.SetIndent("", "  ")
	enc.SetEscapeHTML(false)
	return enc.Encode(pages)
}

// ExportCSV يصدّر ملخص الصفحات إلى ملف CSV متوافق مع Excel وUTF-8 BOM للعربية.
func (s *SQLiteStore) ExportCSV(outPath string) error {
	pages, err := s.listAllPages()
	if err != nil {
		return err
	}
	f, err := os.Create(outPath)
	if err != nil {
		return err
	}
	defer f.Close()

	// UTF-8 BOM لضمان ظهور النص العربي بشكل سليم عند الفتح في Excel
	if _, err := f.Write([]byte{0xEF, 0xBB, 0xBF}); err != nil {
		return err
	}

	w := csv.NewWriter(f)
	defer w.Flush()

	header := []string{"ID", "URL", "Host", "Title", "WordCount", "StatusCode", "Depth", "SimHash", "CrawledAt", "AI_JSON"}
	if err := w.Write(header); err != nil {
		return err
	}
	for _, p := range pages {
		row := []string{
			strconv.FormatInt(p.ID, 10),
			p.URL,
			p.Host,
			p.Title,
			strconv.Itoa(p.WordCount),
			strconv.Itoa(p.StatusCode),
			strconv.Itoa(p.Depth),
			p.SimHashHex,
			p.CrawledAt.UTC().Format(time.RFC3339),
			p.AIJSON,
		}
		if err := w.Write(row); err != nil {
			return err
		}
	}
	return w.Error()
}

func (s *SQLiteStore) listAllPages() ([]PageRecord, error) {
	rows, err := s.db.Query(`
		SELECT id, url, host, title, description, clean_text, word_count,
		       status_code, etag, last_modified, simhash_hex, ai_json, depth, crawled_at
		FROM pages
		ORDER BY id ASC
	`)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	var result []PageRecord
	for rows.Next() {
		var rec PageRecord
		var ts string
		if err := rows.Scan(
			&rec.ID, &rec.URL, &rec.Host, &rec.Title, &rec.Description, &rec.CleanText,
			&rec.WordCount, &rec.StatusCode, &rec.ETag, &rec.LastModified,
			&rec.SimHashHex, &rec.AIJSON, &rec.Depth, &ts,
		); err != nil {
			return nil, err
		}
		if parsed, err := time.Parse(time.RFC3339, ts); err == nil {
			rec.CrawledAt = parsed
		}
		result = append(result, rec)
	}
	return result, rows.Err()
}