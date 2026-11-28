const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const test = require("node:test");
const source = readFileSync(join(__dirname, "../web/preview.js"), "utf8");

function client(invoke, soundDesign = null) {
  const elements = new Map();
  function element() {
    return { value:"", checked:false, hidden:true, disabled:false, textContent:"", dataset:{}, listeners:{}, children:[],
      addEventListener(event, fn) { this.listeners[event] = fn; },
      replaceChildren(...items) { this.children = items; }, append(item) { this.children.push(item); },
    };
  }
  const document = { querySelector(id) { if (!elements.has(id)) elements.set(id, element()); return elements.get(id); }, createElement: element };
  const window = {telystaSoundDesign:soundDesign,__TAURI__:{core:{invoke}}};
  runInNewContext(source, {document, window});
  return { el: id => document.querySelector(`#${id}`), click: id => document.querySelector(`#${id}`).listeners.click(), api: window.telystaPreview };
}
function report() {
  return { data: {
    schemaVersion:"telysta-language-preview-report.v1", rootSeed:"42", profile:"test", previewSha256:"digest",
    lexicon:[{id:{Noun:"Hunter"},gloss:"hunter",spelling:"kimu",animate:true},{id:{Noun:"Child"},gloss:"child",spelling:"mati",animate:true},{id:{Noun:"Stone"},gloss:"stone",spelling:"nasa",animate:false},{id:{Predicate:"See"},gloss:"see",spelling:"suta",transitive:true},{id:{Predicate:"Sleep"},gloss:"sleep",spelling:"mima",transitive:false}],
    sentence:{surface:"kimu mati suta", phonemic:"kimu mati suta", segmentation:"kimu-Ø mati-Ø suta-Ø", gloss:"hunter-SG child-SG see-PRS", analysis:{meaning:{subject:{noun:"Hunter",number:"Singular"},object:{noun:"Child",number:"Singular"},predicate:"See",tense:"Present",polarity:"Positive"}}},
    analyzed:null, manualMarkdown:"same-version manual",
  }};
}
test("configured preview carries current parameters and suppresses a response after sound edits",async()=>{
  let generation={schemaVersion:"telysta-sound-design.v1",phonemes:{L:8},rootShapes:{CV:1}};
  let resolve;const calls=[];
  const ui=client(async(_,args)=>{calls.push(JSON.parse(args.requestJson));return new Promise(yes=>{resolve=yes;});},
    {read:()=>generation,invalidateReport(){},renderReport(){}});
  const pending=ui.click("generate-preview");
  assert.equal(calls[0].schemaVersion,"telysta-language-preview-request.v4");
  assert.equal(calls[0].generation.phonemes.L,8);
  generation={...generation,phonemes:{L:16}};ui.api.invalidate();
  const data=report();data.data.schemaVersion="telysta-language-preview-report.v4";data.data.soundDesign={configuration:calls[0].generation};
  resolve(data);await pending;
  assert.equal(ui.el("sentence-result").hidden,true);assert.equal(ui.el("export-preview").disabled,true);
  assert.equal(ui.api.request().generation.phonemes.L,16);
});
test("invalid sound weights stop a request without a fallback to legacy generation",async()=>{
  let calls=0;const ui=client(async()=>{calls++;return report();},{read(){throw new Error("integer weight required");},invalidateReport(){}});
  await ui.click("generate-preview");assert.equal(calls,0);
  assert.equal(ui.el("preview-status").dataset.kind,"error");
});
test("sends exact seed strings and selected meanings only to Rust", async () => {
  const calls=[];
  const ui=client(async (command,args) => { calls.push([command,JSON.parse(args.requestJson)]); return report(); });
  ui.el("preview-seed").value="18446744073709551615";
  await ui.click("generate-preview");
  assert.equal(calls[0][1].rootSeed,"18446744073709551615");
  assert.equal(ui.el("preview-surface").textContent,"kimu mati suta");
  await ui.click("swap-roles");
  assert.equal(ui.el("export-preview").disabled,true);
  ui.el("preview-negative").checked=true;
  ui.el("preview-subject-number").value="Plural";
  await ui.click("generate-preview");
  assert.equal(calls[1][1].meaning.subject.noun,"Child");
  assert.equal(calls[1][1].meaning.subject.number,"Plural");
  assert.equal(calls[1][1].meaning.object.noun,"Hunter");
  assert.equal(calls[1][1].meaning.polarity,"Negative");
  assert.equal(calls[1][0],"preview_language");
});
test("intransitives send no object and inanimate objects cannot become subjects", async () => {
  let input;
  const ui=client(async (_,args) => {input=JSON.parse(args.requestJson);return report();});
  await ui.click("generate-preview");
  ui.el("preview-object").value="Stone";
  await ui.click("swap-roles");
  assert.equal(ui.el("preview-subject").value,"Hunter");
  assert.equal(ui.el("preview-status").dataset.kind,"error");
  ui.el("preview-predicate").value="Sleep";
  ui.el("preview-form").listeners.input();
  assert.equal(ui.el("preview-object").disabled,true);
  await ui.click("generate-preview");
  assert.equal(input.meaning.object,null);
});
test("edits invalidate export and suppress late success and errors", async () => {
  for(const failure of [false,true]) {
    let resolve, reject;
    const pending=new Promise((a,b) => {resolve=a;reject=b;});
    const ui=client(() => pending);
    const running=ui.click("generate-preview");
    ui.el("preview-seed").value="43";
    ui.el("preview-seed").listeners.input();
    if(failure) reject(new Error("stale error")); else resolve(report());
    await running;
    assert.equal(ui.el("sentence-result").hidden,true);
    assert.equal(ui.el("export-preview").disabled,true);
    assert.match(ui.el("preview-status").textContent,/输入已更改/);
    assert.equal(ui.el("generate-preview").disabled,false);
  }
});
test("analysis gaps do not erase generation and failure cannot export old data", async () => {
  let fail=false;
  const ui=client(async () => {if(fail) throw {message:"<b>unsafe</b>"}; const r=report();r.data.analyzed={status:"gap",code:"unknown_word"};return r;});
  await ui.click("analyze-preview");
  assert.equal(ui.el("sentence-result").hidden,false);
  assert.equal(ui.el("analysis-result").hidden,true);
  assert.match(ui.el("analysis-status").textContent,/unknown_word/);
  fail=true;
  await ui.click("generate-preview");
  assert.equal(ui.el("export-preview").disabled,true);
  assert.equal(ui.el("preview-status").textContent,"<b>unsafe</b>");
});

