package ai

import (
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"
)

func TestRedactPII(t *testing.T) {
	sample := "تواصل معنا عبر admin@example.org أو الهاتف +964 780 123 4567 من الخادم 192.168.10.25 بتاريخ 2026-12-12."
	cleaned, hits := RedactPII(sample)

	if hits != 3 {
		t.Fatalf("expected 3 PII redactions (email, phone, ip), got %d | cleaned=%q", hits, cleaned)
	}
	if strings.Contains(cleaned, "admin@example.org") ||
		strings.Contains(cleaned, "780 123 4567") ||
		strings.Contains(cleaned, "192.168.10.25") {
		t.Fatalf("PII leaked into cleaned text: %q", cleaned)
	}
	if !strings.Contains(cleaned, "2026-12-12") {
		t.Fatalf("valid date 2026-12-12 was wrongly redacted: %q", cleaned)
	}
}

func TestOllamaClientExtractAndListModels(t *testing.T) {
	mockServer := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/api/tags":
			w.Header().Set("Content-Type", "application/json")
			_, _ = w.Write([]byte(`{"models":[{"name":"qwen2.5:3b"},{"name":"phi3:mini"}]}`))
		case "/api/chat":
			var req ollamaChatRequest
			if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
				t.Errorf("decode request: %v", err)
			}
			// التأكد أن البريد الإلكتروني حُجب قبل وصوله للنموذج
			if strings.Contains(req.Messages[1].Content, "secret@corp.io") {
				t.Errorf("PII was sent to Ollama without redaction")
			}
			w.Header().Set("Content-Type", "application/json")
			_, _ = w.Write([]byte(`{
				"message": {
					"content": "{\"language\":\"ar\",\"category\":\"cybersecurity\",\"summary\":\"مقال تقني حول الزواحف القانونية.\",\"key_facts\":[\"يحترم robots.txt\"],\"keywords\":[\"crawler\",\"go\"],\"entities\":[\"RFC 9309\"],\"relevance_score\":0.95}"
				}
			}`))
		default:
			w.WriteHeader(http.StatusNotFound)
		}
	}))
	defer mockServer.Close()

	client := NewOllamaClient(ClientConfig{
		Endpoint:      mockServer.URL,
		Model:         "qwen2.5:3b",
		RedactPII:     true,
		MaxInputChars: 2000,
		Timeout:       5 * time.Second,
	})

	models, err := client.ListModels(context.Background())
	if err != nil || len(models) != 2 {
		t.Fatalf("expected 2 models, got %v (err=%v)", models, err)
	}

	insight, rawJSON, err := client.ExtractStructured(
		context.Background(),
		"https://example.com/guide",
		"دليل الزاحف القانوني",
		"نص نظيف للتجربة مع بريد secret@corp.io يجب حجبه.",
	)
	if err != nil {
		t.Fatalf("extract failed: %v", err)
	}
	if insight.Language != "ar" || insight.PIIRedactedHits != 1 {
		t.Fatalf("unexpected insight: %+v", insight)
	}
	if !strings.Contains(rawJSON, `"category":"cybersecurity"`) {
		t.Fatalf("unexpected canonical JSON: %s", rawJSON)
	}
	t.Logf("Ollama Structured OK => %s", rawJSON)
}