"""Optional Chromium UI checks with the real Rust preview use case over stdio.

Requires Playwright in a developer tool environment. This is not a native Tauri
IPC/WebKit test, cross-platform certification or a human usability study.
First build: cargo +1.88.0 build -p telysta-application --example preview_report --locked
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    from playwright.sync_api import sync_playwright

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome", help="Optional path to an installed Chrome executable")
    args = parser.parse_args()
    artifacts = ROOT / "target/language-preview-browser"
    artifacts.mkdir(parents=True, exist_ok=True)
    executable = ROOT / "target/debug/examples" / ("preview_report.exe" if os.name == "nt" else "preview_report")

    def rust_preview(_source: object, raw: str) -> dict:
        result = subprocess.run([str(executable)], input=raw, text=True,
                                capture_output=True, check=False, timeout=10)
        if result.returncode:
            raise ValueError(result.stderr)
        return json.loads(result.stdout)

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=args.chrome)
        context = browser.new_context(viewport={"width": 1360, "height": 1000}, accept_downloads=True)
        context.set_offline(True)
        page = context.new_page()
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.expose_binding("rustPreview", rust_preview)
        page.add_init_script("""window.__TAURI__ = {core: {invoke(command, args) {
          if(command !== 'preview_language') throw new Error('Unexpected command');
          return window.rustPreview(args.requestJson);
        }}};""")
        page.goto((ROOT / "apps/desktop/web/index.html").as_uri())
        if page.locator('main[data-view="home"]').count():
            page.get_by_role("button", name="完整工作台").click()
        page.locator("#generate-preview").click()
        page.locator("#sentence-result").wait_for(state="visible")
        assert page.locator("#preview-surface").inner_text() == "kimu mati suta"
        assert page.locator("#preview-lexicon tr").count() == 20
        page.locator("#swap-roles").click()
        assert page.locator("#export-preview").is_disabled()
        page.locator("#preview-subject-number").select_option("Plural")
        page.locator("#preview-negative").check()
        page.locator("#preview-tense").select_option("Past")
        page.locator("#generate-preview").click()
        page.locator("#sentence-result").wait_for(state="visible")
        surface = page.locator("#preview-surface").inner_text()
        assert surface == "matimi kimu nu sutata"
        page.locator("#preview-analyze").fill("kimu matimi nu sutata")
        page.locator("#analyze-preview").click()
        page.locator("#analysis-result").wait_for(state="visible")
        assert "主语：hunter（单数）" in page.locator("#analysis-result").inner_text()
        assert "宾语：child（复数）" in page.locator("#analysis-result").inner_text()
        with page.expect_download() as download:
            page.locator("#export-preview").click()
        output = artifacts / "language-42.md"
        download.value.save_as(output)
        manual = output.read_text(encoding="utf-8")
        assert surface in manual and "kimu matimi nu sutata" in manual
        assert "Leipzig" in manual and "尚未保存为项目" in manual
        page.screenshot(path=str(artifacts / "desktop.png"), full_page=True)
        page.set_viewport_size({"width": 390, "height": 844})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.screenshot(path=str(artifacts / "mobile.png"), full_page=True)
        page.locator("#preview-analyze").fill("UNKNOWN")
        page.locator("#analyze-preview").click()
        page.wait_for_function("document.querySelector('#analysis-status').dataset.kind === 'error'")
        assert page.locator("#analysis-result").is_hidden()
        page.locator("#generate-preview").click()
        page.wait_for_function("!document.querySelector('#generate-preview').disabled")
        assert page.locator("#analysis-status").inner_text() == ""
        page.locator("#preview-seed").fill("18446744073709551615")
        assert page.locator("#sentence-result").is_hidden()
        assert page.locator("#export-preview").is_disabled()
        page.locator("#generate-preview").click()
        page.locator("#sentence-result").wait_for(state="visible")
        assert "18446744073709551615" in page.locator("#preview-details").text_content()
        page.locator("#preview-seed").fill("42")
        page.locator("#history-step-1").select_option("IntervocalicVoicing")
        page.locator("#history-step-2").select_option("FinalFrontVowelLoss")
        page.locator("#history-spelling").select_option("Conservative")
        assert page.locator("#history-result").is_hidden()
        page.locator("#generate-preview").click()
        page.locator("#history-result").wait_for(state="visible")
        assert page.locator("#preview-surface").inner_text() == "matimi kimu nu sutata"
        assert page.locator("#preview-phonemic").inner_text() == "madim kimu nu sudada"
        assert page.locator("#history-before").inner_text() == "matimi kimu nu sutata"
        assert "结果一致" in page.locator("#history-replay").inner_text()
        assert page.locator("#history-trace tr").count() == 8
        page.locator("#preview-analyze").fill("matimi kimu nu sutata")
        page.locator("#analyze-preview").click()
        page.locator("#analysis-result").wait_for(state="visible")
        assert "child（复数）" in page.locator("#analysis-result").inner_text()
        with page.expect_download() as download:
            page.locator("#export-preview").click()
        output = artifacts / "language-history-42.md"
        download.value.save_as(output)
        manual = output.read_text(encoding="utf-8")
        assert "madim kimu nu sudada" in manual
        assert "作者指定变化链" in manual and "final-front-vowel-loss-v1" in manual
        assert "词素 2 原音段位置 1" in manual
        page.set_viewport_size({"width": 1360, "height": 1000})
        page.screenshot(path=str(artifacts / "desktop-history.png"), full_page=True)
        page.set_viewport_size({"width": 390, "height": 844})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.screenshot(path=str(artifacts / "mobile-history.png"), full_page=True)
        page.locator("#history-step-1").select_option("FinalFrontVowelLoss")
        assert page.locator("#history-result").is_hidden()
        assert page.locator("#export-preview").is_disabled()
        assert not errors, errors
        browser.close()
    print("Rust-backed Chromium preview: passed (generation, roles, morphology, analysis, history, replay, conservative spelling, export, stale state, responsive layout)")


if __name__ == "__main__":
    main()
