const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const test = require("node:test");
const source = readFileSync(join(__dirname, "../web/comparison.js"), "utf8");
function client(compare) {
  const elements = new Map(), downloads = [], blobs = [];
  function element(tag) {
    return { tag, children: [], textContent: "", dataset: {}, value: "", disabled: false, hidden: true, listeners: {},
      append(...items) { this.children.push(...items); }, replaceChildren(...items) { this.children = items; },
      addEventListener(name, action) { this.listeners[name] = action; }, click() { downloads.push(this); }, remove() {},
    };
  }
  const document = { createElement: element, body: element("body"), querySelector(id) { if (!elements.has(id)) elements.set(id, element()); return elements.get(id); } };
  const window = { telystaProject: { compare }, telystaPreview: { request: () => ({meaning:{finite:"meaning"}}) } };
  runInNewContext(source, { document, window, Blob: class { constructor(parts) { blobs.push(parts); } },
    URL: {createObjectURL:()=>"blob:test",revokeObjectURL(){}}, setTimeout: (f)=>f() });
  return { el:id=>document.querySelector(`#${id}`), click:id=>document.querySelector(`#${id}`).listeners.click(),
    api:window.telystaComparison, downloads, blobs };
}
const project = { branchContext:{activeBranch:"north",branches:[{id:"main",label:"主支"},{id:"north",label:"<script>北方</script>"}]} };
function report() {
  const view = { label:"<img src=x onerror=fail>",sentence:{surface:"kimu",phonemic:"gimu",segmentation:"kim-u",gloss:"person",analysis:{typed:true}},
    reading:{status:"gap",code:"ambiguous_surface"},rules:[],revisionsAfterAncestor:[] };
  return { meaning:{finite:"meaning"}, ancestor:view,current:view,other:view,sharedRuleCount:0,
    lexemes:[{gloss:"hunter",ancestor:{spelling:"tisu",phonemic:"tisu"},current:{spelling:"tisu",phonemic:"titu"},other:{spelling:"tisu",phonemic:"tisu"}}],
    currentBranch:"north",otherBranch:"main",manualMarkdown:"authoritative Rust export\n```" };
}
test("renders Rust spelling/phones separately and downloads exactly its manual", async () => {
  const calls=[];
  const ui=client(async (...args)=>{calls.push(args);return report();});
  ui.api.setProject(project); assert.equal(ui.el("comparison-branch").value,"main");
  await ui.click("compare-branches");
  assert.equal(calls[0][0],"main"); assert.equal(calls[0][1].finite,"meaning");
  assert.equal(ui.el("comparison-result").hidden,false);
  const card=ui.el("comparison-views").children[0];
  assert.equal(card.children[1].textContent,"<img src=x onerror=fail>");
  assert.match(card.children[6].textContent,/多种合法解释/);
  const row=ui.el("comparison-lexemes").children[0];
  assert.equal(row.children[2].children[0].textContent,"tisu");
  assert.equal(row.children[2].children[1].textContent,"/titu/");
  await ui.click("export-comparison");
  assert.equal(ui.blobs[0][0],report().manualMarkdown); assert.equal(ui.downloads.length,1);
  ui.api.invalidate(); await ui.click("export-comparison");
  assert.equal(ui.downloads.length,1); assert.equal(ui.el("comparison-result").hidden,true);
});
test("input, other choice and closing/reopening suppress late success and failure", async () => {
  for (const invalidate of [ui=>ui.api.invalidate(),ui=>ui.el("comparison-branch").listeners.input(),ui=>{ui.api.setProject(null);ui.api.setProject(project);}]) {
    for (const fail of [false,true]) {
      let resolve,reject;
      const ui=client(()=>new Promise((yes,no)=>{resolve=yes;reject=no;}));
      ui.api.setProject(project);
      const running=ui.click("compare-branches");
      assert.equal(ui.el("compare-branches").disabled,true);
      invalidate(ui);
      if(fail) reject(new Error("late failure")); else resolve(report());
      await running;
      assert.equal(ui.el("comparison-result").hidden,true);
      assert.equal(ui.el("export-comparison").disabled,true);
      assert.doesNotMatch(ui.el("comparison-status").textContent,/late failure/);
      assert.equal(ui.el("compare-branches").disabled,false);
    }
  }
});
test("current query failure is visible and never enables an export",async()=>{
  const ui=client(async()=>{throw new Error("stale project");});ui.api.setProject(project);
  await ui.click("compare-branches");assert.match(ui.el("comparison-status").textContent,/stale project/);
  assert.equal(ui.el("export-comparison").disabled,true);
});
