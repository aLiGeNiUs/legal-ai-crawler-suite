package main

import (
	"context"
	"fmt"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"time"

	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/ai"
	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/config"
	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/engine"
	"github.com/aLiGeNiUs/legal-ai-crawler-suite/go-crawler/internal/storage"
	wailsrt "github.com/wailsapp/wails/v2/pkg/runtime"
)

const defaultConfigFile = "data/config_go.json"

// AppStatus معلومات بيئة التشغيل للعرض في الشريط العلوي.
type AppStatus struct {
	Edition    string `json:"edition"`
	GoVersion  string `json:"goVersion"`
	OS         string `json:"os"`
	Arch       string `json:"arch"`
	NumCPU     int    `json:"numCPU"`
	MemLimitMB int    `json:"memLimitMB"`
}

// App الجسر الرئيسي الكامل بين الواجهة الرسومية ومحرك الزحف القانوني في Go.
type App struct {
	ctx        context.Context
	mu         sync.Mutex
	configPath string
	cfg        config.AppConfig
	store      *storage.SQLiteStore
	storePath  string
	coord      *engine.Coordinator
}

// NewApp ينشئ نسخة التطبيق مع الإعدادات الافتراضية الآمنة.
func NewApp() *App {
	return &App{
		configPath: defaultConfigFile,
		cfg:        config.Default(),
	}
}

func (a *App) startup(ctx context.Context) {
	a.ctx = ctx

	a.mu.Lock()
	defer a.mu.Unlock()

	if loaded, err := config.Load(a.configPath); err == nil {
		a.cfg = loaded
	}
	_, _ = a.ensureStoreLocked(a.cfg.DBPath)
}

func (a *App) shutdown(ctx context.Context) {
	a.mu.Lock()
	coord := a.coord
	a.mu.Unlock()

	if coord != nil {
		coord.Stop()
	}

	a.mu.Lock()
	defer a.mu.Unlock()
	if a.store != nil {
		_ = a.store.Close()
		a.store = nil
	}
}

func (a *App) ensureStoreLocked(dbPath string) (*storage.SQLiteStore, error) {
	cleanPath := strings.TrimSpace(dbPath)
	if cleanPath == "" {
		cleanPath = config.Default().DBPath
	}
	if a.store != nil && a.storePath == cleanPath {
		return a.store, nil
	}
	if a.store != nil {
		_ = a.store.Close()
		a.store = nil
	}
	st, err := storage.NewSQLiteStore(cleanPath)
	if err != nil {
		return nil, err
	}
	a.store = st
	a.storePath = cleanPath
	return st, nil
}

// GetAppStatus تعيد بيانات النظام الحية للواجهة الرسومية.
func (a *App) GetAppStatus() AppStatus {
	return AppStatus{
		Edition:    "Go Edition (Wails v2)",
		GoVersion:  runtime.Version(),
		OS:         runtime.GOOS,
		Arch:       runtime.GOARCH,
		NumCPU:     runtime.NumCPU(),
		MemLimitMB: 256,
	}
}

// GetConfig تعيد الإعدادات الحالية المحفوظة.
func (a *App) GetConfig() config.AppConfig {
	a.mu.Lock()
	defer a.mu.Unlock()
	return a.cfg
}

// SaveConfig تحفظ إعدادات المستخدم على القرص وتحدّث مسار القاعدة إذا تغيّر.
func (a *App) SaveConfig(cfg config.AppConfig) error {
	cfg.Sanitize()

	a.mu.Lock()
	defer a.mu.Unlock()

	if a.coord != nil && a.coord.Stats().Running {
		return fmt.Errorf("cannot change configuration while crawler is running")
	}
	if err := config.Save(a.configPath, cfg); err != nil {
		return err
	}
	a.cfg = cfg
	_, err := a.ensureStoreLocked(cfg.DBPath)
	return err
}

