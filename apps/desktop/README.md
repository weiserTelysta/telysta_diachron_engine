# Telysta Desktop Language Workbench

The Tauri workbench calls `telysta-application` for language previews, saved projects,
historical branches, vocabulary, names, and short scenes. The Rust application owns storage
and calls `telysta-core` for generation and analysis. Desktop operation needs no Python runtime.

The desktop uses a frameless window with drag space and window controls in the top bar.
Navigation follows the creation steps and uses local Material Symbols. [Icon sources and license](./web/assets/material-symbols/README.md)

## Commands

Command/response and event envelopes use `telysta-engine-api.v1`. The command names
below are Rust names; Tauri JavaScript arguments use camelCase, e.g. `runId` and
`blueprintJson`.

| Command | Purpose |
|---|---|
| `engine_info` | Reports the Rust runtime and `pythonRuntimeRequired: false`. |
| `run_demo(run_id, seed)` | Starts/resumes a technical demo; the same ID and seed are idempotent, a conflicting seed is rejected. Emits `engine://progress`. |
| `cancel_run(run_id)` | Cancels the demo and emits `engine://cancelled`. |
| `recover_pending_runs` | Restarts workers for recoverable demo runs. |
| `open_project(project_root)` | Opens an existing project through the application service. |
| `get_project_session(project_id)` | Reads its session. |
| `refresh_project(project_id)` | Reloads its session from storage. |
| `close_project(project_id)` | Closes its session. |
| `validate_blueprint(blueprint, blueprint_json)` | Supply exactly one input. Raw JSON retains numeric tokens and duplicate fields for Rust validation. |
| `preview_language(request_json)` | Computes bounded language generation, text analysis and a same-analysis manual in a blocking worker; no project access. |
| `language_creation_options(request_json)` | Returns the stateless Rust sound/profile/root-template catalog and editable author presets. |
| `finite_project(request_json)` | Creates/opens a finite formal local project, appends sound changes, changes spelling, saves samples, recovers and reads same-revision reports. |
| `render_speech(request_json)` | Reads an identified saved revision and renders a bounded, non-authoritative pronunciation plan and PCM16 WAV. |

