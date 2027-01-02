# Implement a feature slice

Apply [the repository contract](../../AGENTS.md) throughout. The live scope and prerequisites are in [TASKS](../../docs/TASKS.md). For UI changes also consult the [workstation journeys](../../docs/WORKSTATION.md).

1. Check prerequisite sign-off or an explicit waiver. Record the behavior, applicable invariants, three counterexamples and affected files before editing. Include protected-data exclusions.
2. Write the smallest failing checks for the behavior and its counterexamples. Reuse project fixtures without changing their expected results. Keep domain semantics and structured diagnostics in the deterministic core.
3. Implement the smallest reversible slice. For UI, follow the user from their starting object through the decision to a visible result. Verify what happens when they change their mind, navigate back, resize or receive an old response.
4. Review UI changes against [CAMELLIA](../../docs/DESIGN_SYSTEM.md#编辑密度与文案取舍) in both locales. Verify grouping, visible results, distinct focus and selection, and concise labels. Keep safety information and accessible names.
5. For visible behavior update both guides and verify runnable examples. Run the evidence gate in AGENTS section 1, including scenario IDs, actual results, unrun checks and rollback. Distinguish component tests from native runs.
