// The client selects meanings and projects Rust reports; it never generates
// roots, applies affixes, parses a language or writes project state.
(() => {
  const el = (id) => document.querySelector(`#${id}`);
  const form = el("preview-form");
  const seed = el("preview-seed");
  const generate = el("generate-preview");
  const analyze = el("analyze-preview");
  const exporter = el("export-preview");
  let revision = 0;
  let busy = false;
  let report = null;
  let lexicon = [];

  function status(message, kind = "info") {
    el("preview-status").textContent = message;
    el("preview-status").dataset.kind = kind;
  }
  function invalidate(clearLexicon = false) {
    revision += 1;
    window.telystaAudio?.invalidate();
    window.telystaComparison?.invalidate();
    window.telystaImpact?.invalidate();
    window.telystaCanon?.invalidateIntent();
    window.telystaSoundDesign?.invalidateReport();
    report = null;
    exporter.disabled = true;
    el("sentence-result").hidden = true;
    el("analysis-result").hidden = true;
    el("history-result").hidden = true;
    el("analysis-status").textContent = "";
    el("preview-details").textContent = "";
    // Generated spellings also belong to the previous seed.
    if (clearLexicon) el("preview-lexicon").replaceChildren();
    status("输入已更改，请重新生成以查看当前结果。");
  }
  function predicateIsTransitive() {
    return lexicon.find((e) => e.id.Predicate === el("preview-predicate").value)?.transitive ?? true;
  }
  function updateObjectControls() {
    const transitive = predicateIsTransitive();
    el("preview-object").disabled = !transitive;
    el("preview-object-number").disabled = !transitive;
    el("swap-roles").disabled = !transitive;
  }
  function phrase(role) {
    return {
      noun: el(`preview-${role}`).value || (role === "subject" ? "Hunter" : "Child"),
      number: el(`preview-${role}-number`).value || "Singular",
    };
  }
  function request(withAnalysis, generation = window.telystaSoundDesign?.read()) {
    const question = el("preview-speech-act").value === "Question" && !window.telystaProject?.isOpen();
    return JSON.stringify({
      schemaVersion: question ? "telysta-language-preview-request.v5"
        : generation ? "telysta-language-preview-request.v4" : "telysta-language-preview-request.v3",
      ...(generation ? { generation } : {}),
      profile: el("preview-profile").value || "telysta-preview-agglutinative.v1",
      soundChanges: [1, 2, 3].map((i) => el(`history-step-${i}`).value).filter(Boolean),
      spellingMode: el("history-spelling").value || "Phonemic",
      rootSeed: seed.value, // Never pass u64 through a JavaScript Number.
      meaning: {
        subject: phrase("subject"),
        predicate: el("preview-predicate").value || "See",
        object: predicateIsTransitive() ? phrase("object") : null,
        polarity: el("preview-negative").checked ? "Negative" : "Positive",
        tense: el("preview-tense").value || "Present",
        speech_act: question ? "Question" : "Statement",
      },
      analyzeText: withAnalysis ? el("preview-analyze").value : null,
    });
  }
  function options(id, entries, key, fallback) {
    const select = el(id);
    const current = select.value || fallback;
    select.replaceChildren(...entries.map((entry) => {
      const option = document.createElement("option");
      option.value = entry.id[key];
      option.textContent = entry.gloss;
      return option;
    }));
    select.value = current;
  }
  function meaningText(m) {
    const noun = (n) => lexicon.find((e) => e.id.Noun === n)?.gloss || n;
    const describe = (p) => `${noun(p.noun)}（${p.number === "Plural" ? "复数" : "单数"}）`;
    const verb = lexicon.find((e) => e.id.Predicate === m.predicate)?.gloss || m.predicate;
    return `${m.speech_act === "Question" ? "询问是否成立\n" : ""}主语：${describe(m.subject)}；动作：${verb}${m.object ? `；宾语：${describe(m.object)}` : ""}；${m.polarity === "Negative" ? "否定" : "肯定"}；${m.tense === "Past" ? "过去" : "现在"}`;
  }
  function render(data) {
    if (!["telysta-language-preview-report.v1", "telysta-language-preview-report.v2", "telysta-language-preview-report.v3", "telysta-language-preview-report.v4", "telysta-language-preview-report.v5"].includes(data.schemaVersion)) {
      throw new Error("不支持的语言预览报告版本。");
    }
    if (data.schemaVersion === "telysta-language-preview-report.v4" && !data.soundDesign) throw new Error("声音设计报告缺失，请重新生成。");
    lexicon = data.lexicon;
    const nouns = lexicon.filter((e) => e.id.Noun);
    options("preview-subject", nouns.filter((e) => e.animate), "Noun", "Hunter");
    options("preview-object", nouns, "Noun", "Child");
    options("preview-predicate", lexicon.filter((e) => e.id.Predicate), "Predicate", "See");
    updateObjectControls();
    el("workbench").hidden = false;
    el("preview-lexicon").replaceChildren(...lexicon.map((entry) => {
      const row = document.createElement("tr");
      for (const value of [entry.spelling, entry.gloss]) {
        const cell = document.createElement("td");
        cell.textContent = value;
        row.append(cell);
      }
      if (entry.pronunciation && entry.ancestorSpelling) {
        const detail = document.createElement("small");
        detail.textContent = `祖语 ${entry.ancestorSpelling} · 当前 /${entry.pronunciation}/`;
        row.children[0].append(detail);
      }
      return row;
    }));
    for (const field of ["surface", "phonemic", "segmentation", "gloss"]) {
      el(`preview-${field}`).textContent = data.sentence[field];
    }
    el("preview-meaning").textContent = meaningText(data.sentence.analysis.meaning);
    el("sentence-result").hidden = false;
    el("preview-details").textContent = JSON.stringify({
      profile: data.profile, rootSeed: data.rootSeed, previewSha256: data.previewSha256,
      analysis: data.sentence.analysis, history: data.history,
      ...(data.soundDesign ? { soundDesign: data.soundDesign } : {}),
    }, null, 2);
    if (data.analyzed) {
      const ok = data.analyzed.status === "ok";
      el("analysis-status").textContent = ok ? "已从文本识别句子结构。" : data.analyzed.code === "ambiguous_surface"
        ? "这段文本有多种合法解释，无法唯一确定意义。同音合流保留了不同词项；可比较祖语或使用保守拼写。"
        : `无法分析：${data.analyzed.code}。请核对词序、词项和词缀。`;
      el("analysis-status").dataset.kind = ok ? "success" : "error";
      el("analysis-result").hidden = !ok;
      if (ok) {
        const sentence = data.analyzed.sentence;
        el("analysis-result").textContent = `${sentence.surface}\n${sentence.segmentation}\n${sentence.gloss}\n${meaningText(sentence.analysis.meaning)}`;
      }
    }
    if (data.history) {
      el("history-result").hidden = false;
      el("history-before").textContent = data.history.ancestorSentence.surface;
      el("history-after").textContent = data.sentence.surface;
      el("history-pronunciation").textContent = `/${data.sentence.phonemic}/`;
      el("history-replay").textContent = data.history.replayVerified ? "从 seed 与规则顺序重新计算，结果一致" : "重放未通过";
      const hits = new Map();
      for (const { stage, effects } of data.history.trace) {
        hits.set(stage, (hits.get(stage) ?? 0) + effects.length);
      }
      el("history-step-summary").textContent = [...hits].sort(([a], [b]) => a - b).map(([stage, count]) =>
        `第 ${stage + 1} 步${count ? `改变 ${count} 处` : "没有命中"}`).join(" · ");
      el("history-trace").replaceChildren(...data.history.trace.map((trace) => {
        const row = document.createElement("tr");
        const hits = trace.effects.map((e) => `词素 ${e.morphIndex + 1} · 原位置 ${e.sourceOffset + 1}`).join("；") || "无命中";
        for (const value of [`${trace.wordIndex + 1} / ${trace.stage + 1}`, trace.ruleId, `${trace.before} → ${trace.after}`, hits]) {
          const cell = document.createElement("td"); cell.textContent = value; row.append(cell);
        }
        return row;
      }));
    }
    report = data;
    window.telystaSoundDesign?.renderReport(data.soundDesign);
    exporter.disabled = false;
    window.telystaAudio?.setAvailable(!!window.telystaProject?.isOpen());
  }
  async function run(withAnalysis) {
    if (busy) return;
    const failure = (error) => {
      const message = error?.message || String(error);
      if (withAnalysis) {
        el("analysis-status").textContent = message;
        el("analysis-status").dataset.kind = "error";
      } else status(message, "error");
    };
    const wizardView = window.telystaWizard?.currentView();
    const currentRevision = revision;
    let requestJson;
    try { requestJson = request(withAnalysis); }
    catch (error) { failure(error); return; }
    busy = true;
    report = null;
    generate.disabled = true;
    window.telystaWizard?.setBusy(true);
    analyze.disabled = true;
    exporter.disabled = true;
    el("sentence-result").hidden = true;
    el("analysis-result").hidden = true;
    el("history-result").hidden = true;
    el("analysis-status").textContent = "";
    el("preview-details").textContent = "";
    status("正在本地生成并检验语言…", "busy");
    try {
      const invoke = window.__TAURI__?.core?.invoke;
      if (!invoke) throw new Error("请在 Telysta 桌面客户端中使用语言预览。");
      const response = window.telystaProject?.isOpen()
        ? await window.telystaProject.query(JSON.parse(requestJson))
        : await invoke("preview_language", { requestJson });
      if (revision !== currentRevision) return;
      render(response.data);
      if (!withAnalysis) window.telystaWizard?.advancePreview(wizardView);
      status(window.telystaProject?.isOpen() ? "已从保存的语言修订生成句子与说明。" : "语言已生成。你可以调整句子、检查结构，或导出说明。");
    } catch (error) {
      if (revision === currentRevision) failure(error);
    } finally {
      busy = false;
      generate.disabled = false;
      window.telystaWizard?.setBusy(false);
      analyze.disabled = false;
    }
  }
  form.addEventListener("submit", (event) => event.preventDefault());
  form.addEventListener("input", () => { invalidate(); updateObjectControls(); });
  seed.addEventListener("input", () => invalidate(true));
  el("preview-profile").addEventListener("input", () => { invalidate(true); profileHelp(); });
  for (const id of ["history-step-1", "history-step-2", "history-step-3", "history-spelling"]) {
    el(id).addEventListener("input", () => invalidate(true));
  }
  el("preview-analyze").addEventListener("input", () => invalidate());
  generate.addEventListener("click", () => run(false));
  analyze.addEventListener("click", () => run(true));
  el("swap-roles").addEventListener("click", () => {
    if (!predicateIsTransitive()) return;
    const object = el("preview-object").value;
    if (!lexicon.some((e) => e.id.Noun === object && e.animate)) {
      status("此方案的主语必须是有生词项，请先更换宾语。", "error");
      return;
    }
    for (const suffix of ["", "-number"]) {
      const a = el(`preview-subject${suffix}`);
      const b = el(`preview-object${suffix}`);
      [a.value, b.value] = [b.value, a.value];
    }
    invalidate();
  });
  exporter.addEventListener("click", () => {
    if (!report || busy) return;
    const url = URL.createObjectURL(new Blob([report.manualMarkdown], { type: "text/markdown;charset=utf-8" }));
    const link = document.createElement("a");
    link.href = url;
    link.download = `telysta-language-${report.rootSeed}.md`;
    document.body.append(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  });
  window.telystaPreview = {
    request: () => JSON.parse(request(true)),
    inspectSoundDesign(generation) {
      return window.__TAURI__.core.invoke("preview_language", { requestJson: request(false, generation) });
    },
    invalidate: () => invalidate(true),
    refresh: () => run(false),
    resetDraft() {
      seed.value = seed.defaultValue;
      el("preview-profile").selectedIndex = 0;
      profileHelp();
      for (const [field, value] of Object.entries({subject: "Hunter", object: "Child", predicate: "See", "subject-number": "Singular", "object-number": "Singular", tense: "Present", "speech-act": "Statement", analyze: ""})) {
        el(`preview-${field}`).value = value;
      }
      el("preview-negative").checked = false;
      for (const id of ["history-step-1", "history-step-2", "history-step-3", "history-spelling"] ) el(id).selectedIndex = 0;
      el("workbench").hidden = true;
      lexicon = [];
      invalidate(true);
    },
    setProject(open, rootSeed, profile) {
      invalidate(true);
      if (open) seed.value = rootSeed;
      if (open) el("preview-profile").value = profile;
      el("preview-profile").disabled = open;
      el("preview-speech-act").disabled = open;
      if (open) el("preview-speech-act").value = "Statement";
      profileHelp();
      seed.disabled = open;
      for (const id of ["history-step-1", "history-step-2", "history-step-3", "history-spelling"]) {
        el(id).disabled = open;
      }
      el("preview-history-controls").hidden = open;
      el("workspace-refresh-history").hidden = open;
      el("history-controls-help").textContent = open
        ? "这里显示当前样句在已保存变化链中的演化。"
        : "依次选择音变，再更新预览。合流可能让句子出现多种解释。";
      generate.textContent = open ? "更新句子" : "生成语言";
      el("export-context").textContent = open
        ? "说明来自当前保存的语言修订，并区分样例的来源与当前分析。"
        : "当前是内存预览。打开或创建档案后，可以保存修订与样例。词汇与规则是明确的创作选择，语音播放将在后续阶段加入。";
    },
  };
  function profileHelp() {
    el("profile-help").textContent = el("preview-profile").value === "telysta-isolating-svo.v1"
      ? "主语、动作、宾语，类似「猎人 看 孩子」。复数 mu 和过去 ta 各用一个独立的词。"
      : "主语、宾语、动作，类似「猎人 孩子 看」。复数 -mi 和过去 -ta 分别附在名词和动词后。";
  }
})();
