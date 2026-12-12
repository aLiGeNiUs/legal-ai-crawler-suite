export function initDeveloperFooter() {
  const link = document.getElementById("dev-youtube-link");
  if (!link) return;

  link.addEventListener("click", (e) => {
    e.preventDefault();
    const url = "https://www.youtube.com/@aLiGeNiUs.TheHackers";
    if (window.runtime && typeof window.runtime.BrowserOpenURL === "function") {
      window.runtime.BrowserOpenURL(url);
    } else {
      window.open(url, "_blank", "noopener,noreferrer");
    }
  });
}