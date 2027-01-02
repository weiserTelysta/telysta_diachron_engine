# Telysta v2 · Repository Engineering Contract (`AGENTS.md`)

> **License**: `GPL-3.0-or-later`
> **North Star**: Let creators design, revise, evolve, and use human-realizable constructed languages over years while always knowing where every word came from, what every change impacts, and whether published works remain intact.
> **Authoritative Docs**:
> - Master Plan & Scope: [`docs/PLAN.md`](./docs/PLAN.md)
> - Live Task & Acceptance Ledger (`V01–M05`, `C01–C34`): [`docs/TASKS.md`](./docs/TASKS.md)
> - Technical Boundaries & Contracts: [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md)
> - Visual System (`TELYSTA / CAMELLIA`): [`docs/DESIGN_SYSTEM.md`](./docs/DESIGN_SYSTEM.md)
> - Workstation flows and acceptance (U0–U6): [`docs/WORKSTATION.md`](./docs/WORKSTATION.md)
> - License Audit Ledger: [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md)

---

## 0. Absolute Red Lines

1. **Protected Directory (`references/`)**: **NEVER read, modify, move, or delete anything under `references/`.** It is managed independently and excluded from all engineering tasks.
2. **Authoritative Truth Separation**:
   - `telysta-core` is zero-IO and deterministic. Never infer semantics from UI locale, system clock, or filesystem paths.
   - Pure queries and previews **never** write authoritative lexemes, bindings, or revisions.
   - Author-confirmed bindings, Canon constraints, and Published Editions (`E1`, `E2`, ...) are **never** silently rewritten by rules or previews.
   - Never fabricate missing pronunciation/etymology or rewrite golden expectations to make failing tests pass.
3. **Public Export Privacy**: Public exports start from a blank copy and copy only explicitly authorized fields. Private notes, unpublished branches, and unapproved spoilers must be absent from every byte of exported files (HTML, Markdown, JSON, metadata).
4. **Honest Boundaries**: Never present budget-truncated analysis as "unique" or incomplete impact checks as "zero conflicts".
5. **Anti-AI-Slop UI Discipline (Global UI Contract)**:
   - **Zero Filler / Zero Marketing Prose**: Never add promotional subtitles, onboarding paragraphs, verbose tooltips, or redundant explanations ("每次创建独立临时副本，如需保留请导出备份", etc.) to the launcher or workstation. Control labels must be self-explanatory; keep short prose ONLY for data-safety boundaries, irreversible consequences, or error recovery.
   - **Zero Raw Dev Leakage in Desktop UI**: Never expose raw filesystem path inputs (`/tmp/*.telysta`), debug toggles, or untranslated internal tokens to desktop users. Project creation and opening must use native OS dialogs or a clean default workspace folder (`!isTauriRuntime()` fallback only).
   - **Zero Orphan Character Wrapping & Visual Clutter**: Never apply `overflow-wrap: anywhere` to IPA, phonemes, or headwords (which splits `/valmira/` into `/valmira` + `/`). Keep IPA cells strictly `white-space: nowrap`, hide secondary columns cleanly on narrow widths, never decorate neutral rows with badge spam, and mark brand logos/wordmarks `user-select: none`.
   - **One Primary Action Per Surface**: Highlight at most one primary wine-red action per toolbar/modal/sheet; never embed inline creation forms inside a launcher action list.

---

## 1. Five Core Engineering Rules (`pstack`-Adapted)

Every implementation or review agent working in this repository MUST follow these 5 rules:

1. **Deep-First (`/reframe`)**: Before writing code for any task ID (`F01..M05`), restate the user behavior and invariants in one sentence, list **at least 3 concrete counterexamples** that could break the design, and confirm scope boundaries against `docs/TASKS.md`.
2. **Blast-Radius Check**: Before editing any shared type, SQLite schema, IPC DTO, or rule semantics, list all upstream/downstream crates, tests, migrations, and user guide pages impacted.
3. **Stacked Small Diffs**: One work package (or sub-slice `≤ 12h`) per focused diff. Prefer TDD: add failing semantic/counterexample tests first, then implement the minimal reversible change.
4. **Prove-It-Works (Hard Evidence Gate)**: Never claim completion based on "it compiles". Every delivery MUST include:
   - `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo fmt --all --check`
   - Frontend typecheck & tests (`apps/desktop`) when UI/IPC is touched. Run `npm run check`, `npm test -- --run` and `npm run build`.
   - Deterministic semantic verification (where applicable) & exact test/scenario IDs (`C01..C34`) executed
   - **Docs-as-Code Sync**: Update `docs/guide/zh/` and `docs/guide/en/` for any user-visible behavior and verify runnable doc examples
   - Explicit list of unrun checks (e.g., missing Windows/Linux physical device) and rollback steps
5. **Controlled Parallelism & Dual-Model Review**:
   - At most **1 active core write task** + **1 read-only independent review task** concurrently (UI components and bilingual guides may run in parallel once contracts stabilize).
   - Shared public types, migrations, and golden fixtures have a single writer at a time.
   - If fixing the same defect fails **twice in a row**, STOP adding prompts and build a minimal reproducible counterexample first.

---

## 2. Task Playbooks (`.agents/playbooks/`)

Pick the matching playbook before starting work. Section 1 owns the shared checks for all four playbooks. Use the task ledger for status and the workstation plan for UI acceptance. Keep project decisions in these versioned documents so contributors can work without optional personal skills.

| Task Type | Playbook |
|---|---|
| Implementing a work package or workstation interaction | [`.agents/playbooks/feature-slice.md`](./.agents/playbooks/feature-slice.md) |
| Fixing a bug or regression | [`.agents/playbooks/bug-root-cause.md`](./.agents/playbooks/bug-root-cause.md) |
| Refactoring shared types, storage, or architecture | [`.agents/playbooks/refactor-blast-radius.md`](./.agents/playbooks/refactor-blast-radius.md) |
| Independent blind review / counterexample audit | [`.agents/playbooks/linguistic-review.md`](./.agents/playbooks/linguistic-review.md) |
