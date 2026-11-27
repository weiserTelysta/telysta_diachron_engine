// Thin full-relation client. Rust owns identities, grammar, inverse analysis,
// history, source snapshots, candidates and the only project writer.
(() => {
  const el = (id) => document.querySelector(`#${id}`);
  const api = () => window.telystaProject;
  const edits = [], buttons = [];
  let project = null, report = null, blocked = false, reading = false, epoch = 0, serial = 0;
  let candidate = null, exported = null, bindings = [], lines = [], sceneKey = null, sceneRevision = null, submittedSceneKey = null;
  const stable = (v) => Array.isArray(v) ? `[${v.map(stable).join(",")}]`
    : v && typeof v === "object" ? `{${Object.keys(v).sort().map((k) => `${JSON.stringify(k)}:${stable(v[k])}`).join(",")}}` : JSON.stringify(v);
  const equal = (a, b) => stable(a) === stable(b);
  const copy = (v) => JSON.parse(JSON.stringify(v));
  function node(tag, text, className) {
    const n = document.createElement(tag);
    if (text !== undefined) n.textContent = text;
    if (className) n.className = className;
    return n;
  }
  function detail(label, value) {
    const n = node("details", undefined, "trace-details");
    n.append(node("summary", label), node("pre", typeof value === "string" ? value : JSON.stringify(value, null, 2)));
    return n;
  }
  function section(parent, id, title, description) {
    const s = node("details", undefined, "reference-section"); s.id = id;
    s.append(node("summary", title));
    if (description) s.append(node("p", description, "muted")); parent.append(s); return s;
  }
  function field(parent, id, label, type = "text", choices = null) {
    const l = node("label", label); l.htmlFor = id;
    const n = node(type === "select" ? "select" : type === "textarea" ? "textarea" : "input"); n.id = id;
    if (!["select", "textarea"].includes(type)) n.type = type;
    if (type === "textarea") { n.rows = 2; n.maxLength = 8192; }
    if (type === "text") { n.className = "full-input"; n.maxLength = 2048; }
    const group = node("div", undefined, "reference-field");
    if (type === "checkbox") { l.textContent = ""; l.className = "check"; l.append(n, node("span", label)); group.append(l); }
    else group.append(l, n);
    parent.append(group); edits.push(id);
    if (choices) fill(id, choices, (c) => c[0], (c) => c[1]);
    n.addEventListener("input", invalidate);
    return n;
  }
  function button(parent, id, label, action, write = false) {
    const b = node("button", label, "secondary action-row"); b.id = id; b.type = "button";
    b.addEventListener("click", () => run(action)); parent.append(b); buttons.push({id, write}); return b;
  }
  function fill(id, rows, value, label) {
    const target = el(id), previous = target.value;
    const choices = rows.map((r) => ({value: JSON.stringify(value(r)), label: label(r)}));
    target.replaceChildren(...choices.map((c) => { const n = node("option", c.label); n.value = c.value; return n; }));
    target.value = choices.some((c) => c.value === previous) ? previous : choices[0]?.value || "";
  }
  function selected(id) {
    if (!el(id).value) throw new Error("请先选择当前资料中的项目。");
    return JSON.parse(el(id).value);
  }
  function stamp() {
    return stable({fields: edits.concat(["finite-change", "finite-spelling", "finite-reason", "finite-branch", "finite-branch-name", "finite-fork-source"])
      .map((id) => [id, el(id).value, !!el(id).checked]), bindings, lines, sceneKey, sceneRevision});
  }
  function status(text, kind = "info") {
    el("reference-status").textContent = text; el("reference-status").dataset.kind = kind;
  }
  function invalidate() {
    epoch++; candidate = null; exported = null;
    for (const id of ["ref-impact", "ref-result", "ref-comparison", "ref-history-result"]) el(id)?.replaceChildren();
    controls();
    if (report) showSource();
  }
  function controls() {
    const available = !!project && !blocked && !reading;
    for (const b of buttons) el(b.id).disabled = !available || (b.write && !api()?.canWrite());
    if (!el("ref-confirm")) return;
    el("ref-confirm").disabled = !available || !api()?.canWrite() || !candidate;
    el("ref-export").disabled = !available || !exported;
    el("ref-enable-lexical").disabled ||= !!report?.snapshot.lexicalEnabled;
    el("ref-enable").disabled ||= !report?.snapshot.lexicalEnabled || !!report?.snapshot.referenceEnabled;
    el("ref-set-roles").disabled ||= !report?.snapshot.referenceEnabled;
    el("ref-disable-roles").disabled ||= !report?.snapshot.referenceEnabled;
    el("ref-add-binding").disabled ||= !report?.catalog.names.length || !report?.referents.length;
    el("ref-canon-preview").disabled ||= !sourceRow() || report.canon.active.some((c) => c.confirmation.source.id === sourceRow()?.source.id);
    el("ref-word-preview").disabled ||= !report?.snapshot.lexicalEnabled
      || (el("ref-word-kind").value === JSON.stringify("name") && !report?.snapshot.referenceEnabled);
    el("ref-cancel").disabled = !candidate;
    for (const b of el("ref-active-canon").querySelectorAll("button")) b.disabled = !available || !api()?.canWrite();
    for (const id of ["ref-lines", "ref-bindings"]) for (const b of el(id).querySelectorAll("button")) b.disabled = !available;
    const kind = el("ref-word-kind").value, formation = el("ref-word-formation").value;
    el("ref-word-owner").disabled = kind !== JSON.stringify("sense");
    el("ref-word-phones").disabled = kind === JSON.stringify("sense") || formation !== JSON.stringify("root");
    el("ref-word-head").disabled = kind === JSON.stringify("sense") || formation === JSON.stringify("root") || formation === JSON.stringify("subjectParticipantOf");
    el("ref-word-material").disabled = kind === JSON.stringify("sense") || formation !== JSON.stringify("madeOf");
    el("ref-word-predicate").disabled = kind === JSON.stringify("sense") || formation !== JSON.stringify("subjectParticipantOf");
    for (const id of ["ref-word-owner", "ref-word-phones", "ref-word-head", "ref-word-material", "ref-word-predicate"]) el(id).parentElement.hidden = el(id).disabled;
    el("ref-word-formation").parentElement.hidden = kind === JSON.stringify("sense");
    el("ref-word-animate").parentElement.hidden = kind === JSON.stringify("noun") && formation !== JSON.stringify("root");
    for (const role of ["subject", "object"]) {
      const mention = el(`ref-${role}-mention`).value, common = mention === JSON.stringify("common"), nominal = el(`ref-${role}-kind`).value;
      for (const id of ["kind", "sense", "material", "predicate", "number"]) el(`ref-${role}-${id}`).parentElement.hidden = !common
        || (id === "sense" && nominal === JSON.stringify("subjectParticipantOf"))
        || (id === "material" && nominal !== JSON.stringify("madeOf"))
        || (id === "predicate" && nominal !== JSON.stringify("subjectParticipantOf"));
      for (const id of ["name", "referent"]) el(`ref-${role}-${id}`).parentElement.hidden = mention !== JSON.stringify("named");
    }
    el("ref-object-fields").hidden = !predicate()?.transitive;
  }
  async function run(action) {
    if (!project || blocked || reading) return;
    invalidate(); const version = epoch, ticket = ++serial, snapshot = project, inputStamp = stamp();
    const current = () => project === snapshot && epoch === version && serial === ticket && !blocked && stamp() === inputStamp;
    reading = true; controls(); status("正在检验同一档案快照……");
    try { await action(current); }
    catch (error) { if (current()) status(error.message || String(error), "error"); }
    finally { if (serial === ticket) { reading = false; controls(); } }
  }
  function lexical() { return report.catalog.lexicalComponent; }
  function context() { return {speaker: selected("ref-speaker"), addressee: selected("ref-addressee"), names: copy(bindings)}; }
  function predicate() { return report && el("ref-predicate").value ? lexical().predicates.find((p) => equal(p.reference, selected("ref-predicate"))) : null; }
  function nominal(prefix) {
    const kind = selected(`${prefix}-kind`);
    if (kind === "subjectParticipantOf") return {kind, predicate: selected(`${prefix}-predicate`)};
    if (kind === "madeOf") return {kind, head: selected(`${prefix}-sense`), material: selected(`${prefix}-material`)};
    return {kind: "sense", sense: selected(`${prefix}-sense`)};
  }
  function mention(role) {
    const kind = selected(`ref-${role}-mention`);
    if (kind === "named") return {kind, name: selected(`ref-${role}-name`), referent: selected(`ref-${role}-referent`)};
    if (kind === "speaker" || kind === "addressee") return {kind: "deictic", role: kind};
    return {kind: "common", phrase: {nominal: nominal(`ref-${role}`), number: selected(`ref-${role}-number`)}};
  }
  function sampleInput(kind) {
    if (kind === "surfaceText") return report.snapshot.referenceEnabled
      ? {kind: "referenceSurfaceText", text: el("ref-text").value, context: context()} : {kind, text: el("ref-text").value};
    const meaning = {subject: mention("subject"), predicate: selected("ref-predicate"), object: predicate()?.transitive ? mention("object") : null,
      tense: selected("ref-tense"), polarity: el("ref-negative").checked ? "Negative" : "Positive", speechAct: "Statement"};
    if (report.snapshot.referenceEnabled) return {kind: "referenceMeaningRequest", meaning, context: context()};
    if (meaning.subject.kind !== "common" || (meaning.object && meaning.object.kind !== "common")) throw new Error("名字和角色表达需要在当前分支显式启用指称层。");
    return {kind: "lexicalMeaningRequest", meaning: {...meaning, subject: meaning.subject.phrase, object: meaning.object?.phrase || null}};
  }
  function phones(id) {
    const value = el(id).value.trim();
    if (!value) throw new Error("请填写以空格分隔的当前音段。");
    return value.split(/\s+/).map((symbol) => {
      const sound = lexical().sounds.find((s) => s.symbol === symbol);
      if (!sound) throw new Error(`未知音段 ${symbol}；请使用列出的音段。`);
      return sound.segment;
    });
  }
  function pair() {
    const word = (role) => ({stableKey: crypto.randomUUID(), phones: phones(`ref-${role}-phones`), animate: el(`ref-${role}-animate`).checked});
    return {speaker: word("speaker"), addressee: word("addressee")};
  }
  function formView(form) {
    if (!form) return node("p", "当前历史位置缺席", "comparison-gap");
    const n = node("div"); n.append(node("p", `${form.surface} /${form.phonemic}/`), node("small", form.segmentation),
      node("small", `登记形式中的同音伙伴 ${form.homophones.length} · 同形伙伴 ${form.homographs.length}`), detail("词界、贡献与伙伴身份", form)); return n;
  }
  function evaluation(view, title) {
    const n = node("article", undefined, "sample-card"); n.append(node("h4", title));
    if (!view) { n.append(node("p", "此位置不可用", "comparison-gap")); return n; }
    if (view.input.text !== undefined) n.append(node("pre", view.input.text));
    if (view.sentence) n.append(node("p", view.sentence.surface, "surface"), node("p", `/${view.sentence.phonemic}/`, "phonemic"), node("p", view.sentence.segmentation));
    if (view.evaluation.kind === "gap") n.append(node("p", `表达／分析缺口：${JSON.stringify(view.evaluation.code)}`, "comparison-gap"));
    if (view.reading) n.append(node("p", view.reading.kind === "gap" ? `独立读法缺口：${JSON.stringify(view.reading.code)}。生成成功不代表唯一分析。`
      : "已由文本及独立语境分析；没有把目标意义作为提示。", view.reading.kind === "gap" ? "comparison-gap" : "muted"));
    n.append(detail("原输入、语境与完整证据", view)); return n;
  }
  function attempt(value, title) { return value?.kind === "view" ? evaluation(value.value, title) : detail(title, value); }
  function intentView(intent) {
    const n = node("div");
    if (intent.kind === "meaning") n.append(evaluation(intent.value, "作者独立意图的当前表达"));
    else if (intent.kind === "namedReferent") n.append(node("p", "作者关联的名字与个体（独立意图语境）"), formView(intent.form));
    else if (intent.kind === "undecidedSpelling") n.append(node("p", "仅保留拼写；含义与读音未决。"));
    else if (intent.kind === "gap") n.append(node("p", `意图在此位置缺口：${JSON.stringify(intent.code)}`, "comparison-gap"));
    n.append(detail("作者意图的完整证据", intent)); return n;
  }
  function exportManual(data) { exported = {text: data.manualMarkdown, stamp: stamp()}; controls(); }
  async function preview(command, reason, current, witness = null) {
    const operation = api().prepare(command, reason);
    const data = await api().reference({kind: "previewChange", request: operation, witness});
    if (!current()) return;
    const impact = data.reference.impact;
    if (!impact || !equal(impact.proposedRequest, operation) || impact.before.historyHead !== project.historyHead
      || impact.before.stateSemanticHash !== project.stateSemanticHash || !equal(impact.witnessInput, witness)) throw new Error("候选与请求或保存快照不匹配。");
    candidate = {operation, project, stamp: stamp(), epoch};
    el("ref-candidate").open = true;
    const target = el("ref-impact"); target.replaceChildren(node("h4", "候选尚未保存"),
      node("p", `${impact.changedWords} 个形式、${impact.changedSources} 份来源、${impact.changedConfirmations} 条确认、${impact.changedReferents} 份个体资料及 ${impact.changedScenes} 个场景有变化。`));
    if (impact.witnessBefore) target.append(attempt(impact.witnessBefore, "选定输入 · 修改前"), attempt(impact.witnessAfter, "选定输入 · 候选后"));
    for (const group of ["words", "sources", "canon", "referents", "scenes"]) {
      for (const item of impact[group].filter((i) => i.changes.length)) target.append(detail(`${({words: "形式", sources: "来源", canon: "确认", referents: "个体资料", scenes: "场景"})[group]}：${item.changes.join("、")}`, item));
    }
    target.append(detail("完整请求及全部候选影响", impact)); exportManual(data); status("请检查候选及作品影响，再确认保存同一请求。", "success"); controls();
  }
  async function prepare(action, current, witness = null) {
    const data = await api().reference(action); if (!current()) return;
    if (!data.reference.preparedCommand) throw new Error("Rust没有返回命令草稿。");
    await preview(data.reference.preparedCommand, el("ref-reason").value, current, witness);
  }
  function renderBindings() {
    const rows = el("ref-bindings"); rows.replaceChildren();
    bindings.forEach((binding, i) => {
      const name = report.catalog.names.find((n) => equal(n.record.request.id, binding.name));
      const ref = report.referents.find((r) => equal(r.referent, binding.referent));
      const row = node("div", undefined, "sample-card"); row.append(node("p", `${name?.record.request.label || "此分支缺席的名字"} → ${ref?.label || binding.referent.key}`), detail("确切关联身份", binding));
      const b = node("button", "移除此关联", "secondary"); b.type = "button";
      b.addEventListener("click", () => { if (blocked || reading) return; bindings.splice(i, 1); invalidate(); renderBindings(); }); row.append(b); rows.append(row);
    });
  }
  function sourceRow() { return report && el("ref-source").value ? report.sources.find((r) => r.source.id === selected("ref-source")) : null; }
  function binding() {
    const source = sourceRow(); if (!source) return null;
    const input = source.source.input;
    if (!["surfaceText", "referenceSurfaceText"].includes(input.kind)) return input.kind === "referenceMeaningRequest"
      ? {kind: "referenceMeaning", meaning: input.meaning, context: input.context}
      : {kind: input.kind === "meaningRequest" ? "meaning" : "lexicalMeaning", meaning: input.meaning};
    const choice = selected("ref-binding");
    if (choice === "undecidedSpelling") return {kind: choice};
    if (choice === "namedReferent") return {kind: choice, name: selected("ref-subject-name"), referent: selected("ref-subject-referent"), context: context()};
    if (choice === "sense") return {kind: choice, id: selected("ref-subject-sense")};
    if (choice === "predicate") return {kind: "lexeme", id: selected("ref-predicate")};
    const value = sampleInput("meaningRequest");
    return {kind: value.kind === "referenceMeaningRequest" ? "referenceMeaning" : "lexicalMeaning", meaning: value.meaning,
      ...(value.context ? {context: value.context} : {})};
  }
  function showSource() {
    const row = sourceRow(), target = el("ref-source-view"); target.replaceChildren();
    if (!row) return;
    target.append(node("p", `${row.working ? "工作样例" : ""}${row.retainedByScene ? " · 场景保留来源" : ""} · ${row.source.annotation}`),
      evaluation(row.sourceView, "来源位置（原语境保留）"), evaluation(row.currentView, "当前位置（仍用原语境）"), detail("不可变来源及hash", row.source));
    const raw = ["surfaceText", "referenceSurfaceText"].includes(row.source.input.kind);
    if (report.canon.active.some((c) => c.confirmation.source.id === row.source.id)) target.append(node("p", "这份来源已有有效确认；重新关联前请先预览撤销原确认。", "muted"));
    el("ref-binding").disabled = !raw;
    try { target.append(detail(raw ? "此次独立作者意图（请核对，语境来自当前编辑器）" : "typed来源只确认原请求及原语境", binding())); }
    catch (error) { target.append(node("p", error.message, "comparison-gap")); }
  }
  function renderSources() {
    fill("ref-source", report.sources, (r) => r.source.id, (r, i) => `${r.source.input.text || "意义请求"} · ${r.source.annotation} · ${r.source.id}`);
    const target = el("ref-active-canon"); target.replaceChildren();
    report.canon.active.forEach((c) => {
      const row = node("article", undefined, "sample-card"); row.append(node("h4", "有效作者确认"), evaluation(c.sourceView, "来源位置的原输入"),
        evaluation(c.currentSource, "当前原输入（原语境）"), intentView(c.intent), detail("完整来源、确认及独立意图语境", c.confirmation));
      const b = node("button", "预览撤销此确认", "secondary"); b.type = "button";
      b.addEventListener("click", () => run((current) => preview({kind: "canonRevoke", id: c.confirmation.id}, el("ref-reason").value, current)));
      row.append(b); target.append(row);
    });
    el("ref-canon-history").replaceChildren(detail("全部确认与撤销记录", report.canon.decisions)); showSource();
  }
  function renderLines() {
    const target = el("ref-lines"); target.replaceChildren();
    lines.forEach((line, i) => {
      const row = node("article", undefined, "sample-card");
      const source = line.source.kind === "newSource" ? line.source.source : report.sources.find((r) => r.source.id === line.source.sourceId)?.source;
      row.append(node("h4", `第 ${i + 1} 行 · ${source?.input.text || "意义请求"}`), detail("该行捕获的输入及语境（编辑不会暗改）", line));
      for (const [label, change] of [["上移", () => { if (i) [lines[i - 1], lines[i]] = [lines[i], lines[i - 1]]; }],
        ["下移", () => { if (i + 1 < lines.length) [lines[i], lines[i + 1]] = [lines[i + 1], lines[i]]; }],
        ["移除当前行", () => lines.splice(i, 1)],
        ["用当前原文及语境替换（新来源）", () => { lines[i] = {stableKey: line.stableKey, source: freshSource("surfaceText")}; }],
        ["用当前意义及语境替换（新来源）", () => { lines[i] = {stableKey: line.stableKey, source: freshSource("meaningRequest")}; }]]) {
        const b = node("button", label, "secondary"); b.type = "button";
        b.addEventListener("click", () => { if (blocked || reading) return; try { change(); invalidate(); renderLines(); } catch (error) { status(error.message, "error"); } }); row.append(b);
      }
      target.append(row);
    });
  }
  function freshSource(kind) {
    return {kind: "newSource", source: {id: crypto.randomUUID(), input: sampleInput(kind), annotation: el("ref-line-note").value,
      source: {kind: "existing", head: project.historyHead}}};
  }
  function loadScene() {
    const key = selected("ref-scene"), scene = report.scenes.find((s) => equal(s.scene, key));
    sceneKey = scene?.scene.key || crypto.randomUUID(); sceneRevision = scene?.id || null;
    lines = scene ? scene.lines.map((l) => ({stableKey: l.id.key, source: {kind: "useExistingSource", sourceId: l.sourceId, expectedSourceHash: l.sourceHash}})) : [];
    el("ref-scene-label").value = scene?.label || ""; el("ref-scene-note").value = scene?.annotation || "";
    invalidate(); renderLines();
  }
  function sceneView(scene, full) {
    const n = node("article", undefined, "sample-card"); n.append(node("h4", scene.label), node("p", scene.annotation));
    scene.lines.forEach((line, i) => {
      const source = full.sources.find((s) => s.source.id === line.sourceId && s.sourceHash === line.sourceHash);
      if (source) n.append(evaluation(source.sourceView, `第 ${i + 1} 行 · 来源位置与原语境`), evaluation(source.currentView, `第 ${i + 1} 行 · 当前位置仍用原语境`));
      else n.append(node("p", `第 ${i + 1} 行来源不可用`, "comparison-gap"));
    });
    n.append(detail("指定不可变场景修订", scene)); return n;
  }
  function renderCatalog() {
    const c = lexical(), senseLabel = (s) => `${s.label} · ${s.singular.surface} — ${s.definition} · 义项 ${c.senses.indexOf(s) + 1}`;
    for (const role of ["subject", "object"]) {
      fill(`ref-${role}-sense`, c.senses, (s) => s.reference, senseLabel);
      fill(`ref-${role}-material`, c.senses, (s) => s.reference, senseLabel);
      fill(`ref-${role}-predicate`, c.predicates, (p) => p.reference, (p) => p.label);
    }
    fill("ref-word-head", c.senses, (s) => s.reference, senseLabel); fill("ref-word-material", c.senses, (s) => s.reference, senseLabel);
    const owners = c.senses.filter((s, i) => c.senses.findIndex((t) => equal(t.owner, s.owner)) === i);
    fill("ref-word-owner", owners, (s) => s.owner, (s) => `${s.label} — ${s.definition} · 词项 ${owners.indexOf(s) + 1}`);
    for (const id of ["ref-predicate", "ref-word-predicate"]) fill(id, c.predicates, (p) => p.reference, (p) => `${p.label} · ${p.present.surface}`);
    const refs = [{referent: null, label: "未指定", definition: ""}, ...report.referents];
    for (const id of ["ref-speaker", "ref-addressee", "ref-referent"]) fill(id, refs, (r) => r.referent, (r) => `${r.label}${r.referent ? ` — ${r.definition} · 个体 ${refs.indexOf(r)}` : ""}`);
    for (const id of ["ref-binding-referent", "ref-subject-referent", "ref-object-referent"]) fill(id, report.referents, (r) => r.referent, (r) => `${r.label} — ${r.definition} · 个体 ${report.referents.indexOf(r) + 1}`);
    for (const id of ["ref-binding-name", "ref-subject-name", "ref-object-name"]) fill(id, report.catalog.names, (r) => r.record.request.id,
      (r) => `${r.record.request.label} · ${r.form.surface} — ${r.record.request.definition} · 名字 ${report.catalog.names.indexOf(r) + 1}`);
    fill("ref-scene", [{scene: null, label: "新场景"}, ...report.scenes], (s) => s.scene, (s) => `${s.label}${s.scene ? ` · ${s.scene.key}` : ""}`);
    fill("ref-scene-history", report.sceneHistory, (s) => ({id: s.scene, revision: s.id}), (s) => `${s.label} · ${s.id.slice(0, 12)}`);
    fill("ref-other-branch", project.branchContext?.branches || [{id: "main", label: "主支"}], (b) => b.id, (b) => b.label);
    el("ref-phone-help").textContent = `可用当前音段：${c.sounds.map((s) => s.symbol).join(" ")}。音段以空格分隔；不重新应用出生前的音变。`;
    const target = el("ref-dictionary"); target.replaceChildren();
    for (const s of c.senses) {
      const row = node("details", undefined, "trace-details"); row.append(node("summary", `${s.label} — ${s.definition}`), formView(s.singular), formView(s.plural), detail("词项／义项及形成证据", s)); target.append(row);
    }
    for (const p of c.predicates) { const row = node("details", undefined, "trace-details"); row.append(node("summary", p.label), formView(p.present), formView(p.past)); target.append(row); }
    for (const n of report.catalog.names) { const row = node("details", undefined, "trace-details"); row.append(node("summary", `名字：${n.record.request.label} — ${n.record.request.definition}`), formView(n.form), detail("名字形成与历史", n.record)); target.append(row); }
    for (const p of report.catalog.deicticWords) { const row = node("details", undefined, "trace-details"); row.append(node("summary", `当前角色词：${p.role}`), formView(p.form)); target.append(row); }
    el("ref-world-history").replaceChildren(detail("个体资料全部修订", report.referentHistory), detail("场景全部修订", report.sceneHistory), detail("当前及历史角色词形成证据", report.catalog.referenceEvidence));
    renderBindings(); renderSources();
  }
  function build() {
    const panel = el("reference-panel"); panel.append(node("p", "LANGUAGE / NAMES / SCENES", "eyebrow"), node("h2", "让语言进入你的世界"));
    const identity = node("p", undefined, "muted"); identity.id = "reference-context"; panel.append(identity);
    const live = node("p", "", "muted"); live.id = "reference-status"; live.setAttribute("role", "status"); live.setAttribute("aria-live", "polite"); panel.append(live);
    const nav = node("nav", undefined, "lexical-nav"); nav.setAttribute("aria-label", "语言与场景工作区导航");
    for (const [id, label] of [["ref-setup", "语言层"], ["ref-words", "词条与名字"], ["ref-world", "世界个体"], ["ref-context", "独立语境"], ["ref-compose", "组合句子"], ["ref-scene-editor", "短场景"], ["ref-sources", "作者确认"], ["ref-compare", "分支对照"], ["ref-forms", "词典"], ["ref-candidate", "候选影响"]]) {
      const a = node("a", label); a.href = `#${id}`; a.addEventListener("click", () => { el(id).open = true; }); nav.append(a);
    }
    panel.append(nav);
    field(panel, "ref-reason", "此次修改的创作原因（用于所有预览与确认）");
    button(panel, "ref-reload", "刷新同版资料", async (current) => { const data = await api().reference({kind: "catalog"}); if (current()) { report = data.reference; renderCatalog(); exportManual(data); status("已读取同一保存快照。", "success"); } });
    const exp = node("button", "导出同版语言使用手册 .md", "secondary action-row"); exp.id = "ref-export"; exp.type = "button"; panel.append(exp);
    exp.addEventListener("click", () => { if (!exported || exported.stamp !== stamp() || blocked || reading) { invalidate(); return; } const url = URL.createObjectURL(new Blob([exported.text], {type: "text/markdown;charset=utf-8"})); const a = node("a"); a.href = url; a.download = "language-manual.md"; document.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(url), 1000); });
    const setup = section(panel, "ref-setup", "语言层与角色词", "只读进入工作区不改变档案。词汇层、指称层及角色词均须显式预览和确认；角色词不是世界个体。");
    button(setup, "ref-enable-lexical", "预览启用可扩充词汇", (current) => preview({kind: "language", action: {kind: "enableLexicon", spec: lexical().enableSpec}, sampleChanges: []}, el("ref-reason").value, current), true);
    field(setup, "ref-use-roles", "启用指称层时同时声明角色词对", "checkbox");
    for (const [role, label] of [["speaker", "说话者"], ["addressee", "受话者"]]) { field(setup, `ref-${role}-phones`, `${label}角色词的当前读音`); field(setup, `ref-${role}-animate`, `${label}角色词语法上有生`, "checkbox"); }
    button(setup, "ref-enable", "预览启用名字与指称", (current) => prepare({kind: "prepareEnableReference", pronouns: el("ref-use-roles").checked ? pair() : null}, current), true);
    button(setup, "ref-set-roles", "预览声明新的角色词对", (current) => prepare({kind: "prepareDeicticWords", pair: pair()}, current), true);
    button(setup, "ref-disable-roles", "预览停用当前角色词", (current) => prepare({kind: "prepareDeicticWords", pair: null}, current), true);
    const words = section(panel, "ref-words", "普通词、义项与名字", "名字词形与世界个体分别创建；同一个名字可在不同语境指称不同个体。");
    const phoneHelp = node("p", "", "muted"); phoneHelp.id = "ref-phone-help"; words.append(phoneHelp);
    field(words, "ref-word-kind", "此次添加", "select", [["noun", "普通名词"], ["sense", "已有名词的新义项"], ["name", "名字词形"]]);
    field(words, "ref-word-owner", "新义项共用的词项", "select");
    field(words, "ref-word-formation", "词形来源", "select", [["root", "自定当前读音"], ["madeOf", "材料与中心名词复合"], ["subjectParticipantOf", "动作参与者名词化"]]);
    field(words, "ref-word-phones", "当前音段"); field(words, "ref-word-head", "复合中心义项", "select"); field(words, "ref-word-material", "材料义项", "select"); field(words, "ref-word-predicate", "参与者的动作", "select");
    field(words, "ref-word-label", "词义或名字的显示名称"); field(words, "ref-word-definition", "定义（区分同名项目）", "textarea"); field(words, "ref-word-animate", "语法上有生", "checkbox");
    button(words, "ref-word-preview", "预览新词、义项或名字", (current) => {
      const kind = selected("ref-word-kind"), formation = selected("ref-word-formation"), stableKey = crypto.randomUUID(), label = el("ref-word-label").value, definition = el("ref-word-definition").value, animate = el("ref-word-animate").checked;
      const expr = () => formation === "madeOf" ? {kind: formation, head: selected("ref-word-head"), material: selected("ref-word-material")} : {kind: formation, predicate: selected("ref-word-predicate")};
      if (kind === "sense") return prepare({kind: "prepareSense", stableKey, owner: selected("ref-word-owner"), label, definition, animate}, current);
      const value = kind === "name" ? formation === "root" ? {kind: "root", phones: phones("ref-word-phones")} : {kind: "fromNominal", expression: expr()}
        : formation === "root" ? {kind: "root", phones: phones("ref-word-phones"), animate} : expr();
      return prepare({kind: kind === "name" ? "prepareName" : "prepareNoun", stableKey, formation: value, label, definition, ...(kind === "name" ? {animate} : {})}, current);
    }, true);
    const world = section(panel, "ref-world", "世界个体与资料", "个体资料独立于语言历史。更改显示名称不会重写旧台词的语境快照。");
    field(world, "ref-referent", "新建或修改哪个个体", "select"); field(world, "ref-referent-label", "个体显示名称"); field(world, "ref-referent-definition", "个体说明", "textarea");
    el("ref-referent").addEventListener("input", () => { const r = report.referents.find((r) => equal(r.referent, selected("ref-referent"))); el("ref-referent-label").value = r?.label || ""; el("ref-referent-definition").value = r?.definition || ""; invalidate(); });
    button(world, "ref-referent-preview", "预览个体资料", (current) => {
      const id = selected("ref-referent"), label = el("ref-referent-label").value, definition = el("ref-referent-definition").value;
      return id ? preview({kind: "referenceWorkspace", action: {kind: "updateReferent", id, expectedRevision: report.referents.find((r) => equal(r.referent, id)).id, label, definition}}, el("ref-reason").value, current)
        : prepare({kind: "prepareReferent", stableKey: crypto.randomUUID(), label, definition}, current);
    }, true);
    const ctx = section(panel, "ref-context", "当前句子的独立语境", "明确选择说话者、受话者及名字关联。选择句中名字不会自动补上关联；可以显式添加多对多关联。");
    field(ctx, "ref-speaker", "谁在说话（可未指定）", "select"); field(ctx, "ref-addressee", "对谁说话（可未指定）", "select"); field(ctx, "ref-binding-name", "关联哪个名字", "select"); field(ctx, "ref-binding-referent", "关联到哪个个体", "select");
    button(ctx, "ref-add-binding", "添加明确的名字关联", () => { bindings.push({name: selected("ref-binding-name"), referent: selected("ref-binding-referent")}); invalidate(); renderBindings(); });
    const bs = node("div"); bs.id = "ref-bindings"; ctx.append(bs);
    const compose = section(panel, "ref-compose", "组合句子与独立分析", "当前支持四个动作及简单陈述句。普通词、名字和角色表达分别选择；程序会报告未表达或歧义。");
    compose.open = true;
    for (const [role, label] of [["subject", "主语"], ["object", "宾语"]]) {
      const fields = node("div", undefined, "samples-panel"); fields.id = `ref-${role}-fields`; compose.append(fields);
      field(fields, `ref-${role}-mention`, `${label}怎样表达`, "select", [["common", "普通名词短语"], ["named", "名字指称个体"], ["speaker", "说话者角色词"], ["addressee", "受话者角色词"]]);
      field(fields, `ref-${role}-kind`, `${label}普通短语的构词`, "select", [["sense", "已有义项"], ["madeOf", "材料复合"], ["subjectParticipantOf", "参与者名词化"]]);
      field(fields, `ref-${role}-sense`, `${label}义项／复合中心`, "select"); field(fields, `ref-${role}-material`, `${label}复合材料`, "select"); field(fields, `ref-${role}-predicate`, `${label}名词化动作`, "select");
      field(fields, `ref-${role}-number`, `${label}普通短语的数量`, "select", [["Singular", "单数"], ["Plural", "复数"]]);
      field(fields, `ref-${role}-name`, `${label}名字词形`, "select"); field(fields, `ref-${role}-referent`, `${label}名字指称的个体`, "select");
    }
    field(compose, "ref-predicate", "动作", "select"); field(compose, "ref-tense", "时间", "select", [["Present", "现在"], ["Past", "过去"]]); field(compose, "ref-negative", "句子否定", "checkbox"); field(compose, "ref-text", "独立分析的原文", "textarea");
    for (const [id, label, kind] of [["ref-generate", "生成并独立分析当前意义", "meaningRequest"], ["ref-analyze", "只从原文及独立语境分析", "surfaceText"]]) button(compose, id, label, async (current) => {
      const input = sampleInput(kind), data = await api().reference({kind: "evaluate", head: project.historyHead, input}); if (!current()) return;
      const view = data.reference.query;
      if (!view || !equal(view.input, input) || view.snapshot.historyHead !== project.historyHead) throw new Error("求值与当前输入不匹配。");
      el("ref-result").replaceChildren(evaluation(view, kind === "surfaceText" ? "原文与独立语境" : "当前意义的表达")); exportManual(data); status("已求值；此输入尚未保存。", "success");
    });
    const result = node("div"); result.id = "ref-result"; compose.append(result);
    const scene = section(panel, "ref-scene-editor", "短场景与台词", "添加一行会捕获当时的输入和语境；继续编辑句子不暗改已捕获的行。替换行会创建新来源，旧来源继续留存。");
    field(scene, "ref-scene", "新建或编辑当前场景", "select"); button(scene, "ref-load-scene", "载入选中场景（替换未保存行草稿）", loadScene);
    field(scene, "ref-scene-label", "场景名称"); field(scene, "ref-scene-note", "场景说明", "textarea"); field(scene, "ref-line-note", "新台词的备注");
    for (const [id, label, kind] of [["ref-add-text", "捕获当前原文及语境为新行", "surfaceText"], ["ref-add-meaning", "捕获当前意义及语境为新行", "meaningRequest"]]) button(scene, id, label, () => { if (!sceneKey) sceneKey = crypto.randomUUID(); lines.push({stableKey: crypto.randomUUID(), source: freshSource(kind)}); invalidate(); renderLines(); });
    button(scene, "ref-add-existing", "将下方选中来源加入场景（保留原语境）", () => { const row = sourceRow(); if (!row) throw new Error("请先选择来源。"); if (!sceneKey) sceneKey = crypto.randomUUID(); lines.push({stableKey: crypto.randomUUID(), source: {kind: "useExistingSource", sourceId: row.source.id, expectedSourceHash: row.sourceHash}}); invalidate(); renderLines(); });
    const list = node("div"); list.id = "ref-lines"; scene.append(list);
    button(scene, "ref-scene-preview", "预览保存场景及全部作品影响", (current) => {
      if (!sceneKey) sceneKey = crypto.randomUUID();
      return prepare({kind: "prepareScene", stableKey: sceneKey, expectedRevision: sceneRevision,
        label: el("ref-scene-label").value, annotation: el("ref-scene-note").value, lines: copy(lines)}, current);
    }, true);
    field(scene, "ref-scene-history", "读取哪次已保存场景修订", "select"); button(scene, "ref-read-history", "只读历史场景", async (current) => {
      const action = {kind: "inspectScene", ...selected("ref-scene-history")}, data = await api().reference(action); if (!current()) return;
      if (!data.reference.selectedScene || !equal(data.reference.selectedScene.scene, action.id) || data.reference.selectedScene.id !== action.revision) throw new Error("历史场景与所选修订不匹配。");
      el("ref-history-result").replaceChildren(sceneView(data.reference.selectedScene, data.reference)); exportManual(data);
    });
    const historical = node("div"); historical.id = "ref-history-result"; scene.append(historical);
    const sources = section(panel, "ref-sources", "来源与作者确认", "来源原语境和作者意图语境分开。未知原文仍可保留拼写，不会由作者关联自动获得读音。");
    field(sources, "ref-source", "工作样例或场景保留来源", "select"); field(sources, "ref-binding", "原文确认的独立意图", "select", [["undecidedSpelling", "仅保留拼写，含义与读音未决"], ["current", "关联当前句子意义及当前独立语境"], ["namedReferent", "关联主语名字、个体及当前独立语境"], ["sense", "关联当前主语义项"], ["predicate", "关联当前动作"]]);
    for (const id of ["ref-source", "ref-binding"]) el(id).addEventListener("input", showSource);
    const sv = node("div"); sv.id = "ref-source-view"; sources.append(sv);
    button(sources, "ref-load-source-context", "将此来源的原语境载入编辑器", () => {
      const value = sourceRow()?.source.input.context;
      if (!value) throw new Error("这份来源没有显式指称语境。");
      el("ref-speaker").value = JSON.stringify(value.speaker); el("ref-addressee").value = JSON.stringify(value.addressee);
      bindings = copy(value.names); invalidate(); renderBindings(); el("ref-context").open = true;
      status("已显式载入来源原语境；原来源及作者确认未改变。", "success");
    });
    button(sources, "ref-canon-preview", "预览确认这份来源", (current) => { const row = sourceRow(); if (!row) throw new Error("请先选择来源。"); return preview({kind: "canonConfirm", id: crypto.randomUUID(), sampleId: row.source.id, expectedSourceHash: row.sourceHash, binding: binding()}, el("ref-reason").value, current); }, true);
    const active = node("div"); active.id = "ref-active-canon"; sources.append(active); const ch = node("div"); ch.id = "ref-canon-history"; sources.append(ch);
    const compare = section(panel, "ref-compare", "同源分支与共同祖先", "使用同一原typed输入对照实际三处历史位置。缺层、缺名字和缺词形明确显示，不自动引入词条。");
    field(compare, "ref-other-branch", "另一支", "select"); button(compare, "ref-compare-meaning", "对照当前意义及语境", async (current) => {
      const input = sampleInput("meaningRequest"), otherBranch = selected("ref-other-branch"), data = await api().reference({kind: "compareBranches", otherBranch, input}); if (!current()) return;
      const c = data.reference.comparison;
      if (!c || !equal(c.input, input) || c.otherBranch !== otherBranch || c.current.snapshot.historyHead !== project.historyHead) throw new Error("分支对照与当前输入不匹配。");
      const target = el("ref-comparison"); target.replaceChildren();
      for (const [label, side] of [["共同祖先", c.ancestor], ["当前支", c.current], ["另一支", c.other]]) target.append(evaluation(side.sentence, `${label} · ${side.label}`), detail(`${label}的真实修订与完整词形`, side));
      target.append(detail("登记完整词形三方并集；缺席位置为null", c.words)); exportManual(data);
    });
    const comparison = node("div"); comparison.id = "ref-comparison"; compare.append(comparison);
    const dict = section(panel, "ref-forms", "完整词典与历史证据", "伙伴覆盖普通词完整形式、名字及当前角色词；退役角色词只留历史证据。整句读法另行分析。");
    const dictionary = node("div"); dictionary.id = "ref-dictionary"; dict.append(dictionary); const history = node("div"); history.id = "ref-world-history"; dict.append(history);
    const impact = section(panel, "ref-candidate", "候选与作品影响", "确认提交刚才查看的同一请求。任何输入或档案变化都会使候选失效。");
    const iv = node("div"); iv.id = "ref-impact"; impact.append(iv);
    const confirm = node("button", "确认并保存此候选", "action-row"); confirm.id = "ref-confirm"; confirm.type = "button"; impact.append(confirm);
    confirm.addEventListener("click", async () => { const value = candidate; if (!value || blocked || reading) return; if (value.project !== project || value.epoch !== epoch || value.stamp !== stamp()) { invalidate(); return; }
      submittedSceneKey = value.operation.command.kind === "referenceWorkspace" && value.operation.command.action.kind === "saveScene"
        ? value.operation.command.action.request.id.key : null;
      try { await api().submitPrepared(value.operation); } catch (error) { status(error.message, "error"); } });
    const cancel = node("button", "取消候选", "secondary action-row"); cancel.id = "ref-cancel"; cancel.type = "button"; cancel.addEventListener("click", invalidate); impact.append(cancel);
  }
  build();
  for (const id of ["finite-change", "finite-spelling", "finite-reason", "finite-branch", "finite-branch-name", "finite-fork-source"]) el(id).addEventListener("input", invalidate);
  window.telystaReference = {
    validate(data) {
      const r = data.reference, w = data.writeContext, c = r?.catalog?.lexicalComponent;
      if (data.schemaVersion !== "telysta-finite-project-response.v8" || r?.schemaVersion !== "telysta-reference-project.v1"
        || !r.snapshot || r.snapshot.historyHead !== data.historyHead || r.snapshot.stateSemanticHash !== data.stateSemanticHash
        || typeof r.isReferenceFormat !== "boolean" || typeof r.snapshot.referenceEnabled !== "boolean" || typeof r.snapshot.lexicalEnabled !== "boolean"
        || !c || c.lexicalEnabled !== r.snapshot.lexicalEnabled || r.catalog.referenceEnabled !== r.snapshot.referenceEnabled
        || !Array.isArray(c.sounds) || !Array.isArray(c.senses) || !Array.isArray(c.predicates) || !c.enableSpec
        || !Array.isArray(r.catalog.names) || !Array.isArray(r.catalog.deicticWords)
        || !Array.isArray(r.sources) || !Array.isArray(r.referents) || !Array.isArray(r.referentHistory) || !Array.isArray(r.scenes) || !Array.isArray(r.sceneHistory)
        || !Array.isArray(r.canon?.active) || !Array.isArray(r.canon?.decisions)
        || !Array.isArray(data.revisions) || !data.rootSpec || typeof data.manualMarkdown !== "string"
        || (r.isReferenceFormat && (typeof r.workspaceRoot !== "string" || w?.hasCanonHistory !== r.hasCanonHistory))
        || (r.isReferenceFormat && (w?.commandSchema !== "telysta-finite-command.v6" || w.referenceEnabled !== r.snapshot.referenceEnabled || w.lexicalEnabled !== r.snapshot.lexicalEnabled))) throw new Error("名字与场景资料或写入上下文不完整，请重新打开档案。");
    },
    sampleInput,
    invalidate,
    previewChange(action, reason) { return run((current) => preview({kind: "language", action, sampleChanges: []}, reason, current, sampleInput("meaningRequest"))); },
    previewCommand(command, reason) { return run((current) => preview(command, reason, current)); },
    previewSample(kind, annotation) { return run((current) => preview({kind: "workspace", sampleChanges: [{kind: "add", id: crypto.randomUUID(),
      input: sampleInput(kind), annotation, source: {kind: "existing", head: project.historyHead}}]}, el("ref-reason").value, current)); },
    setBusy(value) { if (blocked !== value) { blocked = value; if (value) invalidate(); } controls(); },
    setProject(data) {
      const same = project && data && project.projectId === data.projectId && project.languageId === data.languageId;
      project = data?.reference ? data : null; report = project?.reference || null; serial++; reading = false;
      if (!same) { bindings = []; lines = []; sceneKey = null; sceneRevision = null; submittedSceneKey = null; }
      if (report && !sceneKey) sceneKey = crypto.randomUUID();
      invalidate(); el("reference-panel").hidden = !report;
      if (!report) return;
      el("reference-context").textContent = `分支 ${data.branchContext?.activeBranch || "main"} · 词汇${report.snapshot.lexicalEnabled ? "已启用" : "未启用"} · 指称${report.snapshot.referenceEnabled ? "已启用" : "未启用"} · ${data.historyHead}`;
      renderCatalog();
      el("ref-setup").open = !report.snapshot.lexicalEnabled || !report.snapshot.referenceEnabled;
      const saved = report.scenes.find((s) => s.scene.key === sceneKey);
      if (saved && submittedSceneKey === sceneKey) { el("ref-scene").value = JSON.stringify(saved.scene); loadScene(); submittedSceneKey = null; }
      else renderLines();
      exportManual(data); controls(); status("资料绑定实际保存快照；新输入需重新检验。", "success");
    },
  };
  window.telystaReference.setProject(null);
})();
