// A thin author client for the complete Rust lexical relation. This module
// selects typed inputs and renders reports; it has no language or ID algorithm.
(() => {
  const el = (id) => document.querySelector(`#${id}`);
  const api = () => window.telystaProject;
  let project = null, report = null, manual = null, candidate = null, comparison = null;
  let version = 0, serial = 0, reading = false, blocked = false, intentSnapshot = null, manualStamp = null;
  const choiceViews = new Map();
  function stable(value) {
    if (Array.isArray(value)) return `[${value.map(stable).join(",")}]`;
    if (value && typeof value === "object") return `{${Object.keys(value).sort().map((k) => `${JSON.stringify(k)}:${stable(value[k])}`).join(",")}}`;
    return JSON.stringify(value);
  }
  const equal = (a, b) => stable(a) === stable(b);
  function node(tag, text, className) {
    const n = document.createElement(tag);
    if (text !== undefined) n.textContent = text;
    if (className) n.className = className;
    return n;
  }
  function details(title, value) {
    const n = node("details", undefined, "trace-details");
    n.append(node("summary", title), node("pre", typeof value === "string" ? value : JSON.stringify(value, null, 2)));
    return n;
  }
  function status(text, kind = "info") {
    el("lexical-status").textContent = text; el("lexical-status").dataset.kind = kind;
  }
  function code(value) { return typeof value === "string" ? value : JSON.stringify(value); }
  function fill(id, rows, value, label, describe = null) {
    const select = el(id), previous = select.value;
    const choices = rows.map((row) => ({value: JSON.stringify(value(row)), label: label(row)}));
    select.replaceChildren(...choices.map((c) => { const o = node("option", c.label); o.value = c.value; return o; }));
    select.value = choices.some((c) => c.value === previous) ? previous : choices[0]?.value || "";
    if (describe) { choiceViews.set(id, {rows, value, describe}); showChoice(id); }
  }
  function showChoice(id) {
    const view = choiceViews.get(id); if (!view) return;
    let target = el(`${id}-detail`);
    if (!target) {
      target = node("div", undefined, "choice-detail"); target.id = `${id}-detail`;
      el(id).insertAdjacentElement("afterend", target);
    }
    const row = view.rows.find((r) => JSON.stringify(view.value(r)) === el(id).value);
    target.replaceChildren(...(row ? view.describe(row) : []));
    target.hidden = !row;
  }
  function excerpt(text) {
    const chars = Array.from(text); return chars.slice(0, 80).join("") + (chars.length > 80 ? "…" : "");
  }
  function senseDescription(s) {
    return [node("p", `义项定义：${s.definition}`), details("义项身份、词项及形成来源", {reference: s.reference, owner: s.owner, record: s.record})];
  }
  function selected(id) {
    const value = el(id).value;
    if (!value) throw new Error("请先选择报告中的词义或动作。");
    return JSON.parse(value);
  }
  function inputStamp() {
    return stable(editIds.concat(["lexical-canon-source", "lexical-canon-binding", "lexical-canon-reference"])
      .map((id) => [id, el(id).value, el(id).checked]));
  }
  function setManual(text) { manual = text; manualStamp = inputStamp(); }
  function active() { return !!report?.snapshot.lexicalEnabled; }
  function controls() {
    const available = !!project && !reading && !blocked;
    const writable = available && api()?.canWrite();
    for (const id of ["lexical-reload", "lexical-generate", "lexical-analyze", "lexical-compare"]) el(id).disabled = !available || !report;
    el("lexical-enable").disabled = !writable || active();
    el("lexical-preview-word").disabled = !writable || !active();
    el("lexical-try-formation").disabled = !available || !active() || el("lexical-formation").value === "root" || el("lexical-operation").value !== "coin";
    el("lexical-confirm-change").disabled = !writable || !candidate;
    el("lexical-export-impact").disabled = !available || !candidate;
    el("lexical-export").disabled = !available || !manual;
    el("lexical-export-comparison").disabled = !available || !comparison;
    const source = sourceRow();
    el("lexical-canon-confirm").disabled = !writable || !source || !intentSnapshot
      || report.canon.active.some((c) => c.confirmation.source.id === source.source.id)
      || (!active() && intentSnapshot.kind === "lexicalMeaning");
    for (const button of el("lexical-canon-active").querySelectorAll("button")) button.disabled = !writable;
    const operation = el("lexical-operation").value, formation = el("lexical-formation").value;
    el("lexical-owner-field").hidden = operation !== "sense";
    el("lexical-coin-fields").hidden = operation !== "coin";
    el("lexical-root-field").hidden = formation !== "root";
    el("lexical-compound-fields").hidden = formation !== "madeOf";
    el("lexical-derived-field").hidden = formation !== "subjectParticipantOf";
    el("lexical-animate-field").hidden = operation === "coin" && formation !== "root";
    for (const role of ["subject", "object"]) {
      const kind = el(`lexical-${role}-kind`).value;
      el(`lexical-${role}-sense`).disabled = blocked || kind === "subjectParticipantOf";
      el(`lexical-${role}-material`).disabled = blocked || kind !== "madeOf";
      el(`lexical-${role}-predicate`).disabled = blocked || kind !== "subjectParticipantOf";
    }
    el("lexical-object-fields").hidden = !predicate()?.transitive;
  }
  function invalidate() {
    version++; candidate = null; comparison = null; manual = null; manualStamp = null;
    for (const id of ["lexical-candidate", "lexical-result", "lexical-analysis-result", "lexical-comparison-result", "lexical-formation-result"]) el(id).hidden = true;
    for (const id of choiceViews.keys()) showChoice(id);
    refreshIntent(); controls();
  }
  async function run(action) {
    if (!project || reading || blocked) return;
    invalidate(); const v = version, task = ++serial, snapshot = project, stamp = inputStamp();
    const current = () => version === v && project === snapshot && serial === task && !blocked && inputStamp() === stamp;
    reading = true; controls(); status("正在读取同一保存快照并检验输入……");
    try { await action(current); }
    catch (error) { if (current()) status(error?.message || String(error), "error"); }
    finally { if (serial === task) { reading = false; controls(); } }
  }
  function formView(form) {
    const n = node("div");
    n.append(node("span", form.surface), node("small", `/${form.phonemic}/`), node("small", form.segmentation),
      node("small", `已登记同音伙伴 ${form.homophones.length} · 同形伙伴 ${form.homographs.length}`),
      details("词界、贡献与伙伴身份", form));
    return n;
  }
  function senseView(value) {
    if (value.kind === "gap") return node("p", `当前缺口：${code(value.code)}`, "comparison-gap");
    const n = node("div"), e = value.entry;
    n.append(node("p", `${e.label} · ${e.definition}`), node("h5", "单数"), formView(e.singular), node("h5", "复数"), formView(e.plural));
    return n;
  }
  function evaluation(view, title) {
    const n = node("article", undefined, "sample-card");
    n.append(node("h4", title));
    if (view.input.kind === "surfaceText") n.append(node("pre", view.input.text));
    if (view.sentence) n.append(node("p", view.sentence.surface, "surface"), node("p", `/${view.sentence.phonemic}/`, "phonemic"), node("p", view.sentence.segmentation));
    if (view.evaluation.kind === "gap") n.append(node("p", `当前表达／分析缺口：${code(view.evaluation.code)}`, "comparison-gap"));
    if (view.reading) n.append(node("p", view.reading.kind === "unique" ? "独立文本分析：可唯一识别。" : `独立文本分析缺口：${code(view.reading.code)}。生成结果不作为分析提示。`, view.reading.kind === "gap" ? "comparison-gap" : "muted"));
    n.append(details("原输入、历史位置与完整证据", view)); return n;
  }
  function intentView(intent) {
    if (intent.kind === "undecidedSpelling") return node("p", "仅保留拼写；含义和读音未决。");
    if (intent.kind === "sense") return senseView(intent.value);
    if (intent.kind === "meaning") return evaluation(intent.value, "作者关联意义的表达");
    const n = node("div"); n.append(node("p", intent.value.label), formView(intent.value.present), formView(intent.value.past)); return n;
  }
  function predicate() {
    return report?.catalog.predicates.find((p) => JSON.stringify(p.reference) === el("lexical-predicate").value);
  }
  function nominal(role) {
    const kind = el(`lexical-${role}-kind`).value;
    if (kind === "subjectParticipantOf") return {kind, predicate: selected(`lexical-${role}-predicate`)};
    if (kind === "madeOf") return {kind, head: selected(`lexical-${role}-sense`), material: selected(`lexical-${role}-material`)};
    return {kind: "sense", sense: selected(`lexical-${role}-sense`)};
  }
  function meaning() {
    if (!report) throw new Error("请先打开完整词汇档案。");
    const phrase = (role) => ({nominal: nominal(role), number: el(`lexical-${role}-number`).value});
    return {subject: phrase("subject"), predicate: selected("lexical-predicate"), object: predicate()?.transitive ? phrase("object") : null,
      polarity: el("lexical-negative").checked ? "Negative" : "Positive", tense: el("lexical-tense").value, speechAct: "Statement"};
  }
  function formation() {
    const kind = el("lexical-formation").value;
    if (kind === "madeOf") return {kind, head: selected("lexical-head"), material: selected("lexical-material")};
    if (kind === "subjectParticipantOf") return {kind, predicate: selected("lexical-derived-predicate")};
    const symbols = el("lexical-phones").value.trim().split(/\s+/);
    const phones = symbols.map((s) => {
      const sound = report.catalog.sounds.find((p) => p.symbol === s);
      if (!sound) throw new Error(`未识别音段 ${s}；请使用下方列出的音，并以空格分隔。`);
      return sound.segment;
    });
    return {kind: "root", phones, animate: el("lexical-animate").checked};
  }
  function sourceRow() {
    return report?.samples.find((s) => s.source.id === el("lexical-canon-source").value);
  }
  function binding() {
    const row = sourceRow(); if (!row) return null;
    const choice = el("lexical-canon-binding").value;
    if (choice === "source") return {kind: row.source.input.kind === "meaningRequest" ? "meaning" : "lexicalMeaning", meaning: row.source.input.meaning};
    if (choice === "undecidedSpelling") return {kind: choice};
    if (choice === "current") return {kind: "lexicalMeaning", meaning: meaning()};
    const ref = selected("lexical-canon-reference");
    if (ref.type === "predicate") return {kind: "lexeme", id: ref.reference};
    return active() ? {kind: "sense", id: ref.reference} : {kind: "lexeme", id: ref.reference.id};
  }
  function refreshIntent() {
    try { intentSnapshot = binding(); el("lexical-canon-intent").textContent = intentSnapshot ? JSON.stringify(intentSnapshot, null, 2) : ""; }
    catch (error) { intentSnapshot = null; el("lexical-canon-intent").textContent = error.message; }
    const selectedSense = intentSnapshot?.kind === "sense" ? report.catalog.senses.find((s) => equal(s.reference, intentSnapshot.id)) : null;
    const summary = intentSnapshot?.kind === "undecidedSpelling" ? "只保留拼写；没有声明含义或读音。"
      : intentSnapshot?.kind === "sense" ? `关联义项：${selectedSense ? `${selectedSense.label} — ${selectedSense.definition}` : "当前缺席"}。这是作者意图，原文的独立读法另列。`
      : intentSnapshot?.kind === "lexeme" ? "关联所选既有词项；原文的独立读法另列。"
      : intentSnapshot ? "保留所列意义请求；请核对精确结构后确认。" : "";
    el("lexical-canon-intent-summary").textContent = !active() && intentSnapshot?.kind === "lexicalMeaning"
      ? "此意义需要词汇层，请回到已启用分支后确认；原请求继续保留。" : summary;
    el("lexical-canon-reference").disabled = blocked || el("lexical-canon-binding").value !== "reference";
  }
  function selectSource() {
    const row = sourceRow(); el("lexical-canon-form").hidden = !row;
    el("lexical-canon-source-view").replaceChildren();
    if (row) {
      el("lexical-canon-source-view").append(evaluation(row.sourceView, "来源位置（保留）"), evaluation(row.currentView, "当前同一输入（独立求值）"));
      const choices = row.source.input.kind === "surfaceText"
        ? [{id: "undecidedSpelling", label: "仅保留拼写，含义与读音未决"}, {id: "reference", label: "关联所选义项或动作（作者意图）"}, ...(active() ? [{id: "current", label: "关联当前组合句子的意义（作者意图）"}] : [])]
        : [{id: "source", label: "保留这份材料原有的意义请求"}];
      fill("lexical-canon-binding", choices, (x) => x.id, (x) => x.label);
      // These few UI choice values are plain strings; references remain typed JSON.
      for (const o of el("lexical-canon-binding").children) o.value = JSON.parse(o.value);
      el("lexical-canon-binding").value = choices[0].id;
    }
    refreshIntent(); controls();
  }
  function renderCanon() {
    fill("lexical-canon-source", report.samples, (s) => s.source.id, (s) => s.source.input.kind === "surfaceText" ? s.source.input.text : `意义请求 · ${s.source.id}`);
    for (const o of el("lexical-canon-source").children) o.value = JSON.parse(o.value);
    if (report.samples.length && !report.samples.some((s) => s.source.id === el("lexical-canon-source").value)) el("lexical-canon-source").value = report.samples[0].source.id;
    const refs = report.catalog.senses.map((s, i) => ({type: "sense", reference: s.reference,
      label: `${s.label} · ${s.singular.surface} — ${excerpt(s.definition)} · 义项目录 ${i + 1}`, entry: s}))
      .concat(report.catalog.predicates.map((p) => ({type: "predicate", reference: p.reference, label: `${p.label} · ${p.present.surface}`, entry: p})));
    fill("lexical-canon-reference", refs, (r) => ({type: r.type, reference: r.reference}), (r) => r.label,
      (r) => r.type === "sense" ? senseDescription(r.entry) : [node("p", `${r.entry.label} · ${r.entry.transitive ? "需要宾语" : "不带宾语"}`), details("动作身份与完整形式", r.entry)]);
    el("lexical-canon-active").replaceChildren(...report.canon.active.map((c) => {
      const n = node("article", undefined, "sample-card"), confirmation = c.confirmation;
      n.append(node("h4", "当前有效确认"), evaluation(c.sourceView, "来源位置的原输入"), evaluation(c.currentSource, "当前原输入的读法"), node("h4", "作者意图（另列）"), intentView(c.intent), node("p", confirmation.at.reason), details("完整来源与确认", confirmation));
      const reason = document.createElement("input"); reason.className = "full-input"; reason.maxLength = 2048; reason.placeholder = "撤销这条确认的原因"; reason.setAttribute("aria-label", `撤销 ${confirmation.id} 的原因`);
      const revoke = node("button", "撤销确认并保留历史", "secondary"); revoke.type = "button";
      revoke.addEventListener("click", async () => {
        if (!api().canWrite() || !reason.value.trim()) { status("请等待当前操作完成，并填写撤销原因。", "error"); return; }
        try { await api().submitCanon({kind: "canonRevoke", id: confirmation.id}, reason.value, project.authorityHash); }
        catch (error) { status(error.message, "error"); }
      });
      n.append(reason, revoke); return n;
    }));
    el("lexical-canon-history").textContent = JSON.stringify(report.canon.decisions, null, 2);
    selectSource();
  }
  function renderCatalog() {
    const c = report.catalog;
    const senseLabel = (s) => `${s.label} · ${s.singular.surface} /${s.singular.phonemic}/ — ${excerpt(s.definition)} · 义项目录 ${c.senses.indexOf(s) + 1}`;
    for (const id of ["lexical-head", "lexical-material", "lexical-object-sense", "lexical-object-material", "lexical-subject-material"]) fill(id, c.senses, (s) => s.reference, senseLabel, senseDescription);
    fill("lexical-subject-sense", c.senses.filter((s) => s.animate), (s) => s.reference, senseLabel, senseDescription);
    for (const id of ["lexical-predicate", "lexical-derived-predicate", "lexical-subject-predicate", "lexical-object-predicate"]) fill(id, c.predicates, (p) => p.reference, (p) => `${p.label} · ${p.present.surface}`);
    const owners = c.senses.filter((s, i) => c.senses.findIndex((t) => equal(t.owner, s.owner)) === i);
    fill("lexical-owner", owners, (s) => s.owner,
      (s) => `${s.label} · ${s.singular.surface} /${s.singular.phonemic}/ — ${excerpt(s.definition)} · 词项目录 ${owners.indexOf(s) + 1}`,
      (s) => {
        const senses = c.senses.filter((t) => equal(t.owner, s.owner));
        return [node("p", `此词项已有义项：${senses.map((t) => `${t.label} — ${t.definition}`).join("；")}`), details("词项身份与全部义项来源", {owner: s.owner, senses})];
      });
    fill("lexical-compare-branch", project.branchContext.branches, (b) => b.id, (b) => b.label);
    for (const o of el("lexical-compare-branch").children) o.value = JSON.parse(o.value);
    el("lexical-compare-branch").value = project.branchContext.branches.find((b) => b.id !== project.branchContext.activeBranch)?.id || project.branchContext.activeBranch;
    el("lexical-phone-help").textContent = `可用音段：${c.sounds.map((s) => s.symbol).join(" ")}。新词根为当前阶段的读音，不重新应用形成前的音变。`;
    el("lexical-count").textContent = `${c.senses.length} 个义项 · ${owners.length} 个名词词项 · ${c.predicates.length} 个动作。义项不会按同音或同形合并。`;
    el("lexical-senses").replaceChildren(...c.senses.map((s) => {
      const row = node("tr"), title = node("th", s.label); title.append(node("small", s.definition), node("small", s.animate ? "语法上有生" : "语法上无生"), details("词项、义项及形成来源", {reference: s.reference, owner: s.owner, record: s.record}));
      row.append(title); for (const form of [s.singular, s.plural]) { const td = node("td"); td.append(formView(form)); row.append(td); } return row;
    }));
    el("lexical-predicates").replaceChildren(...c.predicates.map((p) => {
      const row = node("tr"), title = node("th", p.label); title.append(node("small", p.transitive ? "需要宾语" : "不带宾语")); row.append(title);
      for (const form of [p.present, p.past]) { const td = node("td"); td.append(formView(form)); row.append(td); } return row;
    }));
    renderCanon();
  }
  function changes(items) { return items.length ? items.map((s) => ({spelling: "拼写", pronunciation: "读音", segmentation: "切分", meaning: "意义", analysis: "分析"})[s] || s).join("、") : "无可见变化"; }
  function showImpact(data, operation, current) {
    const impact = data.lexical.impact;
    if (!impact || !equal(impact.proposedRequest, operation) || impact.before.historyHead !== project.historyHead
      || impact.before.stateSemanticHash !== project.stateSemanticHash) throw new Error("候选与当前请求或保存位置不匹配，请重新预览。");
    candidate = {operation, manual: data.manualMarkdown, version, project, stamp: inputStamp()};
    const views = el("lexical-impact-views"); views.replaceChildren();
    el("lexical-impact-summary").textContent = `${impact.changedSenses} 个义项、${impact.changedPredicates} 个动作、${impact.changedSamples} 条样例及 ${impact.changedConfirmations} 条作者确认有变化。来源材料保持。`;
    if (impact.sentenceBefore) views.append(evaluation(impact.sentenceBefore, "当前意义 · 修改前"), evaluation(impact.sentenceAfter, "当前意义 · 候选后"));
    for (const s of impact.senses.filter((s) => s.changes.length)) {
      const card = node("article", undefined, "sample-card"); card.append(node("h4", `义项变化：${changes(s.changes)}`), node("h5", "修改前"), senseView(s.before), node("h5", "候选后"), senseView(s.after)); views.append(card);
    }
    for (const s of impact.samples.filter((s) => s.changes.length)) views.append(evaluation(s.before, `样例 · 修改前（${changes(s.changes)}）`), evaluation(s.after, "样例 · 候选后"));
    for (const c of impact.canon) {
      const card = node("article", undefined, "sample-card"); card.append(node("h4", `作者确认：${changes(c.changes)}`), evaluation(c.source_before, "原输入 · 修改前"), evaluation(c.source_after, "原输入 · 候选后"), node("h5", "关联意图 · 修改前"), intentView(c.intent_before), node("h5", "关联意图 · 候选后"), intentView(c.intent_after)); views.append(card);
    }
    views.append(details("全部词形、动作、样例及同一正式请求", impact));
    el("lexical-candidate").hidden = false; setManual(data.manualMarkdown);
    if (current()) status("候选已检验；查看影响后确认保存，或继续编辑。", "success"); controls();
  }
  async function preview(command, reason, current, witness = null) {
    const operation = api().prepare(command, reason);
    const data = await api().lexical({kind: "previewChange", request: operation, meaning: witness});
    if (current()) showImpact(data, operation, current);
  }
  el("lexical-enable").addEventListener("click", () => run(async (current) => {
    const catalog = await api().lexical({kind: "catalog"}); if (!current()) return;
    await preview({kind: "language", action: {kind: "enableLexicon", spec: catalog.lexical.catalog.enableSpec}, sampleChanges: []}, el("finite-reason").value.trim() || "作者显式启用可扩充词汇", current);
  }));
  el("lexical-preview-word").addEventListener("click", () => run(async (current) => {
    const label = el("lexical-label").value, definition = el("lexical-definition").value, reason = el("lexical-reason").value;
    if (!label.trim() || !definition.trim() || !reason.trim()) throw new Error("请填写义项名称、定义和创作原因。");
    const stableKey = crypto.randomUUID();
    const action = el("lexical-operation").value === "sense"
      ? {kind: "prepareSense", stableKey, owner: selected("lexical-owner"), label, definition, animate: el("lexical-animate").checked}
      : {kind: "prepareNoun", stableKey, formation: formation(), label, definition};
    const data = await api().lexical(action); if (!current()) return;
    if (!data.lexical.preparedCommand) throw new Error("Rust没有返回词条命令草稿。");
    await preview(data.lexical.preparedCommand, reason, current, meaning());
  }));
  el("lexical-try-formation").addEventListener("click", () => run(async (current) => {
    const expression = formation(); if (expression.kind === "root") throw new Error("自定词根请先预览新词条。");
    const data = await api().lexical({kind: "previewFormation", expression, number: "Singular"}); if (!current()) return;
    const f = data.lexical.formation, target = el("lexical-formation-result");
    target.replaceChildren(node("p", "临时构词，没有登记词项或义项。"), f.kind === "form" ? formView(f.form) : node("p", `构词缺口：${code(f.code)}`)); target.hidden = false; setManual(data.manualMarkdown); status("已试构词；没有保存。", "success");
  }));
  for (const [button, input, target] of [["lexical-generate", () => ({kind: "lexicalMeaningRequest", meaning: meaning()}), "lexical-result"], ["lexical-analyze", () => ({kind: "surfaceText", text: el("lexical-analysis-text").value}), "lexical-analysis-result"]]) {
    el(button).addEventListener("click", () => run(async (current) => {
      const requested = input(), head = project.historyHead;
      const data = await api().lexical({kind: "evaluate", head, input: requested}); if (!current()) return;
      const view = data.lexical.query;
      if (!view || view.historyHead !== head || !equal(view.input, requested)) throw new Error("查询结果与实际输入不匹配。");
      el(target).replaceChildren(evaluation(view, button === "lexical-generate" ? "按当前意义生成" : "只从原文分析")); el(target).hidden = false; setManual(data.manualMarkdown); status("已按当前保存位置求值；没有保存此输入。", "success");
    }));
  }
  el("lexical-confirm-change").addEventListener("click", async () => {
    const value = candidate; if (!value || reading || blocked) return;
    if (value.version !== version || value.project !== project || value.stamp !== inputStamp()) { invalidate(); return; }
    try { await api().submitPrepared(value.operation); } catch (error) { status(error.message, "error"); }
  });
  el("lexical-cancel-change").addEventListener("click", invalidate);
  el("lexical-reload").addEventListener("click", () => run(async (current) => {
    const data = await api().lexical({kind: "catalog"}); if (!current()) return;
    report = data.lexical; renderCatalog(); setManual(data.manualMarkdown); status("资料来自同一保存位置。", "success");
  }));
  el("lexical-canon-source").addEventListener("input", () => { invalidate(); selectSource(); });
  for (const id of ["lexical-canon-binding", "lexical-canon-reference"]) el(id).addEventListener("input", () => { invalidate(); refreshIntent(); controls(); });
  el("lexical-canon-confirm").addEventListener("click", async () => {
    if (!project || reading || blocked || !api().canWrite()) return;
    try {
      const source = sourceRow(), selectedBinding = binding();
      if (!source || !selectedBinding || !equal(selectedBinding, intentSnapshot)) throw new Error("关联输入已变更，请重新查看。");
      if (!el("lexical-canon-reason").value.trim()) throw new Error("请填写确认原因。");
      await api().submitCanon({kind: "canonConfirm", id: crypto.randomUUID(), sampleId: source.source.id,
        expectedSourceHash: source.sourceHash, binding: selectedBinding}, el("lexical-canon-reason").value, project.authorityHash);
    } catch (error) { status(error.message, "error"); }
  });
  el("lexical-compare").addEventListener("click", () => run(async (current) => {
    const otherBranch = el("lexical-compare-branch").value, requested = meaning();
    const data = await api().lexical({kind: "compareBranches", otherBranch, meaning: requested}); if (!current()) return;
    const c = data.lexical.comparison;
    if (!c || c.otherBranch !== otherBranch || !equal(c.meaning, requested) || c.current.snapshot.historyHead !== project.historyHead) throw new Error("分支对照与所选输入不匹配。");
    const target = el("lexical-comparison-result"); target.replaceChildren();
    for (const [label, view] of [["共同祖先", c.ancestor], ["当前支", c.current], ["比较支", c.other]]) target.append(evaluation(view.sentence, `${label} · ${view.label}`), details(`${label}的实际修订路径`, view));
    for (const s of c.senses) {
      const row = node("details", undefined, "trace-details"); row.append(node("summary", `义项 · ${s.current.entry?.label || s.other.entry?.label || s.ancestor.entry?.label || "缺席"}`));
      for (const [label, value] of [["共同祖先", s.ancestor], ["当前支", s.current], ["比较支", s.other]]) row.append(node("h4", label), senseView(value)); target.append(row);
    }
    target.append(details("所有动作完整范式与对照证据", c)); target.hidden = false;
    comparison = {manual: data.manualMarkdown, stamp: inputStamp()}; setManual(data.manualMarkdown); status("已对照真实分支与共同祖先；没有切支或修改项目。", "success");
  }));
  function download(text, name) {
    if (!text || reading || blocked) return;
    const url = URL.createObjectURL(new Blob([text], {type: "text/markdown;charset=utf-8"}));
    const link = document.createElement("a"); link.href = url; link.download = name; document.body.append(link); link.click(); link.remove(); setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
  el("lexical-export").addEventListener("click", () => {
    if (manualStamp !== inputStamp()) { invalidate(); status("输入已改变，请重新查询后导出。"); return; }
    download(manual, "language-manual.md");
  });
  el("lexical-export-impact").addEventListener("click", () => { if (candidate?.stamp === inputStamp()) download(candidate.manual, "language-candidate.md"); else invalidate(); });
  el("lexical-export-comparison").addEventListener("click", () => { if (comparison?.stamp === inputStamp()) download(comparison.manual, "language-comparison.md"); else invalidate(); });
  const editIds = ["lexical-operation", "lexical-formation", "lexical-phones", "lexical-head", "lexical-material", "lexical-derived-predicate", "lexical-owner", "lexical-label", "lexical-definition", "lexical-animate", "lexical-reason", "lexical-subject-kind", "lexical-subject-sense", "lexical-subject-material", "lexical-subject-predicate", "lexical-subject-number", "lexical-object-kind", "lexical-object-sense", "lexical-object-material", "lexical-object-predicate", "lexical-object-number", "lexical-predicate", "lexical-tense", "lexical-negative", "lexical-analysis-text", "lexical-compare-branch", "finite-change", "finite-spelling", "finite-reason"];
  for (const id of editIds) el(id).addEventListener("input", invalidate);
  window.telystaLexical = {
    invalidate,
    sampleInput(kind) { return kind === "surfaceText" ? {kind, text: el("lexical-analysis-text").value} : {kind: "lexicalMeaningRequest", meaning: meaning()}; },
    previewChange(action, reason) { return run((current) => preview({kind: "language", action, sampleChanges: []}, reason, current, meaning())); },
    setBusy(value) { if (blocked !== value) { blocked = value; if (value) invalidate(); } controls(); },
    setProject(data) {
      for (const id of choiceViews.keys()) el(`${id}-detail`)?.replaceChildren();
      choiceViews.clear();
      project = data; report = data?.lexical || null; serial++; reading = false; invalidate();
      el("lexical-panel").hidden = !report;
      el("lexical-start").hidden = !data || active();
      if (report) {
        el("lexical-context").textContent = `分支 ${data.branchContext.activeBranch} · ${active() ? "已启用词汇扩展" : "本历史位置尚未启用，其他分支的词项与来源继续保留"} · ${data.historyHead}`;
        el("lexical-sound-settings").textContent = data.rootSpec.generation ? JSON.stringify(data.rootSpec.generation, null, 2) : "使用原有限声音方案；本项目没有自定义声音偏好。";
        renderCatalog(); setManual(data.manualMarkdown);
      }
      status(data ? "词汇资料绑定当前保存位置；编辑后请重新生成或预览。" : ""); controls();
    },
  };
  window.telystaLexical.setProject(null);
})();
