"""Compare elven preset weights and root templates over fixed seeds in real Rust.

Build the creation_options and preview_report examples before running this audit.
"""
from collections import Counter
from itertools import combinations
import json
from pathlib import Path
from statistics import mean
import subprocess


EXAMPLES = Path(__file__).resolve().parents[1] / "target/debug/examples"
MEANING = {
    "subject": {"noun": "Hunter", "number": "Singular"},
    "predicate": "See",
    "object": {"noun": "Child", "number": "Singular"},
    "polarity": "Positive",
    "tense": "Present",
    "speech_act": "Statement",
}


def rust_report(example: str, request: dict) -> dict:
    result = subprocess.run([EXAMPLES / example], input=json.dumps(request), text=True,
                            stdout=subprocess.PIPE, check=True, timeout=30)
    return json.loads(result.stdout)["data"]


def preview(profile: str, seed: int, generation: dict) -> dict:
    return rust_report("preview_report", {
        "schemaVersion": "telysta-language-preview-request.v4",
        "profile": profile,
        "rootSeed": str(seed),
        "soundChanges": [],
        "spellingMode": "Phonemic",
        "meaning": MEANING,
        "analyzeText": None,
        "generation": generation,
    })


def differs_by_one_sound(first: str, second: str) -> bool:
    if len(first) == len(second):
        return sum(a != b for a, b in zip(first, second, strict=True)) == 1
    shorter, longer = sorted((first, second), key=len)
    if len(longer) != len(shorter) + 1:
        return False
    index = next((i for i, sound in enumerate(shorter) if longer[i] != sound), len(shorter))
    return longer[index + 1:] == shorter[index:]


def measure(report: dict, consonants: set[str]) -> dict:
    roots = [entry["ancestorSpelling"] for entry in report["lexicon"]]
    initials = Counter(root[0] for root in roots)
    sounds = Counter("".join(roots))
    return {
        "rootShapes": sum(count > 0 for count in report["soundDesign"]["rootShapeCounts"].values()),
        "mostCommonInitial": max(initials.values()),
        "liquidInitials": initials["l"] + initials["r"],
        "liquidConsonantShare": (sounds["l"] + sounds["r"]) / sum(sounds[s] for s in consonants),
        "oneEditPairs": sum(differs_by_one_sound(a, b) for a, b in combinations(roots, 2)),
        "rootsRepeatingASound": sum(len(set(root)) < len(root) for root in roots),
    }


def main() -> None:
    catalog = rust_report("creation_options", {"schemaVersion": "telysta-language-creation-options-request.v1"})
    presets = {p["id"]: p["generation"] for p in catalog["presets"]}
    original, revised = presets["elven.v1"], presets["elven.v2"]
    if any(len(sound["symbol"]) != 1 for sound in catalog["sounds"]):
        raise ValueError("This audit requires one-character ancestral sound spellings.")
    consonants = {sound["symbol"] for sound in catalog["sounds"] if not sound["isVowel"]}
    configurations = {
        "original": original,
        "weightsOnly": {**original, "phonemes": revised["phonemes"]},
        "templatesOnly": {**original, "rootShapes": revised["rootShapes"]},
        "revised": revised,
    }
    result = {"seeds": [0, 63], "profiles": {}}
    for profile in catalog["profiles"]:
        comparisons = {}
        for name, generation in configurations.items():
            samples = [measure(preview(profile["id"], seed, generation), consonants) for seed in range(64)]
            comparisons[name] = {
                "mean": {key: round(mean(sample[key] for sample in samples), 4) for key in samples[0]},
                "seed42": samples[42],
            }
        result["profiles"][profile["id"]] = comparisons
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
