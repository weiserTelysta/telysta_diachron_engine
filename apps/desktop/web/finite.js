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
  let reviewed = null;
  let impactVersion = 0;
  let referenceView = false;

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
    el("finite-confirm-change").disabled = busy || !!pending || persistenceBlocked || !reviewed;
    el("finite-export-impact").disabled = busy || !reviewed;
    el("finite-pending").hidden = !pending;
    el("finite-discard").hidden = !canDiscard;
    if (pending) el("finite-pending-description").textContent = `待确认请求：${pending.action.request.idempotencyKey} · ${pending.action.projectRoot}。重试会复用原请求。`;
    window.telystaCanon?.setBusy(busy);
    window.telystaSoundDesign?.setBusy(busy || !!pending);
    window.telystaLexical?.setBusy(busy || !!pending || persistenceBlocked);
    window.telystaReference?.setBusy(busy || !!pending || persistenceBlocked);
    el("finite-reference").disabled = busy || !!pending || persistenceBlocked || !state;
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
    if (presentation) return [presentation.surface, `/${presentation.phonemic}/`, presentation.segmentation, presentation.gloss].filter(Boolean).join("\n");
    try {
      const evidence = JSON.parse(evaluation.evidenceJson);
      return JSON.stringify(evidence, null, 2);
    } catch { return evaluation.evidenceJson; }
  }
  function render(data, root) {
    // A known commit is acknowledged even when its read projection fails. The
    // original intent has already been cleared; reopen before any new write.
    if (data.projectionError) {
      close(); el("finite-root").value = root;
      status(`保存/恢复回执已收到，当前显示失败：${data.projectionError}。请重新打开档案。`, "error");
      return false;
    }
    // Require the complete scene client; a missing module must never fall
    // through to the older language-only display or retain its write session.
    const reference = data.schemaVersion === "telysta-finite-project-response.v8" || !!data.reference
      || data.writeContext?.commandSchema === "telysta-finite-command.v6";
    if (reference) {
      if (!window.telystaReference) {
        close(); el("finite-root").value = root;
        status("当前界面无法完整显示此档案中的名字、指称和场景；请保留档案。", "error");
        return false;
      }
      try { window.telystaReference.validate(data); }
      catch (error) { close(); el("finite-root").value = root; throw error; }
      referenceView = true;
    }
    const lexical = data.schemaVersion === "telysta-finite-project-response.v7";
    const previous = state?.data;
    const destination = reference && !previous?.reference ? "reference" : lexical && !previous?.lexical ? "lexicon" : null;
    if (lexical) {
      validateLexical(data);
      if (data.writeContext.commandSchema !== "telysta-finite-command.v5") throw new Error("只读资料不能替代正式打开的词汇档案。");
    }
    if (!reference && !lexical && (data.schemaVersion === "telysta-finite-project-response.v6" || data.rootSpec?.generation)) {
      if (data.schemaVersion !== "telysta-finite-project-response.v6"
        || data.writeContext?.commandSchema !== "telysta-finite-command.v4"
        || typeof data.writeContext?.hasCanonHistory !== "boolean"
        || !data.rootSpec?.generation || !data.soundDesign
        || stable(data.rootSpec.generation) !== stable(data.soundDesign.configuration)) {
        throw new Error("配置语言的写入上下文或声音报告不完整，请重新打开。");
      }
    }
    invalidateImpact();
    state = { data, root };
    el("finite-root").value = root;
    el("finite-location").textContent = root;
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
      const label = { createRoot: "创建祖语", appendSoundChanges: "追加音变", setSpelling: "修改拼写", enableLexicon: "启用词汇扩展", coinNoun: "新增名词", addNounSense: "新增义项" }[r.action.kind];
      const detail = r.action.kind === "appendSoundChanges" ? r.action.changes.map((c) => ({ IntervocalicVoicing: "元音间浊化", FinalFrontVowelLoss: "词末 i 删除", SibilantStopMerger: "s→t 合流" }[c] || c)).join(" → ")
        : r.action.kind === "setSpelling" ? (r.action.spelling === "Conservative" ? "保留祖语拼写" : "跟随当前读音") : r.action.kind === "enableLexicon" ? "保留旧修订，显式启用" : r.action.request?.label || `seed ${r.action.spec?.seed || data.rootSpec.seed}`;
      const shared = context && (!ownHeads.includes(r.head) || r.head === active.forkHead) ? "共享祖史 · " : "";
      item.textContent = `${index + 1} · ${shared}${label || r.action.kind} · ${detail} · ${r.authorReason}`;
      return item;
    }));
    el("finite-samples").replaceChildren(...(reference ? [] : data.samples).map((sample) => {
      const display = data.sampleDisplays?.find((s) => s.sampleId === sample.id);
      const full = data.lexical?.samples.find((s) => s.source.id === sample.id);
      const isMeaning = sample.input.kind !== "surfaceText";
      const card = document.createElement("article"); card.className = "sample-card";
      const title = document.createElement("h4");
      title.textContent = sample.input.kind === "surfaceText" ? sample.input.text : "意义请求";
      const note = document.createElement("p"); note.textContent = sample.annotation;
      const source = document.createElement("small"); source.textContent = `来源修订 ${sample.sourceHead}`;
      const original = document.createElement("details");
      const originalTitle = document.createElement("summary"); originalTitle.textContent = isMeaning
        ? "来源生成结果（意义请求；不证明唯一分析）" : "来源原文分析（保留）";
      const originalText = document.createElement("pre"); originalText.textContent = sampleReading(sample.originalEvaluation, full?.sourceView.sentence || display?.source);
      original.append(originalTitle, originalText);
      const current = document.createElement("details");
      const currentTitle = document.createElement("summary"); currentTitle.textContent = isMeaning
        ? "当前生成结果（意义请求；不证明唯一分析）" : "当前修订的原文独立分析";
      const currentText = document.createElement("pre");
      const evaluation = data.currentSamples.find((s) => s.sampleId === sample.id);
      currentText.textContent = evaluation ? sampleReading(evaluation.evaluation, full?.currentView.sentence || display?.current) : "当前分析不可用";
      current.append(currentTitle, currentText);
      card.append(title, note, source, original, current);
      return card;
    }));
    window.telystaPreview.setProject(!reference, data.rootSpec.seed, data.rootSpec.profile);
    window.telystaSoundDesign?.setProject(true, data.rootSpec.generation);
    window.telystaComparison?.setProject(lexical || reference ? null : data);
    window.telystaCanon?.setProject(lexical || reference ? null : data);
    window.telystaLexical?.setProject(reference ? null : data);
    try { window.telystaReference?.setProject(reference ? data : null); }
    catch (error) { close(); el("finite-root").value = root; throw error; }
    el("preview-settings").hidden = lexical || reference;
    if (lexical || reference) el("workbench").hidden = true;
    window.telystaWizard?.projectOpened(root, destination);
    updateControls();
    return true;
  }
  function close() {
    invalidateImpact();
    state = null;
    referenceView = false;
    el("finite-session").hidden = true;
    window.telystaSoundDesign?.setProject(false);
    window.telystaPreview.setProject(false);
    window.telystaComparison?.setProject(null);
    window.telystaCanon?.setProject(null);
    window.telystaLexical?.setProject(null);
    window.telystaReference?.setProject(null);
    el("preview-settings").hidden = false;
    window.telystaWizard?.showProjectPage("projects");
    updateControls();
    status("已回到内存预览；本地档案保留。");
  }
  async function task(action, invalidatePreview = true) {
    if (busy) return;
    busy = true;
    invalidateImpact();
    if (invalidatePreview) window.telystaPreview.invalidate();
    updateControls();
    try { await action(); }
    catch (error) {
      // Only explicitly known rejections can be discarded. Unknown outcomes
      // keep the exact original intent and require recovery / idempotent retry.
      status(error?.message || String(error), "error");
    } finally { busy = false; updateControls(); }
  }
  function projectFolder() {
    const root = el("finite-root").value.trim();
    if (!root) throw new Error("请填写本地项目文件夹。创建时可填写尚不存在的新目录。");
    return root;
  }
  async function open() {
    const root = projectFolder();
    let data;
    try { data = await invoke(envelope({ kind: "open", projectRoot: root })); }
    catch (error) {
      if (error?.code !== "recovery_required") throw error;
      throw new Error(pending && pending.action.projectRoot !== root
        ? "此档案需要恢复。请先处理下方其他档案的待确认请求，再检查此档案的中断恢复。"
        : "此档案有中断的保存，请点击「检查中断恢复」。");
    }
    if (await present(data, root) === false) return;
    status("已打开并重放验证本地档案。", "success");
    if (!state.data.lexical && !state.data.reference) await window.telystaPreview.refresh();
  }
  function referenceEnvelope(data, root, action) {
    return {schemaVersion: "telysta-finite-project-request.v6", projectRoot: root,
      projectId: data.projectId, languageId: data.languageId, expectedAuthority: data.authorityHash, action};
  }
  function validateReference(data, snapshot) {
    window.telystaReference.validate(data);
    if (data.projectId !== snapshot.projectId || data.languageId !== snapshot.languageId
      || data.authorityHash !== snapshot.authorityHash || data.historyHead !== snapshot.historyHead
      || data.stateSemanticHash !== snapshot.stateSemanticHash) throw new Error("场景资料与当前档案不匹配，请重新打开。");
  }
  async function present(data, root) {
    if (referenceView && !data.reference && !data.projectionError) {
      try {
        const full = await invoke(referenceEnvelope(data, root, {kind: "catalog"}));
        validateReference(full, data); data = full;
      } catch (error) {
        close(); el("finite-root").value = root;
        status(`档案响应已收到，完整场景资料读取失败：${error.message}。请重新打开。`, "error"); return false;
      }
    }
    return render(data, root);
  }
  function request(command, reason) {
    if (!state) throw new Error("请先打开本地档案。");
    if (!reason.trim()) throw new Error("请填写此次修改的创作原因。");
    const v6 = state.data.writeContext?.commandSchema === "telysta-finite-command.v6"
      || command.kind === "referenceWorkspace" || command.action?.kind === "enableReference";
    const v5 = state.data.writeContext?.commandSchema === "telysta-finite-command.v5"
      || command.action?.kind === "enableLexicon";
    const v4 = state.data.writeContext?.commandSchema === "telysta-finite-command.v4";
    const v3 = hasCanonHistory(state.data)
      || ["canonConfirm", "canonRevoke"].includes(command.kind);
    const v2 = !!state.data.branchContext || ["forkBranch", "selectBranch"].includes(command.kind);
    return {
      projectId: state.data.projectId, languageId: state.data.languageId,
      commandSchema: v6 ? "telysta-finite-command.v6" : v5 ? "telysta-finite-command.v5" : v4 ? "telysta-finite-command.v4" : v3 ? "telysta-finite-command.v3" : v2 ? "telysta-finite-command.v2" : "telysta-finite-command.v1", idempotencyKey: uuid(),
      operationId: `telysta:operation:${uuid()}`, runId: `telysta:run:${uuid()}`,
      expectedAuthority: state.data.authorityHash, expectedHistory: state.data.historyHead,
      ...(v2 || v3 || v4 || v5 || v6 ? { expectedBranch: state.data.branchContext?.activeBranch || "main" } : {}),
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
    if (await present(data, root) === false) return;
    status(data.cleanupWarning ? `已保存；清理记录待恢复：${data.cleanupWarning}` : data.replayed ? "已确认原请求；当前档案未重复追加。" : "已保存到本地档案。", "success");
    if (!state.data.lexical && !state.data.reference) await window.telystaPreview.refresh();
  }
  el("finite-create").addEventListener("click", () => task(async () => {
    const root = projectFolder();
    const generation = window.telystaSoundDesign?.read();
    const operation = {
      projectId: `telysta:project:${uuid()}`, languageId: `telysta:language:${uuid()}`,
      commandSchema: generation ? "telysta-finite-command.v4" : "telysta-finite-command.v1", idempotencyKey: uuid(),
      operationId: `telysta:operation:${uuid()}`, runId: `telysta:run:${uuid()}`,
      expectedAuthority: null, expectedHistory: null, authorReason: "作者创建祖语项目",
      command: { kind: "language", action: { kind: "createRoot", spec: {
        profile: el("preview-profile").value || "telysta-preview-agglutinative.v1", seed: el("preview-seed").value,
        creativeOrigin: "作者选择固定有限方案及 seed", spelling: "Phonemic",
        ...(generation ? { generation } : {}),
      } }, sampleChanges: [] },
    };
    await submit(operation, root);
  }));
  el("finite-open").addEventListener("click", () => task(open));
  el("finite-reference").addEventListener("click", () => task(async () => {
    if (!state || !window.telystaReference) throw new Error("请先打开档案。");
    const snapshot = state, data = await invoke(referenceEnvelope(snapshot.data, snapshot.root, {kind: "catalog"}));
    validateReference(data, snapshot.data);
    if (render(data, snapshot.root) !== false) status("已只读进入名字与场景工作区；语言层和保存格式未改变。", "success");
  }));
  el("finite-close").addEventListener("click", () => {
    close();
    window.telystaWizard?.projectClosed();
  });
  el("finite-root").addEventListener("input", () => { if (state) close(); });
  el("finite-retry").addEventListener("click", () => task(retry));
  el("finite-recover").addEventListener("click", () => task(async () => {
    const root = pending?.action.projectRoot || projectFolder();
    const data = await invoke(envelope({ kind: "recover", projectRoot: root }));
    if (data.projectId && await present(data, root) === false) return;
    status(`恢复检查：${data.recovery}。${pending ? "可以继续确认原请求。" : ""}`, "success");
  }));
  el("finite-discard").addEventListener("click", () => {
    if (!canDiscard || busy) return;
    forget(); status("已丢弃已知未提交的请求；请重新打开档案后继续。");
  });
  function stable(value) {
    if (Array.isArray(value)) return `[${value.map(stable).join(",")}]`;
    if (value && typeof value === "object") return `{${Object.keys(value).sort().map((k) => `${JSON.stringify(k)}:${stable(value[k])}`).join(",")}}`;
    return JSON.stringify(value);
  }
  function validateLexical(data) {
    const r = data.lexical, w = data.writeContext;
    if (data.schemaVersion !== "telysta-finite-project-response.v7" || !r
      || r.schemaVersion !== "telysta-lexical-project.v1" || !w || !r.snapshot || !r.catalog
      || typeof data.historyHead !== "string" || typeof data.stateSemanticHash !== "string"
      || typeof data.authorityHash !== "string" || !data.rootSpec
      || ![1,2,3,4,5].some((v) => w.commandSchema === `telysta-finite-command.v${v}`)
      || typeof w.hasCanonHistory !== "boolean" || typeof w.lexicalEnabled !== "boolean"
      || r.snapshot.historyHead !== data.historyHead || r.snapshot.stateSemanticHash !== data.stateSemanticHash
      || r.snapshot.lexicalEnabled !== w.lexicalEnabled || r.catalog.lexicalEnabled !== w.lexicalEnabled
      || !Array.isArray(r.catalog.senses) || !Array.isArray(r.catalog.predicates)
      || !Array.isArray(r.samples) || !r.canon || !Array.isArray(r.canon.active)
      || !Array.isArray(r.canon.decisions) || !data.branchContext || !Array.isArray(data.branchContext.branches)) {
      throw new Error("完整词汇报告或档案上下文缺失，请重新打开。");
    }
  }
  function hasCanonHistory(data) {
    return data.writeContext ? data.writeContext.hasCanonHistory
      : !!data.reference?.hasCanonHistory || !!data.authorCanon?.hasCanonHistory || data.schemaVersion === "telysta-finite-project-response.v5";
  }
  function impactInputs() {
    return stable({ change: el("finite-change").value, spelling: el("finite-spelling").value,
      reason: el("finite-reason").value, meaning: window.telystaPreview.request().meaning });
  }
  function invalidateImpact() {
    impactVersion++;
    reviewed = null;
    el("finite-impact").hidden = true;
    el("finite-confirm-change").disabled = true;
    el("finite-export-impact").disabled = true;
  }
  const aspectNames = { spelling: "拼写", pronunciation: "读音", segmentation: "词素切分", meaning: "意义", analysis: "分析结果" };
  function impactReading(reading) {
    if (!reading) return "原文尚无受支持的分析";
    return reading.status === "gap" ? `独立分析：${reading.code === "ambiguous_surface" ? "存在多种合法解释" : reading.code}` : "表面可独立分析";
  }
  function textNode(tag, text) {
    const node = document.createElement(tag); node.textContent = text; return node;
  }
  function impactChanges(changes) {
    return changes.length ? changes.map((a) => aspectNames[a] || a).join("、") : "未变化";
  }
  function impactSentence(sentence) {
    return `${sentence.surface}\n/${sentence.phonemic}/\n${sentence.segmentation}\n${sentence.gloss}`;
  }
  function renderCanonImpact(canon) {
    el("finite-impact-canon-section").hidden = !canon;
    el("finite-impact-canon").replaceChildren(...(canon?.confirmations || []).map((item) => {
      const card = document.createElement("article"); card.className = "sample-card";
      const source = item.confirmation.source;
      card.append(textNode("h4", source.input.kind === "surfaceText" ? source.input.text : "已确认的意义请求"),
        textNode("p", `原文分析变化：${impactChanges(item.sourceChanges)}。关联意图不作为原文分析的答案。`));
      for (const [label, view] of [["原文 · 修改前", item.sourceBefore], ["原文 · 候选后", item.sourceAfter]]) {
        // Both projections come from Rust; the author binding never replaces them.
        card.append(textNode("h4", label), textNode("pre", sampleReading(view.evaluation, view.sentence)), textNode("p", impactReading(view.reading)));
      }
      const intent = item.intent;
      if (intent.kind === "undecidedSpelling") {
        card.append(textNode("p", "仅保留原拼写；含义与读音仍未定，没有推测关联表达。"));
      } else {
        card.append(textNode("h4", intent.kind === "lexeme" ? `关联词根：${intent.gloss}` : "关联意义的表达"),
          textNode("p", `关联表达变化：${impactChanges(intent.changes)}。以下不是原文的释读证明。`));
        for (const [label, view] of [["关联 · 修改前", intent.before], ["关联 · 候选后", intent.after]]) {
          card.append(textNode("h4", label));
          if (intent.kind === "lexeme") {
            card.append(textNode("pre", `${view.form.spelling}\n/${view.form.phonemic}/`),
              textNode("p", `其他同音词项：${view.homophones.length}；其他同形词项：${view.homographs.length}。词项身份各自保留。`));
          } else {
            card.append(textNode("pre", impactSentence(view.sentence)), textNode("p", impactReading(view.reading)));
          }
        }
      }
      const evidence = document.createElement("details");
      evidence.append(textNode("summary", "来源、确认原因与完整关联证据"), textNode("pre", JSON.stringify(item, null, 2)));
      card.append(evidence);
      return card;
    }));
    if (canon && !canon.confirmations.length) el("finite-impact-canon").append(textNode("p", "当前没有活跃确认；此前的确认和撤销仍保留在项目日志。"));
  }
  function renderImpact(report) {
    const canon = report.canon;
    el("finite-impact-summary").textContent = `${report.changedSamples} / ${report.samples.length} 条样例、${report.changedLexemes} / ${report.lexemes.length} 个词根发生变化。${canon ? `${canon.changedConfirmations} / ${canon.confirmations.length} 条作者确认受影响，${canon.unresolvedConfirmations} 条仍含义未定。` : ""}来源原文与来源分析保留。`;
    renderCanonImpact(canon);
    el("finite-impact-sentence").replaceChildren(...[["修改前", report.before], ["候选结果", report.after]].map(([label, view]) => {
      const card = document.createElement("article"); card.className = "sample-card";
      card.append(textNode("h4", label), textNode("pre", `${view.sentence.surface}\n/${view.sentence.phonemic}/\n${view.sentence.segmentation}\n${view.sentence.gloss}`), textNode("p", impactReading(view.reading)));
      return card;
    }));
    el("finite-impact-samples").replaceChildren(...report.samples.map((item) => {
      const card = document.createElement("article"); card.className = "sample-card";
      const sample = item.sample;
      card.append(textNode("h4", sample.input.kind === "surfaceText" ? sample.input.text : "意义请求"),
        textNode("p", sample.annotation), textNode("small", `来源修订 ${sample.sourceHead}`),
        textNode("p", item.changes.length ? `变化：${item.changes.map((a) => aspectNames[a] || a).join("、")}` : "本次修改未改变分析或表达"));
      for (const [label, view] of [["修改前", item.before], ["候选结果", item.after]]) {
        card.append(textNode("h4", label), textNode("pre", sampleReading(view.evaluation, view.sentence)), textNode("p", impactReading(view.reading)));
      }
      return card;
    }));
    el("finite-impact-lexemes").replaceChildren(...report.lexemes.map((item) =>
      textNode("p", `${item.gloss}：${item.before.spelling} /${item.before.phonemic}/ → ${item.after.spelling} /${item.after.phonemic}/`)));
    el("finite-impact").hidden = false;
  }
  function change(action) {
    if (state?.data.reference) {
      window.telystaWizard?.showProjectPage("reference");
      return window.telystaReference.previewChange(action, el("finite-reason").value);
    }
    if (state?.data.lexical) {
      window.telystaWizard?.showProjectPage("lexicon");
      return window.telystaLexical.previewChange(action, el("finite-reason").value);
    }
    return task(async () => {
      if (pending || persistenceBlocked) throw new Error("请先处理待确认的保存请求。");
      const snapshot = state;
      const operation = request({ kind: "language", action, sampleChanges: [] }, el("finite-reason").value);
      const version = impactVersion, inputs = impactInputs();
      const meaning = window.telystaPreview.request().meaning;
      let data;
      try {
        data = await invoke({ schemaVersion: "telysta-finite-project-request.v3", query: null,
          action: { kind: "previewChange", projectRoot: snapshot.root, request: operation, meaning } });
      } catch (error) {
        if (version !== impactVersion || state !== snapshot || inputs !== impactInputs()) return;
        throw error;
      }
      if (version !== impactVersion || state !== snapshot || inputs !== impactInputs()) return;
      const report = data.impact;
      if (data.schemaVersion !== "telysta-finite-project-response.v4" || !report
        || report.schemaVersion !== (hasCanonHistory(snapshot.data) ? "telysta-change-impact.v2" : "telysta-change-impact.v1")
        || (report.schemaVersion === "telysta-change-impact.v2") !== !!report.canon
        || report.projectId !== snapshot.data.projectId || report.languageId !== snapshot.data.languageId
        || report.authorityHash !== snapshot.data.authorityHash
        || report.activeBranch !== (snapshot.data.branchContext?.activeBranch || "main")
        || report.before.historyHead !== snapshot.data.historyHead
        || stable(report.proposedRequest) !== stable(operation) || stable(report.meaning) !== stable(meaning)) {
        throw new Error("影响报告与当前档案或修改不匹配，请重新预览。");
      }
      renderImpact(report);
      reviewed = { report, operation, snapshot, inputs };
      status("已计算修改影响；查看候选后可确认保存，或取消。", "success");
    }, false);
  }
  el("finite-confirm-change").addEventListener("click", () => {
    const selected = reviewed;
    if (!selected || busy || pending || persistenceBlocked) return;
    if (state !== selected.snapshot || selected.inputs !== impactInputs()) {
      invalidateImpact(); status("输入已改变，请重新预览影响。"); return;
    }
    // The exact reviewed request enters the existing durable intent/retry path.
    return task(() => submit(selected.operation, selected.snapshot.root));
  });
  el("finite-cancel-change").addEventListener("click", invalidateImpact);
  el("finite-export-impact").addEventListener("click", () => {
    if (!reviewed || busy || reviewed.inputs !== impactInputs()) return;
    const url = URL.createObjectURL(new Blob([reviewed.report.manualMarkdown], { type: "text/markdown;charset=utf-8" }));
    const link = document.createElement("a"); link.href = url; link.download = "language-change-impact.md";
    document.body.append(link); link.click(); link.remove(); setTimeout(() => URL.revokeObjectURL(url), 0);
  });
  for (const id of ["finite-change", "finite-spelling", "finite-reason"]) el(id).addEventListener("input", invalidateImpact);
  window.telystaImpact = { invalidate: invalidateImpact };
  el("finite-append").addEventListener("click", () => change({ kind: "appendSoundChanges", changes: [el("finite-change").value] }));
  el("finite-set-spelling").addEventListener("click", () => change({ kind: "setSpelling", spelling: el("finite-spelling").value }));
  el("finite-fork").addEventListener("click", () => {
    const command = { kind: "forkBranch", branchId: `branch-${uuid()}`, label: el("finite-branch-name").value,
      sourceBranch: state?.data.branchContext?.activeBranch || "main", sourceHead: el("finite-fork-source").value };
    if (state?.data.reference) {
      window.telystaWizard?.showProjectPage("reference");
      return window.telystaReference.previewCommand(command, el("finite-reason").value);
    }
    return task(async () => submit(request(command, el("finite-reason").value), state.root));
  });
  el("finite-switch-branch").addEventListener("click", () => {
    const command = { kind: "selectBranch", branchId: el("finite-branch").value };
    if (state?.data.reference) {
      window.telystaWizard?.showProjectPage("reference");
      return window.telystaReference.previewCommand(command, el("finite-reason").value);
    }
    return task(async () => submit(request(command, el("finite-reason").value), state.root));
  });
  function sample(kind) {
    if (state?.data.reference) {
      window.telystaWizard?.showProjectPage("reference");
      return window.telystaReference.previewSample(kind, el("finite-annotation").value);
    }
    return task(async () => {
      if (!state) throw new Error("请先打开本地档案。");
      const query = state.data.lexical ? null : window.telystaPreview.request();
      const input = state.data.lexical ? window.telystaLexical.sampleInput(kind)
        : kind === "meaningRequest" ? { kind, meaning: query.meaning } : { kind, text: query.analyzeText };
      const operation = request({ kind: "workspace", sampleChanges: [{ kind: "add", id: uuid(), input,
        annotation: el("finite-annotation").value, source: { kind: "existing", head: state.data.historyHead } }] }, "作者留存创作样例");
      await submit(operation, state.root);
    });
  }
  el("finite-save-meaning").addEventListener("click", () => sample("meaningRequest"));
  el("finite-save-text").addEventListener("click", () => sample("surfaceText"));
  window.telystaProject = {
    isOpen: () => !!state,
    isLexical: () => !!state?.data.lexical,
    isReference: () => !!state?.data.reference,
    prepare(command, reason) {
      if (!state || busy || pending || persistenceBlocked) throw new Error("请先处理当前操作或待确认请求。");
      return request(command, reason);
    },
    async lexical(action) {
      if (!state || busy || pending) throw new Error("请等待档案操作完成，并处理待确认请求。");
      const snapshot = state;
      const data = await invoke({schemaVersion: "telysta-finite-project-request.v5",
        projectRoot: snapshot.root, projectId: snapshot.data.projectId, languageId: snapshot.data.languageId,
        expectedAuthority: snapshot.data.authorityHash, action});
      if (state !== snapshot || busy || pending) throw new Error("档案已切换，请重新查询。");
      validateLexical(data);
      if (data.projectId !== snapshot.data.projectId || data.languageId !== snapshot.data.languageId
        || data.authorityHash !== snapshot.data.authorityHash || data.historyHead !== snapshot.data.historyHead
        || data.stateSemanticHash !== snapshot.data.stateSemanticHash) throw new Error("查询报告与当前档案不匹配，请重新打开。");
      return data;
    },
    async reference(action) {
      if (!state || busy || pending || persistenceBlocked || !state.data.reference) throw new Error("请先进入完整场景工作区，并处理待确认请求。");
      const snapshot = state, data = await invoke(referenceEnvelope(snapshot.data, snapshot.root, action));
      if (state !== snapshot || busy || pending || persistenceBlocked) throw new Error("档案已切换，请重新读取场景资料。");
      validateReference(data, snapshot.data); return data;
    },
    async submitPrepared(operation) {
      if (!state || busy || pending || persistenceBlocked) throw new Error("请先处理当前操作或待确认请求。");
      if (operation.projectId !== state.data.projectId || operation.languageId !== state.data.languageId
        || operation.expectedAuthority !== state.data.authorityHash || operation.expectedHistory !== state.data.historyHead
        || operation.expectedBranch !== (operation.commandSchema === "telysta-finite-command.v1" ? undefined : state.data.branchContext?.activeBranch || "main")) throw new Error("候选所属档案已改变，请重新预览。");
      const root = state.root;
      return task(() => submit(operation, root));
    },
    canWrite: () => !!state && !busy && !pending && !persistenceBlocked,
    async inspectCanon() {
      if (!state || busy) throw new Error("请先打开档案，并等待当前操作完成。");
      const snapshot = state;
      const data = await invoke({ schemaVersion: "telysta-finite-project-request.v4", query: null,
        action: { kind: "inspectCanon", projectRoot: snapshot.root, expectedAuthority: snapshot.data.authorityHash } });
      if (state !== snapshot || busy) throw new Error("档案已切换，请重新查看作者材料。");
      const report = data.authorCanon;
      if (data.schemaVersion !== "telysta-finite-project-response.v5" || !report
        || report.schemaVersion !== "telysta-author-canon.v1"
        || report.projectId !== snapshot.data.projectId || report.languageId !== snapshot.data.languageId
        || report.authorityHash !== snapshot.data.authorityHash || report.historyHead !== snapshot.data.historyHead
        || report.activeBranch !== (snapshot.data.branchContext?.activeBranch || "main")
        || report.profile !== snapshot.data.rootSpec.profile) {
        throw new Error("作者材料报告与当前档案不匹配，请重新打开。");
      }
      return report;
    },
    async submitCanon(command, reason, expectedAuthority) {
      if (!state || busy || pending || persistenceBlocked) throw new Error("请先处理当前操作或待确认的保存请求。");
      if (state.data.authorityHash !== expectedAuthority) throw new Error("档案已更新，请重新查看作者材料。");
      if (!["canonConfirm", "canonRevoke"].includes(command.kind)) throw new Error("不支持的作者确认操作。");
      const snapshot = state;
      return task(async () => submit(request(command, reason), snapshot.root));
    },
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
      if (state.data.reference) throw new Error("请在完整场景工作区生成和分析句子。");
      const snapshot = state, root = state.root;
      const data = await invoke(envelope({ kind: "open", projectRoot: root }, { meaning: input.meaning, analyzeText: input.analyzeText }));
      if (state !== snapshot) throw new Error("档案已切换，请重新生成句子。");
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
