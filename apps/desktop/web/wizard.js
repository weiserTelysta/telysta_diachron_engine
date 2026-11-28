// Navigation and locally remembered project paths. Opening and saving still
// use the same validated Rust project workflow.
(() => {
  const el = (id) => document.getElementById(id);
  const main = document.querySelector("main");
  const recentKey = "telysta.recent-projects.v1";
  const pages = {
    home: {}, open: { heading: "打开已有档案", back: "home" },
    save: { heading: "保存祖语设置", back: "result" }, workspace: {},
    sounds: { heading: "设计语言", back: "home", step: 0 },
    sentence: { heading: "写下第一句话", back: "sounds", step: 1 },
    result: { heading: "你的语言", back: "sentence", step: 2 },
  };
  const steps = [...document.querySelectorAll("#wizard-progress li")];
  let starting = false;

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
        show("open");
        el("finite-root").value = path;
        el("finite-open").click();
      });
      row.append(button);
      return row;
    }));
  }

  function show(requested, push = true) {
    let view = Object.hasOwn(pages, requested) ? requested : "home";
    if (view === "workspace" && !window.telystaProject?.isOpen()) view = "open";
    if (view === "save" && el("sentence-result").hidden && el("workbench").hidden) view = "home";
    if ((view === "sentence" || view === "result") && el("workbench").hidden) view = "sounds";
    if (view === "result" && el("sentence-result").hidden) view = "sentence";
    if (push && view !== main.dataset.view) history.pushState({ telystaView: view }, "");
    if (view !== main.dataset.view && el("sound-design-panel").open) el("sound-design-panel").close();
    const page = pages[view];
    main.dataset.view = view;
    selectPage(view === "workspace" ? "projects" : "language");
    el("wizard-header").hidden = !page.heading;
    el("wizard-footer").hidden = view !== "sentence" && view !== "result";
    el("wizard-progress").hidden = page.step === undefined;
    steps.forEach((step, index) => {
      step.toggleAttribute("data-complete", index < page.step);
      if (index === page.step) step.setAttribute("aria-current", "step");
      else step.removeAttribute("aria-current");
    });
    el("wizard-review").hidden = view !== "result";
    if (view === "result") {
      el("review-profile").textContent = el("preview-profile").selectedOptions[0].textContent.split(" · ")[0];
      el("review-preset").textContent = el("sound-preset").selectedOptions[0]?.textContent || "";
      el("review-seed").textContent = el("preview-seed").value;
    }
    el("wizard-heading").textContent = page.heading || "";
    el("wizard-back").textContent = page.back === "home" ? "返回首页" : view === "save" ? "返回结果" : "返回上一步";
    el("generate-preview").textContent = view === "sounds" ? "下一步"
      : window.telystaProject?.isOpen() ? "更新句子" : "生成语言";
    if (view === "home") renderRecent();
    const heading = page.heading ? el("wizard-heading") : el(view === "home" ? "landing-title" : "finite-title");
    if (push) {
      window.scrollTo(0, 0);
      heading.focus({ preventScroll: true });
    }
  }

  async function start() {
    if (starting || el("finite-open").disabled) return;
    starting = true;
    if (window.telystaProject?.isOpen()) el("finite-close").click();
    window.telystaPreview.resetDraft();
    await window.telystaSoundDesign.ready;
    window.telystaSoundDesign.selectDefault();
    show("sounds");
    starting = false;
  }

  function selectPage(page) {
    main.dataset.page = page;
    const heading = page === "history" ? "archive-history-title" : page === "samples" ? "archive-samples-title" : "finite-title";
    el("project-panel").setAttribute("aria-labelledby", heading);
    document.querySelectorAll(".workbench-nav button[data-page]").forEach((button) => {
      if (button.dataset.page === page) button.setAttribute("aria-current", "page");
      else button.removeAttribute("aria-current");
    });
  }

  document.querySelectorAll("[data-wizard-go]").forEach((button) => {
    button.addEventListener("click", () => show(button.dataset.wizardGo));
  });
  document.querySelectorAll("[data-wizard-start]").forEach((button) => button.addEventListener("click", start));
  el("wizard-home").addEventListener("click", () => show("home"));
  el("wizard-back").addEventListener("click", () => show(pages[main.dataset.view].back));
  el("finite-root").addEventListener("keydown", (event) => {
    if (event.key !== "Enter" || event.isComposing) return;
    if (main.dataset.view === "open") el("finite-open").click();
    if (main.dataset.view === "save") el("finite-create").click();
  });
  el("wizard-generate").addEventListener("click", () => window.telystaPreview.refresh());
  el("workspace-refresh-history").addEventListener("click", () => window.telystaPreview.refresh());
  document.querySelectorAll("button[data-page]").forEach((button) => {
    button.addEventListener("click", () => {
      selectPage(button.dataset.page);
      window.scrollTo(0, 0);
    });
  });
  window.addEventListener("popstate", (event) => {
    if (event.state?.telystaView) show(event.state.telystaView, false);
  });
  window.telystaWizard = {
    currentView: () => main.dataset.view,
    setBusy(busy) {
      el("wizard-generate").disabled = busy;
      el("workspace-refresh-history").disabled = busy;
    },
    advancePreview(from) {
      if (from !== main.dataset.view) return;
      if (from === "sounds") show("sentence");
      if (from === "sentence") show("result");
    },
    projectOpened(path, layer) {
      try { localStorage.setItem(recentKey, JSON.stringify([path, ...recent().filter((item) => item !== path)].slice(0, 6))); }
      catch { /* The archive is already open. Remembering its path is optional. */ }
      if (["open", "save"].includes(main.dataset.view)) show("workspace");
      if (main.dataset.view === "workspace" && layer) selectPage(layer);
    },
    showProjectPage(page) {
      if (main.dataset.view !== "workspace") return;
      selectPage(page);
      window.scrollTo(0, 0);
    },
    projectClosed() {
      if (main.dataset.view === "workspace") show("home");
    },
  };
  const initial = history.state?.telystaView || "home";
  history.replaceState({ telystaView: initial }, "");
  show(initial, false);
})();
