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

## 4. Formal Undo, Published Edition Protection & Standalone Backup

- Use **Formal Undo / Formal Redo** in the topbar to revert or reapply formal commits cleanly.
- Click **Publish Edition E1** to pin the current revision; formal undo across a published edition is rejected (`cannot_erase_published_revision`) so published works remain intact.
- Use **Export Backup** to run `VACUUM INTO` into a temporary file, verify SQLite integrity, and atomically move into place—the resulting `.telysta` file opens cleanly without the original project directory.
