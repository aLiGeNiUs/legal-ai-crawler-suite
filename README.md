<div align="center">

# 🕷️ Legal AI Crawler Suite (Go & Rust Editions — v1.0.1)
### المنصة المستقلة متعددة اللغات للزحف الشبكي القانوني فائق الأداء والاستخراج بالذكاء الاصطناعي المحلي (Ollama)
### Dual-Edition Multi-Language Compliant Web Crawler & Local AI (Ollama) Structured Extraction Suite

[![Developer](https://img.shields.io/badge/Developer-Eng.%20Ali%20Al--Kazaly%20(%D8%B9%D9%84%D9%8A%20%D8%B9%D8%A7%D8%B5%D9%81)-0F141F?style=for-the-badge&logo=hackthebox&logoColor=F5C542)](https://www.youtube.com/@aLiGeNiUs.TheHackers)
[![Rust Edition](https://img.shields.io/badge/Rust%20Edition-Tauri%20v2%20%7C%20Tokio%20%7C%20lol__html-EA580C?style=for-the-badge&logo=rust&logoColor=white)](#rust-build-ar)
[![Go Edition](https://img.shields.io/badge/Go%20Edition-Wails%20v2%20%7C%20Zero--DOM%20%7C%20WAL-00ADD8?style=for-the-badge&logo=go&logoColor=white)](#go-build-ar)
[![Languages](https://img.shields.io/badge/UI%20Languages-9%20Languages%20(AR%7CEN%7CFR%7CES%7CRU%7CDE%7CIT%7CZH%7CHI)-7C3AED?style=for-the-badge)](#multilang-overview)
[![Compliance](https://img.shields.io/badge/Compliance-RFC%209309%20%7C%20PII%20Redaction-10B981?style=for-the-badge&logo=shield&logoColor=white)](#architecture-ar)
[![Platforms](https://img.shields.io/badge/Platforms-Linux%20(.deb)%20%7C%20Windows%20(.exe)-0284C7?style=for-the-badge)](https://github.com/aLiGeNiUs/legal-ai-crawler-suite/releases)
[![AI Engine](https://img.shields.io/badge/AI%20Engine-Ollama%20Local%20LLM-10B981?style=for-the-badge&logo=ollama&logoColor=white)](https://ollama.com/)
[![License](https://img.shields.io/badge/License-MIT-F5C542?style=for-the-badge&logoColor=black)](LICENSE)

<br>

**📌 الانتقال السريع للدليل الكامل | Quick Documentation Jump:**
<br>
**[🇮🇶 الدليل الشامل باللغة العربية](#arabic-docs)** &nbsp;|&nbsp; **[🇬🇧 Full Documentation in English](#english-docs)**

<br>

<table>
  <tr>
    <td align="center">
      <img src="assets/screenshot-rust.png" alt="Legal AI Crawler Studio — Rust Edition" width="430" style="border-radius: 10px; border: 1px solid #1E293B;" /><br/>
      <sub><b>Rust Edition (Tauri v2 + Tokio + lol_html)</b></sub>
    </td>
    <td align="center">
      <img src="assets/screenshot-go.png" alt="Legal AI Crawler Studio — Go Edition" width="430" style="border-radius: 10px; border: 1px solid #1E293B;" /><br/>
      <sub><b>Go Edition (Wails v2 + Streaming Parser)</b></sub>
    </td>
  </tr>
</table>

</div>

---

<a id="multilang-overview"></a>
## 🌐 نبذة موجزة باللغات التسع المدعومة داخل الأداة | 9-Language Quick Overview

تتوفر المنصة في **تطبيقَي سطح مكتب مستقلَّين تماماً** (نسخة **Rust / Tauri v2** فائقة الخفة ونسخة **Go / Wails v2**)، مع **محوّل لغة فوري مدمج في الشريط العلوي** يدعم **9 لغات عالمية** وتبديل تلقائي للاتجاه (`RTL` / `LTR`) وتخزين موحّد في `SQLite WAL` واستخراج مهيكل عبر **Ollama** محلياً بخصوصية 100%:

* **🇮🇶 العربية (Arabic):** حزمة مفتوحة المصدر (بنسختين مستقلتين بلغة Rust/Tauri v2 ولغة Go/Wails v2) للزحف الشبكي القانوني الملتزم بمعيار `RFC 9309` مع تنظيف HTML تدفقي بلا شجرة DOM، ومنع تكرار الروابط والمحتوى عبر `Bloom Filter` و`SimHash` (مع تطبيع العربية)، وتنقية البيانات الشخصية (`PII`)، والاستخراج المهيكل عبر `Ollama` المحلي والتصدير إلى `JSON` و`CSV`.
* **🇬🇧 English:** Open-source dual-edition desktop suite (**Rust/Tauri v2** and **Go/Wails v2**) for strictly compliant **RFC 9309** web crawling, zero-DOM streaming HTML extraction, `Bloom Filter` & 64-bit `SimHash` deduplication, automatic **PII redaction**, offline structured JSON extraction via local **Ollama** models, and `SQLite WAL` persistence with `JSON`/`CSV` export.
* **🇫🇷 Français:** Suite open-source double édition (**Rust/Tauri v2** et **Go/Wails v2**) pour l'exploration web conforme à la norme `RFC 9309`, le nettoyage HTML en flux sans arbre DOM, la déduplication (`Bloom Filter` & `SimHash`), l'anonymisation automatique des données personnelles (`PII`) et l'extraction structurée hors ligne avec **Ollama**.
* **🇪🇸 Español:** Suite de escritorio de código abierto en doble edición (**Rust/Tauri v2** y **Go/Wails v2**) para rastreo web legal bajo `RFC 9309`, limpieza HTML en flujo sin DOM, deduplicación con `Bloom Filter` y `SimHash`, ocultación automática de `PII` y extracción estructurada local con **Ollama**.
* **🇷🇺 Русский:** Открытый настольный комплекс в двух независимых редакциях (**Rust/Tauri v2** и **Go/Wails v2**) для легального веб-краулинга по стандарту `RFC 9309`, потоковой очистки HTML без DOM, дедупликации (`Bloom Filter` и `SimHash`), автоматической маскировки `PII` и локального ИИ-извлечения через **Ollama**.
* **🇩🇪 Deutsch:** Open-Source-Desktop-Suite in zwei eigenständigen Editionen (**Rust/Tauri v2** und **Go/Wails v2**) für `RFC 9309`-konformes Web-Crawling, Zero-DOM-HTML-Streaming, `Bloom-Filter`- und `SimHash`-Deduplizierung, automatische `PII`-Schwärzung sowie lokale **Ollama**-Datenextraktion.
* **🇮🇹 Italiano:** Suite desktop open-source in doppia edizione (**Rust/Tauri v2** e **Go/Wails v2**) per web crawling conforme a `RFC 9309`, pulizia HTML in streaming senza DOM, deduplicazione (`Bloom Filter` e `SimHash`), oscuramento automatico `PII` ed estrazione strutturata locale tramite **Ollama**.
* **🇨🇳 中文 (简体):** 开源双版本桌面合规网络爬虫套件（独立提供 **Rust/Tauri v2** 与 **Go/Wails v2** 版本），严格遵循 `RFC 9309` 协议，支持零 DOM 流式 HTML 清洗、`Bloom Filter` 与 `SimHash` 去重、自动隐私脱敏（`PII`）以及基于本地 **Ollama** 的离线结构化数据提取与导出。
* **🇮🇳 हिन्दी (Hindi):** ओपन-सोर्स डुअल-एडिशन डेस्कटॉप सूट (**Rust/Tauri v2** और **Go/Wails v2**), जो `RFC 9309` अनुपालन, ज़ीरो-DOM स्ट्रीमिंग HTML सफाई, `Bloom Filter` व `SimHash` डिडुप्लीकेशन, स्वचालित `PII` सुरक्षा और स्थानीय **Ollama** AI द्वारा ऑफ़लाइन JSON निष्कर्षण प्रदान करता है।

---

<a id="arabic-docs"></a>
# 🇮🇶 الدليل الشامل باللغة العربية

**Legal AI Crawler Suite** هي منصة سطح مكتب مفتوحة المصدر متعددة اللغات (**9 لغات**) مصممة للباحثين، ومهندسي البيانات، ومختصي الأمن السيبراني، لبناء مجموعات بيانات معرفية نظيفة من الصفحات العامة **بامتثال قانوني وأخلاقي صارم**، مع استهلاك منخفض جداً للذاكرة وقدرة كاملة على استخراج معلومات مهيكلة بصيغة `JSON` عبر نماذج الذكاء الاصطناعي المحلية (**Ollama**) دون إرسال أي بيانات إلى خوادم سحابية.

تُبنى المنصة وتُصدر في **نسختين مستقلتين تماماً** بنفس الخوارزميات والواجهة والمواصفات لإتاحة المقارنة والاختيار الحر:
* **نسخة Rust (`rust-v1.0.1`):** مبنية بـ **Tauri v2 + Tokio + `reqwest` (rustls) + `lol_html` + `SQLite WAL`** بدون جامع قمامة (`Zero-GC`) وبحجم مثبّت لا يتجاوز **2.84 MB** على Windows و**4.17 MB** (`.deb`) على Linux.
* **نسخة Go (`go-v1.0.1`):** مبنية بـ **Wails v2 + `GOMEMLIMIT=256MB` + Streaming Tokenizer + `SQLite WAL`** وبسرعة بناء عالية واستقرار فائق.

### 📑 فهرس المحتويات (العربية)
1. [مقارنة النسختين والمميزات التقنية](#features-ar)
2. [المعمارية الهندسية والخوارزميات والامتثال القانوني](#architecture-ar)
3. [هيكل ملفات المشروع](#structure-ar)
4. [التنصيب والتشغيل السريع عبر الإصدارات الجاهزة (Linux و Windows)](#binaries-ar)
5. [البناء والتشغيل من المصدر (نسخة Rust ونسخة Go)](#source-build-ar)
6. [تجهيز وربط الذكاء الاصطناعي المحلي (Ollama)](#ollama-ar)
7. [دليل العمل التفصيلي خطوة بخطوة داخل التطبيق](#workflow-ar)
8. [حل المشكلات الشائعة (Troubleshooting)](#troubleshooting-ar)
9. [الضوابط القانونية والأخلاقية والرخصة](#license-ar)

---

<a id="features-ar"></a>
## ✨ مقارنة النسختين والمميزات التقنية

### مقارنة حزم الإصدار الرسمي (`v1.0.1`)

| المعيار | 🦀 نسخة Rust (`rust-v1.0.1`) | 🐹 نسخة Go (`go-v1.0.1`) |
| :--- | :--- | :--- |
| **إطار الواجهة الرسومية** | **Tauri v2** (WebKitGTK 4.1 / WebView2) | **Wails v2** (WebKitGTK 4.1 / WebView2) |
| **محرك التزامن والشبكة** | `Tokio` + `reqwest` (`rustls-tls`, `gzip`/`brotli`) | Goroutines + `net/http` (`http.Transport`) |
| **تنظيف HTML التدفقي** | **`lol_html`** (تمريرة واحدة دون شجرة DOM) | Streaming HTML Tokenizer (دون شجرة DOM) |
| **إدارة الذاكرة** | **RAII حتمية (`Zero-GC`)** | `GOMEMLIMIT=256MB` + جامع قمامة مضبوط |
| **قاعدة البيانات** | `rusqlite` (`SQLite WAL` مدمج) | `modernc.org/sqlite` (`SQLite WAL` نقي) |
| **حجم التنفيذي (Linux)** | **8.83 MB** (+ حزمة `.deb` بحجم **4.17 MB**) | **13.9 MB** |
| **حجم التنفيذي (Windows)** | **7.19 MB** (+ مثبّت `setup.exe` بحجم **2.84 MB**) | **14.9 MB** |
| **ذاكرة `Bloom Filter`** | **175.51 KB** لكل 100,000 رابط (`0.1% FP`) | **175.51 KB** لكل 100,000 رابط (`0.1% FP`) |
| **ملف الإعدادات والقاعدة** | `data/config_rust.json` و`data/crawler_rust.db` | `data/config_go.json` و`data/crawler_go.db` |

### أبرز القدرات المشتركة في التطبيقين
* **⚖️ امتثال قانوني صارم (RFC 9309):** فحص تلقائي لـ `/robots.txt` مع كاش ذكي (6 ساعات)، وتوحيد الطلبات المتزامنة لنفس النطاق (`Singleflight`)، ووضع حذر (`Fail-Closed`) يوقف الزحف عند أخطاء `429` و`5xx`.
* **⏱️ تنظيم معدل الطلبات وتوفير الباندويث:** محدّد وتيرة `Token Bucket` مستقل لكل نطاق يحترم `Crawl-delay` وترويسة `Retry-After` والتراجع الأسي، مع إرسال `If-None-Match` (`ETag`) و`If-Modified-Since` للاستفادة من استجابات `304 Not Modified`.
* **🧠 منع التكرار الثنائي الذكي (URL + Content):** فلتر `Bloom Filter` بتجزئة `SHA-256` مزدوجة للروابط، وخوارزمية **SimHash 64-bit** مع تطبيع لغوي متقدّم للعربية (حذف التشكيل والتطويل وتوحيد الهمزات والياء والتاء المربوطة) وفهرس `4-Band Pigeonhole` لاكتشاف الصفحات شبه المكررة بمسافة هامينغ $\le 3$.
* **🛡️ تنقية البيانات الشخصية (PII Redaction) + Ollama المحلي:** حجب تلقائي لرسائل البريد الإلكتروني، وأرقام الهواتف (مع استثناء التواريخ)، وأرقام البطاقات المصرفية بعد التحقق بخوارزمية **Luhn**، وعناوين **IPv4**، قبل إرسال النص النظيف إلى **Ollama** لاستخراج حقول `JSON` صارمة (`temperature: 0.1`).
* **🌐 9 لغات مدمجة + تصدير فوري:** تبديل فوري بين 9 لغات مع دعم كامل لـ `RTL` و`LTR`، وجدول نتائج حي معقّم ضد XSS، وتصدير بنقرة واحدة إلى **`JSON`** أو **`CSV`** (بترميز `UTF-8 BOM` المتوافق مع Excel للعربية).

---

<a id="architecture-ar"></a>
## 🏗️ المعمارية الهندسية ومسار معالجة كل صفحة

تمرّ كل صفحة داخل المحرك بتسع مراحل متتالية ومنضبطة لضمان القانونية والكفاءة:

```text
[1] Seed URLs ─▶ [2] BFS Priority Frontier ─▶ [3] Bloom Filter (O(k) URL Dedup)
                                                       │
[6] Streaming HTML Cleaner ◀─ [5] Conditional Fetch ◀─ [4] robots.txt (RFC 9309) + Token Bucket
    (Zero-DOM / lol_html)       (ETag / 304 / 2MB Cap)     (Singleflight + Retry-After Backoff)
             │
             ▼
[7] 64-bit SimHash Dedup ─▶ [8] PII Redaction (Luhn/Regex) ─▶ [9] Local Ollama JSON Schema ─▶ SQLite WAL
```

1. **طابور الأولوية (`Frontier`):** ينفّذ البحث بالعرض أولاً (**BFS**) حسب العمق ثم الوزن ثم ترتيب الوصول لضمان تغطية متوازنة ومنع الغرق في مسار واحد.
2. **فحص `robots.txt`:** يقرأ حتى سقف **512 KB** وفق المعيار القياسي `RFC 9309`، وتفوز أطول قاعدة مطابقة (مع أولوية `Allow` عند التساوي ودعم الرمزين `*` و`$`).
3. **محدّد الوتيرة (`Rate Limiter`):** يضمن عدم تجاوز سرعة الطلبات لأي نطاق، ولا يسمح بتقليص التأخير إلى أقل من الحد الأدنى المحدد من المستخدم حتى لو طلب الموقع تأخيراً أقل.
4. **الجلب المشروط (`Conditional Fetcher`):** يقرأ `ETag` و`Last-Modified` من `SQLite WAL` لتجنّب إعادة تنزيل الصفحات غير المتغيرة (`304 Not Modified`) ويفرض سقفاً أقصى **2 MB** لحجم الصفحة لحماية الذاكرة.
5. **التنظيف التدفقي (`Streaming Cleaner`):** يحذف وسوم الضوضاء (`<script>`, `<style>`, `<nav>`, `<footer>`, `<aside>`, `<svg>`, `<form>`, `<iframe>`) وروابطها في تمريرة واحدة دون بناء شجرة DOM، ويستخرج العنوان والوصف والنص النظيف والروابط الصالحة فقط.
6. **الاستخراج المهيكل عبر الذكاء الاصطناعي المحلي:** يفرض مخطط `JSON Schema` صارماً ينتج: `language`, `category`, `summary`, `key_facts`, `keywords`, `entities`, `relevance_score`, `pii_redacted_hits`.

---

<a id="structure-ar"></a>
## 📁 هيكل ملفات المشروع

```text
legal-ai-crawler-suite/
├── .github/
│   └── workflows/
│       ├── release-go.yml              # اختبارات (-race) وبناء وإصدار Go (Linux + Windows) تلقائياً
│       └── release-rust.yml            # اختبارات cargo وبناء وإصدار Rust (Linux .deb + Windows NSIS) تلقائياً
├── shared/
│   ├── locales/                        # ملفات الترجمة الموحدة للغات التسع (ar, en, fr, es, ru, de, it, zh, hi)
│   └── docs/
│       └── LEGAL_CRAWLER_SPEC.md       # وثيقة المواصفات الهندسية ومعايير الامتثال القانوني
├── assets/                             # لقطات شاشة الواجهة الرسومية للتوثيق
├── rust-crawler/                       # التطبيق المستقل الأول: Rust + Tauri v2
│   ├── frontend/                       # واجهة HTML/CSS/JS + 9 لغات + شريط التوقيع السفلي
│   └── src-tauri/
│       ├── Cargo.toml                  # الاعتماديات وضبط الإنتاج (LTO + strip + opt-level="s")
│       ├── tauri.conf.json             # إعدادات نافذة Tauri v2 والحزم
│       ├── capabilities/default.json   # صلاحيات الفتح الخارجي وحوار حفظ الملفات
│       └── src/
│           ├── main.rs / lib.rs        # نقطة الدخول وجسر Tauri Commands وبث الأحداث الحية
│           ├── config.rs               # إدارة الإعدادات الآمنة وحفظها
│           ├── compliance/             # robots.rs (RFC 9309) + ratelimiter.rs (Token Bucket)
│           ├── dedup/                  # bloom.rs (SHA-256) + simhash.rs (Arabic + 4-Band)
│           ├── cleaner/                # streaming_html.rs (محرك lol_html التدفقي)
│           ├── ai/                     # schema.rs (JSON Schema + PII/Luhn) + ollama_client.rs
│           ├── storage/                # sqlite_wal.rs (SQLite WAL + تصدير JSON/CSV)
│           └── engine/                 # frontier.rs + fetcher.rs + coordinator.rs
├── go-crawler/                         # التطبيق المستقل الثاني: Go + Wails v2
│   ├── main.go / app.go                # نقطة الدخول مع GOMEMLIMIT=256MB وجسر Wails
│   ├── wails.json / go.mod
│   ├── frontend/                       # واجهة HTML/CSS/JS + 9 لغات + شريط التوقيع السفلي
│   └── internal/
│       ├── config/                     # حفظ واسترجاع الإعدادات
│       ├── compliance/                 # robots.go + ratelimiter.go + اختبارات -race
│       ├── dedup/                      # bloom.go + simhash.go + اختبارات -race
│       ├── cleaner/                    # streaming_html.go (Zero-DOM Tokenizer)
│       ├── ai/                         # schema.go + ollama_client.go
│       ├── storage/                    # sqlite_wal.go
│       └── engine/                     # frontier.go + fetcher.go + coordinator.go
├── .gitattributes                      # استثناء الملفات المولّدة لإحصاءات لغات GitHub الدقيقة
├── .gitignore
├── LICENSE                             # رخصة MIT مفتوحة المصدر
└── README.md                           # الدليل الشامل ثنائي اللغة للمشروع
```

---

<a id="binaries-ar"></a>
## ⚡ التنصيب والتشغيل السريع عبر الإصدارات الجاهزة (بدون الحاجة للبناء)

حمّل النسخة المناسبة لنظامك مباشرة من صفحة **[Releases](https://github.com/aLiGeNiUs/legal-ai-crawler-suite/releases)** (مرفق مع كل إصدار ملف `SHA256SUMS.txt` للتحقق من سلامة الملفات):

### أولاً: نسخة Rust (`rust-v1.0.1`) — موصى بها للأخف حجماً والأقل استهلاكاً للذاكرة

| نظام التشغيل | الملف المطلوب تحميله | خطوات التنصيب والتشغيل |
| :--- | :--- | :--- |
| **Linux (Ubuntu 24.04 / Debian `.deb`)** | `Legal AI Crawler Studio — Rust Edition_1.0.1_amd64.deb` (`4.17 MB`) | ثبت الحزمة الأصلية لتظهر في قائمة تطبيقات النظام:<br>`sudo apt install "./Legal AI Crawler Studio — Rust Edition_1.0.1_amd64.deb"`<br>`WEBKIT_DISABLE_DMABUF_RENDERER=1 legal-ai-crawler-rust` |
| **Linux (ملف تنفيذي مستقل)** | `legal-ai-crawler-rust-linux-amd64` (`8.83 MB`) | `chmod +x legal-ai-crawler-rust-linux-amd64`<br>`WEBKIT_DISABLE_DMABUF_RENDERER=1 ./legal-ai-crawler-rust-linux-amd64` |
| **Windows (مثبّت تلقائي)** | `Legal AI Crawler Studio — Rust Edition_1.0.1_x64-setup.exe` (`2.84 MB`) | انقر نقراً مزدوجاً للتثبيت السريع *(يتوفر WebView2 مدمجاً في Windows 10/11)*. |
| **Windows (محمول بدون تثبيت)** | `legal-ai-crawler-rust-windows-amd64.exe` (`7.19 MB`) | انقر نقراً مزدوجاً للتشغيل المباشر *(عند ظهور SmartScreen اختر `More info` ثم `Run anyway`)*. |

### ثانياً: نسخة Go (`go-v1.0.1`)

| نظام التشغيل | الملف المطلوب تحميله | خطوات التشغيل |
| :--- | :--- | :--- |
| **Linux (Ubuntu 24.04 / Debian)** | `legal-ai-crawler-go-linux-amd64` (`13.9 MB`) | `chmod +x legal-ai-crawler-go-linux-amd64`<br>`WEBKIT_DISABLE_DMABUF_RENDERER=1 ./legal-ai-crawler-go-linux-amd64` |
| **Windows (64-bit محمول)** | `legal-ai-crawler-go-windows-amd64.exe` (`14.9 MB`) | انقر نقراً مزدوجاً للتشغيل المباشر. |

### التحقق من بصمة الأمان (`SHA256`) قبل التشغيل (Linux)
```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
```

---

<a id="source-build-ar"></a>
## ⚙️ البناء والتشغيل من المصدر (Ubuntu 24.04 بدون Snap)

### استنساخ المستودع أولاً
```bash
git clone [https://github.com/aLiGeNiUs/legal-ai-crawler-suite.git](https://github.com/aLiGeNiUs/legal-ai-crawler-suite.git)
cd legal-ai-crawler-suite
```

<a id="rust-build-ar"></a>
### أولاً: بناء نسخة Rust (`Tauri v2`) وتوليد حزمة `.deb`
```bash
# 1. تثبيت حزم النظام الأصلية لـ Tauri v2 على Ubuntu 24.04
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev \
  libgtk-3-dev libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev patchelf

# 2. تثبيت Rust و Tauri CLI v2 (إن لم تكن مثبّتة مسبقاً)
curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh -s -- -y
source "$HOME/.cargo/env"
cargo install tauri-cli --version "^2" --locked

# 3. مزامنة اللغات التسع وتشغيل الاختبارات (11/11) ثم البناء الإنتاجي
cp shared/locales/*.json rust-crawler/frontend/locales/
cd rust-crawler/src-tauri
cargo test -- --nocapture
cargo tauri build --bundles deb

# 4. تشغيل النسخة الإنتاجية
WEBKIT_DISABLE_DMABUF_RENDERER=1 ./target/release/legal-ai-crawler-rust
```

<a id="go-build-ar"></a>
### ثانياً: بناء نسخة Go (`Wails v2`)
```bash
# 1. تثبيت حزم النظام الأصلية لـ Wails v2 على Ubuntu 24.04
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev

# 2. تثبيت Wails CLI v2 (يتطلب Go 1.22+)
go install [github.com/wailsapp/wails/v2/cmd/wails@latest](https://github.com/wailsapp/wails/v2/cmd/wails@latest)
export PATH="$PATH:$(go env GOPATH)/bin"

# 3. مزامنة اللغات التسع وتشغيل اختبارات كاشف السباق (-race) ثم البناء الإنتاجي
cp shared/locales/*.json go-crawler/frontend/locales/
cd go-crawler
go test -v -race ./internal/...
wails build -tags webkit2_41

# 4. تشغيل النسخة الإنتاجية
WEBKIT_DISABLE_DMABUF_RENDERER=1 ./build/bin/legal-ai-crawler-go
```

---

<a id="ollama-ar"></a>
## 🤖 تجهيز وربط الذكاء الاصطناعي المحلي (Ollama)

تعمل ميزة الاستخراج المهيكل بالكامل **دون إنترنت وبخصوصية 100%** عبر خادم **Ollama** المحلي:

1. **تثبيت Ollama:**
   * **Linux:** `curl -fsSL https://ollama.com/install.sh | sh`
   * **Windows و macOS:** حمّل المثبّت الرسمي من [ollama.com/download](https://ollama.com/download).
2. **سحب نموذج خفيف مناسب لأجهزة الذاكرة المحدودة (8 GB RAM):**
   ```bash
   ollama pull qwen2.5:3b    # الافتراضي الموصى به — ممتاز في العربية والإنكليزية وJSON الصارم
   ollama pull phi3:mini     # بديل فائق السرعة للاستخراج الإنكليزي
   ```
3. **تشغيل الخدمة والتحقق من الاتصال:**
   ```bash
   ollama serve
   ```
   ثم افتح تبويب **الذكاء الاصطناعي (Ollama)** داخل التطبيق واضغط **فحص النماذج المحلية** لتُجلب قائمة نماذجك المثبّتة تلقائياً.

---

<a id="workflow-ar"></a>
## 🚀 دليل العمل التفصيلي خطوة بخطوة داخل التطبيق

تنطبق الخطوات التالية حرفياً على كلتا النسختين (**Rust** و**Go**) لتطابق واجهتهما بالكامل:

### الخطوة 1: ضبط اللغة ومراقبة حالة المحرك (الشريط العلوي)
* اختر لغتك المفضلة من قائمة **اللغة** أعلى النافذة (من بين 9 لغات)، وسيتغيّر اتجاه الواجهة (`RTL`/`LTR`) وتُحفظ لغتك تلقائياً لجلساتك القادمة.
* يعرض الشريط العلوي شارة النسخة (`RUST` أو `GO`)، ومعلومات بيئة التشغيل (`CPU` والذاكرة)، وشارة حالة المحرك الحية (**جاهز للعمل** / **قيد الزحف** / **جاري الإيقاف** / **اكتمل الزحف**).

### الخطوة 2: مراجعة قواعد الامتثال القانوني (تبويب `قواعد الامتثال`)
قبل بدء أول زحف، راجع الإعدادات الافتراضية الآمنة وعدّلها حسب مهمتك ثم اضغط **حفظ الإعدادات**:
1. **هوية الزاحف (`User-Agent`):** اترك الهوية الصريحة للمشروع أو أضف اسم مشروعك البحثي (لا تنتحل هوية متصفح).
2. **الحد الأدنى للتأخير لكل نطاق (مللي ثانية):** الافتراضي `1000 ms` (طلب واحد كل ثانية كحد أقصى لكل نطاق)؛ الحد الأدنى المسموح قانونياً في المحرك هو `200 ms`.
3. **أقصى مسافة هامينغ لـ `SimHash`:** الافتراضي `3` لاكتشاف الصفحات شبه المتطابقة دون إيجابيات كاذبة.
4. **مسار قاعدة بيانات `SQLite WAL`:** الافتراضي `data/crawler_rust.db` أو `data/crawler_go.db`؛ يمكنك تخصيص قاعدة منفصلة لكل مشروع بحثي.
5. **خيارات الحماية الثلاثة (مفعّلة افتراضياً):**
   * **احترام `robots.txt` بصرامة (`Fail-Closed`):** يمنع الزحف تلقائياً لأي مسار محظور أو عند فشل الوصول لملف الروبوتات.
   * **تفعيل كشف التكرار الدلالي (`SimHash`):** يتخطى حفظ الصفحات المكررة محتوىً رغم اختلاف روابطها.
   * **تنقية البيانات الشخصية تلقائياً (`PII`):** يحجب البريد والهاتف والبطاقات وIP قبل التحليل بالذكاء الاصطناعي.

### الخطوة 3: إعداد الاستخراج الذكي الاختياري (تبويب `الذكاء الاصطناعي Ollama`)
*(يمكنك ترك هذه الميزة مغلقة إذا أردت زحفاً وأرشفة نصية فائقة السرعة فقط.)*
1. فعّل خيار **تفعيل الاستخراج المهيكل عبر Ollama**.
2. تأكد من عنوان الخادم المحلي (`http://127.0.0.1:11434`) واضغط **فحص النماذج المحلية** ثم اختر نموذجك (مثل `qwen2.5:3b`).
3. عدّل **هدف الاستخراج (Prompt)** لتوجيه النموذج بدقة (مثلاً: *"استخرج الملخص، الموضوع، التواريخ المهمة، والكيانات التقنية دون بيانات شخصية"*).
4. اضبط **الحد الأقصى لطول النص** (`4500` حرف افتراضياً) و**مهلة الطلب** (`45` ثانية افتراضياً — ارفعها إلى `90-120` ثانية على الأجهزة التي تعمل بالمعالج CPU فقط) ثم اضغط **حفظ الإعدادات**.

### الخطوة 4: إدخال الأهداف وبدء الزحف ومراقبة المؤشرات (تبويب `محرك الزحف`)
1. أدخل **الروابط الجذرية** (رابط واحد في كل سطر، مثل `https://example.com`).
2. حدّد **الحد الأقصى للصفحات** (مثلاً `100`)، و**أقصى عمق للزحف (`BFS`)** (مثلاً `2`)، و**عدد العمال المتزامنين** (`4` إلى `8` مثالي لمعظم المواقع).
3. أبقِ خيار **الاقتصار على النطاقات الجذرية فقط** مفعّلاً حتى لا ينتشر الزاحف عشوائياً لمواقع خارجية.
4. اضغط **بدء الزحف القانوني** وراقب المؤشرات الاثني عشر الحية:
   * **في الطابور / تمت زيارتها / محفوظة:** تتابع التقدم الفعلي للصفحات.
   * **304 دون تغيير:** عدد الصفحات التي أُعيد فحصها ولم تتغير فتم توفير الباندويث.
   * **محظورة بـ `robots.txt`:** عدد الروابط التي احترم المحرك حظرها تلقائياً.
   * **روابط مكررة (`Bloom`) / محتوى مكرر (`SimHash`):** عدد التكرارات التي تم تخطيها.
   * **تراجع `429/503`:** عدد المرات التي استجاب فيها المحرك لضغط الخادم وتباطأ تلقائياً.
   * **السرعة (طلب/ث) / ذاكرة Bloom (KB) / الزمن المنقضي / آخر حدث للمحرك:** لمتابعة الأداء اللحظي.
5. في أي لحظة يمكنك الضغط على **إيقاف آمن** لإنهاء العمال الجارية بهدوء دون تلف قاعدة البيانات أو فقدان أي صفحة حُفظت.

### الخطوة 5: استعراض النتائج وتصدير البيانات (تبويب `النتائج والتصدير`)
1. انتقل إلى تبويب **النتائج والتصدير** (أو اضغط **تحديث الجدول**) لاستعراض آخر 150 صفحة محفوظة في `SQLite WAL` (المعرّف، العنوان، الرابط، عدد الكلمات، رمز `HTTP`، العمق، ومخرجات `JSON` من الذكاء الاصطناعي).
2. اضغط **تصدير `JSON`** لحفظ جميع الصفحات ونصوصها النظيفة ومخرجات الذكاء الاصطناعي في ملف `JSON` منسّق.
3. اضغط **تصدير `CSV (Excel)`** لحفظ جدول جاهز للفتح المباشر في Microsoft Excel وLibreOffice Calc مع عرض سليم للحروف العربية بفضل ترويسة `UTF-8 BOM`.

---

<a id="troubleshooting-ar"></a>
## 🔧 حل المشكلات الشائعة (Troubleshooting)

| المشكلة | السبب | الحل |
| :--- | :--- | :--- |
| **شاشة سوداء أو تقطّع رسومي عند التشغيل على Ubuntu 24.04 (مع بطاقات NVIDIA أو Wayland)** | تعارض مسرّع DMA-BUF في WebKitGTK 4.1 | شغّل التطبيق دائماً مع المتغير:<br>`WEBKIT_DISABLE_DMABUF_RENDERER=1 ./legal-ai-crawler-rust` |
| **رفض تشغيل الملف التنفيذي على Linux (`Permission denied`)** | غياب صلاحية التنفيذ بعد التحميل من GitHub | نفّذ: `chmod +x legal-ai-crawler-rust-linux-amd64` (أو ملف Go). |
| **فشل الاتصال بـ Ollama (`connection refused`)** | خدمة Ollama غير مشغّلة أو تعمل على منفذ مختلف | شغّل `ollama serve` وتأكد من أن العنوان هو `http://127.0.0.1:11434`. |
| **تأخر مخرجات Ollama أو انتهاء المهلة (`timeout`)** | استدلال النموذج على CPU يحتاج وقتاً أطول من 45 ثانية | استخدم نموذجاً أصغر (`qwen2.5:3b`)، قلّل حد النص إلى `3000` حرف، وارفع المهلة في تبويب Ollama إلى `120` ثانية. |
| **ظهور عدد مرتفع في عدّاد `محظورة بـ robots.txt`** | الموقع يمنع الزواحف في `/robots.txt` أو أعاد `429`/`5xx` | هذا سلوك امتثال سليم يحميك قانونياً؛ التزم بصفحات الموقع المسموح بها فقط. |
| **تحذير Windows Defender SmartScreen عند التشغيل الأول** | الملف التنفيذي مفتوح المصدر وغير موقّع بشهادة تجارية | اضغط **`More info`** ثم **`Run anyway`** بعد التحقق من بصمة `SHA256SUMS.txt`. |
| **تعذّر البناء من المصدر بسبب `webkit2gtk-4.0 not found` على Ubuntu 24.04** | Ubuntu 24.04 يعتمد `webkit2gtk-4.1` وليس `4.0` | ثبّت `libwebkit2gtk-4.1-dev`، وفي Go مرّر دائماً `-tags webkit2_41` مع `wails build`. |

---

<a id="license-ar"></a>
## ⚠️ الضوابط القانونية والأخلاقية والرخصة

> [!IMPORTANT]
> **إخلاء مسؤولية وإرشاد قانوني:** صُمّمت هذه الأداة للزحف المشروع والأبحاث التقنية وأرشفة المحتوى العام المفتوح فقط. يلتزم المحرك تقنياً بمعيار `RFC 9309`، وحدود معدل الطلبات، وعدم تجاوز جدران الدفع أو صفحات تسجيل الدخول أو اختبارات `CAPTCHA`. تقع مسؤولية احترام شروط استخدام المواقع (`Terms of Service`) وحقوق النشر وقوانين حماية البيانات المحلية على عاتق المستخدم.

هذا المشروع مرخّص بموجب **رخصة MIT** مفتوحة المصدر — راجع ملف [LICENSE](LICENSE).

---
---

<a id="english-docs"></a>
# 🇬🇧 Full Documentation in English

**Legal AI Crawler Suite** is an open-source, multi-language (**9 languages**) desktop suite engineered for researchers, data engineers, and cybersecurity specialists who need clean, structured datasets from public web pages with **strict legal and ethical compliance**, an ultra-low memory footprint, and **100% offline local AI extraction via Ollama**.

The suite ships as **two completely independent native desktop applications** sharing the exact same compliance engine, algorithms, and 9-language UI:
* **Rust Edition (`rust-v1.0.1`):** Built with **Tauri v2 + Tokio + `reqwest` (rustls) + `lol_html` + `SQLite WAL`** — zero garbage collection (`Zero-GC`), shipping as a **2.84 MB** Windows installer and **4.17 MB** Linux `.deb` package.
* **Go Edition (`go-v1.0.1`):** Built with **Wails v2 + `GOMEMLIMIT=256MB` + Streaming HTML Tokenizer + `SQLite WAL`** — rapid compilation and rock-solid concurrency.

### 📑 Table of Contents (English)
1. [Edition Comparison & Technical Capabilities](#features-en)
2. [Architecture, Algorithms & Legal Compliance](#architecture-en)
3. [Project Structure](#structure-en)
4. [Quick Start with Prebuilt Releases (Linux & Windows)](#binaries-en)
5. [Building from Source (Rust & Go Editions)](#source-build-en)
6. [Setting Up Local AI Extraction (Ollama)](#ollama-en)
7. [Step-by-Step User Workflow Guide](#workflow-en)
8. [Troubleshooting](#troubleshooting-en)
9. [Legal Notice & License](#license-en)

---

<a id="features-en"></a>
## ✨ Edition Comparison & Technical Capabilities

### Official Release Comparison (`v1.0.1`)

| Metric | 🦀 Rust Edition (`rust-v1.0.1`) | 🐹 Go Edition (`go-v1.0.1`) |
| :--- | :--- | :--- |
| **Desktop Framework** | **Tauri v2** (WebKitGTK 4.1 / WebView2) | **Wails v2** (WebKitGTK 4.1 / WebView2) |
| **Async & HTTP Engine** | `Tokio` + `reqwest` (`rustls-tls`, `gzip`/`brotli`) | Goroutines + `net/http` (`http.Transport`) |
| **HTML Extraction** | **`lol_html`** (single-pass Zero-DOM streaming) | Single-pass streaming HTML tokenizer (Zero-DOM) |
| **Memory Model** | **Deterministic RAII (`Zero-GC`)** | `GOMEMLIMIT=256MB` tuned GC |
| **Persistence** | `rusqlite` (bundled `SQLite WAL`) | `modernc.org/sqlite` (pure-Go `SQLite WAL`) |
| **Linux Release Size** | **8.83 MB** binary / **4.17 MB** `.deb` | **13.9 MB** binary |
| **Windows Release Size** | **7.19 MB** `.exe` / **2.84 MB** NSIS setup | **14.9 MB** `.exe` |
| **Bloom Filter RAM** | **175.51 KB** per 100k URLs (`0.1% FP`) | **175.51 KB** per 100k URLs (`0.1% FP`) |
| **Config & DB Paths** | `data/config_rust.json` & `data/crawler_rust.db` | `data/config_go.json` & `data/crawler_go.db` |

### Core Capabilities Shared by Both Editions
* **⚖️ Strict RFC 9309 Compliance:** Cached `/robots.txt` validation (6h TTL) with request coalescing (`Singleflight`), 512 KB read cap, longest-match rule precedence (`*` and `$`), and fail-closed pausing on HTTP `429`/`5xx`.
* **⏱️ Per-Domain Politeness & Bandwidth Conservation:** Independent `Token Bucket` rate limiter per host honoring `Crawl-delay` (never faster than the user's floor), `Retry-After` / exponential backoff, and `ETag` / `If-Modified-Since` conditional fetching (`304 Not Modified`).
* **🧠 Dual Deduplication (URL + Content):** Double-hashed `SHA-256` `Bloom Filter` for $O(k)$ URL checks (~175.5 KB per 100k URLs), plus 64-bit `SimHash` with Arabic/multilingual normalization and a 4-band Pigeonhole index (Hamming distance $\le 3$).
* **🛡️ Automatic PII Redaction + Local Ollama:** Masks emails, phone numbers (preserving dates), Luhn-verified payment card numbers, and IPv4 addresses before sending clean text to local **Ollama** models with grammar-constrained JSON Schema output (`temperature: 0.1`).
* **🌐 9 Built-in Languages + One-Click Exports:** Live switching across 9 languages (`RTL`/`LTR`), XSS-safe results table, and native save dialogs for formatted **`JSON`** and Excel-ready **`CSV`** (`UTF-8 BOM`).

---

<a id="architecture-en"></a>
## 🏗️ Architecture, Algorithms & Legal Compliance

Every URL flows through a deterministic 9-stage pipeline:

```text
[1] Seed URLs ─▶ [2] BFS Priority Frontier ─▶ [3] Bloom Filter (O(k) URL Dedup)
                                                       │
[6] Streaming HTML Cleaner ◀─ [5] Conditional Fetch ◀─ [4] robots.txt (RFC 9309) + Token Bucket
    (Zero-DOM / lol_html)       (ETag / 304 / 2MB Cap)     (Singleflight + Retry-After Backoff)
             │
             ▼
[7] 64-bit SimHash Dedup ─▶ [8] PII Redaction (Luhn/Regex) ─▶ [9] Local Ollama JSON Schema ─▶ SQLite WAL
```

* **Frontier Ordering:** Depth-first-capped Breadth-First Search (`BFS`) priority heap ensures broad coverage without falling into infinite traps.
* **Zero-DOM Cleaning:** Strips `<script>`, `<style>`, `<nav>`, `<footer>`, `<aside>`, `<svg>`, `<form>`, and `<iframe>` along with their nested navigation links in a single streaming pass with a 2 MB per-page memory cap.
* **Structured AI Schema:** Guarantees consistent JSON fields (`language`, `category`, `summary`, `key_facts`, `keywords`, `entities`, `relevance_score`, `pii_redacted_hits`).

---

<a id="structure-en"></a>
## 📁 Project Structure

```text
legal-ai-crawler-suite/
├── .github/workflows/
│   ├── release-go.yml                  # Go race tests + automated Linux/Windows release builds
│   └── release-rust.yml                # Rust tests + automated Linux (.deb) & Windows (NSIS) builds
├── shared/
│   ├── locales/                        # Unified 9-language JSON dictionaries
│   └── docs/LEGAL_CRAWLER_SPEC.md      # Engineering & compliance specification
├── assets/                             # Documentation screenshots
├── rust-crawler/                       # Standalone Edition 1: Rust + Tauri v2
│   ├── frontend/                       # Vanilla HTML/CSS/JS 9-language UI
│   └── src-tauri/src/                  # compliance/, dedup/, cleaner/, ai/, storage/, engine/, lib.rs
├── go-crawler/                         # Standalone Edition 2: Go + Wails v2
│   ├── frontend/                       # Vanilla HTML/CSS/JS 9-language UI
│   └── internal/                       # compliance/, dedup/, cleaner/, ai/, storage/, engine/
├── .gitattributes
├── .gitignore
├── LICENSE
└── README.md
```

---

<a id="binaries-en"></a>
## ⚡ Quick Start with Prebuilt Releases (Linux & Windows)

Download official binaries and installers directly from **[Releases](https://github.com/aLiGeNiUs/legal-ai-crawler-suite/releases)** (verify integrity via `SHA256SUMS.txt`):

### 1. Rust Edition (`rust-v1.0.1`) — Recommended (Smallest & Zero-GC)

| Operating System | File to Download | Install & Run |
| :--- | :--- | :--- |
| **Linux (Ubuntu 24.04 / Debian `.deb`)** | `Legal AI Crawler Studio — Rust Edition_1.0.1_amd64.deb` (`4.17 MB`) | `sudo apt install "./Legal AI Crawler Studio — Rust Edition_1.0.1_amd64.deb"`<br>`WEBKIT_DISABLE_DMABUF_RENDERER=1 legal-ai-crawler-rust` |
| **Linux (Standalone Binary)** | `legal-ai-crawler-rust-linux-amd64` (`8.83 MB`) | `chmod +x legal-ai-crawler-rust-linux-amd64`<br>`WEBKIT_DISABLE_DMABUF_RENDERER=1 ./legal-ai-crawler-rust-linux-amd64` |
| **Windows (Installer)** | `Legal AI Crawler Studio — Rust Edition_1.0.1_x64-setup.exe` (`2.84 MB`) | Double-click to install *(uses built-in Windows WebView2)*. |
| **Windows (Portable)** | `legal-ai-crawler-rust-windows-amd64.exe` (`7.19 MB`) | Double-click to launch *(choose `More info` → `Run anyway` if SmartScreen prompts)*. |

### 2. Go Edition (`go-v1.0.1`)

| Operating System | File to Download | How to Run |
| :--- | :--- | :--- |
| **Linux (Ubuntu 24.04 / Debian)** | `legal-ai-crawler-go-linux-amd64` (`13.9 MB`) | `chmod +x legal-ai-crawler-go-linux-amd64`<br>`WEBKIT_DISABLE_DMABUF_RENDERER=1 ./legal-ai-crawler-go-linux-amd64` |
| **Windows (64-bit Portable)** | `legal-ai-crawler-go-windows-amd64.exe` (`14.9 MB`) | Double-click to run directly. |

**Verify SHA-256 Checksums (Linux):**
```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
```

---

<a id="source-build-en"></a>
## ⚙️ Building from Source (Ubuntu 24.04)

```bash
git clone [https://github.com/aLiGeNiUs/legal-ai-crawler-suite.git](https://github.com/aLiGeNiUs/legal-ai-crawler-suite.git)
cd legal-ai-crawler-suite
```

### 1. Rust Edition (`Tauri v2`)
```bash
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev \
  libgtk-3-dev libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev patchelf

curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh -s -- -y
source "$HOME/.cargo/env"
cargo install tauri-cli --version "^2" --locked

cp shared/locales/*.json rust-crawler/frontend/locales/
cd rust-crawler/src-tauri
cargo test -- --nocapture
cargo tauri build --bundles deb
WEBKIT_DISABLE_DMABUF_RENDERER=1 ./target/release/legal-ai-crawler-rust
```

### 2. Go Edition (`Wails v2`)
```bash
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev

go install [github.com/wailsapp/wails/v2/cmd/wails@latest](https://github.com/wailsapp/wails/v2/cmd/wails@latest)
export PATH="$PATH:$(go env GOPATH)/bin"

cp shared/locales/*.json go-crawler/frontend/locales/
cd go-crawler
go test -v -race ./internal/...
wails build -tags webkit2_41
WEBKIT_DISABLE_DMABUF_RENDERER=1 ./build/bin/legal-ai-crawler-go
```

---

<a id="ollama-en"></a>
## 🤖 Setting Up Local AI Extraction (Ollama)

1. **Install Ollama:**
   * **Linux:** `curl -fsSL https://ollama.com/install.sh | sh`
   * **Windows & macOS:** Download from [ollama.com/download](https://ollama.com/download).
2. **Pull a Compact Local Model (8 GB RAM friendly):**
   ```bash
   ollama pull qwen2.5:3b    # Recommended default (strong multilingual & strict JSON)
   ollama pull phi3:mini     # Fast English alternative
   ```
3. **Connect:** Ensure `ollama serve` is running, open the **Local AI (Ollama)** tab, and click **Refresh Local Models**.

---

<a id="workflow-en"></a>
## 🚀 Step-by-Step User Workflow Guide

1. **Select Language (Top Bar):** Choose any of the **9 supported languages**; the layout switches cleanly between `RTL` and `LTR` and persists your preference automatically.
2. **Configure Legal Compliance (`Legal Compliance` Tab):** Set your transparent `User-Agent`, minimum per-domain delay (default `1000 ms`, floor `200 ms`), `SimHash` max Hamming distance (`3`), custom `SQLite WAL` path, and verify that **Strict `robots.txt` (Fail-Closed)**, **SimHash**, and **Automatic PII Redaction** are enabled, then click **Save Config**.
3. **Optional Local AI Setup (`Local AI (Ollama)` Tab):** Enable Ollama extraction, verify `http://127.0.0.1:11434`, click **Refresh Local Models**, choose a model, customize the extraction prompt, and adjust max input characters (`4500`) and timeout (`45s`–`120s` for CPU-only machines).
4. **Launch & Monitor (`Crawler Engine` Tab):** Enter one seed URL per line, set **Max Pages**, **Max Depth (BFS)**, and **Concurrency** (`4–8`), keep **Restrict to seed domains only** checked, and click **Start Legal Crawl**. Track all 12 live telemetry counters (`Queued`, `Visited`, `Saved`, `304 Not Modified`, `Blocked by robots.txt`, `Bloom Duplicates`, `SimHash Duplicates`, `429/503 Backoffs`, `Errors`, `RPS`, `Bloom RAM`, `Elapsed`) and use **Safe Stop** anytime without data loss.
5. **Inspect & Export (`Results & Export` Tab):** Click **Refresh Table** to browse stored `SQLite WAL` pages, then export the entire database via **Export JSON** or **Export CSV (Excel)** (`UTF-8 BOM`).

---

<a id="troubleshooting-en"></a>
## 🔧 Troubleshooting

| Issue | Cause | Solution |
| :--- | :--- | :--- |
| **Blank/black window or GPU flicker on Ubuntu 24.04 (NVIDIA / Wayland)** | WebKitGTK 4.1 DMA-BUF rendering conflict | Launch with `WEBKIT_DISABLE_DMABUF_RENDERER=1 ./legal-ai-crawler-rust`. |
| **`Permission denied` on Linux binary** | Missing executable bit after download | Run `chmod +x legal-ai-crawler-rust-linux-amd64` (or the Go binary). |
| **Ollama `connection refused`** | Local Ollama service is stopped or on another port | Start `ollama serve` and confirm `http://127.0.0.1:11434`. |
| **Ollama request timeouts on CPU-only laptops** | Model inference exceeds default 45s | Use `qwen2.5:3b`, lower max chars to `3000`, and increase timeout to `120s`. |
| **High `Blocked by robots.txt` counter** | Site disallows path in `/robots.txt` or returned `429`/`5xx` | Expected fail-closed legal protection; crawl only permitted public paths. |
| **Windows SmartScreen prompt** | Unsigned open-source binary | Verify `SHA256SUMS.txt`, then click `More info` → `Run anyway`. |
| **`webkit2gtk-4.0 not found` building Go on Ubuntu 24.04** | Ubuntu 24.04 ships WebKitGTK 4.1 | Install `libwebkit2gtk-4.1-dev` and build with `wails build -tags webkit2_41`. |

---

<a id="license-en"></a>
## ⚠️ Legal Notice & License

> [!IMPORTANT]
> **Compliance Disclaimer:** This suite is designed exclusively for lawful, ethical crawling of public web pages. It enforces `RFC 9309`, per-domain rate limits, and never bypasses authentication walls, paywalls, or CAPTCHAs. Users remain responsible for respecting each target site's Terms of Service, copyright laws, and applicable data-protection regulations.

This project is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for details.

---

<div align="center">

### 👨‍💻 Developed by: Eng. Ali Al-Kazaly (المهندس علي عاصف)

[![Copyright](https://img.shields.io/badge/%C2%A9%202026%20The%20hackers-Ali%20Al--Kazaly%20(%D8%B9%D9%84%D9%8A%20%D8%B9%D8%A7%D8%B5%D9%81)%20%E2%80%93%20aLi%20GeNiUs-000000?style=for-the-badge&labelColor=0F141F&color=000000)](https://www.youtube.com/@aLiGeNiUs.TheHackers)
<br>
[![YouTube](https://img.shields.io/badge/YouTube-@aLiGeNiUs.TheHackers-FF0000?style=for-the-badge&logo=youtube&logoColor=white)](https://www.youtube.com/@aLiGeNiUs.TheHackers)

</div>