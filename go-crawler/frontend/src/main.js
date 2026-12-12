import { initDeveloperFooter } from "./components/footer.js";
import { SUPPORTED_LANGUAGES, applyLanguage, t } from "./i18n.js";

const $ = (id) => document.getElementById(id);

function backend() {
  if (!window.go || !window.go.main || !window.go.main.App) {
    return null;
  }
  return window.go.main.App;
}

let toastTimer = null;
function showToast(message, type = "info") {
  const banner = $("toast-banner");
  if (!banner) return;
  banner.textContent = message;
  banner.className = `toast-banner toast-${type}`;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    banner.classList.add("hidden");
  }, 4500);
}

function setCrawlStatus(stateKey, cssClass) {
  const pill = $("crawl-status-pill");
  if (!pill) return;
  pill.setAttribute("data-i18n", stateKey);
  pill.textContent = t(stateKey);
  pill.className = `status-pill ${cssClass}`;
}

function setRunningButtons(running) {
  $("btn-start").disabled = running;
  $("btn-stop").disabled = !running;
}

function initLanguageSelector() {
  const select = $("lang-select");
  select.innerHTML = "";
  SUPPORTED_LANGUAGES.forEach((lang) => {
    const opt = document.createElement("option");
    opt.value = lang.code;
    opt.textContent = lang.name;
    select.appendChild(opt);
  });

  select.addEventListener("change", async () => {
    const code = await applyLanguage(select.value);
    const app = backend();
    if (app) {
      try {
        const cfg = collectConfigFromUI();
        cfg.language = code;
        await app.SaveConfig(cfg);
      } catch {
        // تجاهل خطأ الحفظ إذا كان الزاحف قيد التشغيل حالياً
      }
    }
  });
}

function initTabs() {
  const buttons = document.querySelectorAll(".tab-btn");
  buttons.forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.getAttribute("data-tab");
      buttons.forEach((b) => b.classList.toggle("active", b === btn));
      document.querySelectorAll(".tab-panel").forEach((panel) => {
        panel.classList.toggle("active", panel.id === `panel-${target}`);
      });
      if (target === "results") {
        refreshResultsTable();
      }
    });
  });
}

function populateConfigUI(cfg) {
  $("cfg-max-pages").value = cfg.maxPages ?? 100;
  $("cfg-max-depth").value = cfg.maxDepth ?? 2;
  $("cfg-concurrency").value = cfg.concurrency ?? 6;
  $("cfg-same-domain").checked = Boolean(cfg.sameDomainOnly);
  $("cfg-include-subdomains").checked = Boolean(cfg.includeSubdomains);
  syncSubdomainToggle();

  $("cfg-user-agent").value = cfg.userAgent || "";
  $("cfg-delay-ms").value = cfg.delayMs ?? 1000;
  $("cfg-strict-robots").checked = Boolean(cfg.strictRobots);
  $("cfg-enable-simhash").checked = Boolean(cfg.enableSimHash);
  $("cfg-simhash-dist").value = cfg.simhashMaxDist ?? 3;
  $("cfg-redact-pii").checked = Boolean(cfg.redactPii);
  $("cfg-db-path").value = cfg.dbPath || "data/crawler_go.db";

  $("cfg-enable-ai").checked = Boolean(cfg.enableAi);
  $("cfg-ollama-endpoint").value = cfg.ollamaEndpoint || "http://127.0.0.1:11434";
  $("cfg-ollama-model").value = cfg.ollamaModel || "qwen2.5:3b";
  $("cfg-ai-goal").value = cfg.aiPromptGoal || "";
  $("cfg-ai-max-chars").value = cfg.aiMaxInputChar ?? 4500;
  $("cfg-ai-timeout").value = cfg.aiTimeoutSec ?? 45;
}

