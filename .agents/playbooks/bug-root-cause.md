# Diagnose a defect

Use [AGENTS section 1](../../AGENTS.md) for scope, stop-loss and delivery checks.

1. Reproduce the failure with the smallest deterministic test. Trace it to the violated invariant, such as mistaken identity, an obsolete response, a missing anchor check or a silent fallback.
2. After two unsuccessful attempts, isolate a smaller counterexample before further fixes. Bring any unresolved design assumption to the project lead.
3. Fix the cause and keep the repro as a regression test. Check sibling paths, including display and input overrides, rule exceptions and Canon constraints where relevant.
4. Include the original symptom, root cause and test path in the delivery record.
