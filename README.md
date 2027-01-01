# Telysta Diachron Engine

[中文说明](./README_zh.md)

**Telysta** is an open-source (`GPL-3.0-or-later`), offline-first desktop workbench and interactive reader for constructed languages and long-term worldbuilding (Windows, macOS, Linux).

Design, revise, evolve, and use a human-realizable language over years while always knowing where every word came from, what every rule change impacts, and whether already-published works remain intact.

## Core Design Principles

- **Three Orthogonal Timelines**: Author edit revisions (`ProjectRevision`), in-world language stages & events (`Lect` + `HistoricalStage`), and temporary rule experiments (`DesignVariant`) never collide.
- **Reader-First Continuous Verification**: Pin watched sentences and gazetteer entries directly in your manuscript; every sound-change or spelling experiment immediately reports exact impacts without silently rewriting Canon or published editions.
- **Deterministic Offline Core**: Pure Rust linguistic kernel (`telysta-core`), local single-file `.telysta` storage (`telysta-storage`), Tauri v2 + Svelte 5 desktop workbench (`apps/desktop`). Zero cloud API keys required.
- **Honest L1–L4 Boundaries**: Record (`L1`), Generate (`L2`), Analyze (`L3`), and Explain (`L4`) are declared independently per phenomenon—engine limits never cage creative writing.

## Engineering Documentation

- [`AGENTS.md`](./AGENTS.md) — Engineering contract & `pstack`-adapted playbooks
- [`docs/PLAN.md`](./docs/PLAN.md) — Master Architecture & Construction Blueprint (v3.0)
- [`docs/TASKS.md`](./docs/TASKS.md) — 49 Work Packages (`V01–M05`) & 34 Acceptance Scenarios (`C01–C34`)
- [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) — Crate boundaries, state machine, storage & security contracts
- [`docs/DESIGN_SYSTEM.md`](./docs/DESIGN_SYSTEM.md) — `TELYSTA / CAMELLIA` visual design system
- [`docs/guide/en/README.md`](./docs/guide/en/README.md) — English User Guide (Docs-as-Code)
- [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md) — Brand, font & dataset license audit ledger

## Status

**Maintained branch `v2/open-core` · Development preview · SQLite v3.** Start with the [quickstart](docs/guide/en/01-quickstart.md). The [Gate 1 retest and archive record](docs/phase-3b-step-12/evidence/GATE1_RECHECK.md) covers manuscript links, generated candidates, word formation and version compatibility. Keep backups before changing versions. Older v3 writers can drop new phonology recipes. The [v4 migration ADR](docs/ADR-0001-storage-v4-migration.md) is a proposal. Previous alpha history is tagged `archive/alpha-v0.1`.

See the [latest v3 workflow and recovery audit](docs/phase-3b-step-12/evidence/PRODUCTION_V3.md) (Chinese). Use **Versions → Backup** with a new filename before switching builds.

## License

`GPL-3.0-or-later`. See [`LICENSE`](./LICENSE) and [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md).
