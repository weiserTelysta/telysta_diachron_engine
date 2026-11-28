const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const test = require("node:test");
const source = readFileSync(join(__dirname, "../web/finite.js"), "utf8");

function client(invoke, storage = new Map(), denyWrite = false, soundDesign = null, lexical = null, reference = null) {
  const elements = new Map(); let nextId = 0; let invalidations = 0;
  function element() {
    return { value: "", textContent: "", dataset: {}, disabled: false, hidden: true, children: [], listeners: {},
      addEventListener(name, action) { this.listeners[name] = action; },
      replaceChildren(...items) { this.children = items; }, append(...items) { this.children.push(...items); },
    };
  }
  const document = { querySelector(id) { if (!elements.has(id)) elements.set(id, element()); return elements.get(id); }, createElement: element };
  document.querySelector("#finite-root").value = "/world";
  const window = { telystaReference: reference, telystaLexical: lexical, telystaSoundDesign: soundDesign, __TAURI__: { core: { invoke } }, telystaPreview: {
    invalidate() { invalidations++; }, setProject() { invalidations++; }, async refresh() {},
    request() { return { meaning: { requested: "typed" }, analyzeText: "telysta <script>" }; },
  } };
  runInNewContext(source, { document, window, crypto: { randomUUID: () => `id-${++nextId}` },
    localStorage: { get length() { return storage.size; }, key: (i) => [...storage.keys()][i], getItem: (k) => storage.get(k), setItem(k, v) { if (denyWrite) throw new Error("Storage unavailable"); storage.set(k, v); }, removeItem: (k) => storage.delete(k) } });
  return { el: (id) => document.querySelector(`#${id}`), click: (id) => document.querySelector(`#${id}`).listeners.click(),
    api: window.telystaProject, impact: window.telystaImpact, storage, invalidations: () => invalidations };
}
function response(overrides = {}) {
  return { data: { projectId: "telysta:project:test", languageId: "telysta:language:test", historyHead: "head", stateSemanticHash: "semantic", authorityHash: "authority",
    rootSpec: { seed: "42", spelling: "Phonemic" }, revisions: [{ head: "head", sequence: 0, action: { kind: "createRoot" }, authorReason: "creative origin" }],
    samples: [], currentSamples: [], replayed: false, cleanupWarning: null, preview: { schemaVersion: "telysta-language-preview-report.v2" }, manualMarkdown: "formal manual", ...overrides } };
}
function configuredResponse(hasCanonHistory = false, overrides = {}) {
  const generation={schemaVersion:"telysta-sound-design.v1",phonemes:{L:8,N:2},rootShapes:{CV:1}};
  return response({schemaVersion:"telysta-finite-project-response.v6",
    rootSpec:{profile:"telysta-preview-agglutinative.v1",seed:"42",spelling:"Phonemic",generation},
    writeContext:{commandSchema:"telysta-finite-command.v4",hasCanonHistory},soundDesign:{configuration:generation},...overrides});
}
function referenceResponse(authority = "authority", format = true) {
  return response({schemaVersion:"telysta-finite-project-response.v8",authorityHash:authority,
    reference:{schemaVersion:"telysta-reference-project.v1",isReferenceFormat:format,hasCanonHistory:false,
      snapshot:{historyHead:"head",stateSemanticHash:"semantic",lexicalEnabled:false,referenceEnabled:false}},
    ...(format?{writeContext:{commandSchema:"telysta-finite-command.v6",hasCanonHistory:false,lexicalEnabled:false,referenceEnabled:false}}:{})});
}
function referenceClient() {
  return {validate(data){assert.equal(data.schemaVersion,"telysta-finite-project-response.v8");assert.ok(data.reference);},setBusy(){},setProject(){}};
}
test("empty project folder shows instructions before invoking Rust or saving any intent",async()=>{
  const calls=[];
  const ui=client((command)=>calls.push(command));
  ui.el("finite-root").value="  ";
  for (const button of ["finite-create","finite-open"]) {
    await ui.click(button);
    assert.match(ui.el("finite-status").textContent,/请填写本地项目文件夹/);
  }
  assert.equal(calls.length,0);
  assert.equal(ui.storage.size,0);
});
test("an interrupted project can be recovered from a fresh desktop session", async () => {
  const calls = [];
  const ui = client(async (_, args) => {
    const action = JSON.parse(args.requestJson).action;
    calls.push(action);
    if (action.kind === "open") throw { code: "recovery_required", message: "pending publication" };
    return response({ recovery: "committed" });
  });
  await ui.click("finite-open");
  assert.match(ui.el("finite-status").textContent, /请点击「检查中断恢复」/);
  assert.equal(ui.el("finite-pending").hidden, true);
  await ui.click("finite-recover");
  assert.deepEqual(calls, [{ kind: "open", projectRoot: "/world" }, { kind: "recover", projectRoot: "/world" }]);
  assert.equal(ui.el("finite-status").dataset.kind, "success");
  assert.equal(ui.storage.size, 0);
});
test("complete reference reads and writes bind the actual authority and command6 independently of current layers",async()=>{
  const calls=[],storage=new Map();
  const ui=client(async(_,args)=>{const raw=JSON.parse(args.requestJson);calls.push(raw);
    if(raw.action.kind==="submit"){assert.equal(storage.size,1);return referenceResponse("saved");}
    return referenceResponse();
  },storage,false,null,null,referenceClient());
  await ui.click("finite-open");assert.equal(ui.api.isReference(),true);
  await ui.api.reference({kind:"catalog"});
  assert.equal(calls[1].schemaVersion,"telysta-finite-project-request.v6");
  assert.equal(calls[1].expectedAuthority,"authority");
  const request=ui.api.prepare({kind:"workspace",sampleChanges:[]},"保留当前资料");
  assert.equal(request.commandSchema,"telysta-finite-command.v6");assert.equal(request.expectedBranch,"main");
  await ui.api.submitPrepared(request);assert.equal(storage.size,0);
  assert.deepEqual(calls[2].action.request,JSON.parse(JSON.stringify(request)));assert.equal(ui.api.canWrite(),true);
});
test("read6 entry on an old root does not upgrade writes and preserves full mode after the old receipt",async()=>{
  const calls=[];let saved=false;
  const ui=client(async(_,args)=>{const raw=JSON.parse(args.requestJson);calls.push(raw);
    if(raw.schemaVersion==="telysta-finite-project-request.v6")return referenceResponse(saved?"saved":"authority",false);
    if(raw.action.kind==="submit")saved=true;
    return response({authorityHash:saved?"saved":"authority"});
  },new Map(),false,null,null,referenceClient());
  await ui.click("finite-open");await ui.click("finite-reference");
  assert.equal(calls.filter(c=>c.action.kind==="submit").length,0);
  assert.equal(ui.api.isReference(),true);
  const request=ui.api.prepare({kind:"workspace",sampleChanges:[]},"仅保存旧根样例");
  assert.equal(request.commandSchema,"telysta-finite-command.v1");assert.equal(request.expectedBranch,undefined);
  const declared=ui.api.prepare({kind:"referenceWorkspace",action:{kind:"declareReferent"}},"显式声明个体");
  assert.equal(declared.commandSchema,"telysta-finite-command.v6");
  await ui.api.submitPrepared(request);assert.equal(ui.api.isReference(),true);
  assert.equal(calls.at(-1).expectedAuthority,"saved");
});
test("a late reference read cannot attach to a reopened session or foreign authority",async()=>{
  let resolve,foreign=false;
  const ui=client(async(_,args)=>{const raw=JSON.parse(args.requestJson);
    if(raw.schemaVersion==="telysta-finite-project-request.v6"){
      if(foreign)return referenceResponse("foreign");
      return new Promise(done=>{resolve=done;});
    }
    return referenceResponse();
  },new Map(),false,null,null,referenceClient());
  await ui.click("finite-open");const late=ui.api.reference({kind:"catalog"});
  await ui.click("finite-open");resolve(referenceResponse());
  await assert.rejects(late,/档案已切换/);
  foreign=true;await assert.rejects(ui.api.reference({kind:"catalog"}),/当前档案不匹配/);
  assert.equal(ui.api.canWrite(),true);
});
test("configured creation persists full parameters in v4 and restarts retry the same request",async()=>{
  const storage=new Map(),calls=[];
  const sound={read:()=>configuredResponse().data.rootSpec.generation,setBusy(){},setProject(){}};
  const ui=client(async(_,args)=>{calls.push(args.requestJson);throw {code:"commit_outcome_unknown",message:"unknown"};},storage,false,sound);
  ui.el("preview-seed").value="18446744073709551615";await ui.click("finite-create");
  const first=JSON.parse(calls[0]).action.request;
  assert.equal(first.commandSchema,"telysta-finite-command.v4");assert.equal(first.expectedBranch,undefined);
  assert.deepEqual(first.command.action.spec.generation,sound.read());assert.equal(first.command.action.spec.seed,"18446744073709551615");
  const restarted=client(async(_,args)=>{calls.push(args.requestJson);return configuredResponse();},storage,false,sound);
  await restarted.click("finite-retry");assert.equal(calls[0],calls[1]);assert.equal(storage.size,0);
});
test("v6 command routing uses writeContext independently of canon and read-only response versions",async()=>{
  for(const canon of [false,true]){
    const calls=[];
    const ui=client(async(_,args)=>{
      const raw=JSON.parse(args.requestJson);calls.push(raw);
      if(raw.action.kind==="inspectCanon")return response({schemaVersion:"telysta-finite-project-response.v5",authorCanon:{
        schemaVersion:"telysta-author-canon.v1",projectId:"telysta:project:test",languageId:"telysta:language:test",authorityHash:"authority",
        historyHead:"head",activeBranch:"main",profile:"telysta-preview-agglutinative.v1",hasCanonHistory:canon,
      }});
      if(raw.action.kind==="previewChange")return impactResponse(raw,{schemaVersion:canon?"telysta-change-impact.v2":"telysta-change-impact.v1",
        ...(canon?{canon:{confirmations:[],changedConfirmations:0,unresolvedConfirmations:0}}:{})});
      return configuredResponse(canon);
    });
    await ui.click("finite-open");await ui.api.inspectCanon();
    await ui.click("finite-save-text");
    assert.equal(calls[2].action.request.commandSchema,"telysta-finite-command.v4");assert.equal(calls[2].action.request.expectedBranch,"main");
    ui.el("finite-reason").value="inspect configured change";await ui.click("finite-append");
    assert.equal(ui.el("finite-impact").hidden,false);
    await ui.click("finite-confirm-change");
    assert.equal(calls[4].action.request.commandSchema,"telysta-finite-command.v4");
    assert.deepEqual(calls[4].action.request,calls[3].action.request);
  }
});
test("configured formal responses fail closed when write context or report is incomplete",async()=>{
  for(const overrides of [{writeContext:null},{writeContext:{commandSchema:"telysta-finite-command.v3",hasCanonHistory:false}},{soundDesign:null}]){
    const ui=client(async()=>configuredResponse(false,overrides));await ui.click("finite-open");
    assert.equal(ui.api.canWrite(),false);assert.equal(ui.el("finite-status").dataset.kind,"error");
  }
});
test("reference projects close an older write session until the complete scene UI is available",async()=>{
  for(const configured of [false,true]){
    let reference=false;const calls=[];
    const ui=client(async(_,args)=>{
      calls.push(JSON.parse(args.requestJson));
      if(!reference)return response();
      const value=configured?configuredResponse():response();
      return {data:{...value.data,schemaVersion:"telysta-finite-project-response.v8",
        writeContext:{commandSchema:"telysta-finite-command.v6",hasCanonHistory:false,referenceEnabled:true},
        reference:{schemaVersion:"telysta-reference-project.v1"}}};
    });
    await ui.click("finite-open");assert.equal(ui.api.canWrite(),true);
    reference=true;ui.el("finite-root").value="/saved-scene";await ui.click("finite-open");
    assert.equal(ui.api.canWrite(),false);assert.equal(ui.el("finite-session").hidden,true);
    assert.equal(ui.el("finite-root").value,"/saved-scene");
    assert.equal(ui.el("finite-status").dataset.kind,"error");
    assert.match(ui.el("finite-status").textContent,/名字、指称和场景/);
    await ui.click("finite-save-text");
    assert.equal(calls.length,2);
  }
});
test("a known reference receipt clears the exact pending request before declining its display",async()=>{
  const storage=new Map(),calls=[];
  const first=client(async(_,args)=>{calls.push(args.requestJson);throw {code:"commit_outcome_unknown",message:"unknown"};},storage);
  first.el("preview-seed").value="42";await first.click("finite-create");assert.equal(storage.size,1);
  const resumed=client(async(_,args)=>{
    calls.push(args.requestJson);return response({schemaVersion:"telysta-finite-project-response.v8",
      writeContext:{commandSchema:"telysta-finite-command.v6",hasCanonHistory:false,referenceEnabled:true},
      reference:{schemaVersion:"telysta-reference-project.v1"},replayed:true});
  },storage);
  await resumed.click("finite-retry");assert.equal(calls[0],calls[1]);assert.equal(storage.size,0);
  assert.equal(resumed.api.canWrite(),false);assert.equal(resumed.el("finite-session").hidden,true);
  assert.equal(resumed.el("finite-pending").hidden,true);
  assert.match(resumed.el("finite-status").textContent,/名字、指称和场景/);
});
test("canon inspection is read-only and confirmation upgrades later writes to v3", async () => {
  const calls=[],storage=new Map();let activated=false;
  const profile="telysta-preview-agglutinative.v1";
  const ui=client(async (_,args)=>{
    const input=JSON.parse(args.requestJson);calls.push(input);
    const report={schemaVersion:"telysta-author-canon.v1",projectId:"telysta:project:test",languageId:"telysta:language:test",
      authorityHash:"authority",historyHead:"head",activeBranch:"main",profile,hasCanonHistory:activated,sources:[],lexemes:[],active:[],decisions:[]};
    if(input.action.kind==="inspectCanon"){
      assert.equal(storage.size,0);return response({schemaVersion:"telysta-finite-project-response.v5",authorCanon:report});
    }
    if(input.action.kind==="submit"){
      assert.equal(storage.size,1);activated=true;report.hasCanonHistory=true;
      return response({schemaVersion:"telysta-finite-project-response.v5",authorCanon:report});
    }
    return response({rootSpec:{profile,seed:"42",spelling:"Phonemic"}});
  },storage);
  await ui.click("finite-open");const report=await ui.api.inspectCanon();
  assert.equal(calls[1].schemaVersion,"telysta-finite-project-request.v4");assert.equal(report.hasCanonHistory,false);
  assert.equal(ui.api.canWrite(),true);
  await ui.api.submitCanon({kind:"canonConfirm",id:"confirmed",sampleId:"source",expectedSourceHash:"hash",binding:{kind:"undecidedSpelling"}},"作者确认","authority");
  assert.equal(calls[2].action.request.commandSchema,"telysta-finite-command.v3");
  assert.equal(calls[2].action.request.expectedBranch,"main");assert.equal(storage.size,0);
  await ui.click("finite-save-text");
  assert.equal(calls[3].action.request.commandSchema,"telysta-finite-command.v3");
});

