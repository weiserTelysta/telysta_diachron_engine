# Telysta quickstart · SQLite v3

This is a development preview. Use a copy for experiments. Before changing builds, make an independent backup. Older v3 apps can drop a new sound recipe when saving phonology. The automated documentation test checks the `Apa` rule and its fenced examples. It does not exercise desktop interactions.

## 1. Create an Offline `.telysta` Project

1. Launch the desktop app (100% offline, zero outbound network requests; supports both Route A pure conlanging with zero prose and Route B worldbuilding prose/gazetteers).
2. Click **Choose Path & Create** to create a local `.telysta` file via your native file dialog. Use **Open Existing Project** to resume work. **Open Apa Bilingual Demo** creates a separate temporary project each time. Export a backup from **Versions** to keep changes.
3. The topbar status badge displays `● Disk Confirmed` only after SQLite confirms the write on disk.

> **Single-writer lock**: Only one writer instance may hold a `.telysta` file at a time; a second instance receives `project_locked_read_only` to prevent data corruption.

Opening a project checks its version, journal and structure. Allow temporary space for the database and its write-ahead log. If verification fails, close other writers, preserve the entire file set and check storage and permissions. Never discard the journal or edit the version manually. Open the local file directly, avoiding link aliases.

## 2. Texts and gazetteers

Use the outline to jump to a paragraph. Open **More** for structural edits. **Annotations** lists word links and expands for items needing review. On narrow screens use the shortcut beside the title to reach the composer. On wider screens prose and input scroll independently.

Select **Texts** in the left studio sidebar (Camellia III.10 warm porcelain workspace, `1080×700` floor, adaptive launch up to `1440×900`, freely expandable to 1080p/2K/4K with `Cmd/Ctrl +/-/0` 3-tier zoom):

- Enter mixed prose (Chinese, NFC/NFD combining marks, and IPA are stored byte-exact without silent normalization):
  `从 Apa 出发，Apa 遇见了守门人。石碑上的 apa 意为渡口。`
- Record undecided place name `Apa`: Telysta marks **Spelling Confirmed** while keeping **IPA Unknown** instead of fabricating pronunciation or etymology. New passage language defaults to the project language (decoupled from UI locale), zero-match words save plain prose only without inventing a confirmed place, and multiple homograph matches require explicit occurrence and optional referent selection.
- Failed writes preserve your text and retry the exact frozen request/entity IDs; when a write's outcome is uncertain, **Verify Receipt** queries server `operation_receipts` directly instead of unlocking on a plain snapshot refresh.
- Inline block edits use the same replay-first idempotent request so lost-receipt retries create at most one formal revision (a single Undo restores the pre-edit text).

## 3. Forge, Lexicon & Evolve: Roots, Scratchpad, Session Drafts & the `Apa` Rule

Choose a fixed syllable count or range in **Forge**. Open **Phonotactics & weights** for the sample recipe. On narrow screens use **Edit phonology**. Lexicon search shows matches and total entries. Clear an empty search or retry a failed query. Evolve places changed words first. Filtering and paging affect only the view.

- In **Forge**, use arrow keys to browse phonology presets, Enter to select and Escape to cancel. Apply Preset updates the draft only. Save the phonology you want to use. Try a small batch before filling the lexicon. Use a blank fixed sequence to control length with the 1–6 selectors. A fixed recipe such as `VC.CCV` locks both selectors at 2. Use `C V O N K` as template symbols and positive integer weights such as `t r:3`. Disabling a saved recipe retains its contents. A bulk fill removes newly used spellings from the candidate list. Add intentional homographs manually in Lexicon.
- In **Lexicon**, choose any Part of Speech when adding a word, and use **Edit Lexeme** or per-sense **Edit** in the Context Inspector to revise spelling, underlying IPA, POS, bilingual glosses, register, or semantic shift notes in place (preserving `LexemeId`/`SenseId`, prose, and frozen editions with one-click Undo). In Morphology, choose the current entry to see its paradigm. Examples are separate. The preview creates no entries. Try a prefix, suffix or second stem. Under Formation time, select Stage start or Stage end. Enable project sound changes to compare applying or skipping the stage rules. Leave unknown affix IPA blank. Use arrow keys in radio groups.
- Unresolved occurrences keep their historical links and require review. Related Canon checks are unknown and require acknowledgment. Whole-word deletion appears as ∅ and triggers pronunciation watches before adoption. Empty pronunciations are excluded from homophone pairs. See the [Gate 1 review](../../phase-3b-step-12/evidence/GATE1_REVIEW.md).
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

