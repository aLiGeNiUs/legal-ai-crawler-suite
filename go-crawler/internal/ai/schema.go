package ai

import (
	"regexp"
	"strings"
	"unicode"
)

// ExtractedInsight المخطط المهيكل الصارم لمخرجات نموذج الذكاء الاصطناعي لكل صفحة.
type ExtractedInsight struct {
	Language        string   `json:"language"`
	Category        string   `json:"category"`
	Summary         string   `json:"summary"`
	KeyFacts        []string `json:"key_facts"`
	Keywords        []string `json:"keywords"`
	Entities        []string `json:"entities"`
	RelevanceScore  float64  `json:"relevance_score"`
	PIIRedactedHits int      `json:"pii_redacted_hits"`
}

// ExtractionJSONSchema مخطط JSON Schema القياسي الذي يُفرض على Ollama عبر Grammar-Constrained Decoding.
func ExtractionJSONSchema() map[string]any {
	return map[string]any{
		"type": "object",
		"properties": map[string]any{
			"language": map[string]any{
				"type":        "string",
				"description": "Detected ISO 639-1 language code of the page (e.g. ar, en, fr).",
			},
			"category": map[string]any{
				"type":        "string",
				"description": "Short topic category of the page.",
			},
			"summary": map[string]any{
				"type":        "string",
				"description": "Concise factual summary in 2-3 sentences without personal data.",
			},
			"key_facts": map[string]any{
				"type":  "array",
				"items": map[string]any{"type": "string"},
			},
			"keywords": map[string]any{
				"type":  "array",
				"items": map[string]any{"type": "string"},
			},
			"entities": map[string]any{
				"type":        "array",
				"description": "Public organizations, products, standards, or places only (no private personal identities).",
				"items":       map[string]any{"type": "string"},
			},
			"relevance_score": map[string]any{
				"type":    "number",
				"minimum": 0,
				"maximum": 1,
			},
		},
		"required": []string{
			"language",
			"category",
			"summary",
			"key_facts",
			"keywords",
			"entities",
			"relevance_score",
		},
	}
}

var (
	reEmail = regexp.MustCompile(`(?i)\b[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}\b`)
	reIPv4  = regexp.MustCompile(`\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b`)
	rePhone = regexp.MustCompile(`(?:\+?\d{1,3}[\s\-\.]?)?(?:\(\d{2,4}\)|\d{2,4})[\s\-\.]\d{3,4}[\s\-\.]\d{3,4}\b`)
	reCard  = regexp.MustCompile(`\b(?:\d[ \-]?){13,19}\b`)
	reDate  = regexp.MustCompile(`^\d{4}[-/\.]\d{2}[-/\.]\d{2}$`)
)

// RedactPII ينقّي النص من البيانات الشخصية الحساسة قبل تمريره للنموذج أو تخزينه.
func RedactPII(input string) (string, int) {
	if strings.TrimSpace(input) == "" {
		return input, 0
	}

	hits := 0
	out := input

	// 1. حجب عناوين البريد الإلكتروني
	out = reEmail.ReplaceAllStringFunc(out, func(_ string) string {
		hits++
		return "[REDACTED_EMAIL]"
	})

	// 2. حجب أرقام البطاقات المصرفية بعد التحقق الرياضي عبر خوارزمية Luhn
	out = reCard.ReplaceAllStringFunc(out, func(match string) string {
		digits := extractDigits(match)
		if len(digits) >= 13 && len(digits) <= 19 && passesLuhn(digits) {
			hits++
			return "[REDACTED_CARD]"
		}
		return match
	})

	// 3. حجب أرقام الهواتف مع استثناء التواريخ مثل 2026-12-12
	out = rePhone.ReplaceAllStringFunc(out, func(match string) string {
		trimmed := strings.TrimSpace(match)
		if reDate.MatchString(trimmed) {
			return match
		}
		digits := extractDigits(trimmed)
		if len(digits) < 8 || len(digits) > 15 {
			return match
		}
		hits++
		return "[REDACTED_PHONE]"
	})

	// 4. حجب عناوين IPv4
	out = reIPv4.ReplaceAllStringFunc(out, func(_ string) string {
		hits++
		return "[REDACTED_IP]"
	})

	return out, hits
}

func extractDigits(s string) string {
	var b strings.Builder
	for _, r := range s {
		if unicode.IsDigit(r) {
			b.WriteRune(r)
		}
	}
	return b.String()
}

func passesLuhn(digits string) bool {
	sum := 0
	alt := false
	for i := len(digits) - 1; i >= 0; i-- {
		n := int(digits[i] - '0')
		if n < 0 || n > 9 {
			return false
		}
		if alt {
			n *= 2
			if n > 9 {
				n -= 9
			}
		}
		sum += n
		alt = !alt
	}
	return sum%10 == 0
}