test("canon inspector rejects stale reopen and writes cannot bypass an unconfirmed intent",async()=>{
  let resolve;const ui=client(async (_,args)=>{
    const input=JSON.parse(args.requestJson);
    if(input.action.kind==="inspectCanon")return new Promise(yes=>{resolve=yes;});
    return response();
  });
  await ui.click("finite-open");const reading=ui.api.inspectCanon();
  await ui.click("finite-open");resolve(response({schemaVersion:"telysta-finite-project-response.v5",authorCanon:{}}));
  await assert.rejects(reading,/档案已切换/);
  await assert.rejects(ui.api.submitCanon({kind:"workspace"},"reason","authority"),/不支持/);
  await assert.rejects(ui.api.submitCanon({kind:"canonRevoke"},"reason","foreign"),/已更新/);
  const pending=client(async()=>{throw {code:"commit_outcome_unknown",message:"unknown"};});
  await pending.click("finite-create");assert.equal(pending.api.canWrite(),false);
  await assert.rejects(pending.api.submitCanon({kind:"canonConfirm"},"reason","authority"),/待确认/);
});
test("persists exact intent before the first write and reuses it after restart", async () => {
  const calls = []; const storage = new Map();
  const ui = client(async (_, args) => { assert.equal(storage.size, 1); calls.push(args.requestJson); throw { code: "commit_outcome_unknown", message: "unknown" }; }, storage);
  ui.el("finite-root").value = "/local/world"; ui.el("preview-seed").value = "18446744073709551615";
  await ui.click("finite-create");
  const input = JSON.parse(calls[0]);
  assert.equal(input.query, null);
  assert.equal(input.action.request.command.action.spec.seed, "18446744073709551615");
  assert.equal(ui.el("finite-discard").hidden, true);
  assert.equal(ui.el("finite-create").disabled, true);
  const reopened = client(async (_, args) => { calls.push(args.requestJson); return response({ replayed: true }); }, storage);
  assert.equal(reopened.el("finite-pending").hidden, false);
  await reopened.click("finite-retry");
  assert.equal(calls[1], calls[0]); assert.equal(storage.size, 0);
  assert.match(reopened.el("finite-status").textContent, /未重复追加/);
});

