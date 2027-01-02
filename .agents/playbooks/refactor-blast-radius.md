# Refactor shared contracts

Use [AGENTS section 1](../../AGENTS.md) for ownership, scope and evidence.

1. Trace callers, serialized forms, IPC, storage tables, migrations, cache keys and both guides. For workspace state include page entry, back navigation, window resizing, project switching and close.
2. Establish a green baseline and specify the preserved behavior. Check all seven invariants in [PLAN](../../docs/PLAN.md). Determine whether persisted projects need a versioned migration, pre-migration backup and restore test under C19.
3. Move one boundary at a time. Keep structural and behavioral changes in separate commits where possible. Repeat the baseline checks and document both code and data rollback.
