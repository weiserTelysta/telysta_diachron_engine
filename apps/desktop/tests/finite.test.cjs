const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const test = require("node:test");
const source = readFileSync(join(__dirname, "../web/finite.js"), "utf8");

function client(invoke, storage = new Map(), denyWrite = false) {
  const elements = new Map(); let nextId = 0; let invalidations = 0;
  function element() {
    return { value: "", textContent: "", dataset: {}, disabled: false, hidden: true, children: [], listeners: {},
      addEventListener(name, action) { this.listeners[name] = action; },
      replaceChildren(...items) { this.children = items; }, append(...items) { this.children.push(...items); },
    };
  }
  const document = { querySelector(id) { if (!elements.has(id)) elements.set(id, element()); return elements.get(id); }, createElement: element };
  const window = { __TAURI__: { core: { invoke } }, telystaPreview: {
    invalidate() { invalidations++; }, setProject() { invalidations++; }, async refresh() {},
    request() { return { meaning: { requested: "typed" }, analyzeText: "telysta <script>" }; },
  } };
  runInNewContext(source, { document, window, crypto: { randomUUID: () => `id-${++nextId}` },
    localStorage: { get length() { return storage.size; }, key: (i) => [...storage.keys()][i], getItem: (k) => storage.get(k), setItem(k, v) { if (denyWrite) throw new Error("Storage unavailable"); storage.set(k, v); }, removeItem: (k) => storage.delete(k) } });
  return { el: (id) => document.querySelector(`#${id}`), click: (id) => document.querySelector(`#${id}`).listeners.click(),
    api: window.telystaProject, storage, invalidations: () => invalidations };
}
function response(overrides = {}) {
  return { data: { projectId: "telysta:project:test", languageId: "telysta:language:test", historyHead: "head", authorityHash: "authority",
    rootSpec: { seed: "42", spelling: "Phonemic" }, revisions: [{ head: "head", sequence: 0, action: { kind: "createRoot" }, authorReason: "creative origin" }],
    samples: [], currentSamples: [], replayed: false, cleanupWarning: null, preview: { schemaVersion: "telysta-language-preview-report.v2" }, manualMarkdown: "formal manual", ...overrides } };
}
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
  assert.match(ui.el("finite-branch-description").textContent,/北方/);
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
