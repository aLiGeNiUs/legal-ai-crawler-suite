package ai

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strings"
	"time"
)

// ClientConfig إعدادات عميل الذكاء الاصطناعي المحلي (Ollama).
type ClientConfig struct {
	Endpoint      string
	Model         string
	Goal          string
	RedactPII     bool
	MaxInputChars int
	Timeout       time.Duration
}

// OllamaClient عميل خفيف ومنخفض الذاكرة للتكامل المحلي مع Ollama API.
type OllamaClient struct {
	cfg        ClientConfig
	httpClient *http.Client
}

// NewOllamaClient ينشئ عميل Ollama محلي بإعدادات آمنة للذاكرة.
func NewOllamaClient(cfg ClientConfig) *OllamaClient {
	if strings.TrimSpace(cfg.Endpoint) == "" {
		cfg.Endpoint = "http://127.0.0.1:11434"
	}
	cfg.Endpoint = strings.TrimRight(strings.TrimSpace(cfg.Endpoint), "/")
	if strings.TrimSpace(cfg.Model) == "" {
		cfg.Model = "qwen2.5:3b"
	}
	if cfg.MaxInputChars <= 0 {
		cfg.MaxInputChars = 4500
	}
	if cfg.Timeout <= 0 {
		cfg.Timeout = 45 * time.Second
	}

	return &OllamaClient{
		cfg: cfg,
		httpClient: &http.Client{
			Timeout: cfg.Timeout,
		},
	}
}

type tagsResponse struct {
	Models []struct {
		Name string `json:"name"`
	} `json:"models"`
}

// ListModels يعيد قائمة الموديلات المتوفرة محلياً في Ollama لعرضها في الواجهة الرسومية.
func (c *OllamaClient) ListModels(ctx context.Context) ([]string, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.cfg.Endpoint+"/api/tags", nil)
	if err != nil {
		return nil, err
	}

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("connect to ollama at %s: %w", c.cfg.Endpoint, err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("ollama /api/tags returned HTTP %d", resp.StatusCode)
	}

	var parsed tagsResponse
	if err := json.NewDecoder(io.LimitReader(resp.Body, 2*1024*1024)).Decode(&parsed); err != nil {
		return nil, fmt.Errorf("decode /api/tags: %w", err)
	}

	models := make([]string, 0, len(parsed.Models))
	for _, m := range parsed.Models {
		if m.Name != "" {
			models = append(models, m.Name)
		}
	}
	return models, nil
}

type ollamaChatMessage struct {
	Role    string `json:"role"`
	Content string `json:"content"`
}

type ollamaChatRequest struct {
	Model    string              `json:"model"`
	Messages []ollamaChatMessage `json:"messages"`
	Stream   bool                `json:"stream"`
	Format   any                 `json:"format"`
	Options  map[string]any      `json:"options"`
}

type ollamaChatResponse struct {
	Message struct {
		Content string `json:"content"`
	} `json:"message"`
	Error string `json:"error,omitempty"`
}

