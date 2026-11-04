// Read-only speech from Rust's saved-revision pronunciation plan. The webview
// plays/downloads bytes; it never maps spelling or IPA text to sounds.
(() => {
  const el = (id) => document.querySelector(`#${id}`);
  const player = el("sentence-audio");
  const listen = el("listen-sentence");
  const download = el("export-audio");
  let revision = 0;
  let available = false;
  let busy = false;
  let url = null;
  let report = null;
  function status(text, kind = "info") {
    el("audio-status").textContent = text;
    el("audio-status").dataset.kind = kind;
  }
  function clearMedia() {
    player.pause();
    player.removeAttribute("src");
    player.load();
    player.hidden = true;
    if (url) URL.revokeObjectURL(url);
    url = null;
  }
  function invalidate() {
    revision++;
    available = false;
    report = null;
    clearMedia();
    listen.disabled = true;
    download.disabled = true;
    status("输入或修订已变化，请更新句子后重新合成。基础合成近似，非自然人声。");
  }
  window.telystaAudio = {
    invalidate,
    setAvailable(value) {
      available = value;
      listen.disabled = busy || !available;
      if (!available) status("打开或创建本地档案后，可试听当前生成句。基础源滤波近似，非自然人声。");
    },
  };
  listen.addEventListener("click", async () => {
    if (busy || !available) return;
    const source = window.telystaProject?.speechSource();
    if (!source) return;
    const currentRevision = revision;
    const input = { kind: "meaningRequest", meaning: window.telystaPreview.request().meaning };
    busy = true;
    listen.disabled = true;
    download.disabled = true;
    report = null;
    clearMedia();
    status("正在从保存修订的实际音段合成…");
    try {
      const invoke = window.__TAURI__?.core?.invoke;
      if (!invoke) throw new Error("请在桌面客户端使用基础合成。");
      const response = await invoke("render_speech", { requestJson: JSON.stringify({
        schemaVersion: "telysta-basic-speech-request.v1", ...source, input,
      }) });
      if (revision !== currentRevision) return;
      const data = response.data;
      if (data.schemaVersion !== "telysta-basic-speech-report.v1" || data.historyHead !== source.historyHead
        || data.stateSemanticHash !== source.stateSemanticHash || !Array.isArray(data.wavBytes)
        || data.wavBytes.length < 44 || data.wavBytes.length > 44 + 30 * 24000 * 2) {
        throw new Error("语音报告来源或格式不匹配。");
      }
      if (url) URL.revokeObjectURL(url);
      url = URL.createObjectURL(new Blob([new Uint8Array(data.wavBytes)], { type: "audio/wav" }));
      report = data;
      player.src = url;
      player.hidden = false;
      player.load();
      download.disabled = false;
      status(`基础合成 /${data.sentence.phonemic}/ · 非自然人声，未验证辨音率。`);
      try { await player.play(); }
      catch {
        if (revision === currentRevision) status("音频已生成。自动播放未获允许或设备不可用；可点击播放器或导出 WAV。", "error");
      }
    } catch (error) {
      if (revision === currentRevision) status(error?.message || String(error), "error");
    } finally {
      busy = false;
      listen.disabled = !available;
    }
  });
  download.addEventListener("click", () => {
    if (!report || !url || busy) return;
    const link = document.createElement("a");
    link.href = url;
    link.download = `telysta-speech-${report.historyHead.slice(0, 12)}.wav`;
    document.body.append(link);
    link.click();
    link.remove();
  });
})();