test("creation persists the explicitly selected versioned profile", async () => {
  let request;
  const ui=client(async (_,args) => { request=JSON.parse(args.requestJson); return response(); });
  ui.el("preview-profile").value="telysta-isolating-svo.v1";
  ui.el("preview-seed").value="42";
  await ui.click("finite-create");
  assert.equal(request.action.request.command.action.spec.profile,"telysta-isolating-svo.v1");
});

test("fork intent uses v2 and saved branch identity, then later writes stay on that branch", async () => {
  const calls=[];
  const branches=[{id:"main",label:"主支",head:"head",forkHead:"head"},{id:"north",label:"北方",head:"head",forkHead:"head"}];
  let branched=false;
  const ui=client(async (_,args) => {
    const raw=JSON.parse(args.requestJson); calls.push(raw);
    if(raw.action.kind==="submit") branched=true;
    return response(branched ? {branchContext:{activeBranch:"north",branches,currentPath:["head"]}}:{});
  });
  ui.el("finite-root").value="/world"; await ui.click("finite-open");
  ui.el("finite-branch-name").value="北方"; ui.el("finite-reason").value="独立发展";
  await ui.click("finite-fork");
  const fork=calls[1].action.request;
  assert.equal(fork.commandSchema,"telysta-finite-command.v2"); assert.equal(fork.expectedBranch,"main");
  assert.equal(fork.command.sourceBranch,"main"); assert.equal(fork.command.sourceHead,"head");
  assert.equal(fork.command.label,"北方"); assert.equal(fork.expectedAuthority,"authority");
  ui.el("finite-change").value="FinalFrontVowelLoss";
  await ui.click("finite-append");
  assert.equal(calls[2].action.request.expectedBranch,"north");
  assert.equal(calls[2].action.request.commandSchema,"telysta-finite-command.v2");
  assert.equal(calls[2].action.kind,"previewChange");
  assert.match(ui.el("finite-branch-description").textContent,/北方/);
});