// ExtractStructured يستخرج حقلاً مهيكلاً صارماً بصيغة JSON من نص الصفحة المنظّف.
func (c *OllamaClient) ExtractStructured(ctx context.Context, pageURL, title, cleanText string) (ExtractedInsight, string, error) {
	preparedText := cleanText
	redactedHits := 0
	if c.cfg.RedactPII {
		preparedText, redactedHits = RedactPII(preparedText)
	}
	preparedText = truncateRunes(preparedText, c.cfg.MaxInputChars)

	goal := strings.TrimSpace(c.cfg.Goal)
	if goal == "" {
		goal = "Extract an objective summary, topic category, key facts, keywords, and public entities."
	}

	systemPrompt := "You are a strict structured-data extraction engine for a compliant web crawler. " +
		"Return ONLY valid JSON matching the requested schema. " +
		"Never invent facts not present in the provided text. Never output personal private data (PII)."

	userPrompt := fmt.Sprintf(
		"Extraction goal: %s\nURL: %s\nTitle: %s\n\nClean Page Content:\n%s",
		goal,
		pageURL,
		title,
		preparedText,
	)

	payload := ollamaChatRequest{
		Model:  c.cfg.Model,
		Stream: false,
		Format: ExtractionJSONSchema(),
		Messages: []ollamaChatMessage{
			{Role: "system", Content: systemPrompt},
			{Role: "user", Content: userPrompt},
		},
		Options: map[string]any{
			"temperature": 0.1,
			"num_ctx":     4096,
			"num_predict": 512,
		},
	}

	bodyBytes, err := json.Marshal(payload)
	if err != nil {
		return ExtractedInsight{}, "", err
	}

	req, err := http.NewRequestWithContext(ctx, http.MethodPost, c.cfg.Endpoint+"/api/chat", bytes.NewReader(bodyBytes))
	if err != nil {
		return ExtractedInsight{}, "", err
	}
	req.Header.Set("Content-Type", "application/json")

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return ExtractedInsight{}, "", fmt.Errorf("ollama request failed: %w", err)
	}
	defer resp.Body.Close()

	rawResp, err := io.ReadAll(io.LimitReader(resp.Body, 2*1024*1024))
	if err != nil {
		return ExtractedInsight{}, "", fmt.Errorf("read ollama response: %w", err)
	}

	if resp.StatusCode != http.StatusOK {
		return ExtractedInsight{}, "", fmt.Errorf("ollama HTTP %d: %s", resp.StatusCode, strings.TrimSpace(string(rawResp)))
	}

	var chatResp ollamaChatResponse
	if err := json.Unmarshal(rawResp, &chatResp); err != nil {
		return ExtractedInsight{}, "", fmt.Errorf("decode ollama envelope: %w", err)
	}
	if chatResp.Error != "" {
		return ExtractedInsight{}, "", fmt.Errorf("ollama error: %s", chatResp.Error)
	}

	cleanedJSON := stripMarkdownCodeFence(chatResp.Message.Content)

	var insight ExtractedInsight
	if err := json.Unmarshal([]byte(cleanedJSON), &insight); err != nil {
		return ExtractedInsight{}, "", fmt.Errorf("invalid structured JSON from model: %w", err)
	}

	// ضبط الحدود وضمان حفظ عدد تنقيات الخصوصية
	if insight.RelevanceScore < 0 {
		insight.RelevanceScore = 0
	}
	if insight.RelevanceScore > 1 {
		insight.RelevanceScore = 1
	}
	if insight.KeyFacts == nil {
		insight.KeyFacts = []string{}
	}
	if insight.Keywords == nil {
		insight.Keywords = []string{}
	}
	if insight.Entities == nil {
		insight.Entities = []string{}
	}
	insight.PIIRedactedHits = redactedHits

	canonicalBytes, err := json.Marshal(insight)
	if err != nil {
		return insight, "", err
	}
	return insight, string(canonicalBytes), nil
}

// AsHook يغلّف العميل كدالة AIProcessorHook جاهزة للتمرير المباشر إلى engine.NewCoordinator.
func (c *OllamaClient) AsHook() func(ctx context.Context, pageURL, title, cleanText string) (string, error) {
	return func(ctx context.Context, pageURL, title, cleanText string) (string, error) {
		_, canonicalJSON, err := c.ExtractStructured(ctx, pageURL, title, cleanText)
		return canonicalJSON, err
	}
}

func truncateRunes(s string, maxChars int) string {
	runes := []rune(s)
	if len(runes) <= maxChars {
		return s
	}
	return string(runes[:maxChars])
}

func stripMarkdownCodeFence(s string) string {
	trimmed := strings.TrimSpace(s)
	if strings.HasPrefix(trimmed, "```") {
		if idx := strings.IndexByte(trimmed, '\n'); idx != -1 {
			trimmed = trimmed[idx+1:]
		}
		trimmed = strings.TrimSuffix(strings.TrimSpace(trimmed), "```")
	}
	return strings.TrimSpace(trimmed)
}