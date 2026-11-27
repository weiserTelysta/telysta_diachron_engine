const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const test = require("node:test");
const source = readFileSync(join(__dirname, "../web/sound-design.js"), "utf8");
// Small DTO stub for interaction tests, not a linguistic generation fixture.
const generation = (l, n, shape = "CV") => ({schemaVersion:"telysta-sound-design.v1",phonemes:{L:l,N:n},rootShapes:{[shape]:1}});
function catalog() {
  return {data:{schemaVersion:"telysta-language-creation-options-response.v1",minWeight:1,maxWeight:16,
    defaultGeneration:generation(1,1,"CVCV"),
    sounds:[{id:"L",symbol:"l",description:"边近音"},{id:"N",symbol:"n",description:"鼻音"}], rootShapes:["CV","CVCV"],
    profiles:[{id:"profile",grammarRequirements:{N:["Negation"]}}],
    presets:[{id:"elven.v1",label:"精灵语",description:"editable",generation:generation(8,2)},
      {id:"northern.v1",label:"北方语",description:"editable",generation:generation(1,3,"CVCV")}],
  }};
}
function client(invoke = async () => catalog()) {
  const elements = new Map(); let invalidated = 0;
  function element() {
    const node = {value:"",checked:false,hidden:true,disabled:false,textContent:"",dataset:{},children:[],listeners:{},
      append(...items) {this.children.push(...items);},replaceChildren(...items) {this.children=items;},
      addEventListener(name,fn) {this.listeners[name]=fn;}};
    Object.defineProperty(node,"id",{set(value){elements.set(`#${value}`,node);}});
    return node;
  }
  const document={querySelector(id){if(!elements.has(id))elements.set(id,element());return elements.get(id);},createElement:element};
  const window={__TAURI__:{core:{invoke}},telystaPreview:{invalidate(){invalidated++;window.telystaSoundDesign.invalidateReport();}}};
  document.querySelector("#sound-preset").value="legacy";
  document.querySelector("#preview-profile").value="profile";
  runInNewContext(source,{document,window});
  return {api:window.telystaSoundDesign,el:id=>document.querySelector(`#${id}`),
    input(id,value){const node=document.querySelector(`#${id}`);if(typeof value==="boolean")node.checked=value;else node.value=value;node.listeners.input();},
    invalidations:()=>invalidated};
}
test("presets remain editable and omitted grammar phones are never silently restored",async()=>{
  const calls=[];const ui=client(async(command,args)=>{calls.push([command,JSON.parse(args.requestJson)]);return catalog();});
  await ui.api.ready;
  assert.equal(calls[0][0],"language_creation_options");assert.deepEqual(Object.keys(calls[0][1]),["schemaVersion"]);
  assert.equal(ui.api.read(),null);
  assert.equal(ui.el("sound-config-fields").hidden,true);
  ui.input("sound-preset","elven.v1");
  assert.equal(ui.el("sound-config-fields").hidden,false);
  assert.equal(JSON.stringify(ui.api.read()),JSON.stringify(generation(8,2)));
  ui.input("sound-weight-L","3");assert.equal(ui.el("sound-preset").value,"custom");
  ui.input("sound-enabled-N",false);
  assert.equal(ui.api.read().phonemes.N,undefined);assert.equal(ui.el("sound-weight-N").disabled,true);
  assert.match(ui.el("sound-phones").children[1].children[0].children[2].textContent,/当前语法需要：否定/);
  ui.input("sound-weight-L","3.5");assert.throws(()=>ui.api.read(),/整数权重/);
  assert.equal(ui.el("sound-design-status").dataset.kind,"error");
  assert.equal(ui.invalidations(),4);
});
test("saved configuration is read from its snapshot and closing restores the unsaved draft",async()=>{
  const ui=client();await ui.api.ready;ui.input("sound-preset","elven.v1");
  const saved=generation(1,3,"CVCV");ui.api.setProject(true,saved);saved.phonemes.L=16;
  assert.equal(ui.el("sound-preset").disabled,true);assert.equal(ui.el("sound-weight-L").disabled,true);
  ui.el("sound-weight-L").value="15";
  assert.equal(ui.api.read().phonemes.L,1);
  const copy=ui.api.read();copy.phonemes.L=12;assert.equal(ui.api.read().phonemes.L,1);
  ui.api.setProject(false);assert.equal(ui.api.read().phonemes.L,8);
  ui.api.setBusy(true);assert.equal(ui.el("sound-preset").disabled,true);
  ui.api.setBusy(false);assert.equal(ui.el("sound-preset").disabled,false);
  ui.api.setProject(true,null);assert.equal(ui.api.read(),null);assert.equal(ui.el("sound-weight-L").disabled,true);
});
test("late catalog restores the already opened project and queued actual distribution",async()=>{
  let resolve;const ui=client(()=>new Promise(yes=>{resolve=yes;}));
  const config=generation(1,3,"CVCV");ui.api.setProject(true,config);
  ui.api.renderReport({configuration:config,rootCandidateCount:20,rootShapeCounts:{CVCV:20,CV:0},rootPhoneCounts:{L:2,N:4},ancestralParadigmPhoneCounts:{L:4,N:8},currentParadigmPhoneCounts:{L:3,N:8}});
  assert.match(ui.el("sound-shape-summary").textContent,/CVCV 20 个$/);
  resolve(catalog());await ui.api.ready;
  assert.equal(ui.api.read().phonemes.N,3);assert.equal(ui.el("sound-weight-N").disabled,true);
  assert.equal(ui.el("sound-distribution").hidden,false);assert.equal(ui.el("sound-counts").children[0].children[4].textContent,"3");
  ui.api.invalidateReport();assert.equal(ui.el("sound-distribution").hidden,true);
  assert.equal(ui.el("sound-shape-summary").textContent,"");
});
test("catalog failure permits an explicit retry without inventing default parameters",async()=>{
  let calls=0;const ui=client(async()=>{if(!calls++)throw new Error("offline failure");return catalog();});
  await ui.api.ready;assert.equal(ui.el("sound-preset").disabled,true);assert.equal(ui.api.read(),null);
  assert.equal(ui.el("sound-reload").hidden,false);await ui.el("sound-reload").listeners.click();
  ui.input("sound-preset","northern.v1");assert.equal(ui.api.read().phonemes.N,3);
});
test("opening another language preserves excluded sounds and unfinished weights in the draft",async()=>{
  const ui=client();await ui.api.ready;ui.input("sound-preset","elven.v1");
  ui.input("sound-enabled-N",false);ui.input("sound-weight-L","3.5");
  ui.api.setProject(true,generation(1,3,"CVCV"));ui.api.setProject(false);
  assert.equal(ui.el("sound-enabled-N").checked,false);assert.equal(ui.el("sound-weight-L").value,"3.5");
  assert.equal(ui.el("sound-preset").value,"custom");assert.throws(()=>ui.api.read(),/整数权重/);
});