function impactResponse(input, overrides = {}) {
  const sentence = { surface: "kimu mati suta", phonemic: "gimu mat suta", segmentation: "kimu mati suta", gloss: "hunter child see" };
  return response({ schemaVersion: "telysta-finite-project-response.v4", impact: {
    schemaVersion: "telysta-change-impact.v1", projectId: "telysta:project:test", languageId: "telysta:language:test",
    authorityHash: "authority", activeBranch: "main", proposedRequest: input.action.request, meaning: input.action.meaning,
    before: { historyHead: "head", sentence, reading: { status: "ok" } },
    after: { historyHead: "candidate", sentence, reading: { status: "gap", code: "ambiguous_surface" } },
    changedSamples: 0, changedLexemes: 0, samples: [], lexemes: [], manualMarkdown: "Rust impact evidence", ...overrides,
  } });
}

function confirmedImpact(input) {
  const gap = { evaluation: { kind: "gap", code: "unknown_word" }, sentence: null, reading: null };
  const result = impactResponse(input, { schemaVersion: "telysta-change-impact.v2" });
  const sentence = result.data.impact.before.sentence;
  const intents = [
    { kind: "undecidedSpelling" },
    { kind: "lexeme", gloss: "hunter", changes: ["analysis"], before: { form: { spelling: "niti", phonemic: "niti" }, homophones: [], homographs: [] },
      after: { form: { spelling: "niti", phonemic: "niti" }, homophones: [{ lexeme: "Dog" }], homographs: [] } },
    { kind: "meaning", changes: ["analysis"], before: { sentence, reading: { status: "ok" } }, after: { sentence, reading: { status: "gap", code: "ambiguous_surface" } } },
  ];
  result.data.impact.canon = { changedConfirmations: 2, unresolvedConfirmations: 1, confirmations: intents.map((intent, i) => ({
    confirmation: { id: `intent-${i}`, source: { input: { kind: "surfaceText", text: "telysta <script>" } } },
    sourceBefore: gap, sourceAfter: gap, sourceChanges: [], intent,
  })) };
  return result;
}

