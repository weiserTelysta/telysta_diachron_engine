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
  const phones = new Map(), shapes = new Map();
  const mode = el("sound-preset");
  function status(text, kind = "info") {
    el("sound-design-status").textContent = text;
    el("sound-design-status").dataset.kind = kind;
  }
  function invalidateReport() {
    latestReport = null;
    el("sound-shape-summary").textContent = "";
    el("sound-distribution").hidden = true;
    el("sound-counts").replaceChildren();
  }
  function configured() { return projectOpen ? !!savedGeneration : mode.value !== "legacy" && !!mode.value; }
  function updateControls() {
    mode.disabled = !catalog || projectOpen || writeBusy;
    el("sound-config-fields").hidden = !configured();
    for (const rows of [phones, shapes]) for (const { enabled, weight } of rows.values()) {
      enabled.disabled = !catalog || !configured() || projectOpen || writeBusy;
      weight.disabled = enabled.disabled || !enabled.checked;
    }
    el("sound-reload").disabled = loading;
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
  function populate(generation) {
    if (!catalog) return;
    const values = generation || catalog.defaultGeneration;
    for (const [rows, key] of [[phones, "phonemes"], [shapes, "rootShapes"]]) {
      for (const [id, row] of rows) {
        row.enabled.checked = Object.hasOwn(values[key], id);
        row.weight.value = String(values[key][id] ?? catalog.minWeight);
      }
    }
    mode.value = generation ? matching(generation)?.id || "custom" : "legacy";
    describe(generation);
    updateControls();
  }
  function edited() {
    if (projectOpen || writeBusy) return;
    let generation = null;
    try { generation = readFields(); } catch { /* Preserve invalid input for correction. */ }
    mode.value = matching(generation)?.id || "custom";
    describe(generation);
    if (!generation) status("自定义参数尚未完整，请填写有效的整数权重。", "error");
    updateControls();
    window.telystaPreview?.invalidate();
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
      phones.clear(); shapes.clear(); el("sound-phones").replaceChildren(); el("sound-shapes").replaceChildren();
      const option = (value, label) => { const item = document.createElement("option"); item.value = value; item.textContent = label; return item; };
      mode.replaceChildren(option("legacy", "经典词根 · CVCV（如 saka）"), ...catalog.presets.map((p) => option(p.id, p.label)), option("custom", "自定义声音参数"));
      for (const sound of catalog.sounds) field(sound.id, `/${sound.symbol}/`, sound.description, "sound-phones", phones);
      for (const shape of catalog.rootShapes) field(shape, shape, "裸词根构型", "sound-shapes", shapes);
      populate(projectOpen ? savedGeneration : draft);
      grammarNotes();
      if (latestReport) window.telystaSoundDesign.renderReport(latestReport);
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
  window.telystaSoundDesign = {
    read, configured, invalidateReport,
    selectDefault() {
      const recommended = catalog?.presets.find((preset) => preset.id === "varied.v1");
      populate(recommended?.generation ?? null);
      window.telystaPreview?.invalidate();
    },
    setBusy(value) { writeBusy = value; updateControls(); },
    setProject(open, generation) {
      if (open && !projectOpen) {
        try { draft = read(); } catch { draft = null; }
        draftFields = { mode: mode.value, phones: [...phones].map(([id, row]) => [id, row.enabled.checked, row.weight.value]),
          shapes: [...shapes].map(([id, row]) => [id, row.enabled.checked, row.weight.value]) };
      }
      projectOpen = open; savedGeneration = open ? clone(generation) : null;
      populate(open ? savedGeneration : draft);
      if (!open && catalog && draftFields) {
        for (const [rows, values] of [[phones, draftFields.phones], [shapes, draftFields.shapes]]) {
          for (const [id, enabled, weight] of values) {
            const row = rows.get(id); if (row) { row.enabled.checked = enabled; row.weight.value = weight; }
          }
        }
        mode.value = draftFields.mode;
        try { describe(read()); } catch { status("已恢复尚未完整的自定义参数，请修正整数权重。", "error"); }
        updateControls();
      }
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
      el("sound-distribution").hidden = false;
      el("sound-distribution-summary").textContent = `候选空间 ${report.rootCandidateCount}；20个实际词根。权重是相对倾向，全范式计数不代表篇章词频。`;
      el("sound-counts").replaceChildren(...catalog.sounds.map((sound) => {
        const row = document.createElement("tr");
        for (const value of [`/${sound.symbol}/`, report.configuration.phonemes[sound.id] ?? "排除", report.rootPhoneCounts[sound.id], report.ancestralParadigmPhoneCounts[sound.id], report.currentParadigmPhoneCounts[sound.id]]) {
          const cell = document.createElement("td"); cell.textContent = String(value); row.append(cell);
        }
        return row;
      }));
    },
    ready: load(),
  };
})();
