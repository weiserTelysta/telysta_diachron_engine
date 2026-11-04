// Local project coordination only. Rust validates inputs, owns language state,
// publishes manifests and evaluates both original and current sample readings.
(() => {
  const el = (id) => document.querySelector(`#${id}`);
  const pendingKey = "telysta.finite.pending.v1";
  const pendingPrefix = `${pendingKey}.`;
  const controls = ["finite-create", "finite-open", "finite-close", "finite-append", "finite-set-spelling", "finite-save-meaning", "finite-save-text", "finite-retry", "finite-recover", "finite-discard", "finite-fork", "finite-switch-branch"];
  let state = null;
  let busy = false;
  let pending = null;
  let pendingStorageKey = null;
  let pendingWasUncertain = false;
  let canDiscard = false;
  let persistenceBlocked = false;

  function status(message, kind = "info") {
    el("finite-status").textContent = message;
    el("finite-status").dataset.kind = kind;
  }
  function updateControls() {
    for (const id of controls) el(id).disabled = busy;
    el("finite-root").disabled = busy;
    for (const id of ["finite-create", "finite-append", "finite-set-spelling", "finite-save-meaning", "finite-save-text", "finite-fork", "finite-switch-branch"]) {
      el(id).disabled = busy || !!pending || persistenceBlocked || (id !== "finite-create" && !state);
    }
    el("finite-close").disabled = busy || !state;
    el("finite-pending").hidden = !pending;
    el("finite-discard").hidden = !canDiscard;
    if (pending) el("finite-pending-description").textContent = `待确认请求：${pending.action.request.idempotencyKey} · ${pending.action.projectRoot}。重试会复用原请求。`;
  }
  function remember(request) {
    // Persist before invoking the writer. If this fails, no write is attempted.
    const key = `${pendingPrefix}${request.action.request.idempotencyKey}`;
    if (localStorage.getItem(key)) throw new Error("请求标识已存在；请先确认原请求。");
    localStorage.setItem(key, JSON.stringify(request));
    pending = request;
    pendingStorageKey = key;
    pendingWasUncertain = false;
    canDiscard = false;
    updateControls();
  }
  function forget() {
    // Delete only our own intent. Another app instance can have an unrelated
    // unconfirmed write in the same local origin at the same time.
    try { localStorage.removeItem(pendingStorageKey); } catch { /* A leftover retry is still idempotent. */ }
    pending = null;
    pendingStorageKey = null;
    canDiscard = false;
    restorePending();
    updateControls();
  }
  function uuid() { return crypto.randomUUID(); }
  function envelope(action, query = null) {
    return { schemaVersion: "telysta-finite-project-request.v1", action, query };
  }
  async function invoke(request) {
    const call = window.__TAURI__?.core?.invoke;
    if (!call) throw new Error("请在 Telysta 桌面客户端中打开本地档案。");
    return (await call("finite_project", { requestJson: JSON.stringify(request) })).data;
  }
  function sampleReading(evaluation, presentation) {
    if (evaluation.kind === "gap") return `无法分析：${({ unknownWord: "包含当前词形表中不存在的词", malformedSentence: "不符合此方案支持的句子结构", ambiguousSurface: "存在多种合法解释", inputTooLong: "原文超过分析长度限制" })[evaluation.code] || evaluation.code}`;
    if (presentation) return `${presentation.surface}\n/${presentation.phonemic}/\n${presentation.segmentation}\n${presentation.gloss}`;
    try {
      const evidence = JSON.parse(evaluation.evidenceJson);
      return JSON.stringify(evidence, null, 2);
    } catch { return evaluation.evidenceJson; }
  }
  function render(data, root) {
    state = { data, root };
    el("finite-root").value = root;
    el("finite-session").hidden = false;
    el("finite-identity").textContent = `${data.projectId} · ${data.rootSpec.profile === "telysta-isolating-svo.v1" ? "SVO 分析型" : "SOV 黏着型"}`;
    el("finite-head").textContent = data.historyHead;
    const context = data.branchContext;
    const activeId = context?.activeBranch || "main";
    const branches = context?.branches || [{ id: "main", label: "主支", head: data.historyHead, forkHead: data.revisions[0]?.head }];
    const active = branches.find((b) => b.id === activeId);
    const path = context?.currentPath || [...data.revisions].reverse().map((r) => r.head);
    const inPath = data.revisions.filter((r) => path.includes(r.head));
    el("finite-revision").textContent = `${inPath.length} 次当前路径修订 · 全项目 ${data.revisions.length} 次 · ${data.samples.length} 条样例`;
    const ownHeads = path.slice(0, path.indexOf(active.forkHead) + 1);
    el("finite-branch-description").textContent = `当前：${active.label} · ${branches.length} 个分支。修订记录包含共享祖史，并标示本支新增记录。`;
    const option = (value, label) => { const o = document.createElement("option"); o.value = value; o.textContent = label; return o; };
    el("finite-branch").replaceChildren(...branches.map((b) => option(b.id, b.label)));
    el("finite-branch").value = activeId;
    el("finite-fork-source").replaceChildren(...ownHeads.map((head) => {
      const revision = data.revisions.find((r) => r.head === head);
      return option(head, `修订 ${(revision?.sequence ?? 0) + 1} · ${head.slice(0, 10)}`);
    }));
    el("finite-fork-source").value = data.historyHead;
    const latestSpelling = [...inPath].reverse().find((r) => r.action.kind === "setSpelling");
    el("finite-spelling").value = latestSpelling?.action.spelling || data.rootSpec.spelling;
    el("finite-history").replaceChildren(...inPath.map((r, index) => {
      const item = document.createElement("li");
      const label = { createRoot: "创建祖语", appendSoundChanges: "追加音变", setSpelling: "修改拼写" }[r.action.kind];
      const detail = r.action.kind === "appendSoundChanges" ? r.action.changes.map((c) => ({ IntervocalicVoicing: "元音间浊化", FinalFrontVowelLoss: "词末 i 删除", SibilantStopMerger: "s→t 合流" }[c] || c)).join(" → ")
        : r.action.kind === "setSpelling" ? (r.action.spelling === "Conservative" ? "保留祖语拼写" : "跟随当前读音") : `seed ${r.action.spec?.seed || data.rootSpec.seed}`;
      const shared = context && (!ownHeads.includes(r.head) || r.head === active.forkHead) ? "共享祖史 · " : "";
      item.textContent = `${index + 1} · ${shared}${label || r.action.kind} · ${detail} · ${r.authorReason}`;
      return item;
    }));
    el("finite-samples").replaceChildren(...data.samples.map((sample) => {
      const display = data.sampleDisplays?.find((s) => s.sampleId === sample.id);
      const card = document.createElement("article"); card.className = "sample-card";
      const title = document.createElement("h4");
      title.textContent = sample.input.kind === "surfaceText" ? sample.input.text : "意义请求";
      const note = document.createElement("p"); note.textContent = sample.annotation;
      const source = document.createElement("small"); source.textContent = `来源修订 ${sample.sourceHead}`;
      const original = document.createElement("details");
      const originalTitle = document.createElement("summary"); originalTitle.textContent = sample.input.kind === "meaningRequest"
        ? "来源生成结果（意义请求；不证明唯一分析）" : "来源原文分析（保留）";
      const originalText = document.createElement("pre"); originalText.textContent = sampleReading(sample.originalEvaluation, display?.source);
      original.append(originalTitle, originalText);
      const current = document.createElement("details");
      const currentTitle = document.createElement("summary"); currentTitle.textContent = sample.input.kind === "meaningRequest"
        ? "当前生成结果（意义请求；不证明唯一分析）" : "当前修订的原文独立分析";
      const currentText = document.createElement("pre");
      const evaluation = data.currentSamples.find((s) => s.sampleId === sample.id);
      currentText.textContent = evaluation ? sampleReading(evaluation.evaluation, display?.current) : "当前分析不可用";
      current.append(currentTitle, currentText);
      card.append(title, note, source, original, current);
      return card;
    }));
    window.telystaPreview.setProject(true, data.rootSpec.seed, data.rootSpec.profile);
    window.telystaComparison?.setProject(data);
    updateControls();
  }
  function close() {
    state = null;
    el("finite-session").hidden = true;
    window.telystaPreview.setProject(false);
    window.telystaComparison?.setProject(null);
    updateControls();
    status("已回到内存预览；本地档案保留。");
  }
  async function task(action) {
    if (busy) return;
    busy = true;
    window.telystaPreview.invalidate();
    updateControls();
    try { await action(); }
    catch (error) {
      // Only explicitly known rejections can be discarded. Unknown outcomes
      // keep the exact original intent and require recovery / idempotent retry.
      status(error?.message || String(error), "error");
    } finally { busy = false; updateControls(); }
  }
  async function open() {
    const root = el("finite-root").value.trim();
    const data = await invoke(envelope({ kind: "open", projectRoot: root }));
    render(data, root);
    status("已打开并重放验证本地档案。", "success");
    await window.telystaPreview.refresh();
  }
  function request(command, reason) {
    if (!state) throw new Error("请先打开本地档案。");
    if (!reason.trim()) throw new Error("请填写此次修改的创作原因。");
    const v2 = !!state.data.branchContext || ["forkBranch", "selectBranch"].includes(command.kind);
    return {
      projectId: state.data.projectId, languageId: state.data.languageId,
      commandSchema: v2 ? "telysta-finite-command.v2" : "telysta-finite-command.v1", idempotencyKey: uuid(),
      operationId: `telysta:operation:${uuid()}`, runId: `telysta:run:${uuid()}`,
      expectedAuthority: state.data.authorityHash, expectedHistory: state.data.historyHead,
      ...(v2 ? { expectedBranch: state.data.branchContext?.activeBranch || "main" } : {}),
      authorReason: reason, command,
    };
  }
  async function submit(operation, root) {
    remember(envelope({ kind: "submit", projectRoot: root, request: operation }));
    await retry();
  }
  async function retry() {
    if (!pending) return;
    const root = pending.action.projectRoot;
    let data;
    try { data = await invoke(pending); }
    catch (error) {
      canDiscard = !pendingWasUncertain && ["not_published", "write_conflict", "invalid_request", "invalid_project", "idempotency_conflict", "operation_conflict"].includes(error?.code);
      if (!canDiscard) pendingWasUncertain = true;
      throw error;
    }
    // A confirmed receipt clears the pending intent even if the following
    // read-only sentence projection fails. No fresh-key write retry is needed.
    forget();
    render(data, root);
    status(data.cleanupWarning ? `已保存；清理记录待恢复：${data.cleanupWarning}` : data.replayed ? "已确认原请求；当前档案未重复追加。" : "已保存到本地档案。", "success");
    await window.telystaPreview.refresh();
  }
  el("finite-create").addEventListener("click", () => task(async () => {
    const root = el("finite-root").value.trim();
    const operation = {
      projectId: `telysta:project:${uuid()}`, languageId: `telysta:language:${uuid()}`,
      commandSchema: "telysta-finite-command.v1", idempotencyKey: uuid(),
      operationId: `telysta:operation:${uuid()}`, runId: `telysta:run:${uuid()}`,
      expectedAuthority: null, expectedHistory: null, authorReason: "作者创建祖语项目",
      command: { kind: "language", action: { kind: "createRoot", spec: {
        profile: el("preview-profile").value || "telysta-preview-agglutinative.v1", seed: el("preview-seed").value,
        creativeOrigin: "作者选择固定有限方案及 seed", spelling: "Phonemic",
      } }, sampleChanges: [] },
    };
    await submit(operation, root);
  }));
  el("finite-open").addEventListener("click", () => task(open));
  el("finite-close").addEventListener("click", close);
  el("finite-root").addEventListener("input", () => { if (state) close(); });
  el("finite-retry").addEventListener("click", () => task(retry));
  el("finite-recover").addEventListener("click", () => task(async () => {
    const root = pending?.action.projectRoot || el("finite-root").value.trim();
    const data = await invoke(envelope({ kind: "recover", projectRoot: root }));
    if (data.projectId) render(data, root);
    status(`恢复检查：${data.recovery}。${pending ? "可以继续确认原请求。" : ""}`, "success");
  }));
  el("finite-discard").addEventListener("click", () => {
    if (!canDiscard || busy) return;
    forget(); status("已丢弃已知未提交的请求；请重新打开档案后继续。");
  });
  function change(action) {
    return task(async () => {
      const operation = request({ kind: "language", action, sampleChanges: [] }, el("finite-reason").value);
      await submit(operation, state.root);
    });
  }
  el("finite-append").addEventListener("click", () => change({ kind: "appendSoundChanges", changes: [el("finite-change").value] }));
  el("finite-set-spelling").addEventListener("click", () => change({ kind: "setSpelling", spelling: el("finite-spelling").value }));
  el("finite-fork").addEventListener("click", () => task(async () => {
    const command = { kind: "forkBranch", branchId: `branch-${uuid()}`, label: el("finite-branch-name").value,
      sourceBranch: state?.data.branchContext?.activeBranch || "main", sourceHead: el("finite-fork-source").value };
    await submit(request(command, el("finite-reason").value), state.root);
  }));
  el("finite-switch-branch").addEventListener("click", () => task(async () => {
    await submit(request({ kind: "selectBranch", branchId: el("finite-branch").value }, el("finite-reason").value), state.root);
  }));
  function sample(kind) {
    return task(async () => {
      if (!state) throw new Error("请先打开本地档案。");
      const query = window.telystaPreview.request();
      const input = kind === "meaningRequest" ? { kind, meaning: query.meaning } : { kind, text: query.analyzeText };
      const operation = request({ kind: "workspace", sampleChanges: [{ kind: "add", id: uuid(), input,
        annotation: el("finite-annotation").value, source: { kind: "existing", head: state.data.historyHead } }] }, "作者留存创作样例");
      await submit(operation, state.root);
    });
  }
  el("finite-save-meaning").addEventListener("click", () => sample("meaningRequest"));
  el("finite-save-text").addEventListener("click", () => sample("surfaceText"));
  window.telystaProject = {
    isOpen: () => !!state,
    speechSource: () => state ? { projectRoot: state.root, projectId: state.data.projectId,
      languageId: state.data.languageId, historyHead: state.data.historyHead,
      stateSemanticHash: state.data.stateSemanticHash } : null,
    async compare(otherBranch, meaning) {
      if (!state || busy) throw new Error("请先打开档案，并等待当前操作完成。");
      const snapshot = state;
      const expectedOther = snapshot.data.branchContext?.branches.find((b) => b.id === otherBranch)
        || (otherBranch === "main" && !snapshot.data.branchContext ? { head: snapshot.data.historyHead } : null);
      if (!expectedOther) throw new Error("所选分支不属于当前档案。");
      const data = await invoke({ schemaVersion: "telysta-finite-project-request.v2", query: null,
        action: { kind: "compareBranches", projectRoot: snapshot.root,
          expectedAuthority: snapshot.data.authorityHash, otherBranch, meaning } });
      if (state !== snapshot || busy) throw new Error("档案已切换，请重新对照。");
      const report = data.comparison;
      if (data.schemaVersion !== "telysta-finite-project-response.v3"
        || !report || report.schemaVersion !== "telysta-branch-comparison.v1"
        || report.projectId !== snapshot.data.projectId || report.languageId !== snapshot.data.languageId
        || report.authorityHash !== snapshot.data.authorityHash
        || report.currentBranch !== (snapshot.data.branchContext?.activeBranch || "main")
        || report.current.historyHead !== snapshot.data.historyHead || report.otherBranch !== otherBranch
        || report.other.historyHead !== expectedOther.head
        || JSON.stringify(report.meaning) !== JSON.stringify(meaning)) {
        throw new Error("对照报告与所选档案或输入不匹配，请重新打开档案。");
      }
      return report;
    },
    async query(input) {
      if (!state) throw new Error("当前没有打开的档案。");
      const root = state.root;
      const data = await invoke(envelope({ kind: "open", projectRoot: root }, { meaning: input.meaning, analyzeText: input.analyzeText }));
      if (!state || state.root !== root) throw new Error("档案已切换，请重新生成句子。");
      // A query must not silently move the UI to another writer's revision.
      if (data.authorityHash !== state.data.authorityHash) throw new Error("本地档案已更新，请重新打开以查看当前修订。");
      return { data: { ...data.preview, manualMarkdown: data.manualMarkdown } };
    },
  };
  function restorePending() {
    try {
      const keys = [];
      // Keep the previous single-key format recoverable. New writes each have
      // their own immutable key, avoiding shared-map read/modify/write races.
      for (let i = 0; i < localStorage.length; i++) {
        const key = localStorage.key(i);
        if (key === pendingKey || key?.startsWith(pendingPrefix)) keys.push(key);
      }
      keys.sort();
      if (!keys.length) return;
      const key = keys[0];
      const value = JSON.parse(localStorage.getItem(key));
      if (value.schemaVersion !== "telysta-finite-project-request.v1" || value.action?.kind !== "submit" || !value.action.request?.idempotencyKey || typeof value.action.projectRoot !== "string") throw new Error("待确认请求格式无效，请保留记录以便检查。");
      pending = value;
      pendingStorageKey = key;
      // A previous view could have lost the response after a successful write.
      // Later parsing/I/O failures cannot prove that earlier intent uncommitted.
      pendingWasUncertain = true;
      canDiscard = false;
    } catch (error) { persistenceBlocked = true; status(error.message, "error"); }
  }
  window.addEventListener?.("storage", () => {
    if (!busy && !pending) { restorePending(); updateControls(); }
  });
  restorePending();
  updateControls();
})();
