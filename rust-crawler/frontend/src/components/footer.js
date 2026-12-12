export function initDeveloperFooter() {
  const link = document.getElementById("dev-youtube-link");
  if (!link) return;

  link.addEventListener("click", async (e) => {
    e.preventDefault();
    const url = "https://www.youtube.com/@aLiGeNiUs.TheHackers";
    try {
      if (window.__TAURI__?.opener?.openUrl) {
        await window.__TAURI__.opener.openUrl(url);
        return;
      }
      if (window.__TAURI__?.core?.invoke) {
        await window.__TAURI__.core.invoke("plugin:opener|open_url", { url });
        return;
      }
    } catch {
      // fallback below
    }
    window.open(url, "_blank", "noopener,noreferrer");
  });
}
