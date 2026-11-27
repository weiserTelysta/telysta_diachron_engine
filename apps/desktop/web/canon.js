// Author intent is stored by Rust. This module selects an explicit, source-bound
// command and displays Rust's independent source/current evaluations separately.
(() => {
  const el = (id) => document.querySelector(`#${id}`);
  let project = null, report = null, source = null, intentSnapshot = null;
  let generation = 0, reading = false, writing = false, projectBusy = false;
  function status(text, kind = "info") {
    el("canon-status").textContent = text; el("canon-status").dataset.kind = kind;
  }
  function node(tag, text) {
    const item = document.createElement(tag); item.textContent = text; return item;
  }
  function option(value, label) {
    const item = node("option", label); item.value = value; return item;
  }
  function canWrite() { return !!window.telystaProject?.canWrite() && !reading && !writing && !projectBusy; }
  function controls() {
    el("canon-refresh").disabled = !project || reading || writing || projectBusy;
    const active = source && report?.active.some((c) => c.source.id === source.sample.id);
    el("canon-confirm").disabled = !canWrite() || !source || !intentSnapshot || !!active;
    for (const id of ["canon-source", "canon-binding", "canon-lexeme", "canon-reason"]) el(id).disabled = reading || writing || projectBusy;
    for (const button of el("canon-active").querySelectorAll("button")) button.disabled = !canWrite();
  }
  function meaningIntent() {
    return source.sample.input.kind === "meaningRequest" ? source.sample.input.meaning : window.telystaPreview.request().meaning;
  }
  function intent() {
    if (!source) return null;
    if (el("canon-binding").value === "undecidedSpelling") return { kind: "undecidedSpelling" };
    if (el("canon-binding").value === "meaning") return { kind: "meaning", meaning: meaningIntent() };
    const chosen = report.lexemes.find((l) => JSON.stringify(l.id) === el("canon-lexeme").value);
    if (!chosen) throw new Error("请选择报告中的已有词项。");
    return { kind: "lexeme", id: chosen.id };
  }
  function refreshIntent() {
    el("canon-lexeme-field").hidden = el("canon-binding").value !== "lexeme";
    try {
      intentSnapshot = intent();
      el("canon-intent").textContent = intentSnapshot?.kind === "undecidedSpelling"
        ? "仅保留原拼写；含义与读音未定。" : JSON.stringify(intentSnapshot, null, 2);
    } catch (error) { intentSnapshot = null; el("canon-intent").textContent = error.message; }
    controls();
  }
  function selectSource() {
    source = report?.sources.find((s) => s.sample.id === el("canon-source").value) || null;
    if (!source) { intentSnapshot = null; controls(); return; }
    const sample = source.sample;
    el("canon-source-text").textContent = sample.input.kind === "surfaceText" ? sample.input.text : JSON.stringify(sample.input.meaning, null, 2);
    el("canon-source-position").textContent = `来源修订 ${sample.sourceHead} · ${sample.sourceProfile}\n${sample.annotation}`;
    const evaluation = source.currentEvaluation;
    el("canon-source-reading").textContent = evaluation.kind === "gap"
      ? `当前原文仍未获唯一分析：${evaluation.code}。确认不会改变该结果。`
      : source.currentSentence ? `当前${sample.input.kind === "meaningRequest" ? "生成" : "独立分析"}：${source.currentSentence.surface} /${source.currentSentence.phonemic}/` : "当前分析证据已保留。";
    const choices = sample.input.kind === "meaningRequest" ? [["meaning", "关联这份材料原有的意义请求"]]
      : [["undecidedSpelling", "仅保留拼写，含义与读音未定"], ["lexeme", "关联已有词项（作者意图）"], ["meaning", "关联下方当前句子的意义（作者意图）"]];
    el("canon-binding").replaceChildren(...choices.map(([value, label]) => option(value, label)));
    el("canon-binding").value = choices[0][0];
    refreshIntent();
  }
  async function write(command, reason) {
    if (!report || !canWrite()) return;
    if (!reason.trim()) throw new Error("请填写确认或撤销的作者原因。");
    const authority = report.authorityHash, version = generation;
    writing = true; controls(); status("正在保存作者决定……");
    try {
      await window.telystaProject.submitCanon(command, reason, authority);
      if (version === generation) status("保存结果请查看上方创作档案状态；待确认请求应先恢复或重试。");
    } finally { if (version === generation) writing = false; controls(); }
  }
  function show(reportValue) {
    report = reportValue;
    const previous = el("canon-source").value;
    el("canon-source").replaceChildren(...report.sources.map((item) => option(item.sample.id,
      item.sample.input.kind === "surfaceText" ? Array.from(item.sample.input.text).slice(0, 70).join("") : `意义请求 · ${item.sample.id}`)));
    el("canon-source").value = report.sources.some((s) => s.sample.id === previous) ? previous : report.sources[0]?.sample.id || "";
    el("canon-lexeme").replaceChildren(...report.lexemes.map((l) => option(JSON.stringify(l.id), `${l.gloss} · ${l.form.spelling} /${l.form.phonemic}/`)));
    el("canon-lexeme").value = report.lexemes[0] ? JSON.stringify(report.lexemes[0].id) : "";
    el("canon-form").hidden = !report.sources.length;
    el("canon-active").replaceChildren(...report.active.map((confirmation) => {
      const card = document.createElement("article"); card.className = "sample-card";
      const title = confirmation.source.input.kind === "surfaceText" ? confirmation.source.input.text : "意义请求";
      card.append(node("h4", title), node("p", "当前有效的作者确认"), node("pre", JSON.stringify(confirmation.binding, null, 2)),
        node("p", confirmation.at.reason), node("small", `来源 ${confirmation.source.sourceHead} · 确认时 ${confirmation.at.branch} / ${confirmation.at.head}`));
      const reason = document.createElement("input"); reason.className = "full-input"; reason.maxLength = 2048;
      reason.placeholder = "填写撤销这条确认的原因"; reason.setAttribute("aria-label", `撤销 ${confirmation.id} 的作者原因`);
      const revoke = node("button", "撤销此确认并保留记录"); revoke.type = "button"; revoke.className = "secondary";
      revoke.addEventListener("click", async () => { try { await write({ kind: "canonRevoke", id: confirmation.id }, reason.value); } catch (error) { status(error.message, "error"); } });
      card.append(reason, revoke); return card;
    }));
    el("canon-history").replaceChildren(...report.decisions.map((decision, index) => {
      const card = document.createElement("article"); card.className = "sample-card";
      card.append(node("h4", `${index + 1} · ${decision.kind === "confirm" ? "确认" : "撤销"}`), node("pre", JSON.stringify(decision, null, 2)));
      return card;
    }));
    selectSource(); status(`已加载 ${report.active.length} 条有效确认、${report.decisions.length} 条历史决定。`);
  }
  el("canon-refresh").addEventListener("click", async () => {
    if (!project || reading || writing || projectBusy) return;
    const version = ++generation; reading = true; controls(); status("正在读取已保存材料……");
    try {
      const value = await window.telystaProject.inspectCanon();
      if (version !== generation) return;
      show(value);
    } catch (error) { if (version === generation) status(error.message, "error"); }
    finally { if (version === generation) reading = false; controls(); }
  });
  el("canon-confirm").addEventListener("click", async () => {
    try {
      if (!source || !report || !canWrite()) return;
      if (report.active.some((record) => record.source.id === source.sample.id)) return;
      const binding = intent();
      if (el("canon-source").value !== source.sample.id || JSON.stringify(binding) !== JSON.stringify(intentSnapshot)) {
        selectSource(); throw new Error("关联输入已改变，请查看更新后的材料和意图，再确认。");
      }
      await write({ kind: "canonConfirm", id: crypto.randomUUID(), sampleId: source.sample.id,
        expectedSourceHash: source.sourceHash, binding }, el("canon-reason").value);
    } catch (error) { status(error.message, "error"); }
  });
  el("canon-source").addEventListener("input", selectSource);
  for (const id of ["canon-binding", "canon-lexeme"]) el(id).addEventListener("input", refreshIntent);
  window.telystaCanon = {
    setBusy(value) { projectBusy = value; controls(); },
    invalidateIntent: refreshIntent,
    setProject(data) {
      generation++; project = data; report = null; source = null; intentSnapshot = null; reading = false; writing = false;
      el("canon-panel").hidden = !data; el("canon-form").hidden = true;
      el("canon-active").replaceChildren(); el("canon-history").replaceChildren();
      if (data?.authorCanon) show(data.authorCanon);
      else { status(data ? "先保存原文或意义请求，再查看可确认材料。" : "请先打开本地档案。"); controls(); }
    },
  };
  window.telystaCanon.setProject(null);
})();
