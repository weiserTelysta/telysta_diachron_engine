<script lang="ts">
  import Button from '../components/Button.svelte';
  import ChipToggle from '../components/ChipToggle.svelte';
  import Icons from '../components/Icons.svelte';
  import SegmentedControl from '../components/SegmentedControl.svelte';
  import StatusBadge from '../components/StatusBadge.svelte';
  import TextInput from '../components/TextInput.svelte';
  import { t, type UiLocale } from '../lib/i18n';
  import {
    ipc,
    type GeneratedRootCandidate,
    type PhonologyProfile,
    type PhonologyStylePreset,
    type ProjectSnapshot,
    type ReferenceCatalog,
    type RootGenerationReport,
    type ScratchpadInputMode,
    type ScratchpadPreviewReport,
    type SegmentationMode,
  } from '../lib/ipc';

  interface Props {
    locale: UiLocale;
    snapshot: ProjectSnapshot;
    catalog: ReferenceCatalog;
    onSavePhonology: (profile: PhonologyProfile) => void;
    onAutoSeedCore: (seed: number, count: number, minSyl: number, maxSyl: number) => void;
    onAdoptGeneratedRoot: (spelling: string, ipa: string, zh: string, en: string, pos: string) => void;
  }

  let {
    locale,
    snapshot,
    catalog,
    onSavePhonology,
    onAutoSeedCore,
    onAdoptGeneratedRoot,
  }: Props = $props();

  const copy = $derived(t(locale));

  // Editable phonology draft synced from snapshot
  let consonants = $state<string[]>([]);
  let vowels = $state<string[]>([]);
  let templates = $state<string[]>([]);
  let forbiddenRaw = $state('');
  let forbidIdentical = $state(true);
  let segMode = $state<SegmentationMode>('greedy_longest_first');
  let orthMap = $state<Record<string, string>>({});
  let customSymbol = $state('');

  let syncedRev = '';
  $effect(() => {
    if (snapshot.currentRevision !== syncedRev) {
      syncedRev = snapshot.currentRevision;
      consonants = [...snapshot.phonology.consonants];
      vowels = [...snapshot.phonology.vowels];
      templates = [...snapshot.phonology.syllableTemplates];
      forbiddenRaw = snapshot.phonology.forbiddenSequences.join(', ');
      forbidIdentical = snapshot.phonology.forbidIdenticalAdjacent;
      segMode = snapshot.phonology.segmentationMode;
      orthMap = { ...snapshot.phonology.orthographyMap };
    }
  });

  // Root Forge state
  let seedStr = $state('42');
  let genCountStr = $state('18');
  let sylRange = $state<'1-2' | '1-3' | '2-3'>('1-2');
  let report = $state<RootGenerationReport | null>(null);
  let selectedCandidate = $state<GeneratedRootCandidate | null>(null);
  let selectedConceptId = $state<number>(1);

  // Selected style preset in compact dropdown (applied explicitly on click)
  let selectedPresetId = $state<string>('');
  $effect(() => {
    if (!selectedPresetId && catalog.stylePresets.length > 0) {
      selectedPresetId = catalog.stylePresets[0].id;
    }
  });
  const selectedPreset = $derived(
    catalog.stylePresets.find((p) => p.id === selectedPresetId) ?? null,
  );

  // Instant Scratchpad state (B03B — unified backend segmentation + explicit mode)
  let scratchInput = $state('');
  let scratchMode = $state<ScratchpadInputMode>('spelling');
  let scratchReport = $state<ScratchpadPreviewReport | null>(null);

  const scratchModeOptions = $derived([
    { value: 'spelling', label: copy.scratchModeSpelling },
    { value: 'ipa', label: copy.scratchModeIpa },
  ]);

  const ALL_TEMPLATE_CHOICES = ['CV', 'CVC', 'V', 'VC', 'CCV', 'CVV'];

  const segOptions = $derived([
    { value: 'greedy_longest_first', label: copy.phonSegGreedy },
    { value: 'explicit_space_separated', label: copy.phonSegSpace },
  ]);

  const sylOptions = [
    { value: '1-2', label: '1–2' },
    { value: '1-3', label: '1–3' },
    { value: '2-3', label: '2–3' },
  ];

  const uncoveredConcepts = $derived.by(() => {
    const covered = new Set(
      snapshot.senses
        .filter((s) => !s.retired)
        .map((s) => (s.glosses.en ?? '').trim().toLowerCase())
        .filter(Boolean),
    );
    return catalog.swadesh100.filter((c) => !covered.has(c.en.toLowerCase()));
  });

  $effect(() => {
    if (uncoveredConcepts.length > 0 && !uncoveredConcepts.some((c) => c.id === selectedConceptId)) {
      selectedConceptId = uncoveredConcepts[0].id;
    }
  });

  function applyStylePreset(preset: PhonologyStylePreset) {
    consonants = [...preset.consonants];
    vowels = [...preset.vowels];
    templates = [...preset.syllableTemplates];
    forbiddenRaw = preset.forbiddenSequences.join(', ');
    orthMap = { ...preset.orthographyMap };
    saveCurrentPhonology();
  }

  function toggleItem(list: string[], sym: string): string[] {
    return list.includes(sym) ? list.filter((x) => x !== sym) : [...list, sym];
  }

  function addCustom(target: 'c' | 'v') {
    const sym = customSymbol.trim();
    if (!sym) return;
    if (target === 'c' && !consonants.includes(sym)) {
      consonants = [...consonants, sym];
    } else if (target === 'v' && !vowels.includes(sym)) {
      vowels = [...vowels, sym];
    }
    customSymbol = '';
  }

  function saveCurrentPhonology() {
    onSavePhonology({
      consonants: [...consonants],
      vowels: [...vowels],
      syllableTemplates: templates.length > 0 ? [...templates] : ['CV'],
      forbiddenSequences: forbiddenRaw
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean),
      forbidIdenticalAdjacent: forbidIdentical,
      orthographyMap: { ...orthMap },
      segmentationMode: segMode,
    });
  }

  function parseSylBounds(): [number, number] {
    if (sylRange === '1-3') return [1, 3];
    if (sylRange === '2-3') return [2, 3];
    return [1, 2];
  }

  async function runGenerateRoots() {
    const seed = Number.parseInt(seedStr, 10) || 42;
    const count = Math.max(1, Math.min(100, Number.parseInt(genCountStr, 10) || 18));
    const [minSyllables, maxSyllables] = parseSylBounds();
    report = await ipc.generateRootCandidates({
      seed,
      count,
      minSyllables,
      maxSyllables,
      maxAttempts: count * 60,
    });
    selectedCandidate = report.candidates[0] ?? null;
  }

  function runAutoSeed() {
    const seed = Number.parseInt(seedStr, 10) || 42;
    const count = Math.max(1, Math.min(100, Number.parseInt(genCountStr, 10) || 18));
    const [minSyl, maxSyl] = parseSylBounds();
    onAutoSeedCore(seed, count, minSyl, maxSyl);
  }

  function adoptSelectedRoot() {
    if (!selectedCandidate) return;
    const concept = catalog.swadesh100.find((c) => c.id === selectedConceptId);
    onAdoptGeneratedRoot(
      selectedCandidate.spelling,
      selectedCandidate.ipaSpaced,
      concept?.zh ?? '',
      concept?.en ?? '',
      concept?.pos ?? 'noun',
    );
    if (report) {
      const remaining = report.candidates.filter((c) => c.spelling !== selectedCandidate?.spelling);
      report = { ...report, candidates: remaining };
      selectedCandidate = remaining[0] ?? null;
    }
  }

  // Live Scratchpad preview via unified backend `preview_scratchpad_word` (Step 5 / B03B)
  let scratchSeq = 0;
  $effect(() => {
    const raw = scratchInput.trim();
    const mode = scratchMode;
    const _rev = snapshot.currentRevision;
    void _rev;
    const seq = ++scratchSeq;
    if (!raw) {
      scratchReport = null;
      return;
    }
    void (async () => {
      try {
        const rep = await ipc.previewScratchpadWord(raw, mode);
        if (seq === scratchSeq) {
          scratchReport = rep;
        }
      } catch {
        if (seq === scratchSeq) {
          scratchReport = null;
        }
      }
    })();
  });