test("canon impact renders source gaps separately from all three linked intents and submits the inspected v3 request", async () => {
  const calls = [], storage = new Map();
  const ui = client(async (_, args) => {
    const input = JSON.parse(args.requestJson); calls.push(input);
    if (input.action.kind === "previewChange") { assert.equal(storage.size, 0); return confirmedImpact(input); }
    return response({ schemaVersion: "telysta-finite-project-response.v5", authorCanon: { hasCanonHistory: true } });
  }, storage);
  await ui.click("finite-open"); ui.el("finite-reason").value = "check linked intent";
  await ui.click("finite-append");
  assert.equal(ui.el("finite-impact-canon-section").hidden, false);
  assert.match(ui.el("finite-impact-summary").textContent, /2 \/ 3 条作者确认受影响，1 条仍含义未定/);
  const cards = ui.el("finite-impact-canon").children;
  assert.equal(cards.length, 3);
  assert.equal(cards[0].children[0].textContent, "telysta <script>");
  assert.ok(cards[0].children.some(n => /含义与读音仍未定/.test(n.textContent)));
  assert.ok(cards[1].children.some(n => /其他同音词项：1；其他同形词项：0/.test(n.textContent)));
  assert.ok(cards[2].children.some(n => /存在多种合法解释/.test(n.textContent)));
  assert.ok(cards.every(c => c.children.some(n => n.textContent === "原文 · 候选后")));
  await ui.click("finite-confirm-change");
  assert.equal(calls[1].action.request.commandSchema, "telysta-finite-command.v3");
  assert.deepEqual(calls[2].action.request, calls[1].action.request);
  assert.equal(storage.size, 0);
});

test("canon impact cannot be silently downgraded or omit the canon section", async () => {
  for (const mutate of [r => { r.schemaVersion = "telysta-change-impact.v1"; delete r.canon; },
    r => { delete r.canon; }, r => { r.schemaVersion = "telysta-change-impact.v1"; }]) {
    let writes = 0;
    const ui = client(async (_, args) => {
      const input = JSON.parse(args.requestJson);
      if (input.action.kind === "previewChange") { const r = confirmedImpact(input); mutate(r.data.impact); return r; }
      if (input.action.kind === "submit") writes++;
      return response({ schemaVersion: "telysta-finite-project-response.v5", authorCanon: { hasCanonHistory: true } });
    });
    await ui.click("finite-open"); ui.el("finite-reason").value = "change";
    await ui.click("finite-append"); await ui.click("finite-confirm-change");
    assert.equal(writes, 0); assert.equal(ui.storage.size, 0);
    assert.equal(ui.el("finite-impact").hidden, true);
    assert.match(ui.el("finite-status").textContent, /不匹配/);
  }
});

test("all-revoked canon keeps v2 impact and v3 commands even on response projection fallback", async () => {
  let proposed;
  const ui = client(async (_, args) => {
    const input = JSON.parse(args.requestJson);
    if (input.action.kind === "previewChange") {
      proposed = input.action.request;
      return impactResponse(input, { schemaVersion: "telysta-change-impact.v2", canon: { confirmations: [], changedConfirmations: 0, unresolvedConfirmations: 0 } });
    }
    return response({ schemaVersion: "telysta-finite-project-response.v5", authorCanon: null });
  });
  await ui.click("finite-open"); ui.el("finite-reason").value = "after revocation";
  await ui.click("finite-set-spelling");
  assert.equal(ui.el("finite-impact-canon-section").hidden, false);
  assert.match(ui.el("finite-impact-canon").children[0].textContent, /当前没有活跃确认/);
  assert.equal(proposed.commandSchema, "telysta-finite-command.v3");
});

test("impact preview creates no durable intent and confirms exactly the reviewed request", async () => {
  const calls = [], storage = new Map();
  const ui = client(async (_, args) => {
    const input = JSON.parse(args.requestJson); calls.push(input);
    if (input.action.kind === "previewChange") {
      assert.equal(storage.size, 0);
      return impactResponse(input);
    }
    if (input.action.kind === "submit") assert.equal(storage.size, 1);
    return response();
  }, storage);
  ui.el("finite-root").value = "/world"; await ui.click("finite-open");
  ui.el("finite-reason").value = "作者指定音变"; ui.el("finite-change").value = "FinalFrontVowelLoss";
  await ui.click("finite-append");
  assert.equal(calls[1].schemaVersion, "telysta-finite-project-request.v3");
  assert.equal(calls[1].action.kind, "previewChange");
  assert.equal(storage.size, 0);
  assert.equal(ui.el("finite-impact").hidden, false);
  assert.equal(ui.el("finite-confirm-change").disabled, false);
  const after = ui.el("finite-impact-sentence").children[1];
  assert.match(after.children[1].textContent, /gimu mat suta/);
  assert.match(after.children[2].textContent, /多种合法解释/);
  await ui.click("finite-confirm-change");
  assert.equal(calls[2].action.kind, "submit");
  assert.deepEqual(calls[2].action.request, calls[1].action.request);
  assert.equal(storage.size, 0);
  assert.equal(ui.el("finite-impact").hidden, true);
});

