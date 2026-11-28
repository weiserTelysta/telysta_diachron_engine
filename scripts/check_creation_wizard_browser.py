"""Drive the creation wizard over the real Rust application commands."""

import argparse
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT / "target/debug/examples"
ARTIFACTS = ROOT / "target/creation-wizard-browser"
COMMANDS = {
    "preview_language": "preview_report",
    "finite_project": "finite_project",
    "language_creation_options": "creation_options",
}


def main() -> None:
    from playwright.sync_api import sync_playwright

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome")
    args = parser.parse_args()
    ARTIFACTS.mkdir(parents=True, exist_ok=True)
    calls: list[tuple[str, dict]] = []

    def rust_call(_source: object, command: str, raw: str) -> dict:
        result = subprocess.run([str(EXAMPLES / COMMANDS[command])], input=raw, text=True,
                                capture_output=True, check=False, timeout=30)
        reply = json.loads(result.stdout) if result.returncode == 0 else {"error": json.loads(result.stderr)}
        calls.append((command, reply))
        return reply

    with sync_playwright() as pw, TemporaryDirectory(dir=ARTIFACTS) as temp:
        browser = pw.chromium.launch(executable_path=args.chrome)
        page = browser.new_page(viewport={"width": 1100, "height": 760}, accept_downloads=True)
        errors: list[str] = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.expose_binding("rustCall", rust_call)
        page.add_init_script("""window.__TAURI__ = {core: { async invoke(command, args) {
          const reply = await window.rustCall(command, args.requestJson);
          if (reply.error) throw reply.error;
          return reply;
        }}};""")
        page.goto((ROOT / "apps/desktop/web/index.html").as_uri())

        def view(name: str) -> None:
            page.locator(f'main[data-view="{name}"]').wait_for(state="visible")

        def select_page(name: str) -> None:
            button = page.locator(f'.workbench-nav button[data-page="{name}"]')
            button.click()
            assert button.get_attribute("aria-current") == "page"

        def check_full_width(selector: str) -> None:
            masthead = page.locator(".masthead").bounding_box()
            panel = page.locator(selector).bounding_box()
            assert masthead and panel and panel["width"] >= 0.93 * page.viewport_size["width"]
            assert panel["x"] == masthead["x"] and panel["width"] == masthead["width"]

        view("home")
        assert page.locator("#preview-settings").is_hidden()
        assert page.locator(".workbench-nav").is_hidden()
        page.screenshot(path=str(ARTIFACTS / "home.png"))
        page.get_by_role("button", name="打开已有档案").click()
        view("open")
        assert page.locator("#finite-open").is_visible()
        assert page.locator("#finite-create").is_hidden()
        assert page.locator("#finite-close").is_hidden()
        page.locator("#wizard-back").click()
        page.get_by_role("button", name="开始创作").click()
        view("sounds")
        check_full_width("#preview-settings")
        assert page.locator('#wizard-progress [aria-current="step"]').inner_text() == "设计语言"
        assert page.locator("#sound-preset").input_value() == "varied.v1"
        page.screenshot(path=str(ARTIFACTS / "design.png"))
        trigger = page.locator("#open-sound-design")
        dialog = page.get_by_role("dialog", name="高级声音参数")
        trigger.click()
        dialog.wait_for(state="visible")
        assert page.evaluate("document.activeElement.id") == "sound-dialog-title"
        page.locator("#sound-page-shapes").click()
        assert page.locator("#sound-phones").is_hidden()
        page.locator("#sound-weight-CV").fill("5")
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        page.wait_for_function("document.activeElement.id === 'open-sound-design'")
        trigger.click()
        page.locator("#sound-enabled-N").uncheck()
        page.locator("#sound-check").click()
        page.locator('#sound-design-status[data-kind="error"]').wait_for(state="visible")
        assert "当前语法需要 /n/" in page.locator("#sound-design-status").inner_text()
        assert calls[-1][1]["error"]["code"] == "invalid_sound_design"
        page.locator("#sound-enabled-N").check()
        page.locator("#sound-page-shapes").click()
        assert page.locator("#sound-weight-CV").input_value() == "2"
        page.locator("#sound-weight-CV").fill("17")
        page.locator("#sound-check").click()
        assert "整数权重" in page.locator("#sound-design-status").inner_text()
        page.locator("#sound-weight-CV").fill("5")
        page.locator("#sound-check").click()
        page.locator("#sound-distribution").wait_for(state="visible")
        assert page.locator("#sound-counts tr").count() == 16
        assert page.locator("#sound-preset").input_value() == "varied.v1"
        page.screenshot(path=str(ARTIFACTS / "sound-dialog.png"))
        page.locator("#sound-apply").click()
        dialog.wait_for(state="hidden")
        assert page.locator("#sound-preset").input_value() == "custom"
        page.locator("#sound-preset").select_option("varied.v1")
        page.locator("#generate-preview").click()
        view("sentence")
        check_full_width('section[aria-labelledby="compose-title"]')
        assert page.locator('#wizard-progress [aria-current="step"]').inner_text() == "写一句话"
        report = next(reply["data"] for command, reply in reversed(calls) if command == "preview_language")
        assert report["soundDesign"]["rootShapeCounts"]["CVC"] > 0
        assert report["soundDesign"]["rootShapeCounts"]["CVCCV"] > 0
        page.screenshot(path=str(ARTIFACTS / "sentence.png"))
        page.locator("#wizard-back").click()
        view("sounds")
        page.locator("#preview-seed").fill("84")
        page.wait_for_function("!document.querySelector('#sound-preset').disabled")
        page.locator("#sound-preset").select_option("elven.v2")
        page.locator("#generate-preview").click()
        view("sentence")
        assert page.locator("#preview-seed").is_hidden()
        page.locator("#wizard-back").click()
        view("sounds")
        assert page.locator("#preview-seed").input_value() == "84"
        assert page.locator("#sound-preset").input_value() == "elven.v2"
        page.locator("#generate-preview").click()
        view("sentence")
        page.locator("#preview-speech-act").select_option("Question")
        page.locator("#preview-negative").check()
        page.locator("#wizard-generate").click()
        view("result")
        check_full_width('section[aria-labelledby="compose-title"]')
        assert page.locator("#review-seed").inner_text() == "84"
        question = page.locator("#preview-surface").inner_text()
        assert question.endswith(" ma")
        assert page.locator("#preview-form").is_hidden()
        assert page.locator(".export-panel").is_hidden()
        assert page.locator("#preview-lexicon").is_hidden()
        page.screenshot(path=str(ARTIFACTS / "result.png"))
        select_page("lexicon")
        assert page.locator("#preview-lexicon tr").count() == 20
        assert page.locator("#preview-lexicon").is_visible()
        assert page.locator("#preview-surface").is_hidden()
        select_page("export")
        with page.expect_download() as download:
            page.locator("#export-preview").click()
        output = ARTIFACTS / "question-manual.md"
        download.value.save_as(output)
        report = next(reply["data"] for command, reply in reversed(calls) if command == "preview_language")
        assert output.read_bytes() == report["manualMarkdown"].encode()
        select_page("analysis")
        assert page.locator(".export-panel").is_hidden()
        page.locator("#preview-analyze").fill(question)
        page.locator("#analyze-preview").click()
        page.locator("#analysis-result").wait_for(state="visible")
        assert "询问是否成立" in page.locator("#analysis-result").inner_text()
        select_page("history")
        assert page.locator("#analysis-result").is_hidden()
        page.locator("#history-step-1").select_option("IntervocalicVoicing")
        page.locator("#workspace-refresh-history").click()
        page.locator("#history-result").wait_for(state="visible")
        page.locator("#wizard-save").click()
        view("save")
        assert page.locator("#finite-create").is_visible()
        assert page.locator("#finite-open").is_hidden()
        assert page.locator("#finite-recover").is_hidden()
        page.screenshot(path=str(ARTIFACTS / "save.png"))
        page.locator("#wizard-back").click()
        view("result")
        assert page.locator("#preview-surface").inner_text().endswith(" ma")
        page.locator("#wizard-save").click()
        view("save")
        project = Path(temp) / "Harbor"
        page.locator("#finite-root").fill(str(project))
        page.locator("#finite-root").press("Enter")
        view("workspace")
        assert (project / "project.json").is_file()
        assert page.locator("#finite-location").inner_text() == str(project)
        assert page.locator("#finite-root").is_hidden()
        assert page.locator("#preview-settings").is_hidden()
        assert page.locator("#finite-change").is_hidden()
        select_page("language")
        assert page.locator("#finite-root").is_hidden()
        assert page.locator("#preview-form").is_visible()
        assert page.locator("#preview-speech-act").is_disabled()
        select_page("history")
        assert page.locator("#finite-change").is_visible()
        assert page.locator("#finite-root").is_hidden()
        assert page.locator("#finite-save-meaning").is_hidden()
        page.screenshot(path=str(ARTIFACTS / "archive-history.png"))
        page.locator("#finite-reason").fill("验证演化页的真实保存")
        page.locator("#finite-append").click()
        page.locator("#finite-impact").wait_for(state="visible")
        page.locator("#finite-confirm-change").click()
        page.wait_for_function("document.querySelector('#finite-revision').textContent.startsWith('2 次')")
        assert page.locator('.workbench-nav button[data-page="history"]').get_attribute("aria-current") == "page"
        select_page("samples")
        assert page.locator("#finite-save-meaning").is_visible()
        assert page.locator("#finite-change").is_hidden()
        select_page("projects")
        page.locator("#finite-reference").click()
        page.locator("#reference-panel").wait_for(state="visible")
        assert page.locator("#finite-root").is_hidden()
        select_page("history")
        assert page.locator("#reference-panel").is_hidden()
        select_page("reference")
        assert page.locator("#reference-panel").is_visible()
        page.locator("#wizard-home").click()
        page.reload()
        view("home")
        page.locator("#recent-projects button").filter(has_text="Harbor").click()
        view("workspace")
        page.locator("#wizard-home").click()
        page.get_by_role("button", name="开始创作").click()
        view("sounds")
        page.locator("#preview-seed").fill("22")
        page.locator("#generate-preview").click()
        view("sentence")
        page.locator("#wizard-generate").click()
        view("result")
        page.locator("#wizard-restart").click()
        view("sounds")
        assert page.locator("#preview-seed").input_value() == "42"
        assert page.locator("#sound-preset").input_value() == "varied.v1"
        page.set_viewport_size({"width": 390, "height": 844})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.screenshot(path=str(ARTIFACTS / "mobile-design.png"))
        trigger.click()
        dialog.wait_for(state="visible")
        assert dialog.evaluate("element => element.scrollWidth <= element.clientWidth")
        page.screenshot(path=str(ARTIFACTS / "mobile-sound-dialog.png"))
        page.locator("#sound-cancel").click()
        dialog.wait_for(state="hidden")
        assert not errors, errors
        browser.close()
    print(f"Creation wizard passed with {len(calls)} actual Rust calls. Screenshots: {ARTIFACTS}")


if __name__ == "__main__":
    main()
