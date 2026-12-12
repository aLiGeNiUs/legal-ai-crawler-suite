import { initDeveloperFooter } from "./components/footer.js";

async function loadBackendStatus() {
  const pill = document.getElementById("bridge-status");
  try {
    if (!window.go || !window.go.main || !window.go.main.App) {
      pill.textContent = "وضع المعاينة بدون Wails";
      return;
    }
    const status = await window.go.main.App.GetAppStatus();
    document.getElementById("m-edition").textContent = status.edition;
    document.getElementById("m-goversion").textContent = status.goVersion;
    document.getElementById("m-platform").textContent = `${status.os}/${status.arch} (${status.numCPU} CPU)`;
    document.getElementById("m-mem").textContent = `${status.memLimitMB} MB`;
    pill.textContent = "متصل بمحرك Go بنجاح";
  } catch (err) {
    pill.textContent = `خطأ في الجسر: ${err}`;
  }
}

document.addEventListener("DOMContentLoaded", () => {
  initDeveloperFooter();
  loadBackendStatus();
});