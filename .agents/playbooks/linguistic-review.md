# Playbook: Independent Blind Review & Interrogation (`linguistic-review.md`)

Use this playbook when acting as the **Independent Reviewer Model** (read-only role; never edit the same files as the implementer).

## Step 1 — Blind Expectation Derivation (BEFORE Reading the Diff)
1. Read ONLY the task definition (`docs/TASKS.md`), linked scenarios (`C01..C34`), and domain contracts (`docs/PLAN.md`, `docs/ARCHITECTURE.md`).
2. Independently write down:
   - Expected result for every entity/attribute/scope;
   - What MUST NOT change silently;
   - At least **2 adversarial counterexamples** not explicitly listed in the task prompt (e.g., homonymous referents, stale preview race, missing pronunciation, cross-attribute confusion, budget truncation with 1 result, private note leakage).

## Step 2 — Interrogate Diff & Runtime Evidence
1. Inspect the implementer's diff, test suite, and real execution outputs.
2. Check for hidden failure modes:
   - Cross-attribute conflation (e.g., spelling `⟨Apa⟩` flagged because pronunciation is `/aba/`);
   - Queries silently mutating authoritative state or reading UI locale into core semantics;
   - Silent fallback, guessing nearest homograph on edit, or claiming uniqueness after budget truncation;
   - Missing rollback/migration safety or private data left inside exported HTML/JSON payloads;
   - Missing bilingual `docs/guide/{zh,en}/` updates.

## Step 3 — Structured Review Verdict
Deliver a concise findings table:
- `Severity (P0/P1/P2)` | `Scenario / Invariant` | `Repro Steps` | `Expected vs. Observed` | `Recommended Action`
- Explicitly state which checks were **actually run** vs. **not run**. Never count "model agreement" or "compiled cleanly" as behavioral proof.
- For sound changes, compare the exact eligible spans and the fate of old homophones. Separate phonetic observation, historical reconstruction and author-supplied probability. Check the [evidence index](../../docs/CHANGE_EVIDENCE.md) after deriving expectations.
- Escalate unresolved specification or scope decisions to the project lead.
