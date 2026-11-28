"""Exercise configured desktop author tasks through real Rust stdio use cases.

This checks the shipped HTML/JS in Chromium, not native Tauri IPC or usability.
Build the creation_options, preview_report and finite_project examples first.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import tempfile
from pathlib import Path

from browser_workspace_fixture import mount_workspace_panels

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    from playwright.sync_api import sync_playwright

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome")
    args = parser.parse_args()
    artifacts = ROOT / "target/sound-design-browser"
    artifacts.mkdir(parents=True, exist_ok=True)
    calls: list[dict] = []
    drop_next_submit = False

    def rust_call(_source: object, command: str, raw: str) -> dict:
        nonlocal drop_next_submit
        example = {"finite_project": "finite_project", "preview_language": "preview_report",
                   "language_creation_options": "creation_options"}[command]
        result = subprocess.run([str(ROOT / "target/debug/examples" / example)], input=raw,
                                text=True, capture_output=True, check=False, timeout=30)
        value = json.loads(result.stdout) if result.returncode == 0 else {"error": json.loads(result.stderr)}
        request = json.loads(raw)
        calls.append({"command": command, "raw": raw, "request": request, "response": value})
        if drop_next_submit and command == "finite_project" and request["action"]["kind"] == "submit" and "error" not in value:
            drop_next_submit = False
            return {"error": {"code": "commit_outcome_unknown", "message": "test transport lost after actual commit"}}
        return value

    def latest(command: str, action: str | None = None) -> dict:
        return next(item for item in reversed(calls) if item["command"] == command
                    and (action is None or item["request"].get("action", {}).get("kind") == action))

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=args.chrome)
        context = browser.new_context(viewport={"width": 1360, "height": 1000}, accept_downloads=True)
        context.set_offline(True)
        page = context.new_page()
        mount_workspace_panels(page)
        errors: list[str] = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.expose_binding("rustCall", rust_call)
        page.add_init_script("""window.__TAURI__ = {core:{async invoke(command,args) {
          const result = await window.rustCall(command,args.requestJson);
          if(result.error) throw result.error;
          return result;
        }}};""")

        def wait_result() -> None:
            page.locator("#sentence-result").wait_for(state="visible")
            page.wait_for_function("!document.querySelector('#generate-preview').disabled")

        def wait_saved() -> None:
            page.wait_for_function("document.querySelector('#finite-status').dataset.kind==='success' && !document.querySelector('#finite-save-text').disabled")
            wait_result()

        def files(path: Path) -> dict:
            return {str(p.relative_to(path)): p.read_bytes() for p in path.rglob("*") if p.is_file()}

        profiles = ["telysta-preview-agglutinative.v1", "telysta-isolating-svo.v1"]
        for index, profile in enumerate(profiles):
            page.goto((ROOT / "apps/desktop/web/index.html").as_uri())
            page.wait_for_function("!document.querySelector('#sound-preset').disabled")
            assert page.locator("#sound-preset").is_visible()
            assert not page.locator("#sound-design-panel").evaluate("node=>node.open")
            page.locator("#preview-profile").select_option(profile)
            page.locator("#sound-preset").select_option("elven.v2")
            page.locator("#generate-preview").click()
            wait_result()
            report = latest("preview_language")["response"]["data"]["soundDesign"]
            assert len(report["rootShapeCounts"]) == 5
            summary = page.locator("#sound-shape-summary").inner_text()
            for shape, count in report["rootShapeCounts"].items():
                assert count > 0 and f"{shape} {count} 个" in summary
            page.locator("#sound-design-panel").evaluate("node=>node.open=true")
            page.locator("#sound-preset").select_option("elven.v1" if index == 0 else "northern.v1")
            assert page.locator("#sound-weight-L").input_value() == ("8" if index == 0 else "1")
            page.locator("#sound-enabled-P").uncheck()
            page.locator("#sound-weight-L").fill("1")
            assert page.locator("#sound-preset").input_value() == "custom"
            page.locator("#generate-preview").click()
            wait_result()
            low = latest("preview_language")["response"]["data"]
            page.locator("#sound-weight-L").fill("16")
            assert page.locator("#export-preview").is_disabled()
            assert page.locator("#sound-distribution").is_hidden()
            page.locator("#generate-preview").click()
            wait_result()
            high_call = latest("preview_language")
            high = high_call["response"]["data"]
            expected = high_call["request"]["generation"]
            assert "P" not in expected["phonemes"]
            assert high["schemaVersion"] == "telysta-language-preview-report.v4"
            assert high["soundDesign"]["rootPhoneCounts"]["L"] > low["soundDesign"]["rootPhoneCounts"]["L"]
            assert high["previewSha256"] != low["previewSha256"]
            page.locator("#generate-preview").click()
            wait_result()
            assert latest("preview_language")["response"]["data"]["previewSha256"] == high["previewSha256"]
            # A forbidden required sound is an error, never a silent re-add.
            page.locator("#sound-enabled-N").uncheck()
            page.locator("#generate-preview").click()
            page.wait_for_function("document.querySelector('#preview-status').dataset.kind==='error'")
            assert latest("preview_language")["response"]["error"]["code"] == "invalid_sound_design"
            assert not page.locator("#sound-enabled-N").is_checked()
            assert page.locator("#export-preview").is_disabled()
            page.locator("#sound-enabled-N").check()
            page.locator("#generate-preview").click()
            wait_result()

            project = Path(tempfile.mkdtemp(prefix=f"configured-{index}-", dir=artifacts))
            page.locator("#finite-root").fill(str(project))
            drop_next_submit = index == 0
            page.locator("#finite-create").click()
            if index == 0:
                page.wait_for_function("document.querySelector('#finite-status').dataset.kind==='error'")
                original = latest("finite_project", "submit")["raw"]
                assert page.locator("#finite-pending").is_visible()
                page.reload()
                page.locator("#finite-retry").click()
                wait_saved()
                assert latest("finite_project", "submit")["raw"] == original
            else:
                wait_saved()
            saved = latest("finite_project", "open")["response"]["data"]
            assert saved["schemaVersion"] == "telysta-finite-project-response.v6"
            assert saved["writeContext"] == {"commandSchema": "telysta-finite-command.v4", "hasCanonHistory": False}
            assert len(saved["ledger"]) == 1
            assert saved["rootSpec"]["generation"] == expected
            assert saved["preview"]["previewSha256"] == high["previewSha256"]
            assert page.locator("#sound-preset").is_disabled()
            assert page.locator("#sound-weight-L").input_value() == "16"
            assert page.locator("#sound-enabled-P").is_disabled() and not page.locator("#sound-enabled-P").is_checked()
            page.locator("#sound-design-panel").evaluate("node=>node.open=true")
            assert page.locator("#sound-distribution").is_visible()
            page.locator("#preview-analyze").fill("telysta")
            page.locator("#finite-save-text").click()
            wait_saved()
            page.locator("#canon-refresh").click()
            page.locator("#canon-form").wait_for(state="visible")
            page.wait_for_function("!document.querySelector('#canon-source').disabled")
            assert page.locator("#canon-binding").input_value() == "undecidedSpelling"
            page.locator("#canon-reason").fill("保留原拼写，含义未定")
            page.locator("#canon-confirm").click()
            wait_saved()
            assert latest("finite_project", "submit")["request"]["action"]["request"]["commandSchema"] == "telysta-finite-command.v4"
            page.locator("#finite-reason").fill("配置语言继续历史")
            page.locator("#finite-change").select_option("IntervocalicVoicing")
            snapshot = files(project)
            page.locator("#finite-append").click()
            page.locator("#finite-impact").wait_for(state="visible")
            assert files(project) == snapshot
            impact = latest("finite_project", "previewChange")["response"]["data"]["impact"]
            assert impact["schemaVersion"] == "telysta-change-impact.v2"
            page.locator("#finite-confirm-change").click()
            wait_saved()
            page.locator("#finite-branch-name").fill("北方支")
            page.locator("#finite-fork").click()
            wait_saved()
            branch = latest("finite_project", "submit")["response"]["data"]["branchContext"]["activeBranch"]
            page.locator("#compare-branches").click()
            page.wait_for_function("document.querySelector('#comparison-status').dataset.kind==='success'")
            assert latest("finite_project", "compareBranches")["response"]["data"]["schemaVersion"] == "telysta-finite-project-response.v3"
            # A later write must still use v4 after read-only v3/v4/v5 replies.
            page.locator("#finite-save-meaning").click()
            wait_saved()
            current = latest("finite_project", "open")["response"]["data"]
            assert current["writeContext"]["hasCanonHistory"]
            assert current["rootSpec"]["generation"] == expected
            page.locator("#finite-close").click()
            page.locator("#finite-open").click()
            wait_saved()
            reopened = latest("finite_project", "open")["response"]["data"]
            assert reopened["branchContext"]["activeBranch"] == branch
            assert reopened["rootSpec"]["generation"] == expected
            assert reopened["historyHead"] == current["historyHead"]
            assert reopened["preview"]["sentence"]["phonemic"] == current["preview"]["sentence"]["phonemic"]
            with page.expect_download() as download:
                page.locator("#export-preview").click()
            output = artifacts / f"configured-{index}.md"
            download.value.save_as(output)
            assert output.read_text(encoding="utf-8") == reopened["manualMarkdown"]
            assert reopened["historyHead"] in reopened["manualMarkdown"]
            page.locator("#open-sound-design").click()
            page.locator("#sound-page-distribution").click()
            page.locator("#sound-design-panel").screenshot(path=str(artifacts / f"parameters-desktop-{index}.png"))
            page.set_viewport_size({"width":390,"height":844})
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            page.locator("#sound-design-panel").screenshot(path=str(artifacts / f"parameters-mobile-{index}.png"))
            page.locator("#sound-cancel").click()
            page.set_viewport_size({"width":1360,"height":1000})
            assert not errors, errors
        context.close()
        browser.close()
    (artifacts / "calls.json").write_text(json.dumps(calls,ensure_ascii=False,indent=2),encoding="utf-8")
    print(f"Configured browser tasks passed: two profiles, {len(calls)} real Rust requests; artifacts: {artifacts}")


if __name__ == "__main__":
    main()
