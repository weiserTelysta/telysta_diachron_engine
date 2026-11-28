// Render the Rust catalog and transmit author choices. No root generation,
// grammar table, frequency calculation or project writer lives here.
(() => {
  const el = (id) => document.querySelector(`#${id}`);
  const clone = (value) => value == null ? null : JSON.parse(JSON.stringify(value));
  const stable = (value) => value && typeof value === "object"
    ? `{${Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${stable(value[key])}`).join(",")}}`
    : JSON.stringify(value);
  let catalog = null;
  let projectOpen = false;
  let savedGeneration = null;
  let draft = null;
  let draftFields = null;
  let writeBusy = false;
  let loading = false;
  let latestReport = null;
  let modalActive = false;
  let editSession = null;
  const phones = new Map(), shapes = new Map();
  const mode = el("sound-preset");
  const dialog = el("sound-design-panel");
  const soundPages = ["inventory", "shapes", "distribution"];
  function status(text, kind = "info") {
    el("sound-design-status").textContent = text;
    el("sound-design-status").dataset.kind = kind;
  }
  function invalidateReport() {
    latestReport = null;
    el("sound-shape-summary").textContent = "";
    renderDistribution(editSession?.report);
  }
  function configured() { return projectOpen ? !!savedGeneration : mode.value !== "legacy" && !!mode.value; }
  function updateControls() {
    mode.disabled = !catalog || projectOpen || writeBusy;
    const hasFields = configured() || !!editSession;
    el("sound-config-fields").hidden = !hasFields;
    el("sound-page-inventory").hidden = !hasFields;
    el("sound-page-shapes").hidden = !hasFields;
    for (const rows of [phones, shapes]) for (const { enabled, weight } of rows.values()) {
      enabled.disabled = !catalog || !hasFields || projectOpen || writeBusy || !!editSession?.pending;
      weight.disabled = enabled.disabled || !enabled.checked;
    }
    for (const id of ["sound-apply", "sound-check"]) {
      el(id).hidden = projectOpen || !editSession;
      el(id).disabled = !editSession || writeBusy || !!editSession.pending;
    }
    el("sound-cancel").textContent = editSession ? "取消" : "关闭";
    el("sound-reload").disabled = loading;
    window.telystaWizard?.refreshSoundChoices();
  }
  function readFields() {
    const values = (rows) => Object.fromEntries([...rows].filter(([, row]) => row.enabled.checked).map(([id, row]) => {
      const value = Number(row.weight.value);
      if (!row.weight.value.trim() || !Number.isInteger(value) || value < catalog.minWeight || value > catalog.maxWeight) {
        throw new Error(`请为 ${id} 填写 ${catalog.minWeight}–${catalog.maxWeight} 的整数权重。`);
      }
      return [id, value];
    }));
    return { schemaVersion: catalog.defaultGeneration.schemaVersion, phonemes: values(phones), rootShapes: values(shapes) };
  }
  function read() {
    if (projectOpen) return clone(savedGeneration);
    if (editSession) return clone(editSession.generation);
    if (!configured()) return null;
    if (!catalog) throw new Error("声音参数目录尚未加载，请重试。");
    return readFields();
  }
  function matching(generation) {
    return catalog?.presets.find((preset) => stable(preset.generation) === stable(generation));
  }
  function describe(generation) {
    const preset = matching(generation);
    el("sound-preset-description").textContent = generation
      ? preset?.description || "自定义参数。未勾选的音不参与祖语生成；相对权重不承诺精确词频。"
      : "经典词根为辅音＋元音＋辅音＋元音。选择北方语预设可尝试词尾辅音和辅音连缀。";
    status(projectOpen
      ? generation ? "已保存的祖语参数；此档案中固定。后继音变的实际音段另列。" : "此档案使用原有限生成方案，未添加声音配置。"
      : generation ? "参数用于祖语的完整词形；语法冲突与候选空间由生成器检验。" : "可选择创作预设，再按你的偏好修改。");
  }
  function fillParameters(generation) {
    if (!catalog) return;
    const values = generation || catalog.defaultGeneration;
    for (const [rows, key] of [[phones, "phonemes"], [shapes, "rootShapes"]]) {
      for (const [id, row] of rows) {
        row.enabled.checked = Object.hasOwn(values[key], id);
        row.weight.value = String(values[key][id] ?? catalog.minWeight);
      }
    }
  }
  function populate(generation) {
    if (!catalog) return;
    fillParameters(generation);
    mode.value = generation ? matching(generation)?.id || "custom" : "legacy";
    describe(generation);
    updateControls();
  }
  function snapshotFields() {
    return {
      mode: mode.value,
      phones: [...phones].map(([id, row]) => [id, row.enabled.checked, row.weight.value]),
      shapes: [...shapes].map(([id, row]) => [id, row.enabled.checked, row.weight.value]),
    };
  }
  function restoreFields(snapshot) {
    for (const [rows, values] of [[phones, snapshot.phones], [shapes, snapshot.shapes]]) {
      for (const [id, enabled, weight] of values) {
        const row = rows.get(id);
        if (!row) continue;
        row.enabled.checked = enabled;
        row.weight.value = weight;
      }
    }
    mode.value = snapshot.mode;
    try { describe(read()); } catch { status("已恢复尚未完整的自定义参数，请修正整数权重。", "error"); }
    updateControls();
  }
  function edited() {
    if (projectOpen || writeBusy) return;
    if (editSession) {
      editSession.changed = true;
      editSession.report = null;
      renderDistribution(null);
      status("修改已暂存，可以先试算分布。");
      updateControls();
      return;
    }
    let generation = null;
    try { generation = readFields(); } catch { /* Preserve invalid input for correction. */ }
    mode.value = matching(generation)?.id || "custom";
    describe(generation);
    if (!generation) status("自定义参数尚未完整，请填写有效的整数权重。", "error");
    updateControls();
    window.telystaPreview?.invalidate();
  }
  function showSoundPage(page) {
    dialog.dataset.soundPage = page;
    for (const item of soundPages) el(`sound-page-${item}`).setAttribute("aria-pressed", String(item === page));
  }
  function renderDistribution(report) {
    const available = !!report && !!catalog;
    el("sound-distribution").hidden = !available;
    el("sound-no-distribution").hidden = available;
    el("sound-no-distribution").textContent = editSession
      ? "点击「试算分布」，查看当前参数生成的 20 个词根。"
      : "生成词句后，这里会显示实际音段分布。";
    const counts = el("sound-counts");
    counts.replaceChildren();
    if (!available) return;
    const distribution = Object.entries(report.rootShapeCounts)
      .filter(([, count]) => count > 0).map(([shape, count]) => `${shape} ${count} 个`).join("、");
    el("sound-distribution-summary").textContent = `${distribution}。候选空间 ${report.rootCandidateCount.toLocaleString("zh-CN")}；全范式计数不代表篇章词频。`;
    for (const sound of catalog.sounds) {
      const row = document.createElement("tr");
      for (const value of [`/${sound.symbol}/`, report.configuration.phonemes[sound.id] ?? "排除", report.rootPhoneCounts[sound.id], report.ancestralParadigmPhoneCounts[sound.id], report.currentParadigmPhoneCounts[sound.id]]) {
        const cell = document.createElement("td"); cell.textContent = String(value); row.append(cell);
      }
      counts.append(row);
    }
  }
  function beginSoundEdit() {
    if (!catalog || projectOpen || editSession) return;
    let generation = null;
    try { generation = read(); } catch { /* Preserve unfinished weights when opening. */ }
    editSession = { original: snapshotFields(), generation, changed: !configured(), report: null, pending: false };
    if (!configured()) {
      fillParameters(catalog.defaultGeneration);
      status("应用后会使用自定义声音参数。");
    }
    updateControls();
  }
  async function inspectEdits(apply) {
    const session = editSession;
    if (!session || session.pending || writeBusy) return;
    let generation;
    try { generation = readFields(); } catch (error) { status(error.message, "error"); return; }
    session.pending = true;
    status("正在试算词根和音段分布…");
    updateControls();
    try {
      if (!session.report) {
        const response = await window.telystaPreview.inspectSoundDesign(generation);
        if (session !== editSession) return;
        const report = response.data?.soundDesign;
        if (!report || stable(report.configuration) !== stable(generation)) throw new Error("声音报告不匹配，请重新试算。");
        session.report = report;
      }
      if (apply) {
        editSession = null;
        populate(generation);
        if (stable(session.generation) !== stable(generation)) window.telystaPreview.invalidate();
        dialog.close();
      } else {
        renderDistribution(session.report);
        showSoundPage("distribution");
        status("试算完成。选择「应用修改」更新当前设计。", "success");
      }
    } catch (error) {
      if (session !== editSession) return;
      const profile = catalog.profiles.find((item) => item.id === el("preview-profile").value);
      const missing = error?.code === "invalid_sound_design" && catalog.sounds.filter(({ id }) =>
        profile?.grammarRequirements[id] && !Object.hasOwn(generation.phonemes, id));
      if (missing?.length) {
        showSoundPage("inventory");
        status(`当前语法需要 ${missing.map(({ symbol }) => `/${symbol}/`).join("、")}。请重新勾选这些音素。`, "error");
      } else status(error?.message || String(error), "error");
    } finally {
      session.pending = false;
      updateControls();
    }
  }
  function field(id, label, description, target, rows) {
    const row = document.createElement("div"); row.className = "sound-option";
    const text = document.createElement("label");
    const enabled = document.createElement("input"); enabled.type = "checkbox"; enabled.id = `sound-enabled-${id}`;
    const name = document.createElement("span"); name.textContent = label;
    text.append(enabled, name);
    const detail = document.createElement("small"); detail.textContent = description; text.append(detail);
    const weight = document.createElement("input"); weight.type = "number";
    weight.id = `sound-weight-${id}`; weight.min = String(catalog.minWeight); weight.max = String(catalog.maxWeight); weight.step = "1";
    weight.ariaLabel = `${label} 相对权重`;
    enabled.addEventListener("input", edited); weight.addEventListener("input", edited);
    row.append(text, weight); el(target).append(row); rows.set(id, { enabled, weight, detail });
  }
  function grammarNotes() {
    if (!catalog) return;
    const profile = catalog.profiles.find((item) => item.id === el("preview-profile").value);
    const names = { Plural: "复数", Past: "过去时", Negation: "否定" };
    for (const sound of catalog.sounds) {
      const reasons = profile?.grammarRequirements[sound.id];
      phones.get(sound.id).detail.textContent = `${sound.description}${reasons ? ` · 当前语法需要：${reasons.map((r) => names[r] || r).join("、")}` : ""}`;
    }
  }
  async function load() {
    if (loading) return;
    loading = true; updateControls();
    try {
      const invoke = window.__TAURI__?.core?.invoke;
      if (!invoke) throw new Error("请在桌面客户端加载声音参数。");
      const response = await invoke("language_creation_options", { requestJson: JSON.stringify({ schemaVersion: "telysta-language-creation-options-request.v1" }) });
      const data = response.data;
      if (data.schemaVersion !== "telysta-language-creation-options-response.v1" || !data.defaultGeneration) throw new Error("不支持的声音参数目录。");
      catalog = data;
      phones.clear(); shapes.clear();
      for (const id of ["sound-phones", "sound-vowels", "sound-shapes"]) el(id).replaceChildren();
      const option = (value, label) => { const item = document.createElement("option"); item.value = value; item.textContent = label; return item; };
      mode.replaceChildren(option("legacy", "经典词根 · CVCV（如 saka）"), ...catalog.presets.map((p) => option(p.id, p.label)), option("custom", "自定义声音参数"));
      let vowels = 0;
      for (const sound of catalog.sounds) {
        if (sound.isVowel) vowels++;
        field(sound.id, `/${sound.symbol}/`, sound.description, sound.isVowel ? "sound-vowels" : "sound-phones", phones);
      }
      el("sound-inventory-summary").textContent = `当前可选 ${catalog.sounds.length - vowels} 个辅音和 ${vowels} 个元音。语法所需的音已注明。`;
      for (const shape of catalog.rootShapes) field(shape, shape, "裸词根构型", "sound-shapes", shapes);
      populate(projectOpen ? savedGeneration : draft);
      grammarNotes();
      if (latestReport) window.telystaSoundDesign.renderReport(latestReport);
      if (modalActive) beginSoundEdit();
      el("sound-reload").hidden = true;
    } catch (error) {
      status(error?.message || String(error), "error"); el("sound-reload").hidden = false;
    } finally { loading = false; updateControls(); }
  }
  mode.addEventListener("input", () => {
    if (projectOpen || writeBusy || !catalog) return;
    const selected = mode.value;
    let generation = null;
    if (selected !== "legacy") {
      generation = catalog.presets.find((p) => p.id === selected)?.generation;
      if (!generation) {
        try { generation = readFields(); } catch { generation = catalog.defaultGeneration; }
      }
    }
    populate(generation); window.telystaPreview?.invalidate();
  });
  el("preview-profile").addEventListener("input", grammarNotes);
  el("sound-reload").addEventListener("click", load);
  el("open-sound-design").addEventListener("click", () => {
    if (modalActive) return;
    modalActive = true;
    beginSoundEdit();
    showSoundPage(!catalog || (projectOpen && !savedGeneration) ? "distribution" : "inventory");
    renderDistribution(!editSession?.changed ? latestReport : null);
    dialog.showModal();
    el("sound-dialog-title").focus();
  });
  for (const page of soundPages) el(`sound-page-${page}`).addEventListener("click", () => showSoundPage(page));
  el("sound-apply").addEventListener("click", () => inspectEdits(true));
  el("sound-check").addEventListener("click", () => inspectEdits(false));
  el("sound-cancel").addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => {
    modalActive = false;
    const session = editSession;
    editSession = null;
    if (session) restoreFields(session.original);
    renderDistribution(latestReport);
    el("open-sound-design").focus({ preventScroll: true });
  });
  window.telystaSoundDesign = {
    read, configured, invalidateReport,
    selectDefault() {
      const recommended = catalog?.presets.find((preset) => preset.id === "varied.v1");
      populate(recommended?.generation ?? null);
      grammarNotes();
      window.telystaPreview?.invalidate();
    },
    setBusy(value) { writeBusy = value; updateControls(); },
    setProject(open, generation) {
      if (open && !projectOpen) {
        try { draft = read(); } catch { draft = null; }
        draftFields = snapshotFields();
      }
      projectOpen = open; savedGeneration = open ? clone(generation) : null;
      populate(open ? savedGeneration : draft);
      if (!open && catalog && draftFields) restoreFields(draftFields);
      grammarNotes(); invalidateReport();
    },
    renderReport(report) {
      invalidateReport();
      if (!report) {
        el("sound-shape-summary").textContent = "祖语词根全部为 CVCV。换 Seed 可换一组词形，换预设可改变构型。";
        return;
      }
      const counts = Object.entries(report.rootShapeCounts).filter(([, count]) => count > 0);
      el("sound-shape-summary").textContent = `祖语词根构型（C 为辅音，V 为元音）\n${counts.map(([shape, count]) => `${shape} ${count} 个`).join("、")}`;
      latestReport = report;
      if (!catalog) { el("sound-design-status").textContent = "参数目录尚未加载；完整声音报告仍在语言说明中。"; return; }
      renderDistribution(editSession?.report ?? (!editSession?.changed ? latestReport : null));
    },
    ready: load(),
  };
})();
