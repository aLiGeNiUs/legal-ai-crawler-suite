use std::sync::OnceLock;

use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedInsight {
    pub language: String,
    pub category: String,
    pub summary: String,
    #[serde(default)]
    pub key_facts: Vec<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub entities: Vec<String>,
    #[serde(default)]
    pub relevance_score: f64,
    #[serde(default)]
    pub pii_redacted_hits: usize,
}

/// مخطط JSON Schema القياسي لفرض مخرجات منظمة صارمة عبر Ollama.
pub fn extraction_json_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "language": {
                "type": "string",
                "description": "Detected ISO 639-1 language code of the page (e.g. ar, en, fr)."
            },
            "category": {
                "type": "string",
                "description": "Short topic category of the page."
            },
            "summary": {
                "type": "string",
                "description": "Concise factual summary in 2-3 sentences without personal data."
            },
            "key_facts": {
                "type": "array",
                "items": { "type": "string" }
            },
            "keywords": {
                "type": "array",
                "items": { "type": "string" }
            },
            "entities": {
                "type": "array",
                "description": "Public organizations, products, standards, or places only (no private personal identities).",
                "items": { "type": "string" }
            },
            "relevance_score": {
                "type": "number",
                "minimum": 0,
                "maximum": 1
            }
        },
        "required": [
            "language",
            "category",
            "summary",
            "key_facts",
            "keywords",
            "entities",
            "relevance_score"
        ]
    })
}

fn re_email() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\b[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}\b").unwrap())
}

fn re_ipv4() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b").unwrap()
    })
}

fn re_phone() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?:\+?\d{1,3}[\s\-\.]?)?(?:\(\d{2,4}\)|\d{2,4})[\s\-\.]\d{3,4}[\s\-\.]\d{3,4}\b")
            .unwrap()
    })
}

fn re_card() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(?:\d[ \-]?){13,19}\b").unwrap())
}

fn re_date() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\d{4}[-/\.]\d{2}[-/\.]\d{2}$").unwrap())
}

/// ينقّي النص من البيانات الشخصية الحساسة قبل إرساله للنموذج المحلي أو تخزينه.
pub fn redact_pii(input: &str) -> (String, usize) {
    if input.trim().is_empty() {
        return (input.to_string(), 0);
    }

    let mut hits = 0usize;

    // 1. البريد الإلكتروني
    let out = re_email()
        .replace_all(input, |_: &Captures<'_>| {
            hits += 1;
            "[REDACTED_EMAIL]"
        })
        .into_owned();

    // 2. أرقام البطاقات المصرفية بعد التحقق بخوارزمية Luhn
    let out = re_card()
        .replace_all(&out, |caps: &Captures<'_>| {
            let m = &caps[0];
            let digits = extract_digits(m);
            if (13..=19).contains(&digits.len()) && passes_luhn(&digits) {
                hits += 1;
                "[REDACTED_CARD]".to_string()
            } else {
                m.to_string()
            }
        })
        .into_owned();

    // 3. أرقام الهواتف مع استثناء التواريخ مثل 2026-12-12
    let out = re_phone()
        .replace_all(&out, |caps: &Captures<'_>| {
            let m = &caps[0];
            let trimmed = m.trim();
            if re_date().is_match(trimmed) {
                return m.to_string();
            }
            let digits = extract_digits(trimmed);
            if (8..=15).contains(&digits.len()) {
                hits += 1;
                "[REDACTED_PHONE]".to_string()
            } else {
                m.to_string()
            }
        })
        .into_owned();

    // 4. عناوين IPv4
    let out = re_ipv4()
        .replace_all(&out, |_: &Captures<'_>| {
            hits += 1;
            "[REDACTED_IP]"
        })
        .into_owned();

    (out, hits)
}

fn extract_digits(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

fn passes_luhn(digits: &str) -> bool {
    let mut sum = 0u32;
    let mut alt = false;
    for b in digits.bytes().rev() {
        if !b.is_ascii_digit() {
            return false;
        }
        let mut n = (b - b'0') as u32;
        if alt {
            n *= 2;
            if n > 9 {
                n -= 9;
            }
        }
        sum += n;
        alt = !alt;
    }
    sum % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redact_pii_keeps_dates() {
        let sample = "تواصل معنا عبر admin@example.org أو الهاتف +964 780 123 4567 من الخادم 192.168.10.25 بتاريخ 2026-12-12.";
        let (cleaned, hits) = redact_pii(sample);

        assert_eq!(hits, 3);
        assert!(!cleaned.contains("admin@example.org"));
        assert!(!cleaned.contains("780 123 4567"));
        assert!(!cleaned.contains("192.168.10.25"));
        assert!(cleaned.contains("2026-12-12"));
    }
}