The desktop interface generates a finite creative language, composes sentences,
swaps subject/object, adjusts number/tense/negation, analyzes actual text and downloads a
Markdown manual. Existing project and Blueprint tools are under a collapsed section.
Built-in Blueprint compiler capabilities remain `planned`. Finite formal projects use the same kernel
under ADR-015, described below and in the
[product plan](../../docs/PRODUCT_DEVELOPMENT_PLAN.md#22-当前执行队列).

## Try the language preview

The home screen lists recently opened or saved archives. Choose **开始创作** to select grammar, confirm a seed, choose sounds, compose an example and inspect the result. The seed starts at 1. Enter 0 to generate a random seed and record its actual value. From the result, **保存并继续创作** opens the archive form and **导出手册** downloads the manual. A saved preview project shows its locked grammar and sounds under **语言设置**.

Select **是非问句** in the sentence step to opt into preview request/report v5. Rust realizes a separate clause-final `ma` (Q) in both profiles and reads back the actual surface independently. The exported manual includes both the question and its matching statement. Question support is available in the stateless preview. Saving the ancestral settings continues to use the existing project grammar for its saved scenes.

Open **高级声音参数** to edit phonemes and root shapes in separate pages. **试算分布** asks Rust for the frequency table of the proposed configuration. **应用修改** validates and updates the unsaved design. **取消** or Escape restores the original draft. On a saved archive this dialog shows the locked sound parameters and available statistics.

After installing the native dependencies in the development guide:

```bash
cargo +1.88.0 run -p telysta-desktop --locked
```

Choose a grammar, confirm the seed, pick a sound preset, select **去写例句**, and click **生成结果** after setting the sentence. Open
**文本分析**, enter a sentence and click **分析句子**. With SOV and seed 42, the recommended **多样词根** gives
`sarib mebta satta`, while **经典词根** reproduces `kimu mati suta` (hunter-SG child-SG see-PRS).
The recommended preset has 13 out of 20 roots outside CVCV for this example. Open **词汇** to see
actual root shapes. C stands for a consonant and V for a vowel. A root shape describes the root
without grammatical endings. The currently supported root shapes start with a consonant.
Swapping roles changes which noun is the subject.
In **手册**, **导出语言说明** downloads the currently computed Markdown. Edits invalidate old output
and exports; stale responses cannot restore them. Results remain in memory only.

Headless core manual export:

```bash
cargo +1.88.0 run -p telysta-core --example language_preview --locked -- 42 > language-42.md
```

The UI uses request/report **v3** for the original finite generator and **v4** when
sound design is selected, with an explicit closed `profile` selection. Older
request/report v1 and v2 remain supported for the original agglutinative profile and
reject an added profile field. The original core identity report schema is
`telysta-language-preview.v1`, utterance schema is `telysta-preview-utterance.v1`.
`requestJson` contains `schemaVersion`, a canonical decimal **string** `rootSeed`,
typed `meaning` and optional `analyzeText`. Unknown/duplicate fields and unknown enums
are rejected; input is bounded to 8192 bytes and analyzed text to 256 bytes.
See the application integration tests for executable request examples. Request meaning
is validated even if an analysis is also requested; an analysis gap preserves the valid
generated sentence and never claims a successful parse. None of these reports is a
project file or a Genesis artifact.

Profile `telysta-preview-agglutinative.v1` has 16 noun roots, 4 predicates, CVCV roots,
S (O) (NEG) V, PL `-mi`, PST `-ta`, NEG `nu`, SG/PRS zero exponents. All subjects must
be animate. These are explicitly chosen creative restrictions, not empirical laws.
Requests v1–v4 cover statements. Preview v5 adds polar questions. Preview profiles have no reference resolution or free translation.
This restriction describes the isolated preview. Saved projects can explicitly
enable the bounded reference layer described under Names and short scenes below.
The second profile `telysta-isolating-svo.v1` uses `NP(S) [ta:PST] [nu:NEG] V [NP(O)]`,
with NP `N [mu:PL]`. PL/PST are real independent words, while SG/PRS zero contributions
stay on the head word. It has an independent versioned RNG path and generated roots;
changing profiles does not convert an existing language. Current pronunciation, grammar,
word-domain sound changes and the manual come from the same Rust kernel.
Author-selected sound history is described below.

## Ordered sound-change preview

Version 1 stays supported and rejects sound-change fields. V2 and V3 require
`soundChanges` (ordered IDs) and `spellingMode` (`Phonemic` or
`Conservative`) alongside the existing input fields. Supported IDs:

- `IntervocalicVoicing`: voiceless oral stops voice between vowels within a word.
- `FinalFrontVowelLoss`: word-final high front vowels delete; final /u/ is unaffected.
- `SibilantStopMerger`: alveolar fricatives become /t/ and may produce homophony.

Each is an explicitly author-selected creative transformation. UI provides three ordered
steps; the Rust request accepts at most eight. Each step matches its input snapshot,
can cross morpheme boundaries, and never crosses word boundaries. The whole finite
paradigm is validated before a new language value is returned; a word losing every
vowel causes the entire request to fail. There is no hidden repair or partial mutation.

Current pronunciation, inherited spelling, segment effects and morpheme/source positions
stay distinct. Conservative spelling retains ancestral words even when pronunciation
changes. The analyzer uses the selected orthography and returns `ambiguous_surface`
when more than one valid meaning remains after grammar validation; it cannot use the
requested generated sentence as an answer key. It does not perform referential or
contextual disambiguation.

Core history identity is `telysta-preview-history.v1` and evolved utterances use
`telysta-preview-utterance.v2`. Rule order and spelling mode affect the preview digest.
Reports show the ancestral sentence, current forms and an actual recomputation check.
The manual projects the same lexicon, paradigms and per-word rule trace. This is
in-memory replay of a selected rule sequence, not persisted project-event replay,
social simulation or evidence of historical naturalness. Grammar remains inherited;
speaker-driven morphological reanalysis and actual historical dates are not modeled.

Local checks:

```bash
cargo +1.88.0 test --workspace --locked
node --test --test-isolation=none apps/desktop/tests/*.test.cjs
cargo +1.88.0 build -p telysta-application --example preview_report --locked
python scripts/check_language_preview_browser.py
```

The optional last command needs Playwright and Chrome in a separate tool environment.
It drives the shipped page using the real Rust application report over stdio, checks
download bytes and saves screenshots under `target/language-preview-browser/`.
This verifies Chromium behavior, not native Tauri IPC/WebKit downloads or other platforms;
those require an actual desktop run. No hosted service or remote computation is used.

## Demo recovery boundary

The demo stores a `telysta-demo-checkpoint.v1` payload inside a checksum-protected
`telysta-desktop-demo-checkpoint.v1` envelope. Consecutive revisions alternate between
two application-data slots, with temporary-file replacement. Loading validates schema,
checksum and core checkpoint invariants, then chooses the highest valid revision.
If no slots exist it starts empty; if slots exist but none is valid it returns an error.
A surviving valid slot can recover an interrupted write to the other slot.

This is a technical demo, not the production language history or JobStore format.
Opening/refreshing real projects can perform recovery or rebuild the derived index;
these operations are not guaranteed to make no disk writes. See the
[current architecture](../../docs/architecture/CURRENT.md) and
[project storage contract](../../docs/PROJECT_STORAGE_V1.md).

## Local development

Use the exact toolchain, native dependencies and local verification commands in the
[development guide](../../docs/DEVELOPMENT_SETUP.md). The old desktop spike's test counts
and platform claims are historical, not evidence for the current checkout.


## Local creative project

The **语言分支** controls fork an exact saved revision of the current branch and
select an existing branch. Enter a creative reason before either operation.
Each branch continues its own sound changes and spelling; shared ancestry and
original samples remain intact. The first fork explicitly upgrades finite storage
to v2; older readers reject it. Opening an unbranched v1 project does not upgrade it.
The manual includes branch/source heads and nearest common ancestors. In **对照同源分支**,
choose another saved branch, then **对照词句与读音**. The current meaning is realized
in the current branch, comparison branch and actual nearest common ancestor. Each
card separates spelling, actual phones and independent text analysis. Root rows
retain typed lexeme identities even after a merger; full sentence morphology and
rule evidence are expandable. **导出对照 .md** downloads the same Rust report, including
complete generated evidence when independent reading is ambiguous. This query does
not select a branch, upgrade storage, change samples or submit a write. Editing
inputs, selecting another comparison branch or reopening invalidates the result.

The new read-only envelope `telysta-finite-project-request.v2` accepts only
`compareBranches {projectRoot, expectedAuthority, otherBranch, meaning}` with
`query:null`; a stale authority requires reopening. Its response.v3 carries
`comparison`. Existing open/recover/submit envelopes stay v1, including v2 typed
branch commands inside submit. These envelope versions do not change storage.

The **创作档案** panel creates the ancestral language from the selected profile and seed in an empty local
folder. Click **打开项目** to reopen the folder; **回到预览** closes the view without
removing the saved project. Its profile and seed are fixed after creation and restored
from the saved root when opened. Use an explicit creative reason to append one of the
supported sound changes or save a spelling policy. The saved chain is authoritative;
the independent preview controls are hidden while a project is open.

**预览音变影响** and **预览拼写影响** calculate a candidate using the existing Rust
transaction, then compare the current sentence, saved samples and typed lexemes.
Spelling, actual pronunciation and independent surface readings remain separate;
unknown author text stays unresolved. **确认并保存此修改** submits exactly the inspected
request through the existing durable intent/CAS path. Changing inputs, reopening,
or cancelling invalidates that candidate. **导出影响报告** exports the same Rust
evidence. A concurrent save makes the original authority stale and requires a fresh
preview. The **作者确认的影响** section compares the original source analysis and
linked intent separately. Unresolved spelling stays unresolved; a linked lexeme
shows its actual root and other homophone/homograph identities, while a linked
Meaning is realized and independently analyzed using that confirmation's own
Meaning. Neither is a pronunciation or interpretation of the original unknown
text. Revoked records stay in the project journal, outside the active impact list.
This editor does not compile general author form constraints.

The read-only `telysta-finite-project-request.v3` accepts only
`previewChange {projectRoot, request, meaning}` with `query:null`. The closed typed
request must append sound changes or set spelling, without workspace edits. Its
response.v4 carries `impact` (v1 without canon history; v2 with canon history,
including an empty active list after all revocations), the exact proposed request
and its hash, source authority/branch, before/after heads, samples, lexemes and
Markdown. The client rejects a missing or downgraded canon impact section. A new
confirmation/revocation also invalidates the authority, even without a language
head change. Preview publishes no project objects or ledger entry. Existing submit
still uses envelope v1 and retains its original storage format and semantics.

**保存当前意义** stores a typed generation request; **保存输入原文** preserves the exact
text from the analysis field. Source revision/results stay intact; current generation
or independent text analysis is shown separately. An annotation cannot repair a gap
or disambiguate homophones. These samples are not automatically AuthorCanon.
The exported Markdown binds project/language/head/state/authority and includes readable
source/current sentences with their segmentation, gloss and evidence.

The raw envelope is `telysta-finite-project-request.v1`:

```json
{"schemaVersion":"telysta-finite-project-request.v1","action":{"kind":"open","projectRoot":"/home/you/Languages/world"},"query":null}
```

`action` is `open`, `recover`, or `submit` (the latter also carries a closed typed
`FiniteRequest`). Only `open` accepts a non-null query `{meaning,analyzeText}`. Submit
returns a durable receipt before a separate read-only sentence query. Unconfirmed
full requests are persisted locally before IPC and retried with the original key;
unknown outcomes require recovery rather than a new-key write. No API key is stored
there. Keep a local backup of project folders; no cloud service is required.

Only Linux local process-crash behavior has been tested. Other platforms reject
finite writes until their publication primitives are verified. This is not a
power-loss/network-filesystem guarantee. Existing legacy projects are preserved and
require their existing reader; finite loading never invents a migration.

```bash
cargo +1.88.0 build -p telysta-application --example finite_project --example preview_report --example speech_report --example creation_options --locked
python scripts/check_finite_project_browser.py --chrome /usr/bin/google-chrome
python scripts/check_sound_design_browser.py --chrome /usr/bin/google-chrome
```

The browser task runs the actual shipped page against Rust over stdio, exercising
create→sample→impact preview/confirm→close/reopen→identical manual→spelling→saved branches→three-way comparison with exact export and stale invalidation. It is distinct from a
native Tauri IPC/WebKit/download test and a real author usability study.


## Source-bound author confirmation

In **作者确认**, read the saved source catalog, select material, and explicitly
choose unresolved spelling, an existing typed lexeme, or a supported Meaning.
Enter a reason and confirm. Reopening preserves the original source, decision
context and current derived analysis separately. A linked lexeme/Meaning does not
give an unknown source spelling pronunciation or make it analyzable. Revoke with
a reason before removing an active source or confirming it again; previous
decisions remain in the journal and exported manual.

The read-only envelope v4 `inspectCanon {projectRoot, expectedAuthority}` returns
response.v5 with `telysta-author-canon.v1`. Inspection does not upgrade storage.
Actual first confirmation uses command.v3 with explicit expectedBranch, upgrades
samples to v2 and ledger/manifest to v3, and leaves language history versions
independent. Subsequent writes use v3 even after all confirmations are revoked.
Pre-canon v1/v2 bytes remain unchanged; exact old-key retries retain their result.
Submit/open/recover envelopes remain v1. Pending canon writes use the existing
durable full-request retry/recovery path. These are author intent records, not
new lexical entries, aliases, grammatical rules or guessed pronunciation.

## Configured sound design in the Rust interface

ADR-016 adds explicit new roots with non-null `RootSpec.generation`: a strict
`telysta-sound-design.v1` map of allowed typed `phonemes` and `rootShapes`, each
with integer relative weights 1–16. Omitted sounds are excluded from ancestral
generation; the selected grammar's complete forms must also fit. Roots support
CV, CVC, CVCV, CVCCV and CVCVC. These are root templates, not inferred syllables.
Weights affect the bounded selection of 20 distinct roots, not exact text quotas.

Configured creation and successors before explicit lexical activation use command.v4; successors explicitly
name the expected active branch, including `main` before branching. Saved
manifest/authority/ledger.v4, history/proof.v3 and dependencies.v2 retain the
actual parameters and replay the configured generator. Canon and branches remain
independent state; samples become v2 only after a real confirmation. Existing
projects keep their original bytes and generator. There is no implicit upgrade.

Stateless preview request.v4 requires `profile` and `generation`, returning
report.v4 with actual sound counts, grammar requirements and a matching manual.
Formal open/submit/recover still use envelope.v1 and return response.v6 with
`writeContext {commandSchema, hasCanonHistory}` and `soundDesign`. Display failure
preserves the confirmed receipt and write context. Read-only inspection,
comparison and impact retain their existing response envelopes.

Select **声韵与词根构型** above Seed. **精灵语 · 流音与多样词根** includes five root templates
and moderate sound weights. **精灵语原版 · 开放词根** keeps the earlier CV/CVCV parameters.
**高级声音参数** exposes the allowed sounds, integer weights, and root templates. Preset
labels follow exact parameter matches, and projects store the actual parameters. **经典词根**
uses CVCV. The lexicon shows its actual ancestral template counts. The manual includes
the matching counts, paradigm evidence and examples.

**创建祖语项目** saves the chosen sounds and seed. Preview sound changes are explored
in memory; append them in the saved project's history to retain them. Opening a
project restores and locks its ancestral settings. Closing returns to the unsaved
draft, including unfinished weights. Configured writes use the existing durable
pending/retry/CAS workflow and remain v4 after canon or branch read queries.

The catalog accepts only `telysta-language-creation-options-request.v1` with
`schemaVersion`; it accepts no path, seed, preset name or generation override.
Its response.v1 contains the actual core sound features and grammatical sound
requirements, root templates, bounds, default parameters and both complete
presets. The Tauri command and stdio adapter call the same application use case.
Chromium/Rust tasks and native build checks do not establish native IPC validation.

## Extensible saved vocabulary

For an opened project, **预览启用可扩充词汇** makes an explicit command5 proposal;
confirm it to enter the full vocabulary workspace. New nouns accept current typed
phones, material/head compounds or subject-participant nominalization. Existing
noun owners can gain independent senses. Rust prepares IDs, validates the pure
candidate and computes complete forms; confirmation submits that exact request
through the same durable pending/retry path. Reading a catalog does not upgrade a
legacy project. The complete response7 is never sent to the old fixed-vocabulary
composer, and the actual write context remains command5 on an inactive old branch.

Compose with senses or productive expressions, generate and independently analyze
text, save either typed meanings or raw text, inspect separate source/current
readings and author intent, revoke confirmation, compare real branch/LCA gaps and
export the matching Rust manual. Dictionary entries retain all senses and full
SG/PL; predicate PRS/PST keep actual word boundaries. Input edits and late replies
invalidate candidates/exports; direct DOM value changes are also checked before
using a result. An unknown submit outcome retains the original JSON across reload.

Same-label senses show Rust definition summaries and display-only catalog ordinals;
selection shows complete definitions and exact identity/source details. Owner choices
list all their senses; canon intent also distinguishes definitions. Actual option
values stay typed references; ordinals are never saved as semantic identities.

Final v2 checks pass 61 JS tests, four Chromium author tasks with 192 actual Rust
calls and Linux native build. The existing browser/Python checks passed on v1.
Independent AI review accepts the bounded v2 Web slice after reproducing and closing
the same-label selection finding, with 61 JS tests and 26 real-Rust browser assertions.
Its v1 grammar/legacy-input/stale/export checks are recorded separately. Chromium uses a real
Rust stdio bridge, so these checks do not establish native IPC or human usability.

```bash
cargo +1.88.0 build --locked -p telysta-application --example finite_project --example preview_report --example creation_options
.venv/bin/python -I scripts/check_lexical_browser.py --chrome /path/to/chrome
```

The command is run from repository root. New artifacts are written under
`target/lexical-browser/`; no Python language generator or alternate writer is used.

## Names and short scenes

The full Rust read6/response8 application is independently accepted; the thin
scene workspace is implemented and undergoing browser verification and its own
independent review. Open a project and choose **进入名字、指称与短场景工作区**.
This read does not enable a layer or upgrade the saved format. Existing format6
projects open directly in this workspace. Commands follow the actual write context;
explicit world declarations, scene saves or reference activation perform the first
command6 upgrade. A missing complete client fails closed.

World individuals, name forms and speaker/addressee roles have separate controls.
Create individuals and words, explicitly enable the desired layers and optional
role-word pair, then select an independent context and compose. Name associations
are explicit and may be many-to-many. Dictionary peers include ordinary full forms,
names and current role words. Generating a sentence does not establish a unique
inverse reading. Same-label choices include definitions and display ordinals while
option values remain actual Rust identities.

Capture text or meaning and its context into scene lines. Reordering retains line
identity; replacing a line's input or context creates a fresh source. Existing
sources retain their exact ID/hash and original context. Current line removal does
not erase historical scenes or retained sources. Read a selected historical scene
to see its ordered original/current evaluations. Source context can be explicitly
loaded into the editor; it is never inferred from author intent.

Confirmations show original input, current evaluation using the original context,
and independent author intent separately. Typed sources confirm their exact original
request; raw sources can be explicitly associated with a new independent intent.
Revoke before changing an active confirmation. All scene-workspace modifications
use a complete candidate and commit its exact reviewed request through the existing
durable pending/recovery/retry path. Editing or switching projects invalidates stale
candidates and exports. Branch comparisons use the original input at the actual
current/other/LCA heads; missing layers and names remain gaps.

```bash
.venv/bin/python -I scripts/check_reference_browser.py --chrome /path/to/chrome
```

Build the same three Rust stdio examples listed above first. Artifacts are kept in
`target/reference-browser/`. Browser checks include real commits with lost replies,
page reload and exact retry; they do not establish native IPC/download, cross-platform
installation, full grammar coverage or human usability. Basic audio remains deferred
and does not consume the full reference relation.

## Deferred basic offline speech experiment

With a saved project open and the sentence current, click **基础合成试听**, then
**导出 WAV** to keep the audio. This is basic source-filter approximation, not a
natural voice or measured intelligibility. It supports the finite typed inventory,
including /b d g/ introduced by the built-in history. It reads actual current phones,
not spelling: conservative orthography does not restore deleted vowels in audio.
Editing invalidates playback/export and suppresses late responses. If playback is
blocked or no device is available, the valid WAV remains downloadable.

The closed request `telysta-basic-speech-request.v1` specifies `projectRoot`, typed
`projectId/languageId/historyHead/stateSemanticHash`, and `input` as `meaningRequest`
or `surfaceText`. Only a supported generation or unique text analysis can produce
a plan. There is no arbitrary plan, voice, text-to-IPA or provider override. The reply
contains the bound revision, sentence, plan, WAV bytes and SHA256. This query does not
modify the saved project. Explicit older heads remain readable in the Rust use case;
the current UI button reads the displayed current generated sentence.

The optional `--with-audio` browser task verifies software playback, WAV download/hash and stale
audio. Audio production is deferred; phonology and actual pronunciation remain required. Local ALSA physical playback was attempted but its default device could not
open; no human intelligibility/naturalness result is claimed. Native media behavior
still needs a real Tauri/WebKit task.
