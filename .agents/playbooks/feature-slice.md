# Playbook: Feature Slice Implementation (`feature-slice.md`)

Use this playbook when implementing any numbered work package from `docs/TASKS.md` (`F01..M05`).

## Step 1 — Scope & Deep-First Reframe
1. Read the assigned task row in `docs/TASKS.md`, its prerequisite tasks, and all linked acceptance scenarios (`C01..C34`).
2. Verify prerequisite tasks are signed off (or explicitly waived by the project lead).
3. Write a 3-line summary before touching code:
   - **Behavior**: One sentence stating the user-observable behavior.
   - **Invariants**: Which of the 7 permanent invariants apply.
   - **Counterexamples**: At least 3 concrete edge cases that could break a naive implementation.
4. Confirm you will NOT touch `references/` or files outside the task's blast radius.

## Step 2 — Blast-Radius Check
List every crate, SQLite table/migration, IPC DTO, UI view, and user-guide page affected. If a shared contract or migration changes, verify single-writer ownership.

## Step 3 — Test-First Minimal Implementation (Stacked Diff)
1. Add failing automated tests covering the linked `Cxx` scenarios and your 3 counterexamples FIRST.
2. Implement the smallest clean, reversible change that makes them pass.
3. Keep domain logic in `telysta-core` (zero IO, deterministic, structured `DiagnosticCode` only — no hardcoded UI prose).
4. Keep changes modular; split any slice exceeding ~12 hours into independently verifiable sub-diffs.

## Step 4 — Docs-as-Code Synchronization
If user-visible behavior, CLI/IPC surface, or DSL syntax changed:
1. Update `docs/guide/zh/` and `docs/guide/en/` (keeping both locales aligned).
2. Add or update runnable example assertions tested by Rust.

## Step 5 — Prove-It-Works Delivery Report
Run and record exact outputs (never substitute "compiled" for behavior verification):
- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- Frontend typecheck & tests (if `apps/desktop` touched)
- Exact `Cxx` scenarios verified, exact **unrun** checks (e.g., platform not available locally), and clear **rollback steps**.