</script>

<header class="page-header compact-header">
  <h1 class="serif-title">{copy.navPhonology}</h1>
</header>

<div class="forge-layout">
  <!-- Left Column: Open Phonology Studio (B01) -->
  <section class="studio-card">
    <div class="preset-dropdown-row">
      <label class="preset-select-wrap">
        <span class="block-label">{copy.phonPresetSelectLabel}</span>
        <div class="preset-controls">
          <select class="seg-select" bind:value={selectedPresetId}>
            {#each catalog.stylePresets as preset}
              <option value={preset.id}>
                {locale === 'zh-CN' ? preset.nameZh : preset.nameEn} ({preset.consonants.length}C · {preset.vowels.length}V)
              </option>
            {/each}
          </select>
          <Button
            variant="tinted"
            size="md"
            disabled={!selectedPreset}
            onclick={() => selectedPreset && applyStylePreset(selectedPreset)}
          >
            {copy.phonPresetApplyBtn}
          </Button>
        </div>
      </label>
      {#if selectedPreset}
        <p class="preset-brief">
          {locale === 'zh-CN' ? selectedPreset.descZh : selectedPreset.descEn}
        </p>
      {/if}
    </div>

    <div class="divider"></div>

    <div class="field-block">
      <div class="block-label">{copy.phonConsonantsLabel}</div>
      <div class="chip-wrap">
        {#each consonants as c}
          <ChipToggle
            label={c}
            ipa
            checked={true}
            onclick={() => (consonants = toggleItem(consonants, c))}
          />
        {/each}
      </div>
    </div>

    <div class="field-block">
      <div class="block-label">{copy.phonVowelsLabel}</div>
      <div class="chip-wrap">
        {#each vowels as v}
          <ChipToggle
            label={v}
            ipa
            checked={true}
            onclick={() => (vowels = toggleItem(vowels, v))}
          />
        {/each}
      </div>
    </div>

    <div class="custom-add-row">
      <div class="custom-input">
        <TextInput
          id="custom-phoneme"
          label={copy.phonAddCustomPlaceholder}
          bind:value={customSymbol}
          placeholder="kʰ / ʃ / t͡ʃ / ƛ"
          ipa
        />
      </div>
      <Button variant="secondary" size="md" onclick={() => addCustom('c')}>
        {copy.phonAddCBtn}
      </Button>
      <Button variant="secondary" size="md" onclick={() => addCustom('v')}>
        {copy.phonAddVBtn}
      </Button>
    </div>

    <div class="field-block">
      <div class="block-label">{copy.phonTemplatesLabel}</div>
      <div class="chip-wrap">
        {#each ALL_TEMPLATE_CHOICES as tmpl}
          <ChipToggle
            label={tmpl}
            checked={templates.includes(tmpl)}
            onclick={() => (templates = toggleItem(templates, tmpl))}
          />
        {/each}
      </div>
    </div>

    <div class="two-col-controls">
      <TextInput
        id="forbidden-seq"
        label={copy.phonForbiddenLabel}
        bind:value={forbiddenRaw}
        placeholder="pp, tt, kk"
        mono
      />
      <label class="field-block">
        <span class="block-label">{copy.phonSegModeLabel}</span>
        <select class="assign-select" bind:value={segMode}>
          {#each segOptions as opt}
            <option value={opt.value}>{opt.label}</option>
          {/each}
        </select>
      </label>
    </div>

    <div class="footer-row">
      <ChipToggle
        label={copy.phonForbidDoubles}
        checked={forbidIdentical}
        onclick={() => (forbidIdentical = !forbidIdentical)}
      />
      <Button variant="primary" size="md" onclick={saveCurrentPhonology}>
        {copy.phonSaveBtn}
      </Button>
    </div>
  </section>

  <!-- Right Column: Controlled Root Forge + 100 Core Concepts + Instant Scratchpad (B01B + B03B) -->
  <div class="right-stack">
    <section class="studio-card">
      <div class="forge-head">
        <h2 class="card-heading">{copy.forgeTitle}</h2>
        <StatusBadge
          tone="brand"
          label={`${catalog.swadesh100.length - uncoveredConcepts.length} / ${catalog.swadesh100.length}`}
        />
      </div>

      <div class="forge-controls">
        <TextInput id="forge-seed" label={copy.forgeSeedLabel} bind:value={seedStr} mono />
        <TextInput id="forge-count" label={copy.forgeCountLabel} bind:value={genCountStr} mono />
        <div class="field-block">
          <div class="block-label">{copy.forgeSylLabel}</div>
          <SegmentedControl
            options={sylOptions}
            bind:value={sylRange}
            ariaLabel={copy.forgeSylLabel}
          />
        </div>
      </div>

      <div class="forge-actions">
        <Button variant="tinted" size="md" onclick={runGenerateRoots}>
          <Icons name="sparkle" size={14} />
          <span>{copy.forgeGenerateBtn}</span>
        </Button>
        <Button variant="primary" size="md" onclick={runAutoSeed}>
          <Icons name="plus" size={14} />
          <span>{copy.forgeAutoSeedBtn}</span>
        </Button>
      </div>

      {#if report}
        <div class="report-meta">
          <StatusBadge
            tone={report.status === 'completed'
              ? 'ok'
              : report.status === 'space_exhausted'
                ? 'warn'
                : 'compare'}
            label={report.status === 'completed'
              ? copy.forgeStatusCompleted
              : report.status === 'space_exhausted'
                ? copy.forgeStatusSpace
                : copy.forgeStatusBudget}
          />
          <span class="attempts-txt">
            {report.candidates.length}/{report.requested} · {report.attemptsUsed} draws
          </span>
        </div>

        <div class="candidate-grid">
          {#each report.candidates as cand}
            <button
              type="button"
              class={['cand-pill', selectedCandidate?.spelling === cand.spelling && 'selected']}
              onclick={() => {
                selectedCandidate = cand;
                scratchMode = 'ipa';
                scratchInput = cand.ipaSpaced;
              }}
            >
              <strong>{cand.spelling}</strong>
              <span class="ipa-text">/{cand.ipaSegments.join('')}/</span>
            </button>
          {/each}
        </div>

        {#if selectedCandidate && uncoveredConcepts.length > 0}
          <div class="assign-bar">
            <label class="assign-select-wrap">
              <span>{copy.forgeAssignConceptLabel}</span>
              <select class="assign-select" bind:value={selectedConceptId}>
                {#each uncoveredConcepts as c}
                  <option value={c.id}>
                    #{c.id} · {c.zh} / {c.en} ({c.pos})
                  </option>
                {/each}
              </select>
            </label>
            <Button variant="primary" size="md" onclick={adoptSelectedRoot}>
              {copy.forgeAdoptRootBtn} ({selectedCandidate.spelling})
            </Button>
          </div>
        {/if}
      {/if}
    </section>

    <!-- Instant Sound-Change Scratchpad (B03B) -->
    <section class="studio-card">
      <div class="scratch-head">
        <h2 class="card-heading">{copy.scratchpadTitle}</h2>
        <SegmentedControl
          options={scratchModeOptions}
          bind:value={scratchMode}
          ariaLabel={copy.scratchpadTitle}
        />
      </div>

      <div class="scratch-rule-bar">
        {#if snapshot.stageRules[0]}
          <span class="rule-label">{copy.scratchpadActiveRule}:</span>
          <code class="rule-code">{snapshot.stageRules[0].ruleSource}</code>
          {#if !snapshot.stageRules[0].active}
            <StatusBadge tone="muted" label={copy.scratchRulePaused} />
          {/if}
        {:else}
          <span class="rule-label">{copy.scratchpadNoRule}</span>
        {/if}
        <div class="sample-pills">
          <span class="sample-lbl">{copy.scratchpadTrySample}:</span>
          <button
            type="button"
            class="mini-sample"
            onclick={() => {
              scratchMode = 'spelling';
              scratchInput = 'apa';
            }}>apa</button
          >
          <button
            type="button"
            class="mini-sample"
            onclick={() => {
              scratchMode = 'spelling';
              scratchInput = 'upu';
            }}>upu</button
          >
          <button
            type="button"
            class="mini-sample"
            onclick={() => {
              scratchMode = 'spelling';
              scratchInput = 'shapa';
            }}>shapa</button
          >
        </div>
      </div>

      <div class="scratch-row">
        <div class="scratch-input">
          <TextInput
            id="scratch-word"
            label={copy.scratchpadInputLabel}
            bind:value={scratchInput}
            placeholder={copy.scratchpadPlaceholder}
            ipa
          />
        </div>
        <Button
          variant="tinted"
          size="md"
          disabled={!scratchInput.trim()}
          onclick={() =>
            onAdoptGeneratedRoot(
              scratchInput.trim().replace(/\s+/g, ''),
              scratchReport && scratchReport.inputSegments.length > 0
                ? scratchReport.inputSegments.join(' ')
                : scratchInput.trim(),
              '',
              '',
              'noun',
            )}
        >
          {copy.scratchpadAddBtn}
        </Button>
      </div>

      {#if scratchReport && scratchReport.inputSegments.length > 0}
        <div class="scratch-result ipa-text">
          <span class="scratch-in">/{scratchReport.inputSegments.join('')}/</span>
          {#if scratchReport.step}
            <span class="scratch-arrow">→</span>
            <strong class="scratch-out">/{scratchReport.step.output.join('')}/</strong>
            {#if scratchReport.activeRuleSource}
              <code class="scratch-rule">{scratchReport.activeRuleSource}</code>
            {/if}
          {:else if scratchReport.ruleError}
            <StatusBadge tone="danger" label={scratchReport.ruleError} />
          {/if}
        </div>
      {/if}
    </section>
  </div>
</div>

<style>
  .page-header {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .page-header h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .compact-header {
    padding-bottom: 8px;
  }

  .forge-layout {
    display: grid;
    grid-template-columns: minmax(0, 1.05fr) minmax(0, 1fr);
    gap: 18px;
    align-items: start;
  }

  .right-stack {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .studio-card {
    min-width: 0;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-lg);
    padding: 20px;
    box-shadow: var(--shadow-sm);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .card-heading {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 16.5px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .preset-dropdown-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .preset-select-wrap {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .preset-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .preset-controls .seg-select {
    flex: 1;
    min-width: 0;
  }

  .preset-brief {
    margin: 0;
    font-size: 12px;
    color: var(--ink-muted);
    line-height: 1.5;
  }

  .divider {
    height: 1px;
    background: var(--hairline-subtle);
  }

  .field-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .block-label {
    font-size: 12px;
    font-weight: 500;
    line-height: 18px;
    color: var(--ink-secondary);
  }

  .chip-wrap {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .custom-add-row,
  .scratch-row {
    display: flex;
    align-items: flex-end;
    gap: 8px;
  }

  .custom-input,
  .scratch-input {
    flex: 1;
    min-width: 0;
  }

  .two-col-controls {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    align-items: end;
  }

  .footer-row,
  .forge-head,
  .forge-actions,
  .report-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .forge-controls {
    display: grid;
    grid-template-columns: minmax(0, 0.8fr) minmax(0, 0.8fr) minmax(0, 1.2fr);
    gap: 10px;
    align-items: end;
  }

  .attempts-txt {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .candidate-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }

  .cand-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 11px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-canvas);
    font-family: var(--font-ui);
    font-size: 12.5px;
    cursor: pointer;
    transition: all var(--dur-micro) ease;
  }

  .cand-pill:hover,
  .cand-pill.selected {
    border-color: var(--brand-ink);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .assign-bar {
    display: flex;
    align-items: flex-end;
    gap: 10px;
    flex-wrap: wrap;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .assign-select-wrap {
    flex: 1;
    min-width: 200px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--ink-secondary);
  }

  .assign-select {
    height: var(--h-control-md);
    padding: 0 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 13px;
  }

  .scratch-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .scratch-rule-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
    padding: 8px 11px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    font-size: 12px;
  }

  .rule-label,
  .sample-lbl {
    color: var(--ink-muted);
  }

  .rule-code {
    font-weight: 600;
    color: var(--brand-ink);
  }

  .sample-pills {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .mini-sample {
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--brand-ink);
    font-family: var(--font-mono);
    font-size: 11.5px;
    padding: 2px 7px;
    border-radius: var(--radius-pill);
    cursor: pointer;
  }

  .mini-sample:hover {
    background: var(--brand-wash);
    border-color: var(--brand-ink);
  }

  .scratch-result {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    padding: 10px 14px;
    border-radius: var(--radius-md);
    background: var(--surface-mat);
    border: 1px solid var(--hairline-subtle);
    font-size: 16px;
  }

  .scratch-in {
    color: var(--ink-muted);
  }

  .scratch-out {
    color: var(--brand-ink);
  }

  .scratch-rule {
    margin-left: auto;
    font-size: 12px;
    color: var(--ink-secondary);
  }

  @container canvas (max-width: 900px) {
    .forge-layout,
    .two-col-controls,
    .forge-controls {
      grid-template-columns: 1fr;
    }
  }
</style>
