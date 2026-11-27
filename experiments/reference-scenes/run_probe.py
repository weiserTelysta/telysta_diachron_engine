"""Run an isolated Rust-only ADR018 spike; never modify a formal project/core."""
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
    source = ROOT / "crates/telysta-core"
    parent = ROOT / "target/reference-scene-spike"
    parent.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="run-", dir=parent))
    paths = [ROOT / "Cargo.toml", ROOT / "Cargo.lock", *source.rglob("*.rs"), source / "Cargo.toml",
             *ROOT.glob("data/manifests/*.json"), Path(__file__), Path(__file__).with_name("probe.rs"),
             ROOT / "docs/adr/ADR-018-names-reference-and-short-scenes.md"]
    hashes = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}
    (work / "subject.json").write_text(json.dumps(hashes, indent=2) + "\n")
    shutil.copytree(source, work / "crates/telysta-core")
    shutil.copytree(ROOT / "data/manifests", work / "data/manifests")
    workspace = (ROOT / "Cargo.toml").read_text()
    start = workspace.index("members = [")
    end = workspace.index("]", start) + 1
    (work / "Cargo.toml").write_text(workspace[:start] + 'members = ["crates/telysta-core"]' + workspace[end:])
    shutil.copyfile(ROOT / "Cargo.lock", work / "Cargo.lock")
    query = work / "crates/telysta-core/src/preview/lexical/query.rs"
    query.write_text(query.read_text() + "\n#[cfg(test)]\nmod scene_spike;\n")
    folder = query.with_suffix("")
    folder.mkdir(exist_ok=True)
    shutil.copyfile(Path(__file__).with_name("probe.rs"), folder / "scene_spike.rs")
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(parent / "build")
    with (work / "metadata.json").open("w") as log:
        subprocess.run(["cargo", "+1.88.0", "metadata", "--offline", "--format-version=1"],
                       cwd=work, env=env, stdout=log, check=True)
    original = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
    retained = {(p["name"], p["version"]): p.get("checksum") for p in original}
    for p in tomllib.loads((work / "Cargo.lock").read_text())["package"]:
        assert (p["name"], p["version"]) in retained
        assert p.get("checksum") == retained[p["name"], p["version"]]
    print(f"artifacts: {work}", flush=True)
    with (work / "tests.log").open("w") as log:
        result = subprocess.run(["cargo", "+1.88.0", "test", "--locked", "--offline", "-p",
                                 "telysta-core", "--lib", "scene_spike::", "--", "--nocapture"],
                                cwd=work, env=env, stdout=log, stderr=subprocess.STDOUT, check=False)
    assert all(hashlib.sha256((ROOT / n).read_bytes()).hexdigest() == h for n, h in hashes.items())
    print((work / "tests.log").read_text(), flush=True)
    raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()
