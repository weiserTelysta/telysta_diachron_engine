# Playbook: Blast-Radius Refactoring (`refactor-blast-radius.md`)

Use this playbook before reorganizing crates, changing SQLite schemas/migrations, or modifying shared DTOs/contracts.

## Step 1 — Map the Full Blast Radius
1. Enumerate every caller, serialized schema, SQLite table, cache key, IPC command, and user-guide reference touched by the refactor.
2. Explicitly verify whether persisted `.telysta` files require a versioned migration + pre-migration backup test (`C19`).
3. Confirm `references/` is completely outside the diff.

## Step 2 — Behavior Preservation Contract
1. Separate **structural refactoring** from **behavioral changes** into distinct commits whenever possible.
2. Run the existing test suite BEFORE editing to establish a clean green baseline.

## Step 3 — Execute & Verify
1. Refactor incrementally, keeping the workspace compiling and tested at each step.
2. If replacing an engineering choice (e.g., index strategy, checkpoint tuning, typegen), verify all 7 permanent invariants in `AGENTS.md` and `docs/PLAN.md` still hold identically.
3. Run full workspace checks (`fmt`, `clippy`, `test`, frontend checks, doc example tests) and document rollback steps.
