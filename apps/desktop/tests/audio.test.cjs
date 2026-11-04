const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const test = require("node:test");
const script = readFileSync(join(__dirname, "../web/audio.js"), "utf8");
function client(invoke, failPlay = false) {
  const elements = new Map(); const revoked = []; const played = [];
  function element() {
    return { hidden: true, disabled: true, textContent: "", dataset: {}, listeners: {},
      addEventListener(name, fn) { this.listeners[name] = fn; }, pause() {}, load() {},
      removeAttribute(name) { delete this[name]; }, async play() { if (failPlay) throw new Error("no device"); played.push(this.src); },
    };
  }
  const document = { querySelector(id) { if (!elements.has(id)) elements.set(id, element()); return elements.get(id); }, createElement: element };
  const window = { __TAURI__: { core: { invoke } }, telystaProject: { speechSource: () => ({ projectRoot: "/world", projectId: "project", languageId: "language", historyHead: "head", stateSemanticHash: "state" }) },
    telystaPreview: { request: () => ({ meaning: { typed: "Meaning" } }) } };
  runInNewContext(script, { document, window, Blob, Uint8Array, URL: { createObjectURL: () => "blob:speech", revokeObjectURL: (url) => revoked.push(url) } });
  return { api: window.telystaAudio, el: (id) => document.querySelector(`#${id}`), click: () => document.querySelector("#listen-sentence").listeners.click(), revoked, played };
}
function response() { return { data: { schemaVersion: "telysta-basic-speech-report.v1", historyHead: "head", stateSemanticHash: "state", wavBytes: Array(44).fill(0), sentence: { phonemic: "kimu mat suta" } } }; }
test("speech uses saved identity and typed meaning, and playback failure preserves WAV export", async () => {
  let request;
  const ui = client(async (command, args) => { assert.equal(command, "render_speech"); request = JSON.parse(args.requestJson); return response(); }, true);
  ui.api.setAvailable(true); await ui.click();
  assert.equal(request.historyHead, "head"); assert.equal(request.stateSemanticHash, "state");
  assert.equal(request.input.kind, "meaningRequest"); assert.equal(request.input.meaning.typed, "Meaning");
  assert.equal("spelling" in request, false);
  assert.equal(ui.el("sentence-audio").hidden, false);
  assert.equal(ui.el("export-audio").disabled, false);
  assert.match(ui.el("audio-status").textContent, /导出 WAV/);
  ui.api.invalidate(); assert.equal(ui.el("sentence-audio").hidden, true);
  assert.equal(ui.el("export-audio").disabled, true); assert.deepEqual(ui.revoked, ["blob:speech"]);
});
test("late speech responses cannot restore stale audio or export", async () => {
  let resolve;
  const ui = client(() => new Promise((done) => { resolve = done; }));
  ui.api.setAvailable(true); const running = ui.click(); ui.api.invalidate(); resolve(response()); await running;
  assert.equal(ui.el("sentence-audio").hidden, true); assert.equal(ui.el("export-audio").disabled, true);
  assert.equal(ui.played.length, 0);
});
test("mismatched source reports and backend failures cannot enable audio", async () => {
  const ui = client(async () => { const value = response(); value.data.historyHead = "other"; return value; });
  ui.api.setAvailable(true); await ui.click();
  assert.equal(ui.el("export-audio").disabled, true); assert.match(ui.el("audio-status").textContent, /不匹配/);
});
