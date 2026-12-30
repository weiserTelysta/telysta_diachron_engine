# Playbook: Root-Cause Bug Fix (`bug-root-cause.md`)

Use this playbook for any defect, crash, state corruption, or linguistic mismatch.

## Step 1 — Minimal Reproducible Counterexample First
1. Reproduce the failure with the smallest possible deterministic test (unit test in `telysta-core` or storage/app integration test).
2. Never patch symptoms blindly. Trace to the root invariant violation (e.g., mixed attribute comparison, stale preview race, missing anchor revalidation, silent fallback).

## Step 2 — Stop-Loss Rule
If **2 consecutive fix attempts** fail to resolve the same defect:
- STOP patching.
- Strip the failure down to an even smaller standalone minimal counterexample and escalate design assumptions to the project lead.

## Step 3 — Fix & Regression Lock
1. Apply the minimal root-cause fix.
2. Keep the failing test permanently as a regression guard (never weaken or rewrite golden expectations to mask a bug).
3. Run blast-radius checks across sibling paths (e.g., if fixed for `DisplayOverride`, verify `InputOverride`, `RuleException`, and `CanonConstraint`).

## Step 4 — Evidence Report
Report: root cause, minimal repro test path, verification command outputs, any unrun platform tests, and rollback steps.
