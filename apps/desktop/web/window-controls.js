(() => {
  const appWindow = window.__TAURI__?.window?.getCurrentWindow();
  if (!appWindow) return;

  const controls = document.getElementById("window-controls");
  const status = document.getElementById("window-error");
  controls.hidden = false;
  for (const button of controls.querySelectorAll("button")) {
    button.addEventListener("click", async () => {
      status.hidden = true;
      try {
        await appWindow[button.dataset.windowAction]();
      } catch (error) {
        console.error("Window operation failed", error);
        status.textContent = "无法执行窗口操作，请重试。";
        status.hidden = false;
      }
    });
  }
})();
