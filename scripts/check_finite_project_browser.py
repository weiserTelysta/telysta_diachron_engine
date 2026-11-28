"""Chromium local project task using the real Rust use case over stdio.

Build telysta-application --example finite_project and --example preview_report.
This verifies the shipped page, not native Tauri IPC/WebKit or human usability.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import tempfile
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    from playwright.sync_api import sync_playwright

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome")
    parser.add_argument("--with-audio", action="store_true", help="Also run the deferred audio experiment")
    args = parser.parse_args()
    artifacts = ROOT / "target/finite-project-browser"
    artifacts.mkdir(parents=True, exist_ok=True)
    project = Path(tempfile.mkdtemp(prefix="saved-project-", dir=artifacts))
    calls: list[dict] = []

    def rust_call(_source: object, command: str, raw: str) -> dict:
        example = {"finite_project": "finite_project", "preview_language": "preview_report", "render_speech": "speech_report", "language_creation_options": "creation_options"}[command]
        output = subprocess.run([str(ROOT / "target/debug/examples" / example)],
                                input=raw + "\n", text=True, capture_output=True,
                                check=False, timeout=20)
        if output.returncode:
            raise ValueError(output.stderr)
        value = json.loads(output.stdout)
        calls.append({"command": command, "request": json.loads(raw), "response": value})
        return value

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=args.chrome)
        context = browser.new_context(viewport={"width": 1360, "height": 1000}, accept_downloads=True)
        context.set_offline(True)
        page = context.new_page()
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.expose_binding("rustCall", rust_call)
        page.add_init_script("""window.__TAURI__ = {core: {async invoke(command, args) {
          const result = await window.rustCall(command, args.requestJson);
          if (result.error) throw result.error;
          return result;
        }}};""")
        page.goto((ROOT / "apps/desktop/web/index.html").as_uri())
        if page.locator('main[data-view="home"]').count():
            page.get_by_role("button", name="完整工作台").click()
        assert page.locator("#finite-pending").is_hidden()
        assert page.locator("#finite-recover").is_visible()
        page.locator("#finite-root").fill(str(project))
        page.locator("#finite-create").click()
        page.locator("#sentence-result").wait_for(state="visible")
        assert page.locator("#preview-surface").inner_text() == "kimu mati suta"
        assert page.locator("#preview-seed").is_disabled()
        assert page.locator("#preview-history-controls").is_hidden()

        def wait_saved() -> None:
            page.wait_for_function("document.querySelector('#finite-status').dataset.kind === 'success' && !document.querySelector('#finite-save-text').disabled")
            page.locator("#sentence-result").wait_for(state="visible")

        def preview_and_commit(button: str) -> None:
            # Every language edit is inspected as a read-only candidate first.
            root = Path(page.locator("#finite-root").input_value())
            before = {p.relative_to(root): p.read_bytes() for p in root.rglob("*") if p.is_file()}
            page.locator(button).click()
            page.locator("#finite-impact").wait_for(state="visible")
            page.wait_for_function("!document.querySelector('#finite-confirm-change').disabled")
            after = {p.relative_to(root): p.read_bytes() for p in root.rglob("*") if p.is_file()}
            assert before == after
            proposal = calls[-1]["response"]["data"]["impact"]
            assert proposal["before"]["historyHead"] == page.locator("#finite-head").inner_text()
            if "canon" in proposal:
                assert proposal["schemaVersion"] == "telysta-change-impact.v2"
                canon = proposal["canon"]
                assert page.locator("#finite-impact-canon-section").is_visible()
                assert page.locator("#finite-impact-canon > .sample-card").count() == len(canon["confirmations"])
                for item in canon["confirmations"]:
                    if item["confirmation"]["source"]["input"].get("text") in {"telysta", "weiser", "作者未释读的句子"}:
                        assert item["sourceBefore"]["evaluation"]["kind"] == "gap"
                        assert item["sourceAfter"]["sentence"] is None
                page.locator("#finite-impact-canon-section").screenshot(path=str(artifacts / f"canon-impact-desktop-{root.name}.png"))
            else:
                assert proposal["schemaVersion"] == "telysta-change-impact.v1"
                assert page.locator("#finite-impact-canon-section").is_hidden()
            if root == project and button == "#finite-append" and len(proposal["samples"]) == 4:
                assert proposal["samples"][0]["sample"]["input"]["text"] == "telysta"
                assert proposal["samples"][1]["sample"]["input"]["text"] == "weiser"
                assert proposal["samples"][0]["after"]["evaluation"]["kind"] == "gap"
            with page.expect_download() as download:
                page.locator("#finite-export-impact").click()
            exported = artifacts / "change-impact.md"
            download.value.save_as(exported)
            assert exported.read_text(encoding="utf-8") == proposal["manualMarkdown"]
            page.screenshot(path=str(artifacts / "impact-desktop.png"), full_page=True)
            page.set_viewport_size({"width": 390, "height": 844})
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            page.screenshot(path=str(artifacts / "impact-mobile.png"), full_page=True)
            if "canon" in proposal:
                page.locator("#finite-impact-canon-section").screenshot(path=str(artifacts / f"canon-impact-mobile-{root.name}.png"))
            page.set_viewport_size({"width": 1360, "height": 1000})
            page.locator("#finite-confirm-change").click()
            wait_saved()
            writes = [c for c in calls if c["command"] == "finite_project" and c["request"]["action"]["kind"] == "submit"]
            assert writes[-1]["request"]["action"]["request"] == proposal["proposedRequest"]
            assert page.locator("#finite-head").inner_text() == proposal["after"]["historyHead"]

        # Original creator spellings are retained verbatim even when the finite
        # grammar cannot analyze them. Annotation is never a semantic override.
        for text in ["telysta", "weiser", "kimu mati suta"]:
            page.locator("#preview-analyze").fill(text)
            page.locator("#finite-annotation").fill("保留原拼写，含义未定" if text != "kimu mati suta" else "祖语原文")
            page.locator("#finite-save-text").click()
            wait_saved()
        assert page.locator("#finite-samples .sample-card").count() == 3
        original_head = page.locator("#finite-head").inner_text()
        page.locator("#finite-save-meaning").click()
        wait_saved()
        assert page.locator("#finite-head").inner_text() == original_head
        assert page.locator("#finite-history li").count() == 1

        page.locator("#finite-change").select_option("FinalFrontVowelLoss")
        page.locator("#finite-reason").fill("北方支系词末弱化")
        preview_and_commit("#finite-append")
        assert page.locator("#preview-surface").inner_text() == "kimu mat suta"
        assert page.locator("#finite-history li").count() == 2
        assert page.locator("#finite-head").inner_text() != original_head
        cards = page.locator("#finite-samples .sample-card")
        assert cards.nth(0).locator("h4").inner_text() == "telysta"
        assert cards.nth(1).locator("h4").inner_text() == "weiser"
        assert cards.nth(2).locator("h4").inner_text() == "kimu mati suta"
        assert "evidenceJson" not in cards.nth(2).locator("pre").nth(0).text_content()
        assert "mati" in cards.nth(2).locator("pre").nth(0).text_content()
        assert "不存在的词" in cards.nth(2).locator("pre").nth(1).text_content()
        assert "不证明唯一分析" in cards.nth(3).locator("summary").first.inner_text()

        with page.expect_download() as download:
            page.locator("#export-preview").click()
        first_manual = artifacts / "language-current.md"
        download.value.save_as(first_manual)
        manual = first_manual.read_text(encoding="utf-8")
        assert "尚未保存为项目" not in manual
        assert "telysta" in manual and "weiser" in manual and "kimu mat suta" in manual
        first_manifest = (project / "project.json").read_bytes()
        page.locator("#finite-close").click()
        assert page.locator("#export-preview").is_disabled()
        page.locator("#finite-open").click()
        wait_saved()
        assert (project / "project.json").read_bytes() == first_manifest
        with page.expect_download() as download:
            page.locator("#export-preview").click()
        reopened = artifacts / "language-reopened.md"
        download.value.save_as(reopened)
        assert reopened.read_bytes() == first_manual.read_bytes()

        page.locator("#finite-spelling").select_option("Conservative")
        page.locator("#finite-reason").fill("书写传统保留祖语拼写")
        preview_and_commit("#finite-set-spelling")
        assert page.locator("#preview-surface").inner_text() == "kimu mati suta"
        assert page.locator("#preview-phonemic").inner_text() == "kimu mat suta"
        assert page.locator("#finite-history li").count() == 3
        if args.with_audio:
            # Software playback/decoding and byte-exact WAV export; this cannot
            # establish physical sound output or human intelligibility.
            before_speech = (project / "project.json").read_bytes()
            page.locator("#listen-sentence").click()
            page.locator("#sentence-audio").wait_for(state="visible")
            page.wait_for_function("!document.querySelector('#export-audio').disabled")
            page.wait_for_function("document.querySelector('#sentence-audio').readyState >= 2")
            playback = page.evaluate("""async () => {
              const a = document.querySelector('#sentence-audio');
              try { await a.play(); return {accepted: true, duration: a.duration}; }
              catch (e) { return {accepted: false, error: String(e)}; }
            }""")
            assert playback["accepted"], playback
            assert playback["duration"] > 0
            with page.expect_download() as download:
                page.locator("#export-audio").click()
            wav_path = artifacts / "current.wav"
            download.value.save_as(wav_path)
            speech = next(c for c in reversed(calls) if c["command"] == "render_speech")
            report = speech["response"]["data"]
            assert hashlib.sha256(wav_path.read_bytes()).hexdigest() == report["wavSha256"]
            with wave.open(str(wav_path), "rb") as wav:
                assert wav.getframerate() == 24000 and wav.getnchannels() == 1 and wav.getsampwidth() == 2
                assert wav.getnframes() == report["plan"]["totalSamples"]
            repeated = rust_call(None, "render_speech", json.dumps(speech["request"]))
            assert repeated["data"]["wavSha256"] == report["wavSha256"]
            assert (project / "project.json").read_bytes() == before_speech
            (artifacts / "playback.json").write_text(json.dumps(playback), encoding="utf-8")
            page.locator("#preview-negative").check()
            assert page.locator("#sentence-audio").is_hidden()
            assert page.locator("#export-audio").is_disabled()
            page.locator("#generate-preview").click()
            page.locator("#sentence-result").wait_for(state="visible")
        page.screenshot(path=str(artifacts / "desktop.png"), full_page=True)
        page.set_viewport_size({"width": 390, "height": 844})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.screenshot(path=str(artifacts / "mobile.png"), full_page=True)

        # A second project has a genuinely different syntax and word-domain
        # phonology; opening the first one must restore its immutable profile.
        page.set_viewport_size({"width": 1360, "height": 1000})
        page.locator("#finite-close").click()
        page.locator("#preview-profile").select_option("telysta-isolating-svo.v1")
        assert page.locator("#export-preview").is_disabled()
        assert page.locator("#preview-lexicon tr").count() == 0
        isolating = Path(tempfile.mkdtemp(prefix="isolating-project-", dir=artifacts))
        page.locator("#finite-root").fill(str(isolating))
        page.locator("#preview-subject-number").select_option("Plural")
        page.locator("#preview-object-number").select_option("Plural")
        page.locator("#preview-tense").select_option("Past")
        page.locator("#preview-negative").check()
        page.locator("#finite-create").click()
        wait_saved()
        assert page.locator("#preview-profile").is_disabled()
        assert page.locator("#preview-profile").input_value() == "telysta-isolating-svo.v1"
        ancestor = page.locator("#preview-surface").inner_text()
        tokens = ancestor.split()
        assert len(tokens) == 7 and tokens[1:4] == ["mu", "ta", "nu"] and tokens[6] == "mu"
        assert page.locator("#preview-phonemic").inner_text() == ancestor
        page.locator("#preview-analyze").fill(ancestor)
        page.locator("#analyze-preview").click()
        page.locator("#analysis-result").wait_for(state="visible")
        page.locator("#finite-annotation").fill("SVO 来源原文，注释不参与分析")
        page.locator("#finite-save-text").click()
        wait_saved()
        page.locator("#finite-save-meaning").click()
        wait_saved()
        iso_head = page.locator("#finite-head").inner_text()
        for change in ["IntervocalicVoicing", "FinalFrontVowelLoss"]:
            page.locator("#finite-change").select_option(change)
            page.locator("#finite-reason").fill("验证独立词的音变与来源追踪")
            preview_and_commit("#finite-append")
        assert page.locator("#finite-head").inner_text() != iso_head
        pronunciation = page.locator("#preview-phonemic").inner_text()
        assert pronunciation != ancestor
        spoken = pronunciation.split()
        assert spoken[1:4] == ["mu", "ta", "nu"] and spoken[6] == "mu"
        page.locator("#finite-spelling").select_option("Conservative")
        page.locator("#finite-reason").fill("SVO 保留祖语拼写与当前读音")
        preview_and_commit("#finite-set-spelling")
        assert page.locator("#preview-surface").inner_text() == ancestor
        assert page.locator("#preview-phonemic").inner_text() == pronunciation
        assert ancestor in page.locator("#finite-samples .sample-card").first.inner_text()
        with page.expect_download() as download:
            page.locator("#export-preview").click()
        iso_manual = artifacts / "isolating-language.md"
        download.value.save_as(iso_manual)
        manual_bytes = iso_manual.read_bytes()
        assert "当前读音" in manual_bytes.decode()
        assert "telysta-isolating-svo.v1" in manual_bytes.decode()
        iso_manifest = (isolating / "project.json").read_bytes()
        page.locator("#finite-close").click()
        page.locator("#finite-open").click()
        wait_saved()
        assert (isolating / "project.json").read_bytes() == iso_manifest
        assert page.locator("#preview-phonemic").inner_text() == pronunciation
        with page.expect_download() as download:
            page.locator("#export-preview").click()
        iso_reopened = artifacts / "isolating-reopened.md"
        download.value.save_as(iso_reopened)
        assert iso_reopened.read_bytes() == manual_bytes
        page.screenshot(path=str(artifacts / "isolating-desktop.png"), full_page=True)
        page.set_viewport_size({"width": 390, "height": 844})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.screenshot(path=str(artifacts / "isolating-mobile.png"), full_page=True)
        page.locator("#finite-close").click()
        page.locator("#finite-root").fill(str(project))
        page.locator("#finite-open").click()
        wait_saved()
        assert page.locator("#preview-profile").input_value() == "telysta-preview-agglutinative.v1"
        assert page.locator("#finite-samples .sample-card").count() == 4
        # Branches inherit an explicit saved ancestor, rather than the most
        # recently created node. Both UI tasks call the real persisted writer.
        page.set_viewport_size({"width": 1360, "height": 1000})
        for source_project, sample_count in [(project, 4), (isolating, 2)]:
            page.locator("#finite-close").click()
            page.locator("#finite-root").fill(str(source_project))
            page.locator("#finite-open").click()
            wait_saved()
            page.locator("#preview-object").select_option("Bird")
            page.locator("#generate-preview").click()
            page.locator("#sentence-result").wait_for(state="visible")
            main_head = page.locator("#finite-head").inner_text()
            root_head = page.locator("#finite-fork-source option").last.get_attribute("value")
            page.locator("#finite-fork-source").select_option(root_head)
            page.locator("#finite-branch-name").fill("北方支系")
            page.locator("#finite-reason").fill("从共同祖语独立发展")
            page.locator("#finite-fork").click()
            wait_saved()
            north_id = page.locator("#finite-branch").input_value()
            assert north_id != "main"
            assert page.locator("#finite-head").inner_text() == root_head
            assert page.locator("#finite-history li").count() == 1
            history = page.locator("#finite-session > details.trace-details")
            if history.get_attribute("open") is None:
                history.locator("summary").click()
            assert "共享祖史" in page.locator("#finite-history li").first.inner_text()
            ancestor_sentence = page.locator("#preview-surface").inner_text()
            page.locator("#finite-change").select_option("IntervocalicVoicing")
            page.locator("#finite-reason").fill("北方支系单独浊化")
            preview_and_commit("#finite-append")
            north_phones = page.locator("#preview-phonemic").inner_text()
            assert north_phones != ancestor_sentence
            page.locator("#finite-spelling").select_option("Conservative")
            page.locator("#finite-reason").fill("北方沿用祖语书写")
            preview_and_commit("#finite-set-spelling")
            assert page.locator("#preview-surface").inner_text() == ancestor_sentence
            assert page.locator("#preview-phonemic").inner_text() == north_phones
            north_head = page.locator("#finite-head").inner_text()
            page.locator("#finite-branch").select_option("main")
            page.locator("#finite-reason").fill("返回原主支核对其未变")
            page.locator("#finite-switch-branch").click()
            wait_saved()
            assert page.locator("#finite-head").inner_text() == main_head
            page.locator("#finite-branch").select_option(north_id)
            page.locator("#finite-reason").fill("继续北方创作")
            page.locator("#finite-switch-branch").click()
            wait_saved()
            assert page.locator("#finite-head").inner_text() == north_head
            before_reopen = (source_project / "project.json").read_bytes()
            page.locator("#finite-close").click()
            page.locator("#finite-open").click()
            wait_saved()
            assert (source_project / "project.json").read_bytes() == before_reopen
            assert page.locator("#finite-branch").input_value() == north_id
            assert page.locator("#preview-phonemic").inner_text() == north_phones
            assert page.locator("#finite-samples .sample-card").count() == sample_count
            with page.expect_download() as download:
                page.locator("#export-preview").click()
            branch_manual = artifacts / f"branches-{source_project.name}.md"
            download.value.save_as(branch_manual)
            text = branch_manual.read_text(encoding="utf-8")
            assert "北方支系" in text and "最近共同祖先" in text and root_head in text
            # Real read-only three-way projection, including the independent
            # reading and exact Rust-generated Markdown export, on both profiles.
            page.locator("#comparison-branch").select_option("main")
            before_compare = (source_project / "project.json").read_bytes()
            page.locator("#compare-branches").click()
            page.wait_for_function("document.querySelector('#comparison-status').dataset.kind === 'success'")
            assert page.locator("#comparison-views article").count() == 3
            assert page.locator("#comparison-lexemes tr").count() == 20
            compared = next(c for c in reversed(calls) if c["request"].get("action", {}).get("kind") == "compareBranches")
            report = compared["response"]["data"]["comparison"]
            assert report["currentBranch"] == north_id and report["otherBranch"] == "main"
            assert report["ancestor"]["historyHead"] == root_head
            assert report["current"]["historyHead"] == north_head
            assert report["other"]["historyHead"] == main_head
            assert report["current"]["sentence"]["surface"] == ancestor_sentence
            assert report["current"]["sentence"]["phonemic"] == north_phones
            assert page.locator("#comparison-views article").nth(1).locator(".phonemic").inner_text() == f"/{north_phones}/"
            assert (source_project / "project.json").read_bytes() == before_compare
            with page.expect_download() as download:
                page.locator("#export-comparison").click()
            exported_comparison = artifacts / f"comparison-{source_project.name}.md"
            download.value.save_as(exported_comparison)
            assert exported_comparison.read_text(encoding="utf-8") == report["manualMarkdown"]
            assert page.locator("#finite-branch").input_value() == north_id
            page.locator("#comparison-branch").select_option(north_id)
            assert page.locator("#comparison-result").is_hidden()
            assert page.locator("#export-comparison").is_disabled()
            page.locator("#comparison-branch").select_option("main")
            page.locator("#compare-branches").click()
            page.wait_for_function("document.querySelector('#comparison-status').dataset.kind === 'success'")
            page.locator("#preview-subject-number").select_option("Plural")
            assert page.locator("#comparison-result").is_hidden()
            assert page.locator("#export-comparison").is_disabled()
            page.locator("#compare-branches").click()
            page.wait_for_function("document.querySelector('#comparison-status').dataset.kind === 'success'")
            page.set_viewport_size({"width": 390, "height": 844})
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            page.locator("#comparison-panel").screenshot(path=str(artifacts / f"comparison-mobile-{source_project.name}.png"))
            page.set_viewport_size({"width": 1360, "height": 1000})
            page.locator("#comparison-panel").screenshot(path=str(artifacts / f"comparison-desktop-{source_project.name}.png"))
        def latest_canon() -> dict:
            return next(call["response"]["data"]["authorCanon"] for call in reversed(calls)
                        if call["command"] == "finite_project" and call["response"].get("data", {}).get("authorCanon"))

        # Actual author-intent persistence on both profiles. The names remain
        # independently unanalyzable, including after explicit lexical linking.
        for source_project in [project, isolating]:
            page.locator("#finite-close").click()
            page.locator("#finite-root").fill(str(source_project))
            page.locator("#finite-open").click()
            wait_saved()
            existing = {sample["input"].get("text") for sample in calls[-1]["response"]["data"]["samples"]}
            for name in ["telysta", "weiser"]:
                if name not in existing:
                    page.locator("#preview-analyze").fill(name)
                    page.locator("#finite-annotation").fill("原拼写保留，含义/读音未定")
                    page.locator("#finite-save-text").click()
                    wait_saved()
            before_inspect = {p.relative_to(source_project): p.read_bytes() for p in source_project.rglob("*") if p.is_file()}
            page.locator("#canon-refresh").click()
            page.locator("#canon-form").wait_for(state="visible")
            page.wait_for_function("!document.querySelector('#canon-source').disabled")
            assert {p.relative_to(source_project): p.read_bytes() for p in source_project.rglob("*") if p.is_file()} == before_inspect
            inspected = latest_canon()
            assert not inspected["hasCanonHistory"] and not inspected["active"]
            sources = {item["sample"]["input"].get("text"): item for item in inspected["sources"]}
            unchanged_head = page.locator("#finite-head").inner_text()
            for index, name in enumerate(["telysta", "weiser"], 1):
                page.locator("#canon-source").select_option(sources[name]["sample"]["id"])
                assert page.locator("#canon-source-text").inner_text() == name
                assert page.locator("#canon-binding").input_value() == "undecidedSpelling"
                assert "未获唯一分析" in page.locator("#canon-source-reading").inner_text()
                page.locator("#canon-reason").fill("作者测试：明确保留原拼写，含义和读音未定")
                page.locator("#canon-confirm").click()
                wait_saved()
                assert page.locator("#canon-active .sample-card").count() == index
                assert page.locator("#finite-head").inner_text() == unchanged_head
                assert latest_canon()["active"][-1]["source"] == sources[name]["sample"]
            assert json.loads((source_project / "project.json").read_bytes())["schemaVersion"] == "telysta-finite-project.v3"
            confirmations = latest_canon()["active"]
            page.locator("#finite-close").click()
            page.locator("#finite-open").click()
            wait_saved()
            assert latest_canon()["active"] == confirmations
            page.locator("#finite-change").select_option("FinalFrontVowelLoss")
            page.locator("#finite-reason").fill("作者确认后继续语言历史")
            preview_and_commit("#finite-append")
            assert latest_canon()["active"] == confirmations
            assert all(item["currentSentence"] is None for item in latest_canon()["sources"]
                       if item["sample"]["input"].get("text") in {"telysta", "weiser"})
            first_card = page.locator("#canon-active .sample-card").first
            first_card.locator("input").fill("作者测试：显式撤销第一条确认，保留历史")
            first_card.locator("button").click()
            wait_saved()
            assert len(latest_canon()["active"]) == 1 and len(latest_canon()["decisions"]) == 3
            assert latest_canon()["decisions"][0]["confirmation"] == confirmations[0]
            page.locator("#canon-source").select_option(sources["telysta"]["sample"]["id"])
            page.locator("#canon-binding").select_option("lexeme")
            page.locator("#canon-reason").fill("作者测试：关联已有词项，但原文仍未获分析")
            page.locator("#canon-confirm").click()
            wait_saved()
            assert len(latest_canon()["active"]) == 2 and len(latest_canon()["decisions"]) == 4
            linked = latest_canon()["active"][-1]
            assert linked["source"]["input"]["text"] == "telysta" and linked["binding"]["kind"] == "lexeme"
            assert next(item for item in latest_canon()["sources"] if item["sample"]["id"] == linked["source"]["id"])["currentSentence"] is None
            with page.expect_download() as download:
                page.locator("#export-preview").click()
            canon_manual = artifacts / f"canon-{source_project.name}.md"
            download.value.save_as(canon_manual)
            assert "作者确认与撤销" in canon_manual.read_text(encoding="utf-8")
            page.locator("#finite-close").click()
            page.locator("#finite-open").click()
            wait_saved()
            with page.expect_download() as download:
                page.locator("#export-preview").click()
            reopened_manual = artifacts / f"canon-reopened-{source_project.name}.md"
            download.value.save_as(reopened_manual)
            assert reopened_manual.read_bytes() == canon_manual.read_bytes()
            page.locator("#canon-panel").screenshot(path=str(artifacts / f"canon-desktop-{source_project.name}.png"))
            page.set_viewport_size({"width": 390, "height": 844})
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            page.locator("#canon-panel").screenshot(path=str(artifacts / f"canon-mobile-{source_project.name}.png"))
            page.set_viewport_size({"width": 1360, "height": 1000})

            # A third source links an explicit Meaning, while its own original
            # text remains unknown. Inspect all three intent kinds together.
            page.locator("#preview-analyze").fill("作者未释读的句子")
            page.locator("#finite-save-text").click()
            wait_saved()
            source = next(s for s in latest_canon()["sources"] if s["sample"]["input"].get("text") == "作者未释读的句子")
            page.locator("#canon-source").select_option(source["sample"]["id"])
            page.locator("#canon-binding").select_option("meaning")
            page.locator("#canon-reason").fill("作者测试：显式关联句义，原文仍未获释读")
            page.locator("#canon-confirm").click()
            wait_saved()
            confirmed = latest_canon()["active"]
            assert {item["binding"]["kind"] for item in confirmed} == {"undecidedSpelling", "lexeme", "meaning"}
            number = page.locator("#preview-subject-number")
            number.select_option("Singular" if number.input_value() == "Plural" else "Plural")
            page.locator("#finite-spelling").select_option("Phonemic" if page.locator("#finite-spelling").input_value() == "Conservative" else "Conservative")
            page.locator("#finite-reason").fill("同时检查未决拼写、词项与句义的影响")
            preview_and_commit("#finite-set-spelling")
            proposal = next(c["response"]["data"]["impact"] for c in reversed(calls) if c["request"]["action"]["kind"] == "previewChange")
            assert len(proposal["canon"]["confirmations"]) == 3
            linked_meaning = next(c["intent"] for c in proposal["canon"]["confirmations"] if c["intent"]["kind"] == "meaning")
            assert linked_meaning["meaning"] != proposal["meaning"]
            assert latest_canon()["active"] == confirmed
            page.locator("#finite-close").click()
            page.locator("#finite-open").click()
            wait_saved()
            assert latest_canon()["active"] == confirmed

        page.screenshot(path=str(artifacts / "branches-desktop.png"), full_page=True)
        page.set_viewport_size({"width": 390, "height": 844})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.screenshot(path=str(artifacts / "branches-mobile.png"), full_page=True)
        assert not errors, errors
        browser.close()
    (artifacts / "calls.json").write_text(json.dumps(calls, ensure_ascii=False, indent=2), encoding="utf-8")
    (artifacts / "project-path.txt").write_text(str(project) + "\n", encoding="utf-8")
    print("Rust-backed Chromium finite project: passed (create, samples, source/current, read-only impact preview, exact reviewed commit, reopen, identical export, spelling, two versioned profiles, actual pronunciations, three-way LCA comparison, author canon confirm/revoke/reconfirm/intent-gap, exact exports, stale invalidation, responsive; audio only with --with-audio)")


if __name__ == "__main__":
    main()
