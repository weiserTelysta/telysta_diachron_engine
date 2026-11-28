"""Exercise complete reference author workflows in Chromium over real Rust.

No generation, analysis, identity or source-hash implementation lives here.
This bridge verifies browser behavior, not native Tauri IPC or downloads.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    from playwright.sync_api import sync_playwright

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome")
    parser.add_argument("--cases", type=int, choices=[1, 4, 6], default=6)
    args = parser.parse_args()
    parent = ROOT / "target/reference-browser"
    parent.mkdir(parents=True, exist_ok=True)
    artifacts = Path(tempfile.mkdtemp(prefix="run-", dir=parent))
    calls: list[dict] = []
    errors: list[str] = []
    drop_next = False
    inputs = sorted((ROOT / "apps/desktop/web").glob("*.js")) + [ROOT / "apps/desktop/web/index.html", ROOT / "apps/desktop/web/styles.css", Path(__file__).resolve()]
    before_inputs = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
    binaries = ["finite_project", "preview_report", "creation_options"]
    before_binaries = {name: hashlib.sha256((ROOT / "target/debug/examples" / name).read_bytes()).hexdigest() for name in binaries}
    print(f"artifacts: {artifacts}", flush=True)

    def rpc(_source: object, command: str, raw: str) -> dict:
        nonlocal drop_next
        example = {"finite_project": "finite_project", "preview_language": "preview_report",
                   "language_creation_options": "creation_options"}[command]
        result = subprocess.run([str(ROOT / "target/debug/examples" / example)], input=raw,
                                text=True, capture_output=True, timeout=90, check=False)
        value = json.loads(result.stdout) if result.returncode == 0 else {"error": json.loads(result.stderr)}
        request = json.loads(raw)
        calls.append({"command": command, "raw": raw, "request": request, "response": value})
        if drop_next and command == "finite_project" and request["action"]["kind"] == "submit" and "error" not in value:
            drop_next = False
            return {"error": {"code": "commit_outcome_unknown", "message": "real commit completed; response lost"}}
        return value

    def latest(kind: str) -> dict:
        return next(c for c in reversed(calls) if c["command"] == "finite_project" and c["request"]["action"]["kind"] == kind)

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
        page.add_init_script("""window.__holdKind=null;window.__held=null;
          window.__TAURI__={core:{async invoke(command,args){
            const request=JSON.parse(args.requestJson),result=await window.rustCall(command,args.requestJson);
            if(result.error)throw result.error;
            if(command==='finite_project'&&request.action.kind===window.__holdKind){window.__holdKind=null;
              return await new Promise(resolve=>window.__held=()=>{window.__held=null;resolve(result)});}
            return result;
          }}};""")

        def quiet() -> None:
            page.wait_for_function("!document.querySelector('#ref-reload').disabled")

        def saved(reference: bool = True) -> None:
            page.wait_for_function("window.telystaProject?.canWrite() && document.querySelector('#finite-status').dataset.kind==='success'")
            if reference:
                assert page.evaluate("window.telystaProject.isReference()")
                page.locator("#reference-panel").wait_for(state="visible")

        def choose(selector: str, text: str) -> None:
            reveal(selector)
            value = page.locator(selector).evaluate("(e,text)=>Array.from(e.options).find(o=>o.textContent.startsWith(text))?.value", text)
            assert value is not None, (selector, text)
            page.locator(selector).select_option(value)

        def select(selector: str, value: object) -> None:
            reveal(selector)
            page.locator(selector).select_option(json.dumps(value, ensure_ascii=False, separators=(",", ":")))

        def reveal(selector: str) -> None:
            page.locator(selector).evaluate("e=>{for(let p=e.parentElement;p;p=p.parentElement)if(p.tagName==='DETAILS')p.open=true}")

        def preview(button: str, project: Path) -> dict:
            before = files(project)
            reveal(button)
            page.locator(button).click()
            try:
                page.wait_for_function("!document.querySelector('#ref-confirm').disabled")
            except Exception:
                print("preview status:", page.locator("#reference-status").inner_text(), flush=True)
                raise
            assert files(project) == before, "candidate or preparation wrote saved files"
            return latest("previewChange")["request"]["action"]["request"]

        def confirm(request: dict) -> dict:
            page.locator("#ref-confirm").click()
            saved()
            actual = latest("submit")
            assert actual["request"]["action"]["request"] == request
            return actual["response"]["data"]

        try:
            cases = [(p, s, None) for p in ["telysta-preview-agglutinative.v1", "telysta-isolating-svo.v1"]
                     for s in ["Phonemic", "Conservative"]]
            cases += [("telysta-preview-agglutinative.v1", "Phonemic", "elven.v1"),
                      ("telysta-isolating-svo.v1", "Conservative", "northern.v1")]
            for index, (profile, spelling, preset) in enumerate(cases[:args.cases]):
                project = artifacts / f"project-{index}"
                page.goto((ROOT / "apps/desktop/web/index.html").as_uri())
                if page.locator('main[data-view="home"]').count():
                    page.get_by_role("button", name="完整工作台").click()
                page.wait_for_function("!document.querySelector('#sound-preset').disabled")
                page.locator("#preview-profile").select_option(profile)
                page.locator("#preview-seed").fill("84")
                if preset:
                    page.locator("#sound-design-panel").evaluate("e=>e.open=true")
                    page.locator("#sound-preset").select_option(preset)
                page.locator("#finite-root").fill(str(project))
                page.locator("#finite-create").click()
                saved(False)
                before = files(project)
                page.locator("#finite-reference").click()
                saved()
                assert files(project) == before
                page.locator("#ref-reason").fill("为双人场景构建语言与世界资料")
                actors = {}
                for key in ["a", "b"]:
                    select("#ref-referent", None)
                    page.locator("#ref-referent-label").fill("同行者")
                    page.locator("#ref-referent-definition").fill(f"独立个体{key}")
                    data = confirm(preview("#ref-referent-preview", project))
                    actors[key] = next(r["referent"] for r in data["reference"]["referents"] if r["definition"] == f"独立个体{key}")
                assert actors["a"] != actors["b"]
                assert len(set(page.locator("#ref-speaker option").all_text_contents())) == 3
                lexical_head = confirm(preview("#ref-enable-lexical", project))["historyHead"]
                page.locator("#ref-use-roles").check()
                for role, sounds in [("speaker", "a l a"), ("addressee", "u l u")]:
                    page.locator(f"#ref-{role}-phones").fill(sounds)
                    page.locator(f"#ref-{role}-animate").check()
                confirm(preview("#ref-enable", project))
                names = {}
                for key, sounds in [("a", "a p a"), ("b", "u t u")]:
                    select("#ref-word-kind", "name")
                    page.locator("#ref-word-phones").fill(sounds)
                    page.locator("#ref-word-label").fill("名字词")
                    page.locator("#ref-word-definition").fill(f"名字{key} <script> quoted ```")
                    page.locator("#ref-word-animate").check()
                    data = confirm(preview("#ref-word-preview", project))
                    names[key] = next(n["record"]["request"]["id"] for n in data["reference"]["catalog"]["names"]
                                      if n["record"]["request"]["definition"].startswith(f"名字{key}"))
                assert names["a"] != names["b"]
                select("#ref-word-kind", "noun")
                page.locator("#ref-word-phones").fill("a m a")
                page.locator("#ref-word-label").fill("旅人")
                page.locator("#ref-word-definition").fill("第一独立义项")
                preview("#ref-word-preview", project)
                submitted = sum(c["request"]["action"]["kind"] == "submit" for c in calls if c["command"] == "finite_project")
                page.locator("#ref-word-definition").fill("第一独立义项（已编辑）")
                assert page.locator("#ref-confirm").is_disabled()
                assert submitted == sum(c["request"]["action"]["kind"] == "submit" for c in calls if c["command"] == "finite_project")
                data = confirm(preview("#ref-word-preview", project))
                first_sense = next(s for s in data["reference"]["catalog"]["lexicalComponent"]["senses"] if s["label"] == "旅人")
                select("#ref-word-kind", "sense")
                select("#ref-word-owner", first_sense["owner"])
                page.locator("#ref-word-definition").fill("同名同词形的第二独立义项")
                data = confirm(preview("#ref-word-preview", project))
                senses = [s for s in data["reference"]["catalog"]["lexicalComponent"]["senses"] if s["label"] == "旅人"]
                assert len(senses) == 2
                for sense in senses:
                    select("#ref-subject-sense", sense["reference"])
                    page.locator("#ref-generate").click()
                    page.locator("#ref-result > article").wait_for()
                    quiet()
                    view = latest("evaluate")["response"]["data"]["reference"]["query"]
                    assert view["input"]["meaning"]["subject"]["phrase"]["nominal"]["sense"] == sense["reference"]
                    assert view["evaluation"]["kind"] == "accepted" and view["reading"]["kind"] == "gap"
                for key in ["a", "b"]:
                    select("#ref-binding-name", names[key])
                    select("#ref-binding-referent", actors[key])
                    page.locator("#ref-add-binding").click()
                    quiet()
                select("#ref-speaker", actors["a"])
                select("#ref-addressee", actors["b"])
                select("#ref-subject-mention", "speaker")
                choose("#ref-predicate", "see")
                select("#ref-object-mention", "named")
                select("#ref-object-name", names["b"])
                select("#ref-object-referent", actors["b"])
                select("#ref-tense", "Past")
                page.locator("#ref-negative").check()
                page.locator("#ref-generate").click()
                page.locator("#ref-result article").wait_for()
                quiet()
                query = latest("evaluate")["response"]["data"]["reference"]["query"]
                assert query["reading"]["kind"] == "reference"
                assert query["sentence"]["plan"]["utterance"]["subjectReferent"] == actors["a"]
                page.locator("#ref-text").fill(query["sentence"]["surface"])
                page.evaluate("window.__holdKind='evaluate'")
                page.locator("#ref-analyze").click()
                page.wait_for_function("typeof window.__held==='function'")
                page.locator("#ref-text").fill(query["sentence"]["surface"] + " ")
                page.evaluate("window.__held()")
                quiet()
                assert page.locator("#ref-result").inner_text() == ""
                assert page.locator("#ref-export").is_disabled()
                page.locator("#ref-text").fill(query["sentence"]["surface"])
                reveal("#ref-add-text")
                page.locator("#ref-add-text").click()
                quiet()
                select("#ref-speaker", actors["b"])
                select("#ref-addressee", actors["a"])
                page.locator("#ref-scene-label").fill("两人会面")
                page.locator("#ref-scene-note").fill("逐行保存独立语境")
                data = confirm(preview("#ref-scene-preview", project))
                scene = data["reference"]["scenes"][0]
                original_scene = scene.copy()
                source_id = scene["lines"][0]["sourceId"]
                source = next(r for r in data["reference"]["sources"] if r["source"]["id"] == source_id)
                assert source["source"]["input"]["context"]["speaker"] == actors["a"]
                select("#ref-source", source_id)
                select("#ref-binding", "current")
                data = confirm(preview("#ref-canon-preview", project))
                canon = data["reference"]["canon"]["active"][0]
                assert canon["confirmation"]["binding"]["context"]["speaker"] == actors["b"]
                assert canon["currentSource"]["sentence"]["plan"]["utterance"]["subjectReferent"] == actors["a"]
                select("#ref-referent", actors["a"])
                page.locator("#ref-referent-label").fill("新版个体甲")
                page.locator("#ref-referent-definition").fill("资料更新，不替换旧语境")
                head = data["historyHead"]
                data = confirm(preview("#ref-referent-preview", project))
                assert data["historyHead"] == head
                page.locator("#ref-lines button", has_text="用当前原文及语境替换").click()
                data = confirm(preview("#ref-scene-preview", project))
                scene = data["reference"]["scenes"][0]
                assert scene["lines"][0]["id"] == original_scene["lines"][0]["id"]
                assert scene["lines"][0]["sourceId"] != source_id
                assert any(r["source"]["id"] == source_id and r["retainedByScene"] for r in data["reference"]["sources"])
                page.locator("#ref-add-meaning").click()
                quiet()
                page.locator("#ref-lines > article").first.locator("button", has_text="移除当前行").click()
                data = confirm(preview("#ref-scene-preview", project))
                assert len(data["reference"]["scenes"][0]["lines"]) == 1
                assert any(r["source"]["id"] == source_id and r["retainedByScene"] for r in data["reference"]["sources"])
                select("#ref-scene-history", {"id": scene["scene"], "revision": original_scene["id"]})
                page.locator("#ref-read-history").click()
                page.locator("#ref-history-result > article").wait_for()
                quiet()
                assert latest("inspectScene")["response"]["data"]["reference"]["selectedScene"] == original_scene
                page.locator("#finite-branch-name").fill("旧词汇支")
                page.locator("#finite-fork-source").select_option(lexical_head)
                page.locator("#finite-reason").fill("保留启用指称前的同源分支")
                fork = preview("#finite-fork", project)
                old_branch = fork["command"]["branchId"]
                data = confirm(fork)
                assert not data["reference"]["snapshot"]["referenceEnabled"]
                assert data["writeContext"]["commandSchema"] == "telysta-finite-command.v6"
                page.locator("#finite-branch").select_option("main")
                confirm(preview("#finite-switch-branch", project))
                select("#ref-object-name", names["b"])
                select("#ref-other-branch", old_branch)
                reveal("#ref-compare-meaning")
                page.locator("#ref-compare-meaning").click()
                page.locator("#ref-comparison > article").first.wait_for()
                quiet()
                comparison = latest("compareBranches")["response"]["data"]["reference"]["comparison"]
                assert comparison["ancestor"]["snapshot"]["historyHead"] == lexical_head
                assert comparison["other"]["sentence"]["evaluation"]["kind"] == "gap"
                assert any(w["current"] is not None and w["other"] is None and w["ancestor"] is None for w in comparison["words"])
                if spelling == "Conservative":
                    page.locator("#finite-reason").fill("保留祖语拼写")
                    page.locator("#finite-spelling").select_option("Conservative")
                    confirm(preview("#finite-set-spelling", project))
                page.locator("#finite-reason").fill("场景中的名字经历元音间浊化")
                operation = preview("#finite-append", project)
                drop_next = True
                page.locator("#ref-confirm").click()
                page.locator("#finite-pending").wait_for(state="visible")
                page.wait_for_function("document.querySelector('#finite-status').dataset.kind==='error'")
                first_raw = latest("submit")["raw"]
                page.reload()
                page.locator("#finite-pending").wait_for(state="visible")
                page.locator("#finite-retry").click()
                saved()
                assert latest("submit")["raw"] == first_raw
                assert latest("submit")["request"]["action"]["request"] == operation
                data = latest("submit")["response"]["data"]
                assert data["replayed"]
                form = next(n["form"] for n in data["reference"]["catalog"]["names"] if n["record"]["request"]["id"] == names["b"])
                assert form["phonemic"] == "udu"
                assert form["surface"] == ("utu" if spelling == "Conservative" else "udu")
                page.locator("#ref-reload").click()
                quiet()
                expected = latest("catalog")["response"]["data"]["manualMarkdown"]
                with page.expect_download() as download:
                    page.locator("#ref-export").click()
                target = artifacts / f"manual-{index}.md"
                download.value.save_as(target)
                assert target.read_bytes() == expected.encode()
                page.screenshot(path=str(artifacts / f"case-{index}.png"), full_page=True)
                page.locator("#reference-panel").scroll_into_view_if_needed()
                page.screenshot(path=str(artifacts / f"viewport-{index}.png"))
                assert not errors, errors
                print(f"passed case {index}: {profile} {spelling} preset={preset}", flush=True)
        finally:
            (artifacts / "calls.json").write_text(json.dumps(calls, ensure_ascii=False, indent=2) + "\n")
            (artifacts / "errors.json").write_text(json.dumps(errors, ensure_ascii=False, indent=2) + "\n")
            page.screenshot(path=str(artifacts / "last-page.png"), full_page=True)
            browser.close()
    print(f"passed {args.cases} reference browser cases; actual RPC calls {len(calls)}", flush=True)
    after_inputs = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
    assert before_inputs == after_inputs, "browser source changed during the run"
    after_binaries = {name: hashlib.sha256((ROOT / "target/debug/examples" / name).read_bytes()).hexdigest() for name in binaries}
    assert before_binaries == after_binaries, "Rust binary changed during the run"
    result = {"cases": args.cases, "actualCalls": len(calls), "actualFiniteCalls": sum(c["command"] == "finite_project" for c in calls),
              "actualSubmits": sum(c["command"] == "finite_project" and c["request"]["action"]["kind"] == "submit" for c in calls),
              "lostReplyExactRetries": args.cases, "errors": errors, "inputSha256": before_inputs,
              "binarySha256": before_binaries}
    (artifacts / "result.json").write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")


if __name__ == "__main__":
    main()
