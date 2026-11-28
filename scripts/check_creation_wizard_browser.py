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
        reply = json.loads(result.stdout if result.returncode == 0 else result.stderr)
        calls.append((command, reply))
        return reply

    with sync_playwright() as pw, TemporaryDirectory(dir=ARTIFACTS) as temp:
        browser = pw.chromium.launch(executable_path=args.chrome)
        page = browser.new_page(viewport={"width": 1100, "height": 780}, accept_downloads=True)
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

        view("home")
        assert page.locator("#preview-settings").is_hidden()
        page.screenshot(path=str(ARTIFACTS / "home.png"))
        page.get_by_role("button", name="开始创作").click()
        view("sounds")
        page.locator("#preview-seed").fill("84")
        page.wait_for_function("!document.querySelector('#sound-preset').disabled")
        page.locator("#sound-preset").select_option("elven.v2")
        page.screenshot(path=str(ARTIFACTS / "design.png"))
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
        question = page.locator("#preview-surface").inner_text()
        assert question.endswith(" ma")
        assert page.locator("#preview-form").is_hidden()
        with page.expect_download() as download:
            page.locator("#export-preview").click()
        output = ARTIFACTS / "question-manual.md"
        download.value.save_as(output)
        report = next(reply["data"] for command, reply in reversed(calls) if command == "preview_language")
        assert output.read_bytes() == report["manualMarkdown"].encode()
        page.evaluate("window.scrollTo(0, 0)")
        page.screenshot(path=str(ARTIFACTS / "result.png"))
        page.locator("#wizard-analyze").click()
        page.locator("#preview-analyze").fill(question)
        page.locator("#analyze-preview").click()
        page.locator("#analysis-result").wait_for(state="visible")
        assert "询问是否成立" in page.locator("#analysis-result").inner_text()
        page.locator("#wizard-save").click()
        view("projects")
        project = Path(temp) / "Harbor"
        page.locator("#finite-root").fill(str(project))
        page.locator("#finite-create").click()
        view("workspace")
        assert (project / "project.json").is_file()
        assert page.locator("#preview-speech-act").is_disabled()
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
        assert page.locator("#sound-preset").input_value() == "legacy"
        page.set_viewport_size({"width": 390, "height": 844})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.screenshot(path=str(ARTIFACTS / "mobile-design.png"))
        assert not errors, errors
        browser.close()
    print(f"Creation wizard passed with {len(calls)} actual Rust calls. Screenshots: {ARTIFACTS}")


if __name__ == "__main__":
    main()