function collectConfigFromUI() {
  return {
    language: $("lang-select").value || "ar",
    userAgent: $("cfg-user-agent").value.trim(),
    sameDomainOnly: $("cfg-same-domain").checked,
    includeSubdomains: $("cfg-include-subdomains").checked,
    strictRobots: $("cfg-strict-robots").checked,
    enableSimHash: $("cfg-enable-simhash").checked,
    redactPii: $("cfg-redact-pii").checked,
    maxPages: Number($("cfg-max-pages").value) || 100,
    maxDepth: Number($("cfg-max-depth").value) || 0,
    concurrency: Number($("cfg-concurrency").value) || 6,
    delayMs: Number($("cfg-delay-ms").value) || 1000,
    simhashMaxDist: Number($("cfg-simhash-dist").value) || 3,
    dbPath: $("cfg-db-path").value.trim() || "data/crawler_go.db",
    enableAi: $("cfg-enable-ai").checked,
    ollamaEndpoint: $("cfg-ollama-endpoint").value.trim() || "http://127.0.0.1:11434",
    ollamaModel: $("cfg-ollama-model").value.trim() || "qwen2.5:3b",
    aiPromptGoal: $("cfg-ai-goal").value.trim(),
    aiMaxInputChar: Number($("cfg-ai-max-chars").value) || 4500,
    aiTimeoutSec: Number($("cfg-ai-timeout").value) || 45
  };
}

let wasRunning = false;

function renderStats(st) {
  if (!st) return;
  $("m-queued").textContent = st.queued ?? 0;
  $("m-visited").textContent = st.visited ?? 0;
  $("m-saved").textContent = st.saved ?? 0;
  $("m-notmod").textContent = st.notModified ?? 0;
  $("m-blocked").textContent = st.blockedRobots ?? 0;
  $("m-dupurl").textContent = st.duplicateUrl ?? 0;
  $("m-dupcontent").textContent = st.duplicateContent ?? 0;
  $("m-backoffs").textContent = st.backoffs ?? 0;
  $("m-errors").textContent = st.errors ?? 0;
  $("m-rps").textContent = Number(st.currentRps || 0).toFixed(2);
  $("m-bloomram").textContent = Number(st.bloomRamKb || 0).toFixed(2);
  $("m-elapsed").textContent = Number(st.elapsedSec || 0).toFixed(1);
  if (st.lastEvent) {
    $("m-last-event").textContent = st.lastEvent;
  }

  setRunningButtons(Boolean(st.running));
  if (st.running) {
    setCrawlStatus("status_running", "status-running");
  } else if (wasRunning) {
    setCrawlStatus("status_done", "status-done");
    refreshResultsTable();
  }
  wasRunning = Boolean(st.running);
}

async function handleSaveConfig() {
  const app = backend();
  if (!app) return;
  try {
    await app.SaveConfig(collectConfigFromUI());
    showToast(t("msg_saved_cfg"), "success");
  } catch (err) {
    showToast(String(err), "error");
  }
}

async function handleStartCrawl() {
  const app = backend();
  if (!app) return;
  const seedText = $("seed-urls").value;
  try {
    setRunningButtons(true);
    setCrawlStatus("status_running", "status-running");
    await app.StartCrawl(seedText, collectConfigFromUI());
  } catch (err) {
    setRunningButtons(false);
    setCrawlStatus("status_ready", "status-idle");
    showToast(String(err), "error");
  }
}

async function handleStopCrawl() {
  const app = backend();
  if (!app) return;
  try {
    setCrawlStatus("status_stopping", "status-warn");
    await app.StopCrawl();
    const latest = await app.GetStats();
    renderStats(latest);
    setCrawlStatus("status_done", "status-done");
  } catch (err) {
    showToast(String(err), "error");
  }
}

async function handleRefreshOllamaModels() {
  const app = backend();
  if (!app) return;
  const endpoint = $("cfg-ollama-endpoint").value.trim() || "http://127.0.0.1:11434";
  try {
    const models = await app.ListOllamaModels(endpoint);
    const datalist = $("ollama-models-list");
    datalist.innerHTML = "";
    (models || []).forEach((m) => {
      const opt = document.createElement("option");
      opt.value = m;
      datalist.appendChild(opt);
    });
    if (models && models.length > 0 && !$("cfg-ollama-model").value.trim()) {
      $("cfg-ollama-model").value = models[0];
    }
    showToast(`${t("msg_models_loaded")} (${(models || []).length})`, "success");
  } catch (err) {
    showToast(`${t("msg_ollama_offline")}: ${err}`, "error");
  }
}