test("edited inputs and closed sessions discard late impact successes and failures", async () => {
  for (const fail of [false, true]) {
    for (const invalidate of [ui => ui.el("finite-reason").listeners.input(), ui => ui.impact.invalidate(), ui => ui.click("finite-close"), ui => { ui.el("finite-change").value = "SibilantStopMerger"; }]) {
      let resolve, reject;
      const ui = client(async (_, args) => {
        const input = JSON.parse(args.requestJson);
        if (input.action.kind !== "previewChange") return response();
        return new Promise((yes, no) => { resolve = () => yes(impactResponse(input)); reject = no; });
      });
      await ui.click("finite-open"); ui.el("finite-reason").value = "change";
      const running = ui.click("finite-append");
      invalidate(ui);
      if (fail) reject(new Error("obsolete failure")); else resolve();
      await running;
      assert.equal(ui.el("finite-impact").hidden, true);
      assert.equal(ui.el("finite-confirm-change").disabled, true);
      assert.equal(ui.storage.size, 0);
      assert.doesNotMatch(ui.el("finite-status").textContent, /obsolete failure/);
    }
  }
});

test("impact confirmation rejects programmatic edits, cancellation and mismatched reports", async () => {
  const mutations = [report => { report.authorityHash = "foreign"; }, report => { report.activeBranch = "other"; },
    report => { report.proposedRequest.authorReason = "different"; }, report => { report.before.historyHead = "foreign"; },
    report => { report.meaning = { different: "meaning" }; }];
  for (const mutate of mutations) {
    let submits = 0;
    const ui = client(async (_, args) => {
      const input = JSON.parse(args.requestJson);
      if (input.action.kind === "previewChange") {
        const result = impactResponse(input); mutate(result.data.impact); return result;
      }
      if (input.action.kind === "submit") submits++;
      return response();
    });
    await ui.click("finite-open"); ui.el("finite-reason").value = "change";
    await ui.click("finite-append"); await ui.click("finite-confirm-change");
    assert.equal(submits, 0); assert.equal(ui.storage.size, 0);
    assert.equal(ui.el("finite-impact").hidden, true);
    assert.match(ui.el("finite-status").textContent, /不匹配/);
  }
  let submits = 0;
  const ui = client(async (_, args) => {
    const input = JSON.parse(args.requestJson);
    if (input.action.kind === "previewChange") return impactResponse(input);
    if (input.action.kind === "submit") submits++;
    return response();
  });
  await ui.click("finite-open"); ui.el("finite-reason").value = "change";
  await ui.click("finite-set-spelling");
  ui.el("finite-reason").value = "programmatic edit";
  await ui.click("finite-confirm-change");
  assert.equal(submits, 0);
  await ui.click("finite-set-spelling"); await ui.click("finite-cancel-change");
  await ui.click("finite-confirm-change"); assert.equal(submits, 0);
});

test("an uncertain confirmed change retains the exact reviewed intent for restart", async () => {
  let proposed;
  const storage = new Map();
  const ui = client(async (_, args) => {
    const input = JSON.parse(args.requestJson);
    if (input.action.kind === "previewChange") { proposed = input.action.request; return impactResponse(input); }
    if (input.action.kind === "submit") throw { code: "commit_outcome_unknown", message: "lost receipt" };
    return response();
  }, storage);
  await ui.click("finite-open"); ui.el("finite-reason").value = "change";
  await ui.click("finite-append"); await ui.click("finite-confirm-change");
  assert.equal(storage.size, 1);
  assert.deepEqual(JSON.parse([...storage.values()][0]).action.request, proposed);
  const restarted = client(async (_, args) => {
    assert.deepEqual(JSON.parse(args.requestJson).action.request, proposed); return response({ replayed: true });
  }, storage);
  await restarted.click("finite-retry"); assert.equal(storage.size, 0);
});

