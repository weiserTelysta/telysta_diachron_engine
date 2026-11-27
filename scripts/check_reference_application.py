"""Drive real Rust v8 scene tasks over stdio, with no language implementation.

All identities, source hashes, words, analyses, candidates and saves come from
the shipped Rust adapter. Each case creates its own new local project.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CONTROL = "telysta-finite-project-request.v1"
READ = "telysta-finite-project-request.v6"
COMMAND = "telysta-finite-command.v6"


def saved_files(root: Path) -> dict[str, str]:
    return {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in root.rglob("*") if path.is_file()}


def scenario(binary: Path, directory: Path, profile: str, spelling: str) -> dict:
    project = directory / "project"
    state: dict = {}
    calls = 0
    errors = (directory / "stderr.log").open("w", encoding="utf-8")
    log = (directory / "calls.jsonl").open("w", encoding="utf-8")
    process = subprocess.Popen([str(binary)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                               stderr=errors, text=True, encoding="utf-8")
    assert process.stdin is not None and process.stdout is not None

    def rpc(request: dict) -> dict:
        nonlocal calls
        process.stdin.write(json.dumps(request, ensure_ascii=False) + "\n")
        process.stdin.flush()
        raw = process.stdout.readline()
        if not raw:
            raise RuntimeError(f"Rust stdio ended: {process.poll()}")
        response = json.loads(raw)
        calls += 1
        log.write(json.dumps({"request": request, "response": response,
                              "rawResponseSha256": hashlib.sha256(raw.encode()).hexdigest()},
                             ensure_ascii=False) + "\n")
        log.flush()
        if "error" in response:
            raise RuntimeError(response["error"])
        result = response["data"]
        assert result["projectionError"] is None, result["projectionError"]
        return result

    def control(action: dict) -> dict:
        return rpc({"schemaVersion": CONTROL, "query": None, "action": action})

    def submit(request: dict) -> dict:
        nonlocal state
        state = control({"kind": "submit", "projectRoot": str(project), "request": request})
        return state

    def command(key: str, body: dict, *, upgrade: bool = False) -> dict:
        return {"projectId": state["projectId"], "languageId": state["languageId"],
                "commandSchema": COMMAND if upgrade else state["writeContext"]["commandSchema"],
                "idempotencyKey": key, "operationId": f"telysta:operation:{key}",
                "runId": f"telysta:run:{key}", "expectedAuthority": state["authorityHash"],
                "expectedHistory": state["historyHead"],
                "expectedBranch": (state.get("branchContext") or {}).get("activeBranch", "main"),
                "authorReason": "作者通过真实指称应用提交", "command": body}

    def read(action: dict) -> dict:
        before = saved_files(project)
        result = rpc({"schemaVersion": READ, "projectRoot": str(project),
                      "projectId": state["projectId"], "languageId": state["languageId"],
                      "expectedAuthority": state["authorityHash"], "action": action})
        assert saved_files(project) == before, "read-only operation changed saved files"
        assert result["schemaVersion"] == "telysta-finite-project-response.v8"
        return result["reference"]

    def prepared(action: dict) -> dict:
        return read(action)["preparedCommand"]

    def language(action: dict) -> dict:
        return {"kind": "language", "action": action, "sampleChanges": []}

    def roles(prefix: str) -> dict:
        return {"speaker": {"stableKey": prefix + "-speaker", "phones": ["A", "L", "A"], "animate": True},
                "addressee": {"stableKey": prefix + "-addressee", "phones": ["U", "L", "U"], "animate": True}}

    try:
        order = "sov" if "agglutinative" in profile else "svo"
        stem = f"reference-stdio-{order}-{spelling.lower()}"
        original = {"projectId": f"telysta:project:{stem}", "languageId": f"telysta:language:{stem}",
                    "commandSchema": "telysta-finite-command.v1", "idempotencyKey": "root",
                    "operationId": "telysta:operation:root", "runId": "telysta:run:root",
                    "expectedAuthority": None, "expectedHistory": None, "authorReason": "创建祖语",
                    "command": {"kind": "language", "action": {"kind": "createRoot", "spec": {
                        "profile": profile, "seed": "84", "creativeOrigin": "场景应用实战", "spelling": spelling}},
                        "sampleChanges": [{"kind": "add", "id": "original",
                            "input": {"kind": "surfaceText", "text": "weiser"}, "annotation": "保留原文，意义未定",
                            "source": {"kind": "bindToResult"}}]}}
        submit(original)
        actors = {}
        for key in ["a", "b"]:
            body = prepared({"kind": "prepareReferent", "stableKey": key,
                             "label": "同名显示", "definition": f"独立个体{key}"})
            actors[key] = body["action"]["id"]
            submit(command("declare-" + key, body, upgrade=True))
        report = read({"kind": "catalog"})
        assert report["isReferenceFormat"] and not report["snapshot"]["referenceEnabled"]
        submit(command("lexicon", language({"kind": "enableLexicon",
            "spec": report["catalog"]["lexicalComponent"]["enableSpec"]})))
        lexical_head = state["historyHead"]
        submit(command("reference", prepared({"kind": "prepareEnableReference", "pronouns": roles("initial")})))
        names = {}
        for key, phones in [("a", ["A", "P", "A"]), ("b", ["U", "T", "U"])]:
            body = prepared({"kind": "prepareName", "stableKey": "name-" + key,
                             "formation": {"kind": "root", "phones": phones}, "animate": True,
                             "label": "名字词 ```", "definition": f"名字{key}\n````\n# quoted heading\n<script>quoted</script>"})
            names[key] = body["action"]["request"]["id"]
            request = command("name-" + key, body)
            preview = read({"kind": "previewChange", "request": request, "witness": None})
            submit(request)
            assert state["historyHead"] == preview["impact"]["after"]["historyHead"]

        def context(speaker: str) -> dict:
            return {"speaker": actors[speaker], "addressee": actors["b" if speaker == "a" else "a"],
                    "names": [{"name": names[key], "referent": actors[key]} for key in ["b", "a"]]}

        report = read({"kind": "catalog"})
        predicate = next(row["reference"] for row in report["catalog"]["lexicalComponent"]["predicates"] if row["label"] == "see")
        meaning = {"subject": {"kind": "deictic", "role": "speaker"}, "predicate": predicate,
                   "object": {"kind": "named", "name": names["b"], "referent": actors["b"]},
                   "tense": "Past", "polarity": "Negative", "speechAct": "Statement"}
        query = read({"kind": "evaluate", "head": state["historyHead"], "input": {
            "kind": "referenceMeaningRequest", "meaning": meaning, "context": context("a")}})["query"]
        assert query["reading"]["kind"] == "reference"
        text = query["sentence"]["surface"]
        raw = {"kind": "referenceSurfaceText", "text": text, "context": context("a")}
        body = prepared({"kind": "prepareScene", "stableKey": "meeting", "expectedRevision": None,
            "label": "两人会面", "annotation": "原语境与作者意图分开", "lines": [{"stableKey": "line-a",
                "source": {"kind": "newSource", "source": {"id": "source-a", "input": raw,
                    "annotation": "原始台词 ```", "source": {"kind": "bindToResult"}}}}]})
        scene_id = body["action"]["request"]["id"]
        submit(command("scene", body))
        report = read({"kind": "inspectCanon"})
        source = next(row for row in report["sources"] if row["source"]["id"] == "source-a")
        assert source["currentView"]["sentence"]["plan"]["utterance"]["subjectReferent"] == actors["a"]
        original_source = source["source"]
        actor_a = next(row for row in report["referents"] if row["referent"] == actors["a"])
        head = state["historyHead"]
        submit(command("rename", {"kind": "referenceWorkspace", "action": {"kind": "updateReferent",
            "id": actors["a"], "expectedRevision": actor_a["id"], "label": "新版角色甲", "definition": "新资料"}}))
        assert state["historyHead"] == head
        submit(command("intent-b", {"kind": "canonConfirm", "id": "intent-b", "sampleId": "source-a",
            "expectedSourceHash": source["sourceHash"], "binding": {"kind": "referenceMeaning",
                "meaning": meaning, "context": context("b")}}))
        canon = state["reference"]["canon"]["active"][0]
        assert canon["currentSource"]["sentence"]["plan"]["utterance"]["subjectReferent"] == actors["a"]
        assert canon["intent"]["value"]["sentence"]["plan"]["utterance"]["subjectReferent"] == actors["b"]
        first_revision = state["reference"]["scenes"][0]["id"]
        edited = {"kind": "referenceSurfaceText", "text": text, "context": context("b")}
        body = prepared({"kind": "prepareScene", "stableKey": "meeting", "expectedRevision": first_revision,
            "label": "只改语境", "annotation": "相同Line与原文，新source", "lines": [{"stableKey": "line-a",
                "source": {"kind": "newSource", "source": {"id": "source-a2", "input": edited,
                    "annotation": "新语境", "source": {"kind": "bindToResult"}}}}]})
        submit(command("edit-context", body))
        old = read({"kind": "inspectScene", "id": scene_id, "revision": first_revision})
        assert old["selectedScene"]["lines"][0]["sourceId"] == "source-a"
        assert next(row["source"] for row in old["sources"] if row["source"]["id"] == "source-a") == original_source
        request = command("voice", language({"kind": "appendSoundChanges", "changes": ["IntervocalicVoicing"]}))
        (directory / "pending-request.json").write_text(json.dumps(request, ensure_ascii=False), encoding="utf-8")
        # Deliberately keep the old local state and repeat the exact request.
        committed = control({"kind": "submit", "projectRoot": str(project), "request": request})
        retried = submit(request)
        assert retried["replayed"] and retried["authorityHash"] == committed["authorityHash"]
        latest = read({"kind": "catalog"})
        name_b = next(row for row in latest["catalog"]["names"] if row["record"]["request"]["id"] == names["b"])
        assert name_b["form"]["phonemic"] == "udu"
        assert name_b["form"]["surface"] == ("utu" if spelling == "Conservative" else "udu")
        submit(command("fork-old", {"kind": "forkBranch", "branchId": "old", "label": "旧支",
            "sourceBranch": "main", "sourceHead": lexical_head}))
        submit(command("sibling-reference", prepared({"kind": "prepareEnableReference", "pronouns": roles("sibling")})))
        comparison = read({"kind": "compareBranches", "otherBranch": "main", "input": {
            "kind": "referenceMeaningRequest", "meaning": meaning, "context": context("a")}})["comparison"]
        assert comparison["ancestor"]["snapshot"]["historyHead"] == lexical_head
        assert comparison["current"]["sentence"]["evaluation"]["code"] == "nameUnavailableAtHead"
        assert comparison["other"]["sentence"]["reading"]["kind"] == "reference"
        submit(command("select-main", {"kind": "selectBranch", "branchId": "main"}))
        current_authority = state["authorityHash"]
        before = saved_files(project)
        submit(original)
        assert state["replayed"] and state["authorityHash"] == current_authority
        assert saved_files(project) == before
        opened = control({"kind": "open", "projectRoot": str(project)})
        assert opened["authorityHash"] == current_authority
        manual = opened["manualMarkdown"]
        assert "已保存语言使用手册" in manual and "独立的作者意图" in manual
        assert "这是纯内核教学篇" not in manual
        (directory / "manual.md").write_text(manual, encoding="utf-8")
        return {"profile": profile, "spelling": spelling, "calls": calls, "project": str(project),
                "historyHead": opened["historyHead"], "authority": current_authority,
                "manualSha256": hashlib.sha256(manual.encode()).hexdigest()}
    finally:
        process.stdin.close()
        process.wait(timeout=30)
        log.close()
        errors.close()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/debug/examples/finite_project")
    parser.add_argument("--output", type=Path, default=ROOT / "target/reference-application-rpc")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    run = Path(tempfile.mkdtemp(prefix="run-", dir=args.output))
    print(run, flush=True)
    results = []
    for profile in ["telysta-preview-agglutinative.v1", "telysta-isolating-svo.v1"]:
        for spelling in ["Phonemic", "Conservative"]:
            case = run / f"case-{len(results)}"
            case.mkdir()
            results.append(scenario(args.binary.resolve(), case, profile, spelling))
    value = {"binarySha256": hashlib.sha256(args.binary.read_bytes()).hexdigest(), "cases": results}
    (run / "result.json").write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"artifacts": str(run), "actualCalls": sum(row["calls"] for row in results)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
