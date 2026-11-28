// Navigation and locally remembered project paths. Opening and saving still
// use the same validated Rust project workflow.
(() => {
  const el = (id) => document.getElementById(id);
  const main = document.querySelector("main");
  const recentKey = "telysta.recent-projects.v1";
  const pages = {
    home: {}, open: { heading: "打开已有档案", back: "home" },
    save: { heading: "保存祖语设置", back: "result" }, workspace: {},
    grammar: { heading: "选择语法", back: "home", step: 0 },
    seed: { heading: "填写种子", back: "grammar", step: 1 },
    sounds: { heading: "选择声音", back: "seed", step: 2 },
    sentence: { heading: "写下第一句话", back: "sounds", step: 3 },
    result: { heading: "第一句已生成", back: "sentence", step: 4 },
  };
  const steps = [...document.querySelectorAll("#wizard-progress li")];
  let starting = false;
  let seedEntered = false;
  const grammarCards = el("grammar-cards");
  const grammarSource = el("preview-profile");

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
    if (view === "sounds" && !seedEntered) view = "seed";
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
    el("wizard-next-action").hidden = view !== "result";
    document.querySelector('.workbench-nav button[data-page="language"]').textContent = view === "result" ? "结果" : "词句";
    el("compose-title").textContent = view === "result" ? "生成的例句" : "组合一句话";
    if (view === "result") {
      el("review-profile").textContent = el("preview-profile").selectedOptions[0].textContent.split(" · ")[0];
      el("review-preset").textContent = el("sound-preset").selectedOptions[0]?.textContent || "";
      el("review-seed").textContent = el("preview-seed").value;
    }
    el("wizard-heading").textContent = page.heading || "";
    el("wizard-back").textContent = page.back === "home" ? "返回首页" : view === "save" ? "返回结果" : "返回上一步";
    el("generate-preview").textContent = view === "sounds" ? "去写例句"
      : window.telystaProject?.isOpen() ? "更新句子" : "生成语言";
    if (view === "seed") {
      const input = el("wizard-seed-input");
      input.value = seedEntered ? el("preview-seed").value : input.defaultValue;
      el("wizard-seed-input").removeAttribute("aria-invalid");
      el("wizard-seed-error").hidden = true;
    }
    if (view === "grammar") {
      for (const radio of grammarCards.querySelectorAll("input")) radio.checked = radio.value === grammarSource.value;
    }
    if (view === "sounds") refreshSoundChoices();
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
    seedEntered = false;
    el("wizard-random-seed").hidden = true;
    await window.telystaSoundDesign.ready;
    window.telystaSoundDesign.selectDefault();
    show("grammar");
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
  function updateSource(select, value) {
    select.value = value;
    select.dispatchEvent(new Event("input", { bubbles: true }));
  }
  function refreshSoundChoices() {
    if (main.dataset.view !== "sounds") return;
    const source = el("sound-preset");
    const target = el("sound-card-options");
    const options = [...source.options];
    if (target.children.length !== options.length) {
      target.replaceChildren(...options.map((option) => {
        const label = document.createElement("label");
        const input = document.createElement("input");
        input.type = "radio";
        input.name = "wizard-sound";
        input.value = option.value;
        const title = document.createElement("span");
        title.textContent = option.textContent;
        label.append(input, title);
        return label;
      }));
    }
    for (const input of target.querySelectorAll("input")) {
      input.checked = input.value === source.value;
      input.disabled = source.disabled;
    }
  }
  grammarCards.addEventListener("change", (event) => updateSource(grammarSource, event.target.value));
  el("sound-card-options").addEventListener("change", (event) => updateSource(el("sound-preset"), event.target.value));

  document.querySelectorAll("[data-wizard-go]").forEach((button) => {
    button.addEventListener("click", () => show(button.dataset.wizardGo));
  });
  document.querySelectorAll("[data-wizard-start]").forEach((button) => button.addEventListener("click", start));
  el("wizard-home").addEventListener("click", () => show("home"));
  el("wizard-back").addEventListener("click", () => show(pages[main.dataset.view].back));
  el("wizard-seed-form").addEventListener("submit", (event) => {
    event.preventDefault();
    const input = el("wizard-seed-input");
    const value = input.value.trim();
    if (!/^(0|[1-9][0-9]{0,19})$/.test(value) || BigInt(value) > 18446744073709551615n) {
      input.setAttribute("aria-invalid", "true");
      const error = el("wizard-seed-error");
      error.textContent = "请输入 0 到 18446744073709551615 之间的整数，开头无需补零。";
      error.hidden = false;
      input.focus();
      return;
    }
    let applied = value;
    const notice = el("wizard-random-seed");
    if (value === "0") {
      const sample = new BigUint64Array(1);
      do { crypto.getRandomValues(sample); } while (sample[0] === 0n);
      applied = sample[0].toString();
      notice.textContent = `本次随机种子为 ${applied}。结果页会记录这个编号。`;
    }
    notice.hidden = value !== "0";
    const seed = el("preview-seed");
    if (seed.value !== applied) {
      seed.value = applied;
      seed.dispatchEvent(new Event("input", { bubbles: true }));
    }
    seedEntered = true;
    show("sounds");
  });
  el("finite-root").addEventListener("keydown", (event) => {
    if (event.key !== "Enter" || event.isComposing) return;
    if (main.dataset.view === "open") el("finite-open").click();
    if (main.dataset.view === "save") el("finite-create").click();
  });
  el("wizard-generate").addEventListener("click", () => window.telystaPreview.refresh());
  el("wizard-export").addEventListener("click", () => {
    const exportButton = el("export-preview");
    if (exportButton.disabled) selectPage("export");
    else exportButton.click();
  });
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
    refreshSoundChoices,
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
