"""Capture existing v5 bytes through an isolated Rust writer before v6 edits."""
from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main() -> None:
    parent = ROOT / "target/reference-storage-baseline"
    parent.mkdir(exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="capture-", dir=parent))
    crates = ["telysta-core", "telysta-storage"]
    inputs = [ROOT / "Cargo.toml", ROOT / "Cargo.lock", Path(__file__), Path(__file__).with_suffix(".rs"),
              *ROOT.glob("data/manifests/*.json"),
              *[p for crate in crates for p in (ROOT / "crates" / crate).rglob("*.rs")],
              *[ROOT / "crates" / crate / "Cargo.toml" for crate in crates]]
    hashes = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(inputs)}
    (work / "subject.json").write_text(json.dumps(hashes, indent=2) + "\n")
    for crate in crates:
        shutil.copytree(ROOT / "crates" / crate, work / "crates" / crate)
    shutil.copytree(ROOT / "data/manifests", work / "data/manifests")
    workspace = (ROOT / "Cargo.toml").read_text()
    start = workspace.index("members = [")
    end = workspace.index("]", start) + 1
    (work / "Cargo.toml").write_text(workspace[:start] + 'members = ["crates/telysta-core", "crates/telysta-storage"]' + workspace[end:])
    shutil.copyfile(ROOT / "Cargo.lock", work / "Cargo.lock")
    example = work / "crates/telysta-storage/examples/capture_pre_reference.rs"
    example.parent.mkdir(exist_ok=True)
    shutil.copyfile(Path(__file__).with_suffix(".rs"), example)
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(parent / "build")
    version = subprocess.run(["rustc", "+1.88.0", "-vV"], capture_output=True, text=True, check=True).stdout
    host = next(line.removeprefix("host: ") for line in version.splitlines() if line.startswith("host: "))
    with (work / "metadata.json").open("w") as output:
        subprocess.run(["cargo", "+1.88.0", "metadata", "--offline", "--format-version=1", "--filter-platform", host],
                       cwd=work, env=env, stdout=output, check=True)
    original = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
    locked = {(p["name"], p["version"]): (p.get("source"), p.get("checksum")) for p in original}
    for p in tomllib.loads((work / "Cargo.lock").read_text())["package"]:
        assert (p["name"], p["version"]) in locked
        assert locked[p["name"], p["version"]] == (p.get("source"), p.get("checksum"))
    print(f"artifacts: {work}", flush=True)
    with (work / "baseline.json").open("w") as output, (work / "capture.log").open("w") as log:
        result = subprocess.run(["cargo", "+1.88.0", "run", "--locked", "--offline", "-p", "telysta-storage",
                                 "--example", "capture_pre_reference", "--", str(work / "saved")],
                                cwd=work, env=env, stdout=output, stderr=log, check=False)
    assert all(hashlib.sha256((ROOT / p).read_bytes()).hexdigest() == h for p, h in hashes.items())
    if result.returncode:
        print((work / "capture.log").read_text(), flush=True)
        raise SystemExit(result.returncode)
    fixture = json.loads((work / "baseline.json").read_text())
    assert len(fixture["cases"]) == 4
    assert all(len(case["steps"]) == 18 for case in fixture["cases"])
    assert all(step["request"]["commandSchema"] != "telysta-finite-command.v6"
               for case in fixture["cases"] for step in case["steps"])
    print(json.dumps({"capturedStates": 72, "unchangedInputs": len(hashes),
                      "fixtureSha256": hashlib.sha256((work / "baseline.json").read_bytes()).hexdigest()}), flush=True)


if __name__ == "__main__":
    main()