test("branch history and spelling come from its own path rather than the last created node", async () => {
  const revisions=[{head:"root",sequence:0,action:{kind:"createRoot"}},
    {head:"main",sequence:1,action:{kind:"setSpelling",spelling:"Phonemic"}},
    {head:"north",sequence:2,action:{kind:"setSpelling",spelling:"Conservative"}}];
  const ui=client(async () => response({historyHead:"main",revisions,branchContext:{activeBranch:"main",currentPath:["main","root"],branches:[{id:"main",label:"主支",head:"main",forkHead:"root"},{id:"north",label:"北方",head:"north",forkHead:"root"}]}}));
  await ui.click("finite-open");
  assert.equal(ui.el("finite-spelling").value,"Phonemic");
  assert.equal(ui.el("finite-history").children.length,2);
  assert.equal(ui.el("finite-fork-source").children.length,2);
});
test("unavailable or corrupt local persistence blocks writes", async () => {
  let count = 0;
  const ui = client(async () => { count++; }, new Map(), true);
  await ui.click("finite-create"); assert.equal(count, 0);
  assert.match(ui.el("finite-status").textContent, /Storage unavailable/);
  const corrupted = client(async () => { count++; }, new Map([["telysta.finite.pending.v1", "{bad"]]));
  assert.equal(corrupted.el("finite-create").disabled, true);
});
test("workspace text keeps the source and does not smuggle annotation into meaning", async () => {
  const calls = [];
  const ui = client(async (_, args) => { calls.push(JSON.parse(args.requestJson)); return response(); });
  ui.el("finite-root").value = "/local/world"; await ui.click("finite-open");
  ui.el("finite-annotation").value = "<b>not canon</b>";
  await ui.click("finite-save-text");
  const request = calls[1].action.request;
  assert.equal(request.command.kind, "workspace");
  assert.equal(request.expectedAuthority, "authority");
  assert.equal(request.command.sampleChanges[0].input.text, "telysta <script>");
  assert.equal(request.command.sampleChanges[0].source.head, "head");
  assert.equal(request.command.sampleChanges[0].annotation, "<b>not canon</b>");
  assert.equal(calls[1].query, null);
});
test("a failed read cannot authorize discarding an earlier unknown write", async () => {
  let writing = true;
  const ui = client(async () => { throw writing ? { code: "commit_outcome_unknown", message: "unknown" } : { code: "invalid_project", message: "bad read" }; });
  await ui.click("finite-create"); writing = false; await ui.click("finite-open");
  assert.equal(ui.el("finite-discard").hidden, true);
  assert.equal(ui.el("finite-create").disabled, true);
});
test("a failed retry never erases an earlier uncertain outcome", async () => {
  let attempt = 0;
  const ui = client(async () => { throw attempt++ ? { code: "invalid_project", message: "damaged object" } : { code: "commit_outcome_unknown", message: "lost receipt" }; });
  await ui.click("finite-create"); await ui.click("finite-retry");
  assert.equal(ui.el("finite-discard").hidden, true);
  assert.equal(ui.storage.size, 1);
});
test("independent intents never overwrite or delete another window's pending intent", async () => {
  const storage = new Map();
  const one = client(async () => { throw { code: "commit_outcome_unknown", message: "unknown one" }; }, storage);
  const two = client(async () => { throw { code: "commit_outcome_unknown", message: "unknown two" }; }, storage);
  await one.click("finite-create");
  // Give the second window a different UUID namespace, as actual crypto does.
  two.el("finite-root").value = "/second";
  await two.click("finite-create");
  // The fake UUID collision must itself fail closed instead of replacing one.
  assert.equal(storage.size, 1);
  assert.match(two.el("finite-status").textContent, /请求标识已存在/);
  const original = [...storage.values()][0];
  const other = JSON.parse(original); other.action.request.idempotencyKey = "other";
  storage.set("telysta.finite.pending.v1.other", JSON.stringify(other));
  const reopened = client(async () => response({ replayed: true }), storage);
  await reopened.click("finite-retry");
  assert.equal(storage.size, 1);
  assert.equal(reopened.el("finite-pending").hidden, false);
});
test("read projection detects an external revision and never silently changes the open project", async () => {
  let changed = false;
  const ui = client(async () => response(changed ? { authorityHash: "other" } : {}));
  ui.el("finite-root").value = "/local/world"; await ui.click("finite-open"); changed = true;
  await assert.rejects(ui.api.query({ meaning: {}, analyzeText: null }), /重新打开/);
  assert.equal(ui.el("finite-head").textContent, "head");
  await ui.click("finite-close"); assert.equal(ui.api.isOpen(), false);
});

test("comparison is a read-only v2 request and preserves pending write intents", async () => {
  const calls=[], storage=new Map();
  const meaning={subject:{noun:"Hunter",number:"Singular"}};
  const ui=client(async(_,args)=>{
    const req=JSON.parse(args.requestJson);calls.push(req);
    if(req.action.kind!=="compareBranches")return response();
    return response({schemaVersion:"telysta-finite-project-response.v3",comparison:{schemaVersion:"telysta-branch-comparison.v1",
      projectId:"telysta:project:test",languageId:"telysta:language:test",authorityHash:"authority",
      currentBranch:"main",otherBranch:"main",current:{historyHead:"head"},other:{historyHead:"head"},meaning}});
  },storage);
  await ui.click("finite-open");
  storage.set("unrelated","preserved");
  await ui.api.compare("main",meaning);
  assert.equal(calls[1].schemaVersion,"telysta-finite-project-request.v2");
  assert.equal(calls[1].action.expectedAuthority,"authority");
  assert.equal(calls[1].query,null);assert.equal(storage.get("unrelated"),"preserved");
  assert.equal(storage.size,1);
});
test("comparison rejects a late response after identical reopen and mismatched evidence",async()=>{
  let resolve;
  const ui=client(async(_,args)=>{
    if(JSON.parse(args.requestJson).action.kind==="compareBranches")return new Promise(yes=>{resolve=yes;});
    return response();
  });
  await ui.click("finite-open");
  const pending=ui.api.compare("main",{});
  ui.click("finite-close");await ui.click("finite-open");
  resolve(response());await assert.rejects(pending,/档案已切换/);
  const ui2=client(async(_,args)=>JSON.parse(args.requestJson).action.kind==="compareBranches"
    ? response({schemaVersion:"telysta-finite-project-response.v3",comparison:{schemaVersion:"telysta-branch-comparison.v1",projectId:"wrong"}}):response());
  await ui2.click("finite-open");await assert.rejects(ui2.api.compare("main",{}),/不匹配/);
});

