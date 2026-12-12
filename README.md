# Legal AI Crawler Suite (Go & Rust Editions)

A dual-edition, standalone desktop suite for **compliant, high-performance web crawling** with **offline local AI structured extraction (Ollama)**, engineered in both **Go (Wails v2)** and **Rust (Tauri v2)**.

## Editions

| Edition | Directory | Stack | Status |
| :--- | :--- | :--- | :--- |
| **Go Edition** | `go-crawler/` | Go + Wails v2 + SQLite WAL + Ollama API | **Released (`go-v1.0.0`)** |
| **Rust Edition** | `rust-crawler/` | Rust + Tauri v2 + Tokio + `lol_html` + SQLite WAL | Planned (Phase 5) |

## Key Capabilities
- **Strict Legal Compliance (RFC 9309):** Cached `robots.txt` validation, per-domain `Token Bucket` rate limiting, `Retry-After` & exponential backoff (`429`/`503`), and `ETag`/`If-Modified-Since` conditional fetching (`304 Not Modified`).
- **Low-Memory Architecture:** `GOMEMLIMIT=256MB`, single-pass streaming HTML cleaning (no DOM tree allocation), `Bloom Filter` URL deduplication (~176 KB per 100k URLs), and Arabic/multilingual 64-bit `SimHash` near-duplicate filtering.
- **Privacy-First Local AI:** Connects exclusively to local **Ollama** models using strict JSON Schema output and automatic **PII Redaction** (emails, phones, Luhn-checked cards, IPv4).
- **9 Built-in Languages (RTL & LTR):** العربية, English, Français, Español, Русский, Deutsch, Italiano, 中文, हिन्दी.
- **One-Click Exports:** Export stored `SQLite WAL` records directly to formatted `JSON` or Excel-ready `CSV` (UTF-8 BOM).

## Quick Build — Go Edition (Ubuntu 24.04)

```bash
cd go-crawler
go test -v -race ./internal/...
wails build -tags webkit2_41
WEBKIT_DISABLE_DMABUF_RENDERER=1 ./build/bin/legal-ai-crawler-go