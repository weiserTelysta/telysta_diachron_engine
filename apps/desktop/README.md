# Telysta Desktop Language Workbench

The Tauri shell uses `telysta-application` for existing project sessions and Blueprint
inspection, plus an isolated language preview. The application owns its private storage runtime. The separate Rust demo
still calls `telysta-core`; neither path launches a Python sidecar.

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
| `finite_project(request_json)` | Creates/opens a finite formal local project, appends sound changes, changes spelling, saves samples, recovers and reads same-revision reports. |
| `render_speech(request_json)` | Reads an identified saved revision and renders a bounded, non-authoritative pronunciation plan and PCM16 WAV. |

The default Rosé Pine interface generates a finite creative language, composes sentences,
swaps subject/object, adjusts number/tense/negation, analyzes actual text and downloads a
Markdown manual. Existing project and Blueprint tools are under a collapsed section.
Built-in Blueprint compiler capabilities remain `planned`; the finite creative profiles
does not compile arbitrary Blueprints. Finite formal projects now use the same kernel
under ADR-015, described below and in the
[product plan](../../docs/PRODUCT_DEVELOPMENT_PLAN.md#22-当前执行队列).

## Try the language preview

After installing the native dependencies in the development guide:

```bash
cargo +1.88.0 run -p telysta-desktop --locked
```

Select a **语言结构方案**, click **生成语言**, change the sentence selectors, then generate again. Enter a sentence
under **试着读懂一句话** and click **分析句子**. Seed 42 yields `kimu mati suta`
(hunter-SG child-SG see-PRS); swapping roles changes which noun is the subject.
**导出语言说明** downloads the currently computed Markdown. Edits invalidate old output
and exports; stale responses cannot restore them. Results remain in memory only.

Headless core manual export:

```bash
cargo +1.88.0 run -p telysta-core --example language_preview --locked -- 42 > language-42.md
```

The UI uses request/report **v3**, with an explicit closed `profile` selection. Older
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
Both profiles exclude reference resolution, questions and free translation.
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
cargo +1.88.0 build -p telysta-application --example finite_project --example preview_report --example speech_report --locked
python scripts/check_finite_project_browser.py --chrome /usr/bin/google-chrome
```

The browser task runs the actual shipped page against Rust over stdio, exercising
create→sample→append→close/reopen→identical manual→spelling→saved branches→three-way comparison with exact export and stale invalidation. It is distinct from a
native Tauri IPC/WebKit/download test and a real author usability study.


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