// StartCrawl يبدأ جلسة زحف قانوني جديدة ويبث الإحصاءات الحية للواجهة.
func (a *App) StartCrawl(seedText string, cfg config.AppConfig) error {
	cfg.Sanitize()

	var seeds []string
	for _, line := range strings.Split(seedText, "\n") {
		trimmed := strings.TrimSpace(line)
		if trimmed != "" {
			seeds = append(seeds, trimmed)
		}
	}
	if len(seeds) == 0 {
		return fmt.Errorf("please enter at least one valid seed URL")
	}

	a.mu.Lock()
	if a.coord != nil && a.coord.Stats().Running {
		a.mu.Unlock()
		return fmt.Errorf("crawler is already running")
	}

	_ = config.Save(a.configPath, cfg)
	a.cfg = cfg

	store, err := a.ensureStoreLocked(cfg.DBPath)
	if err != nil {
		a.mu.Unlock()
		return fmt.Errorf("open sqlite wal: %w", err)
	}

	var aiHook engine.AIProcessorHook
	if cfg.EnableAI {
		client := ai.NewOllamaClient(ai.ClientConfig{
			Endpoint:      cfg.OllamaEndpoint,
			Model:         cfg.OllamaModel,
			Goal:          cfg.AIPromptGoal,
			RedactPII:     cfg.RedactPII,
			MaxInputChars: cfg.AIMaxInputChar,
			Timeout:       time.Duration(cfg.AITimeoutSec) * time.Second,
		})
		aiHook = client.AsHook()
	}

	crawlCfg := engine.CrawlConfig{
		SeedURLs:       seeds,
		UserAgent:      cfg.UserAgent,
		SameDomainOnly:    cfg.SameDomainOnly,
		IncludeSubdomains: cfg.IncludeSubdomains,
		StrictRobots:   cfg.StrictRobots,
		EnableSimHash:  cfg.EnableSimHash,
		MaxPages:       cfg.MaxPages,
		MaxDepth:       cfg.MaxDepth,
		Concurrency:    cfg.Concurrency,
		DelayMS:        cfg.DelayMS,
		SimHashMaxDist: cfg.SimHashMaxDist,
		DBPath:         cfg.DBPath,
	}

	coord, err := engine.NewCoordinator(crawlCfg, store, aiHook, func(st engine.CrawlStats) {
		if a.ctx != nil {
			wailsrt.EventsEmit(a.ctx, "crawler:stats", st)
		}
	})
	if err != nil {
		a.mu.Unlock()
		return err
	}

	a.coord = coord
	a.mu.Unlock()

	return coord.Start(a.ctx)
}

// StopCrawl يوقف الزاحف بشكل آمن دون فقدان أي بيانات محفوظة.
func (a *App) StopCrawl() error {
	a.mu.Lock()
	coord := a.coord
	a.mu.Unlock()

	if coord == nil {
		return nil
	}
	coord.Stop()
	return nil
}

// GetStats تعيد أحدث لقطة من مؤشرات المحرك.
func (a *App) GetStats() engine.CrawlStats {
	a.mu.Lock()
	coord := a.coord
	a.mu.Unlock()

	if coord == nil {
		return engine.CrawlStats{}
	}
	return coord.Stats()
}

// ListOllamaModels تفحص خادم Ollama المحلي وتعيد النماذج المثبّتة.
func (a *App) ListOllamaModels(endpoint string) ([]string, error) {
	client := ai.NewOllamaClient(ai.ClientConfig{
		Endpoint: endpoint,
		Timeout:  8 * time.Second,
	})
	ctx, cancel := context.WithTimeout(a.ctx, 8*time.Second)
	defer cancel()
	return client.ListModels(ctx)
}

// ListRecentPages تعيد أحدث الصفحات المخزّنة في قاعدة SQLite WAL.
func (a *App) ListRecentPages(limit int) ([]storage.PageRecord, error) {
	a.mu.Lock()
	store, err := a.ensureStoreLocked(a.cfg.DBPath)
	a.mu.Unlock()
	if err != nil {
		return nil, err
	}
	return store.ListRecentPages(limit)
}

// ExportJSON تفتح نافذة حفظ النظام الأصلية وتصدّر جميع الصفحات بصيغة JSON.
func (a *App) ExportJSON() (string, error) {
	a.mu.Lock()
	store, err := a.ensureStoreLocked(a.cfg.DBPath)
	a.mu.Unlock()
	if err != nil {
		return "", err
	}

	defaultName := fmt.Sprintf("crawl_export_%s.json", time.Now().Format("20060102_150405"))
	outPath, err := wailsrt.SaveFileDialog(a.ctx, wailsrt.SaveDialogOptions{
		Title:           "Export Crawled Data (JSON)",
		DefaultFilename: defaultName,
		Filters: []wailsrt.FileFilter{
			{DisplayName: "JSON Files (*.json)", Pattern: "*.json"},
		},
	})
	if err != nil {
		return "", err
	}
	if strings.TrimSpace(outPath) == "" {
		return "", nil
	}
	if filepath.Ext(outPath) == "" {
		outPath += ".json"
	}
	if err := store.ExportJSON(outPath); err != nil {
		return "", err
	}
	return outPath, nil
}

// ExportCSV تفتح نافذة حفظ النظام الأصلية وتصدّر جميع الصفحات بصيغة CSV متوافقة مع Excel.
func (a *App) ExportCSV() (string, error) {
	a.mu.Lock()
	store, err := a.ensureStoreLocked(a.cfg.DBPath)
	a.mu.Unlock()
	if err != nil {
		return "", err
	}

	defaultName := fmt.Sprintf("crawl_export_%s.csv", time.Now().Format("20060102_150405"))
	outPath, err := wailsrt.SaveFileDialog(a.ctx, wailsrt.SaveDialogOptions{
		Title:           "Export Crawled Data (CSV)",
		DefaultFilename: defaultName,
		Filters: []wailsrt.FileFilter{
			{DisplayName: "CSV Files (*.csv)", Pattern: "*.csv"},
		},
	})
	if err != nil {
		return "", err
	}
	if strings.TrimSpace(outPath) == "" {
		return "", nil
	}
	if filepath.Ext(outPath) == "" {
		outPath += ".csv"
	}
	if err := store.ExportCSV(outPath); err != nil {
		return "", err
	}
	return outPath, nil
}