In Evolve, choose **Edit rule text** to edit the rule directly. **Save draft** keeps your work in progress. Review the candidate before adoption.

### Probability and linked changes in the rule editor

For an ordinary rule, pick a preset such as **Velar palatalization · ki → t͡ʃi**. Expand **Sounds & context** to refine it. Presets fill your draft. Adoption still requires review.

Choose a primary rule in **Evolve**. In a narrow window, click **Edit Rule** first. Expand **Probability & companions** for a trial of 1–8 rounds. Choosing a rule updates the usual draft. The trial uses that draft for round one. Trial settings and results stay in memory. Candidate adoption uses only the deterministic rule in the editor. Collapsing the editor or resizing the window retains the trial. Changing the rule, its vowel set or paused state, or leaving Evolve clears it.

1. Search for `pan` in the primary rule picker, choose **Final nasal loss** and expand **Probability & companions**. This rule targets only final `an`. With **Primary only**, `pan` can become `pa`.
2. Select **Retain vowel nasality**. Set the primary probability to `60` and the conditional probability to `25`. Each eligible position has a 15% chance of both, 45% of the primary alone and 40% of neither. The initial 100% values make the examples predictable. These are author settings.
3. Expand **Per round · Seed 42**, choose **Per site**, seed `2`, then **Run history**. With the original round key 1 you should see `pan → pã`, `dan → da` and `ka → ka`. Expand the first word to see the draws 30 and 22. The last word has no match. **Per round** shares one decision across all matches in a round.
4. Add **Initial stop devoicing**. It targets initial `da` in the actual output of the previous round. An earlier `dã` will escape it. The first round stays fixed. Reordering later rounds preserves their keys. Deleting and recreating a round gives it a new key.
5. Open **Evidence and rule** to check research limits, inspect the first rule, set the full joint replacement or edit later rules with one nonempty target. Under **Use my words**, enter one word per line with spaces between segments, e.g. `k i kʲ i`. The trial supports up to 32 words and 256 segments per word at each step. Insertions and parallel mappings are unsupported. See the [source index](../../CHANGE_EVIDENCE.md).

## 4. Watched passages, candidates, editions and backup

Open a frozen edition directly from the outline. Closing the reader returns focus to that edition in the list.

- **Inline Click-to-Bind, Watches & Canon Constraints**: Bound surface tokens appear directly inside prose with a subtle Camellia dashed underline; click any token to edit its lexeme/referent binding, click **+ Watch** to monitor selected attributes against observed baselines without fabricating missing IPA, or click **+ Add Canon** to attach orthogonal spelling or pronunciation constraints (all with one-click Undo). Splitting preserves `OccurrenceId`s, duplicating allocates fresh IDs, and ambiguous edits mark `Needs Review` instead of guessing nearest matches.
- **Guided Rule Builder, Temp `B` & Watched Passages**: Browse the 21 rules by term, sound or example. Use arrow keys to browse, Enter to commit to the draft and Escape to cancel. Choose **Back to lexicon results** after a trial to review the deterministic rule. Stage changes as **Temp Candidate B** to inspect exact monitored-attribute deltas in **Watched Passages**, then either **Discard Temp B** or **Adopt B into Formal A**.
- **Immutable Edition `E1` Book Reader (Non-Recursive `EditionFolioV1`)**: The button shows the next edition number. Click **Versions → Publish E1** for your first edition to pin an atomic, non-recursive folio excluding drafts and candidates, storing underlying IPA and frozen formal pronunciation side by side. Legacy pre-3B editions remain read-only with an explicit note and are never backfilled with live rules; formal undo across `E1` is rejected (`cannot_erase_published_revision`).
- **Repair a passage link**. Select the flagged word under the edited passage. Choose a matching excerpt and confirm. Occupied positions are excluded. If none remain, restore the word in the text. Replace or clear any retired sense. Use Undo to restore the previous link.
- **Standalone backup**. Choose **Versions → Backup** and a fresh filename on a local drive that supports hard links. Existing files and sidecars are protected. This copy includes saved private data. Save outstanding edits separately first. To test recovery, copy the single `.telysta` file into an empty folder and reopen it.
- **Second Independent Corpus (*Kalen*)**: In addition to `Apa`, `second_corpus_gate1.rs` verifies multi-step ordered rules (`a i -> eː` coalescence + `p -> 0 / * _ #` final stop loss) across `StageStart`, `After(R1)`, and `After(R2)` anchors.

Selecting Edit Text again returns to your draft. Save or cancel unsaved changes before editing another paragraph. Cancel returns focus to that paragraph’s edit button. Keyboard focus has a visible outline. With reduced motion enabled, control transitions and press scaling are disabled.
