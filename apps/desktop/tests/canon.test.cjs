const assert = require("node:assert/strict");
const {readFileSync} = require("node:fs");
const {join} = require("node:path");
const {runInNewContext} = require("node:vm");
const test = require("node:test");
const source = readFileSync(join(__dirname,"../web/canon.js"),"utf8");

function client(inspect, submit = async()=>{}) {
  const elements=new Map(); let writable=true, meaning={subject:"chosen meaning"};
  function element(tag) {
    return {tag,value:"",textContent:"",children:[],listeners:{},dataset:{},disabled:false,hidden:true,
      addEventListener(name,action){this.listeners[name]=action;}, append(...items){this.children.push(...items);},
      replaceChildren(...items){this.children=items;},setAttribute(){},
      querySelectorAll(tag){const found=[];const walk=node=>{for(const child of node.children){if(child.tag===tag)found.push(child);walk(child);}};walk(this);return found;},
    };
  }
  const document={createElement:element,querySelector(id){if(!elements.has(id))elements.set(id,element());return elements.get(id);}};
  const window={telystaProject:{canWrite:()=>writable,inspectCanon:inspect,submitCanon:submit},telystaPreview:{request:()=>({meaning})}};
  runInNewContext(source,{document,window,crypto:{randomUUID:()=>"canon-test-id"}});
  return {el:id=>document.querySelector(`#${id}`),click:id=>document.querySelector(`#${id}`).listeners.click(),
    api:window.telystaCanon,setWritable:value=>{writable=value;window.telystaCanon.setBusy(false);},
    setMeaning:value=>{meaning=value;window.telystaCanon.invalidateIntent();}};
}
const project={projectId:"project",authorityHash:"authority"};
function report(){return {schemaVersion:"telysta-author-canon.v1",authorityHash:"authority",active:[],decisions:[],
  sources:[{sample:{id:"name",input:{kind:"surfaceText",text:"telysta <script>"},annotation:"含义未定",sourceHead:"source",sourceProfile:"profile"},sourceHash:"source-hash",currentEvaluation:{kind:"gap",code:"unknownWord"},currentSentence:null},
    {sample:{id:"typed",input:{kind:"meaningRequest",meaning:{saved:"original meaning"}},annotation:"",sourceHead:"source",sourceProfile:"profile"},sourceHash:"typed-hash",currentEvaluation:{kind:"accepted"},currentSentence:{surface:"actual",phonemic:"actual"}}],
  lexemes:[{id:{languageId:"language",profile:"profile",lexeme:{Noun:"Hunter"}},gloss:"hunter",form:{spelling:"kimu",phonemic:"gimu"}}]};}

test("confirms the exact preserved source with explicit unresolved intent and no invented pronunciation",async()=>{
  const writes=[];const ui=client(async()=>report(),async(...args)=>writes.push(args));
  ui.api.setProject(project);await ui.click("canon-refresh");
  assert.equal(ui.el("canon-source-text").textContent,"telysta <script>");
  assert.match(ui.el("canon-source-reading").textContent,/未获唯一分析/);
  assert.equal(ui.el("canon-binding").value,"undecidedSpelling");
  ui.el("canon-reason").value="作者明确保留，含义与读音未定";
  await ui.click("canon-confirm");
  assert.equal(writes.length,1);const [command,reason,authority]=writes[0];
  assert.equal(command.kind,"canonConfirm");assert.equal(command.sampleId,"name");assert.equal(command.expectedSourceHash,"source-hash");
  assert.deepEqual(JSON.parse(JSON.stringify(command.binding)),{kind:"undecidedSpelling"});
  assert.equal(reason,"作者明确保留，含义与读音未定");assert.equal(authority,"authority");
});

test("typed source meaning stays fixed and lexical association keeps independent gap visible",async()=>{
  const writes=[];const ui=client(async()=>report(),async(...args)=>writes.push(args));
  ui.api.setProject(project);await ui.click("canon-refresh");ui.el("canon-reason").value="explicit intent";
  ui.el("canon-source").value="typed";ui.el("canon-source").listeners.input();
  ui.setMeaning({different:"current sentence"});await ui.click("canon-confirm");
  assert.deepEqual(JSON.parse(JSON.stringify(writes[0][0].binding)),{kind:"meaning",meaning:{saved:"original meaning"}});
  ui.el("canon-source").value="name";ui.el("canon-source").listeners.input();
  ui.el("canon-binding").value="lexeme";ui.el("canon-binding").listeners.input();await ui.click("canon-confirm");
  assert.equal(writes[1][0].binding.id.lexeme.Noun,"Hunter");
  assert.match(ui.el("canon-source-reading").textContent,/未获唯一分析/);
});

test("stale reads, programmatic intent edits and unavailable writer cannot issue confirmations",async()=>{
  for(const fail of [false,true]){
    let resolve,reject;const ui=client(()=>new Promise((yes,no)=>{resolve=yes;reject=no;}));
    ui.api.setProject(project);const running=ui.click("canon-refresh");
    ui.api.setProject(null);ui.api.setProject(project);
    if(fail)reject(new Error("obsolete error"));else resolve(report());await running;
    assert.equal(ui.el("canon-form").hidden,true);assert.doesNotMatch(ui.el("canon-status").textContent,/obsolete/);
    assert.equal(ui.el("canon-refresh").disabled,false);
  }
  const writes=[];const ui=client(async()=>report(),async(...args)=>writes.push(args));
  ui.api.setProject(project);await ui.click("canon-refresh");ui.el("canon-reason").value="explicit";
  ui.el("canon-binding").value="lexeme";await ui.click("canon-confirm");
  assert.equal(writes.length,0);assert.match(ui.el("canon-status").textContent,/输入已改变/);
  ui.setWritable(false);await ui.click("canon-confirm");assert.equal(writes.length,0);
  assert.equal(ui.el("canon-confirm").disabled,true);
});

test("active source cannot be confirmed twice and revocation requires its own explicit reason",async()=>{
  const data=report();data.active=[{id:"confirmed",source:data.sources[0].sample,binding:{kind:"undecidedSpelling"},at:{head:"confirm-head",branch:"main",reason:"author decision"}}];
  data.decisions=[{kind:"confirm",confirmation:data.active[0]}];
  const writes=[];const ui=client(async()=>data,async(...args)=>writes.push(args));
  ui.api.setProject({...project,authorCanon:data});ui.el("canon-reason").value="duplicate";
  assert.equal(ui.el("canon-confirm").disabled,true);await ui.click("canon-confirm");assert.equal(writes.length,0);
  const card=ui.el("canon-active").children[0];const reason=card.children.at(-2),revoke=card.children.at(-1);
  await revoke.listeners.click();assert.equal(writes.length,0);assert.match(ui.el("canon-status").textContent,/作者原因/);
  reason.value="作者显式撤销";await revoke.listeners.click();
  assert.equal(writes[0][0].kind,"canonRevoke");assert.equal(writes[0][0].id,"confirmed");
  assert.equal(writes[0][1],"作者显式撤销");assert.equal(ui.el("canon-history").children.length,1);
});
