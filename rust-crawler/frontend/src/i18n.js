export const SUPPORTED_LANGUAGES = [
  { code: "ar", name: "العربية", dir: "rtl" },
  { code: "en", name: "English", dir: "ltr" },
  { code: "fr", name: "Français", dir: "ltr" },
  { code: "es", name: "Español", dir: "ltr" },
  { code: "ru", name: "Русский", dir: "ltr" },
  { code: "de", name: "Deutsch", dir: "ltr" },
  { code: "it", name: "Italiano", dir: "ltr" },
  { code: "zh", name: "中文", dir: "ltr" },
  { code: "hi", name: "हिन्दी", dir: "ltr" }
];

const localeCache = new Map();
let activeDict = {};
let activeLang = "ar";

export function t(key, fallback = "") {
  return activeDict[key] || fallback || key;
}

export function getCurrentLanguage() {
  return activeLang;
}

export async function loadLocale(langCode) {
  if (localeCache.has(langCode)) {
    return localeCache.get(langCode);
  }
  const resp = await fetch(`/locales/${langCode}.json`);
  if (!resp.ok) {
    throw new Error(`Failed to load locale ${langCode}: HTTP ${resp.status}`);
  }
  const dict = await resp.json();
  localeCache.set(langCode, dict);
  return dict;
}

export async function applyLanguage(langCode) {
  const meta = SUPPORTED_LANGUAGES.find((l) => l.code === langCode) || SUPPORTED_LANGUAGES[0];
  let dict;
  try {
    dict = await loadLocale(meta.code);
  } catch {
    dict = await loadLocale("en");
  }

  activeDict = dict;
  activeLang = meta.code;

  document.documentElement.lang = meta.code;
  document.documentElement.dir = meta.dir;

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (dict[key]) {
      el.textContent = dict[key];
    }
  });

  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    const key = el.getAttribute("data-i18n-placeholder");
    if (dict[key]) {
      el.setAttribute("placeholder", dict[key]);
    }
  });

  localStorage.setItem("legal_crawler_rust_lang", meta.code);
  return meta.code;
}