async function refreshResultsTable() {
  const app = backend();
  if (!app) return;
  const tbody = $("results-tbody");
  try {
    const rows = await app.ListRecentPages(150);
    tbody.innerHTML = "";
    if (!rows || rows.length === 0) {
      const tr = document.createElement("tr");
      const td = document.createElement("td");
      td.colSpan = 7;
      td.className = "empty-cell";
      td.setAttribute("data-i18n", "msg_no_results");
      td.textContent = t("msg_no_results");
      tr.appendChild(td);
      tbody.appendChild(tr);
      return;
    }

    rows.forEach((rec) => {
      const tr = document.createElement("tr");

      const tdId = document.createElement("td");
      tdId.textContent = String(rec.id);

      const tdTitle = document.createElement("td");
      tdTitle.className = "cell-title";
      tdTitle.textContent = rec.title || "—";

      const tdUrl = document.createElement("td");
      tdUrl.className = "cell-url";
      tdUrl.dir = "ltr";
      tdUrl.textContent = rec.url || "";

      const tdWords = document.createElement("td");
      tdWords.textContent = String(rec.wordCount ?? 0);

      const tdStatus = document.createElement("td");
      tdStatus.textContent = String(rec.statusCode ?? 0);

      const tdDepth = document.createElement("td");
      tdDepth.textContent = String(rec.depth ?? 0);

      const tdAi = document.createElement("td");
      tdAi.className = "cell-ai";
      tdAi.dir = "ltr";
      tdAi.textContent = rec.aiJson ? rec.aiJson.slice(0, 140) : "—";
      if (rec.aiJson) {
        tdAi.title = rec.aiJson;
      }

      tr.append(tdId, tdTitle, tdUrl, tdWords, tdStatus, tdDepth, tdAi);
      tbody.appendChild(tr);
    });
  } catch (err) {
    showToast(String(err), "error");
  }
}

async function handleExport(kind) {
  const app = backend();
  if (!app) return;
  try {
    const outPath = kind === "json" ? await app.ExportJSON() : await app.ExportCSV();
    if (outPath) {
      showToast(`${t("msg_exported")} ${outPath}`, "success");
    }
  } catch (err) {
    showToast(String(err), "error");
  }
}

async function bootApp() {
  initDeveloperFooter();
  initLanguageSelector();
  initTabs();

  $("btn-start").addEventListener("click", handleStartCrawl);
  $("btn-stop").addEventListener("click", handleStopCrawl);
  $("btn-save-cfg").addEventListener("click", handleSaveConfig);
  $("btn-save-cfg-2").addEventListener("click", handleSaveConfig);
  $("btn-save-cfg-3").addEventListener("click", handleSaveConfig);
  $("btn-refresh-models").addEventListener("click", handleRefreshOllamaModels);
  $("btn-refresh-results").addEventListener("click", refreshResultsTable);
  $("btn-export-json").addEventListener("click", () => handleExport("json"));
  $("btn-export-csv").addEventListener("click", () => handleExport("csv"));

  const app = backend();
  let preferredLang = localStorage.getItem("legal_crawler_lang") || "ar";

  if (app) {
    try {
      const [status, cfg] = await Promise.all([app.GetAppStatus(), app.GetConfig()]);
      $("runtime-chip").textContent = `${status.goVersion} • ${status.numCPU} CPU • ${status.memLimitMB} MB`;
      populateConfigUI(cfg);
      if (cfg.language) {
        preferredLang = cfg.language;
      }
    } catch (err) {
      showToast(String(err), "error");
    }

    if (window.runtime && typeof window.runtime.EventsOn === "function") {
      window.runtime.EventsOn("crawler:stats", (st) => renderStats(st));
    }
  }

  $("lang-select").value = preferredLang;
  await applyLanguage(preferredLang);
  await refreshResultsTable();
}

document.addEventListener("DOMContentLoaded", bootApp);
function syncSubdomainToggle() {
  const sameEl = $("cfg-same-domain");
  const subEl = $("cfg-include-subdomains");
  const wrapEl = $("wrap-include-subdomains");
  if (!sameEl || !subEl) return;
  if (!sameEl.dataset.subBound) {
    sameEl.dataset.subBound = "1";
    sameEl.addEventListener("change", syncSubdomainToggle);
  }
  const enabled = sameEl.checked;
  subEl.disabled = !enabled;
  if (wrapEl) wrapEl.classList.toggle("is-disabled", !enabled);
}
