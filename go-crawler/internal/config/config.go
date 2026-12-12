package config

import (
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"strings"
)

// AppConfig الإعدادات الدائمة للتطبيق (الزحف القانوني + الذكاء الاصطناعي المحلي + الواجهة).
type AppConfig struct {
	Language       string `json:"language"`
	UserAgent      string `json:"userAgent"`
	SameDomainOnly    bool   `json:"sameDomainOnly"`
	IncludeSubdomains bool   `json:"includeSubdomains"`
	StrictRobots   bool   `json:"strictRobots"`
	EnableSimHash  bool   `json:"enableSimHash"`
	RedactPII      bool   `json:"redactPii"`
	MaxPages       int    `json:"maxPages"`
	MaxDepth       int    `json:"maxDepth"`
	Concurrency    int    `json:"concurrency"`
	DelayMS        int    `json:"delayMs"`
	SimHashMaxDist int    `json:"simhashMaxDist"`
	DBPath         string `json:"dbPath"`

	// إعدادات الذكاء الاصطناعي المحلي (Ollama)
	EnableAI       bool   `json:"enableAi"`
	OllamaEndpoint string `json:"ollamaEndpoint"`
	OllamaModel    string `json:"ollamaModel"`
	AIPromptGoal   string `json:"aiPromptGoal"`
	AIMaxInputChar int    `json:"aiMaxInputChar"`
	AITimeoutSec   int    `json:"aiTimeoutSec"`
}

// Default يعيد الإعدادات القانونية والأمنية الموصى بها افتراضياً.
func Default() AppConfig {
	return AppConfig{
		Language:       "ar",
		UserAgent:      "LegalAICrawlerBot/1.0 (+https://github.com/aLiGeNiUs/legal-ai-crawler-suite)",
		SameDomainOnly:    true,
		IncludeSubdomains: false,
		StrictRobots:   true,
		EnableSimHash:  true,
		RedactPII:      true,
		MaxPages:       100,
		MaxDepth:       2,
		Concurrency:    6,
		DelayMS:        1000,
		SimHashMaxDist: 3,
		DBPath:         "data/crawler_go.db",

		EnableAI:       false,
		OllamaEndpoint: "http://127.0.0.1:11434",
		OllamaModel:    "qwen2.5:3b",
		AIPromptGoal:   "استخراج الملخص، الموضوع الرئيسي، الكلمات المفتاحية، والكيانات المهمة دون بيانات شخصية.",
		AIMaxInputChar: 4500,
		AITimeoutSec:   45,
	}
}

// Sanitize يضبط القيم ضمن الحدود الآمنة والقانونية.
func (c *AppConfig) Sanitize() {
	def := Default()
	if strings.TrimSpace(c.Language) == "" {
		c.Language = def.Language
	}
	if strings.TrimSpace(c.UserAgent) == "" {
		c.UserAgent = def.UserAgent
	}
	if c.MaxPages <= 0 {
		c.MaxPages = def.MaxPages
	}
	if c.MaxPages > 200_000 {
		c.MaxPages = 200_000
	}
	if c.MaxDepth < 0 {
		c.MaxDepth = def.MaxDepth
	}
	if c.MaxDepth > 10 {
		c.MaxDepth = 10
	}
	if c.Concurrency <= 0 {
		c.Concurrency = def.Concurrency
	}
	if c.Concurrency > 128 {
		c.Concurrency = 128
	}
	if c.DelayMS < 200 {
		c.DelayMS = 200
	}
	if c.SimHashMaxDist < 0 || c.SimHashMaxDist > 16 {
		c.SimHashMaxDist = def.SimHashMaxDist
	}
	if strings.TrimSpace(c.DBPath) == "" {
		c.DBPath = def.DBPath
	}
	if strings.TrimSpace(c.OllamaEndpoint) == "" {
		c.OllamaEndpoint = def.OllamaEndpoint
	}
	c.OllamaEndpoint = strings.TrimRight(strings.TrimSpace(c.OllamaEndpoint), "/")
	if strings.TrimSpace(c.OllamaModel) == "" {
		c.OllamaModel = def.OllamaModel
	}
	if c.AIMaxInputChar < 500 || c.AIMaxInputChar > 24000 {
		c.AIMaxInputChar = def.AIMaxInputChar
	}
	if c.AITimeoutSec < 5 || c.AITimeoutSec > 300 {
		c.AITimeoutSec = def.AITimeoutSec
	}
}

// Load يقرأ الإعدادات من القرص أو يعيد القيم الافتراضية إن لم يوجد الملف.
func Load(path string) (AppConfig, error) {
	cfg := Default()
	data, err := os.ReadFile(path)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return cfg, nil
		}
		return cfg, err
	}
	if err := json.Unmarshal(data, &cfg); err != nil {
		return Default(), err
	}
	cfg.Sanitize()
	return cfg, nil
}

// Save يحفظ الإعدادات بصيغة JSON منسّقة.
func Save(path string, cfg AppConfig) error {
	cfg.Sanitize()
	dir := filepath.Dir(path)
	if dir != "" && dir != "." {
		if err := os.MkdirAll(dir, 0o755); err != nil {
			return err
		}
	}
	raw, err := json.MarshalIndent(cfg, "", "  ")
	if err != nil {
		return err
	}
	return os.WriteFile(path, raw, 0o600)
}