test("ordered sound rules and spelling stay bound to the current report", async () => {
  let request;
  const ui=client(async (_, args) => {
    request=JSON.parse(args.requestJson);
    const output=report();
    output.data.schemaVersion="telysta-language-preview-report.v2";
    output.data.history={ancestorSentence:{surface:"ancestor"}, replayVerified:true,trace:[{wordIndex:0,stage:0,ruleId:"test-v1",before:"mati",after:"madi",effects:[{morphIndex:0,sourceOffset:2}]}]};
    return output;
  });
  ui.el("history-step-1").value="IntervocalicVoicing";
  ui.el("history-step-2").value="FinalFrontVowelLoss";
  ui.el("history-spelling").value="Conservative";
  await ui.click("generate-preview");
  assert.deepEqual(request.soundChanges,["IntervocalicVoicing","FinalFrontVowelLoss"]);
  assert.equal(request.spellingMode,"Conservative");
  assert.equal(ui.el("history-before").textContent,"ancestor");
  assert.equal(ui.el("history-trace").children.length,1);
  ui.el("history-step-1").listeners.input();
  assert.equal(ui.el("history-result").hidden,true);
  assert.equal(ui.el("export-preview").disabled,true);
});

test("profile changes invalidate old output and open projects lock their actual profile", async () => {
  let request;
  const ui=client(async (_,args) => {
    request=JSON.parse(args.requestJson);
    const r=report(); r.data.schemaVersion="telysta-language-preview-report.v3";
    r.data.profile=request.profile;
    return r;
  });
  await ui.click("generate-preview");
  ui.el("preview-profile").value="telysta-isolating-svo.v1";
  ui.el("preview-profile").listeners.input();
  assert.equal(ui.el("export-preview").disabled,true);
  assert.equal(ui.el("sentence-result").hidden,true);
  assert.equal(ui.el("preview-lexicon").children.length,0);
  assert.match(ui.el("profile-help").textContent,/复数 mu.*独立的词/);
  await ui.click("generate-preview");
  assert.equal(request.schemaVersion,"telysta-language-preview-request.v3");
  assert.equal(request.profile,"telysta-isolating-svo.v1");
  ui.api.setProject(true,"42","telysta-preview-agglutinative.v1");
  assert.equal(ui.el("preview-profile").value,"telysta-preview-agglutinative.v1");
  assert.equal(ui.el("preview-profile").disabled,true);
  assert.match(ui.el("profile-help").textContent,/分别附在名词和动词后/);
  ui.api.setProject(false);
  assert.equal(ui.el("preview-profile").disabled,false);
});
