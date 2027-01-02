# Telysta quickstart · SQLite v3

This is a development preview. Use a copy for experiments. Before changing builds, make an independent backup. Older v3 apps can drop a new sound recipe when saving phonology. The automated documentation test checks the `Apa` rule and its fenced examples. It does not exercise desktop interactions.

## 1. Create an Offline `.telysta` Project

When creating a project, Enter in the name field submits the project. Enter on a button activates that button. Escape cancels.

1. Launch the desktop app (100% offline, zero outbound network requests; supports both Route A pure conlanging with zero prose and Route B worldbuilding prose/gazetteers).
2. Click **New Project** to enter a project name (defaults to `Documents/Telysta/` with a **Change…** folder picker). Use **Open Project…** to resume work. **Long-Reach Chronicles Demo** creates a separate temporary project seeded with Essemu cities (`Antheris`, `Lythara`, `Svelarnth`, `Kaelis`, `Deanhallia`, `Morisa`, `Peretir`), orthography mappings, and live A/B rules. Export a backup from **Versions** to keep changes.
3. The topbar status badge displays `● Disk Confirmed` only after SQLite confirms the write on disk.

> **Single-writer lock**: Only one writer instance may hold a `.telysta` file at a time; a second instance receives `project_locked_read_only` to prevent data corruption.

Opening a project checks its version, journal and structure. Allow temporary space for the database and its write-ahead log. If verification fails, close other writers, preserve the entire file set and check storage and permissions. Never discard the journal or edit the version manually. Open the local file directly, avoiding link aliases.

## 2. Texts and gazetteers

Use the outline to jump to a paragraph. The center canvas presents a single-column immersive reading stream: click **New paragraph** or **New gazetteer** to open an inline composer (automatically staying open while drafts or uncertain writes are pending, and collapsing cleanly after commit), and empty watch sections stay hidden until you watch a token. Click any underlined word to edit bindings, referents, watches, or Canon constraints in the fixed-width right Inspector.

Select **Texts** in the left studio sidebar (Camellia III.10 warm porcelain workspace, `1080×700` floor, adaptive launch up to `1440×900`, freely expandable to 1080p/2K/4K with `Cmd/Ctrl +/-/0` 3-tier zoom):

- Enter mixed prose (Chinese, NFC/NFD combining marks, and IPA are stored byte-exact without silent normalization):
  `从 Apa 出发，Apa 遇见了守门人。石碑上的 apa 意为渡口。`
- Record undecided place name `Apa`: Telysta marks **Spelling Confirmed** while keeping **IPA Unknown** instead of fabricating pronunciation or etymology. New passage language defaults to the project language (decoupled from UI locale), zero-match words save plain prose only without inventing a confirmed place, and multiple homograph matches require explicit occurrence and optional referent selection.
- Failed writes preserve your text and retry the exact frozen request/entity IDs; when a write's outcome is uncertain, **Verify Receipt** queries server `operation_receipts` directly instead of unlocking on a plain snapshot refresh.
- Inline block edits use the same replay-first idempotent request so lost-receipt retries create at most one formal revision (a single Undo restores the pre-edit text).

## 3. Forge, Lexicon & Evolve: Roots, Scratchpad, Session Drafts & the `Apa` Rule

Expand **Orthography** to edit spellings. New keys use lowercase and target one inventory segment. The IPA chart fills missing spellings. Quick presets replace the draft map. Rendering suggests a spelling and can lose contrasts. In the Elvish preset, /t h/ and /θ/ can both yield th. Keep authored IPA and proper names.

If a root adoption receipt is missing, check the receipt or use **Retry Same Request**. Retrying sends the original request even after paging.

Choose a fixed syllable count or range in **Forge**. Open **Phonotactics & weights** for the sample recipe. On narrow screens use **Edit phonology**. Lexicon search shows matches and total entries. Clear an empty search or retry a failed query. Evolve places changed words first. Filtering and paging affect only the view.

- **Forge** — Apply a preset, adjust consonants/vowels via the **IPA chart**, and configure **Orthography mappings** (e.g. `c → /k/`, `th → /θ/`, `ae → /ɛː/`, `ll → /ʎ/`) in **Phonology & Templates** so generated spellings stay distinct from underlying IPA. Save the phonology, open **Root Forge**, choose a syllable range, then generate roots and assign a concept. Clicking a candidate never overwrites manual scratchpad input (use **Send to scratchpad** explicitly with replace confirmation), and adoption is strictly bound to a visible on-page candidate. **Fill core lexicon** writes to the project.
- **Lexicon (pinned bottom pagination & fixed-width inspector)**: The table fits available viewport height with a pinned bottom pagination bar (session-preserved page-size mode, continuous `PageUp`/`PageDown` focus restoration, non-wrapping IPA cells, and progressive secondary-column hiding on narrow containers), and the right Contextual Inspector keeps a single fixed width across **Senses & Usage** and **Morphology (Trial)** without squeezing or shifting the main table. Edit lexemes and senses in place while preserving `LexemeId`/`SenseId`, prose, and frozen editions with one-click Undo.
- Unresolved occurrences keep their historical links and require review. Related Canon checks are unknown and require acknowledgment. Whole-word deletion appears as ∅ and triggers pronunciation watches before adoption. Empty pronunciations are excluded from homophone pairs. See the [Gate 1 review](../../phase-3b-step-12/evidence/GATE1_REVIEW.md).
- **Evolve** — The table separates direct hits from differences caused by replacing a rule. Open **Edit rule** to find natural classes, single segments and literature cases by term, sample or rule. Compatible rules also support read-only probability trials with a single-row 1–8 round switcher, paginated sample results, and preserved trial state across diff-table returns.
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

