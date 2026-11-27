"""Run real Rust v7 author tasks over the shipped stdio adapter; no native IPC.

Build with cargo +1.88.0 build --locked -p telysta-application --example finite_project.
All language/identity/transaction results come from Rust, and every write uses
the existing versioned submit envelope. Output projects are new local artifacts.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ENVELOPE = "telysta-finite-project-request.v1"
READ = "telysta-finite-project-request.v5"
COMMAND = "telysta-finite-command.v5"


def saved_files(root: Path) -> dict[str, str]:
    return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in root.rglob("*") if p.is_file()}


def scenario(binary: Path, directory: Path, profile: str, spelling: str) -> dict:
    project = directory / "project"
    calls: list[dict] = []
    state: dict = {}
    with (directory / "stderr.log").open("w", encoding="utf-8") as errors:
        process = subprocess.Popen([str(binary)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                   stderr=errors, text=True, encoding="utf-8")
        assert process.stdin is not None and process.stdout is not None

        def rpc(request: dict) -> dict:
            process.stdin.write(json.dumps(request, ensure_ascii=False) + "\n")
            process.stdin.flush()
            raw = process.stdout.readline()
            if not raw:
                raise RuntimeError(f"Rust stdio ended: {process.poll()}")
            response = json.loads(raw)
            calls.append({"request": request, "response": response})
            if "error" in response:
                raise RuntimeError(response["error"])
            data = response["data"]
            assert data["projectionError"] is None, data["projectionError"]
            return data

        def submit(request: dict) -> dict:
            nonlocal state
            state = rpc({"schemaVersion": ENVELOPE, "query": None,
                         "action": {"kind": "submit", "projectRoot": str(project),
                                    "request": request}})
            return state

        def command(key: str, body: dict) -> dict:
            return {"projectId": state["projectId"], "languageId": state["languageId"],
                    "commandSchema": COMMAND, "idempotencyKey": key,
                    "operationId": f"telysta:operation:{key}", "runId": f"telysta:run:{key}",
                    "expectedAuthority": state["authorityHash"],
                    "expectedHistory": state["historyHead"],
                    "expectedBranch": state.get("branchContext", {}).get("activeBranch", "main"),
                    "authorReason": "作者通过实际应用接口提交", "command": body}

        def read(action: dict) -> dict:
            before = saved_files(project)
            result = rpc({"schemaVersion": READ, "projectRoot": str(project),
                          "projectId": state["projectId"], "languageId": state["languageId"],
                          "expectedAuthority": state["authorityHash"], "action": action})
            assert saved_files(project) == before, "read-only call changed project files"
            return result

        try:
            order = "sov" if "agglutinative" in profile else "svo"
            stem = f"lexical-rpc-{order}-{spelling.lower()}"
            original = {"projectId": f"telysta:project:{stem}",
                        "languageId": f"telysta:language:{stem}",
                        "commandSchema": "telysta-finite-command.v1", "idempotencyKey": "root",
                        "operationId": "telysta:operation:root", "runId": "telysta:run:root",
                        "expectedAuthority": None, "expectedHistory": None,
                        "authorReason": "作者创建语言",
                        "command": {"kind": "language", "action": {"kind": "createRoot",
                            "spec": {"profile": profile, "seed": "42", "creativeOrigin": "应用场景",
                                     "spelling": spelling}}, "sampleChanges": [{"kind": "add",
                            "id": "name", "input": {"kind": "surfaceText", "text": "weiser"},
                            "annotation": "原拼写与未决读音保留", "source": {"kind": "bindToResult"}}]}}
            submit(original)
            root_head = state["historyHead"]
            catalog = read({"kind": "catalog"})
            assert catalog["writeContext"]["lexicalEnabled"] is False
            submit(command("enable", {"kind": "language", "action": {"kind": "enableLexicon",
                "spec": catalog["lexical"]["catalog"]["enableSpec"]}, "sampleChanges": []}))
            draft = read({"kind": "prepareNoun", "stableKey": "traveller",
                          "formation": {"kind": "root", "phones": ["L", "E"], "animate": True},
                          "label": "旅人", "definition": "作者声明的有生名词"})
            proposed = command("coin", draft["lexical"]["preparedCommand"])
            sense = {"kind": "authored", "id": proposed["command"]["action"]["request"]["senseId"]}
            predicate = next(p["reference"] for p in draft["lexical"]["catalog"]["predicates"]
                             if p["label"] == "sleep")
            meaning = {"subject": {"nominal": {"kind": "sense", "sense": sense},
                                   "number": "Plural"}, "predicate": predicate, "object": None,
                       "polarity": "Negative", "tense": "Past", "speechAct": "Statement"}
            preview = read({"kind": "previewChange", "request": proposed, "meaning": meaning})
            impact = preview["lexical"]["impact"]
            assert impact["sentenceBefore"]["evaluation"]["code"] == "senseUnavailableAtHead"
            submit(proposed)
            assert state["historyHead"] == impact["after"]["historyHead"]
            evaluated = read({"kind": "evaluate", "head": state["historyHead"],
                              "input": {"kind": "lexicalMeaningRequest", "meaning": meaning}})
            text = evaluated["lexical"]["query"]["sentence"]["surface"]
            reading = read({"kind": "evaluate", "head": state["historyHead"],
                            "input": {"kind": "surfaceText", "text": text}})
            assert reading["lexical"]["query"]["reading"]["kind"] == "unique"
            submit(command("sample", {"kind": "workspace", "sampleChanges": [{"kind": "add",
                "id": "sentence", "input": {"kind": "surfaceText", "text": text},
                "annotation": "新词实际造句", "source": {"kind": "bindToResult"}}]}))
            source = read({"kind": "inspectCanon"})["lexical"]["samples"][0]
            # Source hashes and identities are computed by Rust.
            assert source["source"]["input"]["text"] == "weiser"
            submit(command("confirm", {"kind": "canonConfirm", "id": "name-intent",
                "sampleId": "name", "expectedSourceHash": source["sourceHash"],
                "binding": {"kind": "sense", "id": sense}}))
            intent = state["lexical"]["canon"]["active"][0]
            assert intent["currentSource"]["sentence"] is None
            assert intent["intent"]["value"]["kind"] == "available"
            view = next(s for s in state["lexical"]["catalog"]["senses"] if s["reference"] == sense)
            alias = read({"kind": "prepareSense", "stableKey": "alias", "owner": view["owner"],
                          "label": "另一义项", "definition": "作者独立定义", "animate": True})
            submit(command("alias", alias["lexical"]["preparedCommand"]))
            reading = read({"kind": "evaluate", "head": state["historyHead"],
                            "input": {"kind": "surfaceText", "text": text}})
            assert reading["lexical"]["query"]["evaluation"]["code"] == "ambiguousSurface"
            submit(command("fork", {"kind": "forkBranch", "branchId": "old", "label": "旧支",
                "sourceBranch": "main", "sourceHead": root_head}))
            assert state["writeContext"]["lexicalEnabled"] is False
            comparison = read({"kind": "compareBranches", "otherBranch": "main", "meaning": meaning})
            assert comparison["lexical"]["comparison"]["current"]["sentence"]["evaluation"]["code"] == "lexicalLayerNotEnabled"
            assert comparison["lexical"]["canon"]["active"][0]["intent"]["value"]["code"] == "lexicalLayerNotEnabled"
            submit(command("select", {"kind": "selectBranch", "branchId": "main"}))
            latest = state["authorityHash"]
            submit(original)
            assert state["replayed"] is True and state["authorityHash"] == latest
            opened = rpc({"schemaVersion": ENVELOPE, "query": None,
                          "action": {"kind": "open", "projectRoot": str(project)}})
            manual = opened["manualMarkdown"]
            assert "当前示例尚未接入正式语言项目" not in manual
            assert "实际独立读法" in manual and "### 练习" in manual
            (directory / "manual.md").write_text(manual, encoding="utf-8")
            with (directory / "calls.jsonl").open("w", encoding="utf-8") as log:
                for call in calls:
                    log.write(json.dumps(call, ensure_ascii=False) + "\n")
            return {"profile": profile, "spelling": spelling, "calls": len(calls),
                    "project": str(project), "historyHead": opened["historyHead"],
                    "authority": opened["authorityHash"], "savedSenses": len(opened["lexical"]["catalog"]["senses"]),
                    "manualSha256": hashlib.sha256(manual.encode()).hexdigest()}
        finally:
            process.stdin.close()
            process.wait(timeout=30)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/debug/examples/finite_project")
    parser.add_argument("--output", type=Path, default=ROOT / "target/lexical-application-rpc")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    run = Path(tempfile.mkdtemp(prefix="run-", dir=args.output))
    rows = []
    for profile in ["telysta-preview-agglutinative.v1", "telysta-isolating-svo.v1"]:
        for spelling in ["Phonemic", "Conservative"]:
            case = run / f"{len(rows)}-{spelling.lower()}"
            case.mkdir()
            rows.append(scenario(args.binary.resolve(), case, profile, spelling))
    result = {"binarySha256": hashlib.sha256(args.binary.read_bytes()).hexdigest(), "runs": rows}
    (run / "result.json").write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"artifacts": str(run), "calls": sum(row["calls"] for row in rows)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
