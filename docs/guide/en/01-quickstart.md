# Telysta Quickstart (M0 & `Apa` Golden Example)

This guide matches the implemented M0 foundation and pure-Rust `Apa` domain kernel on `v2/open-core`. Every documented rule and test case below is automatically verified by `crates/telysta-core/tests/docs_examples.rs`.

## 1. Create an Offline `.telysta` Project

1. Launch the desktop app (100% offline, zero outbound network requests).
2. In the right inspector, enter a local file path (for example `/tmp/telysta_apa_demo.telysta`) and project name, then click **Create Project**.
3. The topbar status badge displays `● Disk Confirmed` only after SQLite confirms the write on disk.

> **Single-writer lock**: Only one writer instance may hold a `.telysta` file at a time; a second instance receives `project_locked_read_only` to prevent data corruption.

## 2. Writer View: Paragraphs, Gazetteers & Undecided Names

Stay in **Writer View (`¶`)** from the right icon rail, and toggle between **Dark Graphite Canvas** and **Camellia Ivory Canvas** for long-form reading:

- Enter mixed prose (Chinese, NFC/NFD combining marks, and IPA are stored byte-exact without silent normalization):
  `从 Apa 出发，Apa 遇见了守门人。石碑上的 apa 意为渡口。`
- Record undecided place name `Apa`: Telysta marks **Spelling Confirmed** while keeping **IPA Unknown** instead of fabricating pronunciation or etymology.

## 3. Linguist View: Lexicon, Working Drafts & the `Apa` Rule

Switch to **Linguist View (`æ`)**:

- Add the ancient lexeme `apa` (underlying `/a p a/`, `zh-CN`: `渡口`, `en`: `ford`).
- Keep exploratory edits in the **Working Draft Pad** (isolated from formal revisions and formal undo).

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
- **Immutable Edition `E1` Book Reader**: Click **Publish E1** to pin the current snapshot, then open **Editions E1 & Backup → Open Immutable Snapshot** to view frozen prose and lexicon data completely isolated from later edits; formal undo across `E1` is rejected (`cannot_erase_published_revision`).
- **Standalone Backup**: Use **Backup** via the native file dialog to run `VACUUM INTO` temp verification and save a self-contained `.telysta` file.
- **Second Independent Corpus (*Kalen*)**: In addition to `Apa`, `second_corpus_gate1.rs` verifies multi-step ordered rules (`a i -> eː` coalescence + `p -> 0 / * _ #` final stop loss) across `StageStart`, `After(R1)`, and `After(R2)` anchors.
