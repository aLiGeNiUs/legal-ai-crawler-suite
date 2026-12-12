# Legal AI Crawler Suite — Engineering & Compliance Specification

## 1. Legal & Ethical Compliance Rules
1. **RFC 9309 `robots.txt` Enforcement:** Strict fail-closed parsing with per-host caching (TTL 6h), request coalescing (singleflight), and a 512 KB read cap.
2. **Explicit Bot Identification:** Clear `User-Agent` header identifying the crawler and project repository; no browser spoofing.
3. **Per-Domain Politeness:** Independent `Token Bucket` limiter per domain respecting `Crawl-delay` (never faster than the user's configured floor) plus automatic `Retry-After` and exponential backoff on HTTP `429`/`503`.
4. **Conditional Requests:** Persists `ETag` and `Last-Modified` validators in SQLite WAL to leverage `304 Not Modified` and conserve server bandwidth.
5. **Public Pages Only:** Never bypasses login screens, paywalls, or CAPTCHA challenges.
6. **Privacy & PII Protection:** Automatically redacts emails, phone numbers, Luhn-verified payment card numbers, and IPv4 addresses prior to local AI inference and storage.

## 2. Core Algorithms
- **Frontier Ordering:** Breadth-First Search (`BFS`) + depth-weighted priority queue (`Min-Heap`).
- **URL Deduplication:** Double-hashed `Bloom Filter` ($O(k)$ lookup, ~176 KB RAM per 100k URLs at 0.1% FP).
- **Near-Duplicate Content Filtering:** 64-bit `SimHash` with multilingual/Arabic normalization (diacritics, tatweel, alef/yaa/taa marbuta) and a 4-band Pigeonhole index (Hamming distance $\le 3$).
- **HTML Extraction:** Single-pass streaming tokenizer (`Zero-DOM`) stripping `<script>`, `<style>`, `<nav>`, `<footer>`, `<aside>`, `<svg>`, and `<form>`.
- **Local AI Extraction:** Offline `Ollama` API integration using Grammar-Constrained JSON Schema decoding (`temperature: 0.1`).