function lexicalResponse(enabled = true, configured = false, overrides = {}) {
  const base = configured ? configuredResponse().data : response().data;
  return response({...base, schemaVersion:"telysta-finite-project-response.v7", stateSemanticHash:"semantic",
    writeContext:{commandSchema:"telysta-finite-command.v5",hasCanonHistory:false,lexicalEnabled:enabled},soundDesign:null,
    branchContext:{activeBranch:"main",branches:[{id:"main",label:"主支",head:"head",forkHead:"head"}],currentPath:["head"]},
    lexical:{schemaVersion:"telysta-lexical-project.v1",snapshot:{historyHead:"head",stateSemanticHash:"semantic",lexicalEnabled:enabled},
      catalog:{lexicalEnabled:enabled,senses:[],predicates:[]},samples:[],canon:{active:[],decisions:[]}},...overrides});
}
const lexicalStub = {setBusy(){},setProject(){},sampleInput:()=>({kind:"lexicalMeaningRequest",meaning:{typed:"lexical"}})};
test("v7 supports configured and inactive heads while keeping command5 for workspace and canon",async()=>{
  for (const enabled of [false,true]) for (const configured of [false,true]) {
    const calls=[];
    const sound={setBusy(){},setProject(){},read:()=>null};
    const ui=client(async(_,args)=>{calls.push(JSON.parse(args.requestJson));return lexicalResponse(enabled,configured);},new Map(),false,sound,lexicalStub);
    await ui.click("finite-open");assert.equal(ui.api.canWrite(),true);assert.equal(ui.api.isLexical(),true);
    assert.equal(ui.el("preview-settings").hidden,true);assert.equal(ui.el("workbench").hidden,true);
    await ui.click("finite-save-meaning");
    let op=calls.at(-1).action.request;assert.equal(op.commandSchema,"telysta-finite-command.v5");assert.equal(op.expectedBranch,"main");
    assert.equal(op.command.sampleChanges[0].input.kind,"lexicalMeaningRequest");
    await ui.api.submitCanon({kind:"canonRevoke",id:"c"},"撤销确认","authority");
    op=calls.at(-1).action.request;assert.equal(op.commandSchema,"telysta-finite-command.v5");assert.equal(op.expectedBranch,"main");
  }
});
test("readonly v7 catalog on an old archive never changes its write version; explicit enable uses5",async()=>{
  const calls=[];
  const ui=client(async(_,args)=>{
    const q=JSON.parse(args.requestJson);calls.push(q);
    return q.schemaVersion==="telysta-finite-project-request.v5" ? lexicalResponse(false,false,{writeContext:{commandSchema:"telysta-finite-command.v1",hasCanonHistory:false,lexicalEnabled:false}}) : response();
  });
  await ui.click("finite-open");await ui.api.lexical({kind:"catalog"});
  assert.equal(calls[1].expectedAuthority,"authority");assert.equal(calls[1].projectId,"telysta:project:test");
  assert.equal(ui.api.prepare({kind:"workspace",sampleChanges:[]},"样例").commandSchema,"telysta-finite-command.v1");
  const enable=ui.api.prepare({kind:"language",action:{kind:"enableLexicon",spec:{}},sampleChanges:[]},"显式启用");
  assert.equal(enable.commandSchema,"telysta-finite-command.v5");assert.equal(enable.expectedBranch,"main");
});
test("lexical reads reject late responses after identical reopen and changed authority evidence",async()=>{
  let resolve;
  const ui=client(async(_,args)=>JSON.parse(args.requestJson).schemaVersion==="telysta-finite-project-request.v5" ? new Promise(yes=>{resolve=yes;}) : lexicalResponse());
  await ui.click("finite-open");const pending=ui.api.lexical({kind:"catalog"});
  ui.click("finite-close");await ui.click("finite-open");resolve(lexicalResponse());await assert.rejects(pending,/档案已切换/);
  const ui2=client(async(_,args)=>JSON.parse(args.requestJson).schemaVersion==="telysta-finite-project-request.v5" ? lexicalResponse(true,false,{authorityHash:"new-workspace-same-head"}) : lexicalResponse());
  await ui2.click("finite-open");await assert.rejects(ui2.api.lexical({kind:"catalog"}),/不匹配/);
});
test("reviewed lexical request keeps exact durable bytes across lost reply and reload",async()=>{
  const calls=[],storage=new Map();let first=true;
  const invoke=async(_,args)=>{
    const q=JSON.parse(args.requestJson);if(q.action.kind!=="submit")return lexicalResponse();
    calls.push(args.requestJson);if(first){first=false;throw {code:"commit_outcome_unknown",message:"lost"};}return lexicalResponse();
  };
  const ui=client(invoke,storage);await ui.click("finite-open");
  const request=ui.api.prepare({kind:"language",action:{kind:"coinNoun",request:{typed:"from Rust draft"}},sampleChanges:[]},"造词");
  await ui.api.submitPrepared(request);assert.equal(storage.size,1);
  const restart=client(invoke,storage);await restart.click("finite-retry");assert.equal(calls[0],calls[1]);assert.equal(storage.size,0);
  const stale={...request,expectedAuthority:"stale"};await assert.rejects(restart.api.submitPrepared(stale),/已改变/);
});
test("known committed lexical receipt clears pending and requires reopen when projection fails",async()=>{
  const storage=new Map();
  const ui=client(async(_,args)=>JSON.parse(args.requestJson).action.kind==="submit" ? lexicalResponse(true,false,{projectionError:"injected read error",lexical:null,originalResult:{head:"committed"}}) : lexicalResponse(),storage);
  await ui.click("finite-open");const request=ui.api.prepare({kind:"workspace",sampleChanges:[]},"保存");
  await ui.api.submitPrepared(request);assert.equal(storage.size,0);assert.equal(ui.api.canWrite(),false);
  assert.match(ui.el("finite-status").textContent,/回执已收到/);assert.equal(ui.el("finite-status").dataset.kind,"error");
});