Choose a primary rule in **Evolve**. In a narrow window, click **Edit Rule** first. Expand **Probability & companions** for a trial of 1–8 rounds. Choosing a rule updates the usual draft. The trial uses that draft for round one. Trial settings and results stay in memory. Candidate adoption uses only the deterministic rule in the editor. In this preview, returning to the lexicon results resets the trial. Record the settings and samples first. Changing the rule, its vowel set or paused state, or leaving Evolve clears it.

1. Search for `pan` in the primary rule picker, choose **Final nasal loss** and expand **Probability & companions**. This rule targets only final `an`. With **Primary only**, `pan` can become `pa`.
2. Select **Retain vowel nasality**. Set the primary probability to `60` and the conditional probability to `25`. Each eligible position has a 15% chance of both, 45% of the primary alone and 40% of neither. The initial 100% values make the examples predictable. These are author settings.
3. Expand **Per round · Seed 42**, choose **Per site**, seed `2`, then **Run history**. With the original round key 1 you should see `pan → pã`, `dan → da` and `ka → ka`. Expand the first word to see the draws 30 and 22. The last word has no match. **Per round** shares one decision across all matches in a round.
4. Add **Initial stop devoicing**. It targets initial `da` in the actual output of the previous round. An earlier `dã` will escape it. The first round stays fixed. Reordering later rounds preserves their keys. Deleting and recreating a round gives it a new key.
5. Open **Evidence and rule** to check research limits, inspect the first rule, set the full joint replacement or edit later rules with one nonempty target. Under **Use my words**, enter one word per line with spaces between segments, e.g. `k i kʲ i`. The trial supports up to 32 words and 256 segments per word at each step. Insertions and parallel mappings are unsupported. See the [source index](../../CHANGE_EVIDENCE.md).

## 4. Watched passages, candidates, editions and backup

Open a frozen edition directly from the outline. Closing the reader returns focus to that edition in the list.

- **Inline Click-to-Bind, Watches & Canon Constraints**: Bound surface tokens appear directly inside prose with a subtle Camellia dashed underline; click any token to edit its lexeme/referent binding, click **+ Watch** to monitor selected attributes against observed baselines without fabricating missing IPA, or click **+ Add Canon** to attach orthogonal spelling or pronunciation constraints (all with one-click Undo). Splitting preserves `OccurrenceId`s, duplicating allocates fresh IDs, and ambiguous edits mark `Needs Review` instead of guessing nearest matches.
- **Guided Rule Builder, Temp `B` & Watched Passages**: Browse the 37 rules by term, sound or example. Use arrow keys to browse, Enter to commit to the draft and Escape to cancel. Choose **Back to lexicon results** after a trial to review the deterministic rule. Stage changes as **Temp Candidate B** to inspect exact monitored-attribute deltas in **Watched Passages**, then either **Discard Temp B** or **Adopt B into Formal A**.
- **Immutable Edition `E1` Book Reader (Non-Recursive `EditionFolioV1`)**: The button shows the next edition number. Click **Versions → Publish E1** for your first edition to pin an atomic, non-recursive folio excluding drafts and candidates, storing underlying IPA and frozen formal pronunciation side by side. Legacy pre-3B editions remain read-only with an explicit note and are never backfilled with live rules; formal undo across `E1` is rejected (`cannot_erase_published_revision`).
- **Repair a passage link**. Select the flagged word under the edited passage. Choose a matching excerpt and confirm. Occupied positions are excluded. If none remain, restore the word in the text. Replace or clear any retired sense. Use Undo to restore the previous link.
- **Standalone backup**. Choose **Versions → Backup** and a fresh filename on a local drive that supports hard links. Existing files and sidecars are protected. This copy includes saved private data. Save outstanding edits separately first. To test recovery, copy the single `.telysta` file into an empty folder and reopen it.
- **Second Independent Corpus (*Kalen*)**: In addition to `Apa`, `second_corpus_gate1.rs` verifies multi-step ordered rules (`a i -> eː` coalescence + `p -> 0 / * _ #` final stop loss) across `StageStart`, `After(R1)`, and `After(R2)` anchors.

Selecting Edit Text again returns to your draft. Save or cancel unsaved changes before editing another paragraph. Cancel returns focus to that paragraph’s edit button. Keyboard focus has a visible outline. With reduced motion enabled, control transitions and press scaling are disabled.
