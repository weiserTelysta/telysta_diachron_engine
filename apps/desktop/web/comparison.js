// Read-only Rust projections. No language rules, ancestor inference or writer.
(() => {
  const el = (id) => document.querySelector(`#${id}`);
  let project = null;
  let revision = 0;
  let busy = false;
  let report = null;
  function status(text, kind = "info") {
    el("comparison-status").textContent = text;
    el("comparison-status").dataset.kind = kind;
  }
  function controls() {
    el("compare-branches").disabled = !project || busy;
    el("export-comparison").disabled = !report || busy;
  }
  function invalidate() {
    revision++;
    report = null;
    el("comparison-result").hidden = true;
    status("输入已更改，请重新对照。");
    controls();
  }
  function node(tag, text, className) {
    const item = document.createElement(tag);
    if (text !== undefined) item.textContent = text;
    if (className) item.className = className;
    return item;
  }
  function details(title, data) {
    const item = node("details", undefined, "trace-details");
    item.append(node("summary", title), node("pre", JSON.stringify(data, null, 2)));
    return item;
  }
  function render(data) {
    const views = [["共同祖先", data.ancestor], ["当前支", data.current], ["比较支", data.other]];
    const m = data.meaning;
    const phrase = (p) => `${p.noun}（${p.number === "Plural" ? "复数" : "单数"}）`;
    el("comparison-meaning").textContent = m.subject
      ? `同一意义：${phrase(m.subject)} · ${m.predicate}${m.object ? ` · ${phrase(m.object)}` : ""} · ${m.tense === "Past" ? "过去" : "现在"} · ${m.polarity === "Negative" ? "否定" : "肯定"}。共同规则 ${data.sharedRuleCount} 条。`
      : `共同规则 ${data.sharedRuleCount} 条。`;
    el("comparison-views").replaceChildren(...views.map(([role, view]) => {
      const card = node("article", undefined, "comparison-card");
      card.append(node("p", role, "eyebrow"), node("h3", view.label),
        node("p", view.sentence.surface, "surface"), node("p", `/${view.sentence.phonemic}/`, "phonemic"),
        node("p", view.sentence.segmentation), node("p", view.sentence.gloss, "muted"));
      const reading = view.reading.status === "ok" ? "独立文本分析：可唯一恢复意义。"
        : view.reading.code === "ambiguous_surface" ? "独立文本分析：有多种合法解释，不能唯一恢复意义。"
          : `独立文本分析：${view.reading.message}`;
      card.append(node("p", reading, view.reading.status === "gap" ? "comparison-gap" : "muted"),
        details("句中实际词形、词素与音变", view.sentence.analysis),
        details("独立分析证据", view.reading),
        details("从共同祖先到本支的修订与规则", { head: view.historyHead, state: view.stateSemanticHash,
          spelling: view.spellingMode, rules: view.rules, revisions: view.revisionsAfterAncestor }));
      return card;
    }));
    el("comparison-lexemes").replaceChildren(...data.lexemes.map((row) => {
      const tr = node("tr");
      tr.append(node("th", row.gloss));
      for (const form of [row.ancestor, row.current, row.other]) {
        const td = node("td");
        td.append(node("span", form.spelling), node("small", `/${form.phonemic}/`));
        tr.append(td);
      }
      return tr;
    }));
    el("comparison-evidence").textContent = JSON.stringify(data.lexemes, null, 2);
    el("comparison-result").hidden = false;
    report = data;
    status("已对照同一保存快照；分支、修订和样例未修改。", "success");
  }
  el("comparison-branch").addEventListener("input", invalidate);
  el("compare-branches").addEventListener("click", async () => {
    if (!project || busy) return;
    invalidate();
    const currentRevision = revision;
    busy = true;
    controls();
    status("正在读取保存的分支与共同祖先…");
    try {
      const meaning = window.telystaPreview.request().meaning;
      const data = await window.telystaProject.compare(el("comparison-branch").value, meaning);
      if (revision !== currentRevision) return;
      render(data);
    } catch (error) {
      if (revision === currentRevision) status(error?.message || String(error), "error");
    } finally {
      busy = false;
      controls();
    }
  });
  el("export-comparison").addEventListener("click", () => {
    if (!report || busy) return;
    const url = URL.createObjectURL(new Blob([report.manualMarkdown], { type: "text/markdown;charset=utf-8" }));
    const link = document.createElement("a");
    link.href = url;
    link.download = `telysta-comparison-${report.currentBranch}-${report.otherBranch}.md`;
    document.body.append(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  });
  window.telystaComparison = {
    invalidate,
    setProject(data) {
      invalidate();
      project = data;
      el("comparison-panel").hidden = !data;
      const branches = data?.branchContext?.branches || (data ? [{ id: "main", label: "主支" }] : []);
      const active = data?.branchContext?.activeBranch || "main";
      el("comparison-branch").replaceChildren(...branches.map((b) => {
        const option = node("option", b.label); option.value = b.id; return option;
      }));
      el("comparison-branch").value = branches.find((b) => b.id !== active)?.id || active;
      controls();
    },
  };
})();
