"""Exercise shipped lexical author pages in Chromium over actual Rust stdio.

Build finite_project, preview_report and creation_options examples first.
This verifies HTML/JS tasks, not Tauri native IPC or human usability.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    from playwright.sync_api import sync_playwright

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome")
    args = parser.parse_args()
    parent = ROOT / "target/lexical-browser"
    parent.mkdir(parents=True, exist_ok=True)
    artifacts = Path(tempfile.mkdtemp(prefix="run-", dir=parent))
    calls: list[dict] = []
    errors: list[str] = []
    drop_next = False
    print(f"artifacts: {artifacts}", flush=True)

    def rpc(_source: object, command: str, raw: str) -> dict:
        nonlocal drop_next
        example = {"finite_project": "finite_project", "preview_language": "preview_report",
                   "language_creation_options": "creation_options"}[command]
        result = subprocess.run([str(ROOT / "target/debug/examples" / example)], input=raw,
                                text=True, capture_output=True, check=False, timeout=90)
        value = json.loads(result.stdout) if result.returncode == 0 else {"error": json.loads(result.stderr)}
        request = json.loads(raw)
        calls.append({"command": command, "raw": raw, "request": request, "response": value})
        if drop_next and command == "finite_project" and request["action"]["kind"] == "submit" and "error" not in value:
            drop_next = False
            return {"error": {"code": "commit_outcome_unknown", "message": "actual commit completed; transport reply lost"}}
        return value

    def latest(action: str | None = None) -> dict:
        return next(c for c in reversed(calls) if c["command"] == "finite_project"
                    and (action is None or c["request"]["action"]["kind"] == action))

    def files(path: Path) -> dict:
        return {str(p.relative_to(path)): hashlib.sha256(p.read_bytes()).hexdigest()
                for p in path.rglob("*") if p.is_file()}

    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=args.chrome)
        context = browser.new_context(viewport={"width": 1360, "height": 1000}, accept_downloads=True)
        context.set_offline(True)
        page = context.new_page()
        page.set_default_timeout(20000)
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.expose_binding("rustCall", rpc)
        page.add_init_script("""window.__holdKind=null; window.__held=null;
          window.__TAURI__={core:{async invoke(command,args){
            const request=JSON.parse(args.requestJson);
            const result=await window.rustCall(command,args.requestJson);
            if(result.error)throw result.error;
            if(command==='finite_project'&&request.action.kind===window.__holdKind){
              window.__holdKind=null;
              return await new Promise(resolve=>window.__held=()=>{window.__held=null;resolve(result)});
            }
            return result;
          }}};""")

        def saved(lexical: bool = True) -> None:
            page.wait_for_function("window.telystaProject?.canWrite() && document.querySelector('#finite-status').dataset.kind==='success'")
            if lexical:
                assert page.evaluate("window.telystaProject.isLexical()")
                page.locator("#lexical-panel").wait_for(state="visible")

        def quiet() -> None:
            page.wait_for_function("!document.querySelector('#lexical-reload').disabled")

        def choose(selector: str, text: str) -> None:
            value = page.locator(selector).evaluate("(e,text)=>Array.from(e.options).find(o=>o.textContent.startsWith(text))?.value", text)
            assert value is not None, (selector, text)
            page.locator(selector).select_option(value)

        def preview(button: str) -> dict:
            page.locator(button).click()
            page.locator("#lexical-candidate").wait_for(state="visible")
            page.wait_for_function("!document.querySelector('#lexical-confirm-change').disabled")
            return latest("previewChange")["request"]["action"]["request"]

        def confirm(request: dict) -> None:
            page.locator("#lexical-confirm-change").click()
            saved()
            assert latest("submit")["request"]["action"]["request"] == request

        try:
            for index, (profile, configured) in enumerate((
                ("telysta-preview-agglutinative.v1", False), ("telysta-isolating-svo.v1", False),
                ("telysta-preview-agglutinative.v1", True), ("telysta-isolating-svo.v1", True),
            )):
                project = artifacts / f"project-{index}"
                page.goto((ROOT / "apps/desktop/web/index.html").as_uri())
                if page.locator('main[data-view="home"]').count():
                    page.get_by_role("button", name="完整工作台").click()
                page.wait_for_function("!document.querySelector('#sound-preset').disabled")
                page.locator("#preview-profile").select_option(profile)
                if configured:
                    page.locator("#sound-design-panel").evaluate("e=>e.open=true")
                    page.locator("#sound-preset").select_option("elven.v1" if index == 2 else "northern.v1")
                page.locator("#finite-root").fill(str(project))
                page.locator("#finite-create").click()
                saved(False)
                root_head = latest("submit")["response"]["data"]["historyHead"]
                before = files(project)
                enable = preview("#lexical-enable")
                assert files(project) == before
                assert enable["commandSchema"] == "telysta-finite-command.v5"
                confirm(enable)
                assert page.locator("#preview-settings").is_hidden()
                assert page.locator("#workbench").is_hidden()
                assert page.locator("#lexical-senses tr").count() == 16

                page.locator("#lexical-phones").fill("a p a")
                page.locator("#lexical-label").fill("旅人")
                page.locator("#lexical-definition").fill("经常在各地行走的人")
                page.locator("#lexical-animate").check()
                page.locator("#lexical-reason").fill("为旅行场景增加参与者")
                coin = preview("#lexical-preview-word")
                drop_next = True
                page.locator("#lexical-confirm-change").click()
                page.wait_for_function("document.querySelector('#finite-status').dataset.kind==='error' && !document.querySelector('#finite-retry').disabled")
                lost_raw = latest("submit")["raw"]
                assert latest("submit")["request"]["action"]["request"] == coin
                assert page.locator("#finite-pending").is_visible()
                page.reload()
                page.locator("#finite-retry").click()
                saved()
                assert latest("submit")["raw"] == lost_raw
                assert latest("submit")["response"]["data"]["replayed"]
                assert page.locator("#lexical-senses tr").count() == 17
                choose("#lexical-subject-sense", "旅人")
                choose("#lexical-predicate", "sleep")
                page.locator("#lexical-generate").click()
                page.locator("#lexical-result").wait_for(state="visible")
                quiet()
                generated = latest("evaluate")["response"]["data"]["lexical"]["query"]
                assert generated["evaluation"]["kind"] == "accepted"
                assert generated["reading"]["kind"] == "unique"
                page.locator("#lexical-subject-number").select_option("Plural")
                page.locator("#lexical-tense").select_option("Past")
                page.locator("#lexical-negative").check()
                page.locator("#lexical-generate").click()
                page.locator("#lexical-result").wait_for(state="visible")
                quiet()
                assert latest("evaluate")["response"]["data"]["lexical"]["query"]["evaluation"]["kind"] == "accepted"
                page.locator("#finite-save-meaning").click()
                saved()
                page.locator("#lexical-analysis-text").fill("weiser")
                before = files(project)
                page.locator("#lexical-analyze").click()
                page.locator("#lexical-analysis-result").wait_for(state="visible")
                quiet()
                assert latest("evaluate")["response"]["data"]["lexical"]["query"]["input"]["text"] == "weiser"
                assert files(project) == before
                page.locator("#finite-save-text").click()
                saved()
                source = next(s for s in latest("submit")["response"]["data"]["lexical"]["samples"] if s["source"]["input"].get("text") == "weiser")
                page.locator("#lexical-canon-source").select_option(source["source"]["id"])
                page.locator("#lexical-canon-binding").select_option("reference")
                choose("#lexical-canon-reference", "旅人")
                page.locator("#lexical-canon-reason").fill("这个未决拼写指向旅人义项")
                page.locator("#lexical-canon-confirm").click()
                saved()
                canon = latest("submit")["response"]["data"]["lexical"]["canon"]["active"][0]
                assert canon["currentSource"]["sentence"] is None
                assert canon["intent"]["kind"] == "sense"
                assert canon["intent"]["value"]["kind"] == "available"

                page.locator("#lexical-operation").select_option("sense")
                choose("#lexical-owner", "旅人")
                page.locator("#lexical-label").fill("使者")
                page.locator("#lexical-definition").fill("往来传递消息的人")
                page.locator("#lexical-animate").check()
                page.locator("#lexical-reason").fill("增加同一词项的独立义项")
                alias = preview("#lexical-preview-word")
                confirm(alias)
                page.locator("#lexical-generate").click()
                page.locator("#lexical-result").wait_for(state="visible")
                quiet()
                ambiguous = latest("evaluate")["response"]["data"]["lexical"]["query"]
                assert ambiguous["evaluation"]["kind"] == "accepted"
                assert ambiguous["reading"]["kind"] == "gap"

                # Same label/owner/forms must remain semantically selectable.
                catalogue = latest("submit")["response"]["data"]["lexical"]["catalog"]
                owner = next(s["owner"] for s in catalogue["senses"] if s["label"] == "旅人")
                page.locator("#lexical-owner").select_option(json.dumps(owner, ensure_ascii=False, separators=(",", ":")))
                page.locator("#lexical-label").fill("旅人")
                page.locator("#lexical-definition").fill("同名旅人词项的另一独立义项")
                page.locator("#lexical-reason").fill("同名义项仍须依据定义辨选")
                confirm(preview("#lexical-preview-word"))
                catalogue = latest("submit")["response"]["data"]["lexical"]["catalog"]
                same_label = [s for s in catalogue["senses"] if s["label"] == "旅人"]
                assert len(same_label) == 2
                labels = page.locator("#lexical-subject-sense").evaluate("e=>Array.from(e.options).filter(o=>o.textContent.startsWith('旅人')).map(o=>o.textContent)")
                assert len(set(labels)) == 2
                for entry in same_label:
                    encoded = json.dumps(entry["reference"], ensure_ascii=False, separators=(",", ":"))
                    page.locator("#lexical-subject-sense").select_option(encoded)
                    assert entry["definition"] in page.locator("#lexical-subject-sense-detail").inner_text()
                    page.locator("#lexical-generate").click()
                    page.locator("#lexical-result").wait_for(state="visible")
                    quiet()
                    selected = latest("evaluate")["response"]["data"]["lexical"]["query"]
                    assert selected["input"]["meaning"]["subject"]["nominal"]["sense"] == entry["reference"]
                    page.locator("#lexical-canon-source").select_option(source["source"]["id"])
                    page.locator("#lexical-canon-binding").select_option("reference")
                    reference = {"type": "sense", "reference": entry["reference"]}
                    page.locator("#lexical-canon-reference").select_option(json.dumps(reference, ensure_ascii=False, separators=(",", ":")))
                    assert entry["definition"] in page.locator("#lexical-canon-reference-detail").inner_text()
                    assert entry["definition"] in page.locator("#lexical-canon-intent-summary").inner_text()

                page.locator("#lexical-operation").select_option("coin")
                page.locator("#lexical-formation").select_option("madeOf")
                choose("#lexical-head", "house")
                choose("#lexical-material", "stone")
                before = files(project)
                page.locator("#lexical-try-formation").click()
                page.locator("#lexical-formation-result").wait_for(state="visible")
                quiet()
                assert files(project) == before
                page.locator("#lexical-label").fill("石屋")
                page.locator("#lexical-definition").fill("以石为材料的房屋")
                page.locator("#lexical-reason").fill("把试过的材料复合登记为词条")
                confirm(preview("#lexical-preview-word"))
                page.locator("#lexical-formation").select_option("subjectParticipantOf")
                choose("#lexical-derived-predicate", "carry")
                page.locator("#lexical-label").fill("搬运者")
                page.locator("#lexical-definition").fill("经常参与搬运动作的主体")
                page.locator("#lexical-reason").fill("登记参与者名词化")
                confirm(preview("#lexical-preview-word"))
                page.locator("#lexical-subject-kind").select_option("subjectParticipantOf")
                choose("#lexical-subject-predicate", "carry")
                choose("#lexical-predicate", "carry")
                page.locator("#lexical-object-kind").select_option("madeOf")
                choose("#lexical-object-sense", "house")
                choose("#lexical-object-material", "stone")
                page.locator("#lexical-object-number").select_option("Plural")
                page.locator("#lexical-generate").click()
                page.locator("#lexical-result").wait_for(state="visible")
                quiet()
                productive = latest("evaluate")["response"]["data"]["lexical"]["query"]
                assert productive["evaluation"]["kind"] == "accepted"
                assert productive["input"]["meaning"]["subject"]["nominal"]["kind"] == "subjectParticipantOf"
                assert productive["input"]["meaning"]["object"]["nominal"]["kind"] == "madeOf"

                page.locator("#finite-reason").fill("元音间清塞音浊化")
                confirm(preview("#finite-append"))
                page.locator("#finite-spelling").select_option("Conservative")
                page.locator("#finite-reason").fill("保留形成时拼写")
                confirm(preview("#finite-set-spelling"))
                saved_data = latest("submit")["response"]["data"]
                traveller = next(s for s in saved_data["lexical"]["catalog"]["senses"] if s["label"] == "旅人")
                assert traveller["singular"]["surface"] == "apa" and traveller["singular"]["phonemic"] == "aba"
                page.locator("#finite-fork-source").select_option(root_head)
                page.locator("#finite-branch-name").fill("未启用词汇的祖语支")
                page.locator("#finite-reason").fill("检验旧支保留原状态")
                page.locator("#finite-fork").click()
                saved()
                old_branch = page.locator("#finite-branch").input_value()
                assert old_branch != "main" and page.locator("#lexical-start").is_visible()
                old_data = latest("submit")["response"]["data"]
                assert old_data["writeContext"]["commandSchema"] == "telysta-finite-command.v5"
                assert not old_data["writeContext"]["lexicalEnabled"]
                assert old_data["lexical"]["canon"]["active"][0]["intent"]["value"]["kind"] == "gap"
                page.locator("#lexical-canon-active input").fill("在缺席支撤销全局确认，保留来源")
                page.locator("#lexical-canon-active button").click()
                saved()
                page.locator("#finite-branch").select_option("main")
                page.locator("#finite-reason").fill("回到扩充词汇的主支")
                page.locator("#finite-switch-branch").click()
                saved()
                page.locator("#lexical-subject-kind").select_option("sense")
                choose("#lexical-subject-sense", "旅人")
                page.locator("#lexical-compare-branch").select_option(old_branch)
                page.locator("#lexical-compare").click()
                page.locator("#lexical-comparison-result").wait_for(state="visible")
                quiet()
                comparison = latest("compareBranches")["response"]["data"]["lexical"]["comparison"]
                assert comparison["current"]["sentence"]["evaluation"]["kind"] == "accepted"
                assert comparison["other"]["sentence"]["evaluation"]["kind"] == "gap"
                with page.expect_download() as download:
                    page.locator("#lexical-export").click()
                path = artifacts / f"manual-{index}.md"
                download.value.save_as(path)
                assert "旅人" in path.read_text() and "使者" in path.read_text()

                before = files(project)
                page.locator("#lexical-formation").select_option("root")
                page.locator("#lexical-phones").fill("a p a")
                page.locator("#lexical-label").fill("未保存的草稿")
                page.locator("#lexical-definition").fill("只用于检查输入变化")
                page.locator("#lexical-reason").fill("检查纯草稿")
                page.evaluate("window.__holdKind='prepareNoun'")
                page.locator("#lexical-preview-word").click()
                page.wait_for_function("window.__held!==null")
                page.locator("#lexical-label").evaluate("e=>e.value='直接改值但未发input事件'")
                page.evaluate("window.__held()")
                quiet()
                assert page.locator("#lexical-candidate").is_hidden()
                assert latest()["request"]["action"]["kind"] == "prepareNoun"
                page.locator("#lexical-label").fill("重新准备的草稿")
                preview("#lexical-preview-word")
                count_before_confirm = len(calls)
                page.locator("#lexical-reason").evaluate("e=>e.value='直接改值的原因'")
                page.locator("#lexical-confirm-change").click()
                assert page.locator("#lexical-candidate").is_hidden()
                assert len(calls) == count_before_confirm
                assert files(project) == before
                page.evaluate("window.__holdKind='evaluate'")
                page.locator("#lexical-generate").click()
                page.wait_for_function("window.__held!==null")
                page.locator("#lexical-negative").set_checked(not page.locator("#lexical-negative").is_checked())
                page.evaluate("window.__held()")
                quiet()
                assert page.locator("#lexical-result").is_hidden()
                assert page.locator("#lexical-export").is_disabled()
                assert files(project) == before
                page.evaluate("window.__holdKind='evaluate'")
                page.locator("#lexical-generate").click()
                page.wait_for_function("window.__held!==null")
                page.locator("#finite-close").click()
                page.locator("#finite-open").click()
                saved()
                page.evaluate("window.__held()")
                quiet()
                assert page.locator("#lexical-result").is_hidden()
                assert files(project) == before
                assert not latest("open")["response"]["data"]["lexical"]["canon"]["active"]
                page.screenshot(path=str(artifacts / f"desktop-{index}.png"), full_page=True)
                page.set_viewport_size({"width": 390, "height": 844})
                assert page.evaluate("document.documentElement.scrollWidth<=window.innerWidth")
                page.screenshot(path=str(artifacts / f"mobile-{index}.png"), full_page=True)
                page.set_viewport_size({"width": 1360, "height": 1000})
                assert not errors, errors
                print(f"completed profile={profile} configured={configured}", flush=True)
        finally:
            (artifacts / "calls.json").write_text(json.dumps(calls, ensure_ascii=False, indent=2) + "\n")
            (artifacts / "errors.json").write_text(json.dumps(errors, ensure_ascii=False) + "\n")
            page.screenshot(path=str(artifacts / "last-page.png"), full_page=True)
            browser.close()
    print(json.dumps({"artifacts": str(artifacts), "calls": len(calls), "pageErrors": errors}))


if __name__ == "__main__":
    main()
