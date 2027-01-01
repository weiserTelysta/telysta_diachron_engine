# Telysta Quickstart (M0 & `Apa` Golden Example)

This guide matches the implemented M0 foundation and pure-Rust `Apa` domain kernel on `v2/open-core`. Every documented rule and test case below is automatically verified by `crates/telysta-core/tests/docs_examples.rs`.

## 1. Create an Offline `.telysta` Project

1. Launch the desktop app (100% offline, zero outbound network requests; supports both Route A pure conlanging with zero prose and Route B worldbuilding prose/gazetteers).
2. Click **Choose Path & Create** to create a local `.telysta` file via your native file dialog (or launch the **Apa Bilingual Demo**).
3. The topbar status badge displays `● Disk Confirmed` only after SQLite confirms the write on disk.

> **Single-writer lock**: Only one writer instance may hold a `.telysta` file at a time; a second instance receives `project_locked_read_only` to prevent data corruption.

## 2. Texts Workspace: Paragraphs, Gazetteers & Undecided Names

Select **Texts** in the left studio sidebar (Camellia III.10 warm porcelain workspace, `1080×700` floor, adaptive launch up to `1440×900`, freely expandable to 1080p/2K/4K with `Cmd/Ctrl +/-/0` 3-tier zoom):

- Enter mixed prose (Chinese, NFC/NFD combining marks, and IPA are stored byte-exact without silent normalization):
  `从 Apa 出发，Apa 遇见了守门人。石碑上的 apa 意为渡口。`
- Record undecided place name `Apa`: Telysta marks **Spelling Confirmed** while keeping **IPA Unknown** instead of fabricating pronunciation or etymology. New passage language defaults to the project language (decoupled from UI locale), zero-match words save plain prose only without inventing a confirmed place, and multiple homograph matches require explicit occurrence and optional referent selection.
- Failed writes preserve your text and retry the exact frozen request/entity IDs; when a write's outcome is uncertain, **Verify Receipt** queries server `operation_receipts` directly instead of unlocking on a plain snapshot refresh.
- Inline block edits use the same replay-first idempotent request so lost-receipt retries create at most one formal revision (a single Undo restores the pre-edit text).

## 3. Forge, Lexicon & Evolve: Roots, Scratchpad, Session Drafts & the `Apa` Rule

Use **Forge**, **Lexicon**, and **Evolve** from the left navigation rail:

- In **Forge**, configure open phonology (presets edit the session draft only, surviving unrelated commits and tab switches, while empty templates fail explicitly rather than falling back to `CV`), deterministic `1–6` syllable root generation (preserving seed `0`), collapsible `v2` positional phonotactics & cluster/weight recipes (e.g. `VC.CCV` yielding `as·tra` with separate segment-boundary vs. orthographic bans), and the live scratchpad (preserving spaces in multi-word spellings; inputs, modes, unique root candidate IDs, and concept selections survive tab switches; if a commit lands while list refresh fails, the banner explicitly reports the committed revision and locks writes until reload succeeds).
- In **Lexicon**, add the ancient lexeme `apa` (underlying `/a p a/`, `zh-CN`: `渡口`, `en`: `ford`) with provenance-tracked IPA guessing (clears stale auto-guesses on spelling edits while respecting manual IPA), three search modes (with one-click fallback to exact spelling), bidirectional sense-to-text jump/return (scrolls and focuses the exact occurrence ID and restores filter/page on return), and the right-hand read-only **Morphology (Preview)** lab (coexisting agglutinative, fusional, hybrid stem-alternation, and verb paradigms in the same language, single-source Matrix/Slot views, and derivation/compounding preview with `New Entries: 0` and zero DB writes).
- In **Evolve**, keep exploratory edits in the session-lived working draft (strict parser rejects multi-arrow/multi-slash/multi-underscore syntax; advanced parallel rules lock simple controls behind an explicit diff confirmation; auto-saves after 2s, isolated from formal undo), inspect common-underlying A/B aligned diffs with filter/expansion state preserved across tab switches, while the top Review Bar separates **Canon deviations / unknown** from **Watched alerts** and requires report-bound Canon acknowledgment before adoption without altering Canon or prose; multi-step or non-primary `v3` chains display **Single-step trial only** and lock direct adoption.
- **Unified Leave Guard**: closing the window or switching projects checks all pending work (rule draft, new lexeme, new passage, inline edit, root adopt, scratchpad, and candidate refresh), disabling direct discard whenever any write is in flight or outcome-uncertain.

The rule and test cases below are verified verbatim by the Rust test suite:

```telysta-rule
p -> b / V _ V
```

```telysta-cases
vowels: a u
a p a => a b a
u p u => u b u
p a => p a
a p => a p
```

- An ancient word anchored `Before(R)` evolves `/a p a/` → `/a b a/`.
- A late borrowing anchored `After(R)` remains `/a p a/`, strictly independent of UI entry order.
- A city constrained only on spelling (`⟨Apa⟩`) coexists cleanly with predicted pronunciation `/a b a/` without raising a false cross-attribute spelling conflict.

## 4. Watched Passages, Temp Candidate `B`, Immutable `E1` Reader & Backup

- **Inline Click-to-Bind & Block Editing**: Bound surface tokens appear directly inside prose with a subtle Camellia dashed underline; click any token to edit its lexeme or referent in the Context Inspector. Splitting preserves `OccurrenceId`s, duplicating allocates fresh IDs, and ambiguous edits mark `Needs Review` instead of guessing nearest matches.
- **Guided Rule Builder, Temp `B` & Watched Passages**: Compose sound changes with one-click bilingual presets, IPA chips, environment selectors, and vowel checkboxes (working drafts auto-save after 2s). Stage changes as **Temp Candidate B** to inspect exact monitored-attribute deltas in **Watched Passages**, then either **Discard Temp B** or **Adopt B into Formal A**.
- **Immutable Edition `E1` Book Reader (Non-Recursive `EditionFolioV1`)**: Click **Versions → Publish E1** to pin an atomic, non-recursive folio excluding drafts and candidates, storing underlying IPA and frozen formal pronunciation side by side. Legacy pre-3B editions remain read-only with an explicit note and are never backfilled with live rules; formal undo across `E1` is rejected (`cannot_erase_published_revision`).
- **Standalone Backup**: Use **Backup** via the native file dialog to run `VACUUM INTO` temp verification and save a self-contained `.telysta` file.
- **Second Independent Corpus (*Kalen*)**: In addition to `Apa`, `second_corpus_gate1.rs` verifies multi-step ordered rules (`a i -> eː` coalescence + `p -> 0 / * _ #` final stop loss) across `StageStart`, `After(R1)`, and `After(R2)` anchors.
