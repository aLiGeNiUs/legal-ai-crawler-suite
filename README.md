# Legal AI Crawler Suite (Go & Rust Editions)

A dual-edition, standalone desktop suite for **compliant, high-performance web crawling** with **offline local AI structured extraction (Ollama)**, engineered independently in both **Go (Wails v2)** and **Rust (Tauri v2)**.

## Editions

| Edition | Directory | Stack | Status |
| :--- | :--- | :--- | :--- |
| **Go Edition** | `go-crawler/` | Go + Wails v2 + SQLite WAL + Ollama API | **Released (`go-v1.0.0`)** |
| **Rust Edition** | `rust-crawler/` | Rust + Tauri v2 + Tokio + `lol_html` + SQLite WAL + Ollama API | **Released (`rust-v1.0.0`)** |

## Key Capabilities
- **Strict Legal Compliance (RFC 9309):** Cached `robots.txt` validation with request coalescing, per-domain `Token Bucket` rate limiting, `Retry-After` & exponential backoff (`429`/`503`), and `ETag`/`If-Modified-Since` conditional fetching (`304 Not Modified`).
- **Low-Memory Architecture:** Single-pass streaming HTML cleaning (no DOM tree allocation), double-hashed `Bloom Filter` URL deduplication (~175.5 KB per 100k URLs), and Arabic/multilingual 64-bit `SimHash` near-duplicate filtering with a 4-band Pigeonhole index.
- **Privacy-First Local AI:** Connects exclusively to local **Ollama** models using strict JSON Schema decoding (`temperature: 0.1`) and automatic **PII Redaction** (emails, phones, Luhn-checked payment cards, IPv4).
- **9 Built-in Languages (RTL & LTR):** العربية, English, Français, Español, Русский, Deutsch, Italiano, 中文, हिन्दी.
- **One-Click Exports:** Export stored `SQLite WAL` records directly to formatted `JSON` or Excel-ready `CSV` (UTF-8 BOM).

## Quick Build (Ubuntu 24.04)

### Go Edition
```bash
cd go-crawler
go test -v -race ./internal/...
wails build -tags webkit2_41
WEBKIT_DISABLE_DMABUF_RENDERER=1 ./build/bin/legal-ai-crawler-go

Rust Edition
Bash

cd rust-crawler/src-tauri
cargo test -- --nocapture
cargo tauri build --bundles deb
WEBKIT_DISABLE_DMABUF_RENDERER=1 ./target/release/legal-ai-crawler-rust

Author

المهندس علي عاصف

© 2026 The hackers Ali Al-Kazaly (علي عاصف) – aLi GeNiUs

🔗 https://www.youtube.com/@aLiGeNiUs.TheHackers
