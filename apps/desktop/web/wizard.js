// Navigation and locally remembered project paths. Opening and saving still
// use the same validated Rust project workflow.
(() => {
  const el = (id) => document.getElementById(id);
  const main = document.querySelector("main");
  const recentKey = "telysta.recent-projects.v1";
  const pages = {
    home: {}, projects: { heading: "创作档案", back: "home" }, workspace: {},
    sounds: { heading: "设计语言", back: "home", progress: "第 1 步，共 3 步" },
    sentence: { heading: "写下第一句话", back: "sounds", progress: "第 2 步，共 3 步" },
    result: { heading: "你的语言", back: "sentence", progress: "第 3 步，共 3 步" },
  };

  function recent() {
    try {
      const paths = JSON.parse(localStorage.getItem(recentKey) || "[]");
      return Array.isArray(paths) ? paths.filter((path) => typeof path === "string" && path.trim()).slice(0, 6) : [];
    } catch {
      return [];
    }
  }

  function renderRecent() {
    const paths = recent();
    el("recent-empty").hidden = paths.length > 0;
    el("recent-projects").replaceChildren(...paths.map((path) => {
      const row = document.createElement("li");
      const button = document.createElement("button");
      const label = document.createElement("strong");
      const directory = document.createElement("small");
      button.type = "button";
      label.textContent = path.replace(/[\\/]+$/, "").split(/[\\/]/).pop() || path;
      directory.textContent = path;
      button.append(label, directory);
      button.addEventListener("click", () => {
        if (el("finite-open").disabled) return;
        show("projects");
        el("finite-root").value = path;
        el("finite-open").click();
      });
      row.append(button);
      return row;
    }));
  }

  function show(requested, push = true) {
    let view = Object.hasOwn(pages, requested) ? requested : "home";
    if ((view === "sentence" || view === "result") && el("workbench").hidden) view = "sounds";
    if (view === "result" && el("sentence-result").hidden) view = "sentence";
    if (push && view !== main.dataset.view) history.pushState({ telystaView: view }, "");
    const page = pages[view];
    main.dataset.view = view;
    delete main.dataset.inspect;
    el("wizard-analyze").setAttribute("aria-expanded", "false");
    el("wizard-header").hidden = !page.heading;
    el("wizard-footer").hidden = !page.progress || view === "sounds";
    el("wizard-progress").textContent = page.progress || "";
    el("wizard-progress").hidden = !page.progress;
    el("wizard-heading").textContent = page.heading || "";
    el("wizard-back").textContent = page.back === "home" ? "返回首页" : "返回上一步";
    el("generate-preview").textContent = view === "sounds" ? "下一步"
      : window.telystaProject?.isOpen() ? "更新句子" : "生成语言";
    if (view === "home") renderRecent();
    const heading = page.heading ? el("wizard-heading") : el(view === "home" ? "landing-title" : "finite-title");
    if (push) {
      window.scrollTo(0, 0);
      heading.focus({ preventScroll: true });
    }
  }

  function start() {
    if (el("finite-open").disabled) return;
    if (window.telystaProject?.isOpen()) el("finite-close").click();
    const preset = el("sound-preset");
    preset.value = "legacy";
    preset.dispatchEvent(new Event("input", { bubbles: true }));
    window.telystaPreview.resetDraft();
    show("sounds");
  }

  document.querySelectorAll("[data-wizard-go]").forEach((button) => {
    button.addEventListener("click", () => show(button.dataset.wizardGo));
  });
  document.querySelectorAll("[data-wizard-start]").forEach((button) => button.addEventListener("click", start));
  el("wizard-home").addEventListener("click", () => show("home"));
  el("wizard-back").addEventListener("click", () => show(pages[main.dataset.view].back));
  el("wizard-generate").addEventListener("click", () => window.telystaPreview.refresh());
  el("wizard-analyze").addEventListener("click", () => {
    const expanded = main.dataset.inspect !== "true";
    main.dataset.inspect = String(expanded);
    el("wizard-analyze").setAttribute("aria-expanded", String(expanded));
    if (expanded) el("preview-analyze").focus();
  });
  window.addEventListener("popstate", (event) => {
    if (event.state?.telystaView) show(event.state.telystaView, false);
  });
  window.telystaWizard = {
    currentView: () => main.dataset.view,
    setBusy(busy) { el("wizard-generate").disabled = busy; },
    advancePreview(from) {
      if (from !== main.dataset.view) return;
      if (from === "sounds") show("sentence");
      if (from === "sentence") show("result");
    },
    projectOpened(path) {
      try { localStorage.setItem(recentKey, JSON.stringify([path, ...recent().filter((item) => item !== path)].slice(0, 6))); }
      catch { /* The archive is already open. Remembering its path is optional. */ }
      if (main.dataset.view === "projects") show("workspace");
    },
  };
  const initial = history.state?.telystaView || "home";
  history.replaceState({ telystaView: initial }, "");
  show(initial, false);
})();
