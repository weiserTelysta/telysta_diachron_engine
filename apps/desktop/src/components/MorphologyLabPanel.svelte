<script lang="ts">
  import Button from './Button.svelte';
  import ChipToggle from './ChipToggle.svelte';
  import SegmentedControl from './SegmentedControl.svelte';
  import StatusBadge from './StatusBadge.svelte';
  import TextInput from './TextInput.svelte';
  import { formatDiagnostic, interpolate, t, type UiLocale } from '../lib/i18n';
  import {
    ipc,
    isDiagnostic,
    type CellStatus,
    type InflectionParadigmPreview,
    type Lexeme,
    type WholeWordExceptionDto,
    type WordFormationKind,
    type WordFormationPreview,
  } from '../lib/ipc';
  import {
    buildParadigmMatrix,
    classifyCellBadgeTone,
    formatFeatureBundle,
    formationRule,
  } from '../lib/morphologyLab';

  interface Props {
    locale: UiLocale;
    selectedLexeme: Lexeme;
    allLexemes: Lexeme[];
    revisionKey: string;
  }

  let { locale, selectedLexeme, allLexemes, revisionKey }: Props = $props();

  const copy = $derived(t(locale));

  type LabMode = 'inflection' | 'formation';
  type ParadigmViewMode = 'matrix' | 'slot';
  type ParadigmTargetMode = 'sample' | 'current';
  type PresetSchemeId =
    | 'agglutinative'
    | 'fusional'
    | 'hybrid'
    | 'verb_agglutinative'
    | 'verb_fusional';

  let labMode = $state<LabMode>('inflection');

  // Inflection paradigm preview state (zero DB writes)
  let targetMode = $state<ParadigmTargetMode>('current');
  let schemeId = $state<PresetSchemeId>('agglutinative');
  let viewMode = $state<ParadigmViewMode>('matrix');
  let applySoundChanges = $state(false);
  let includeSampleException = $state(false);
  let paradigmPreview = $state<InflectionParadigmPreview | null>(null);
  let paradigmLoading = $state(false);
  let paradigmError = $state<string | null>(null);

  // Word formation preview state (zero DB writes)
  let formationKind = $state<WordFormationKind>('suffix_derivation');
  let affixSpelling = $state('en');
  let affixIpaRaw = $state('e n');
  let resultPos = $state('noun');
  let formationAnchorKind = $state<'stage_start' | 'stage_end'>('stage_start');
  let formationUseTalDemo = $state(false);
  let secondLexemeId = $state('');
  let formationPreview = $state<WordFormationPreview | null>(null);
  let formationLoading = $state(false);
  let formationError = $state<string | null>(null);

  const activeOtherLexemes = $derived(
    allLexemes.filter((l) => !l.retired && l.id !== selectedLexeme.id),
  );

  $effect(() => {
    if (!secondLexemeId && activeOtherLexemes.length > 0) {
      secondLexemeId = activeOtherLexemes[0].id;
    } else if (secondLexemeId && !activeOtherLexemes.some((l) => l.id === secondLexemeId)) {
      secondLexemeId = activeOtherLexemes[0]?.id ?? '';
    }
  });

  const modeOptions = $derived([
    { value: 'inflection' as LabMode, label: copy.morphModeInflection },
    { value: 'formation' as LabMode, label: copy.morphModeFormation },
  ]);

  const targetOptions = $derived([
    { value: 'sample' as ParadigmTargetMode, label: copy.morphTargetSample },
    {
      value: 'current' as ParadigmTargetMode,
      label: interpolate(copy.morphTargetCurrent, { word: selectedLexeme.citationSpelling }),
    },
  ]);

  const viewOptions = $derived([
    { value: 'matrix' as ParadigmViewMode, label: copy.morphViewMatrix },
    { value: 'slot' as ParadigmViewMode, label: copy.morphViewSlot },
  ]);

  const schemeChips = $derived([
    { id: 'agglutinative' as PresetSchemeId, label: copy.morphSchemeAgg },
    { id: 'fusional' as PresetSchemeId, label: copy.morphSchemeFus },
    { id: 'hybrid' as PresetSchemeId, label: copy.morphSchemeHyb },
    { id: 'verb_agglutinative' as PresetSchemeId, label: copy.morphSchemeVerbAgg },
    { id: 'verb_fusional' as PresetSchemeId, label: copy.morphSchemeVerbFus },
  ]);

  const formationKindOptions = $derived([
    { value: 'suffix_derivation' as WordFormationKind, label: copy.morphKindSuffix },
    { value: 'prefix_derivation' as WordFormationKind, label: copy.morphKindPrefix },
    { value: 'compound' as WordFormationKind, label: copy.morphKindCompound },
  ]);

  const matrix = $derived(
    paradigmPreview ? buildParadigmMatrix(paradigmPreview, locale) : null,
  );

  function statusLabel(status: CellStatus): string {
    switch (status.kind) {
      case 'realized':
        return status.zero_marked ? copy.morphStatusZero : copy.morphStatusRealized;
      case 'missing_rule':
        return copy.morphStatusMissing;
      case 'forbidden_cell':
        return copy.morphStatusForbidden;
      case 'pending_unknown_input':
        return copy.morphStatusPendingIpa;
      case 'priority_conflict':
        return copy.morphStatusConflict;
    }
  }

  let paradigmReqSeq = 0;
  $effect(() => {
    if (labMode !== 'inflection') return;
    const _rev = revisionKey;
    const _lexId = selectedLexeme.id;
    const currentScheme = schemeId;
    const currentTarget = targetMode;
    const applySc = applySoundChanges;
    const withEx = currentTarget === 'sample' && includeSampleException;
    void _rev;

    const seq = ++paradigmReqSeq;
    paradigmPreview = null;
    paradigmLoading = true;
    paradigmError = null;

    const isVerb = currentScheme.startsWith('verb_');
    const sampleExceptions: WholeWordExceptionDto[] = withEx
      ? [
          isVerb
            ? {
                featureBundle: { tense: 'past', person: '1', number: 'pl' },
                spelling: 'mirsu',
                segments: ['m', 'i', 'r', 's', 'u'],
                note: locale === 'zh-CN' ? '不规则古过去式复数' : 'irregular archaic past 1PL',
              }
            : {
                featureBundle: { number: 'pl', case: 'loc' },
                spelling: 'talno',
                segments: ['t', 'a', 'l', 'n', 'o'],
                note: locale === 'zh-CN' ? '缩约不规则复数处所格' : 'syncopated irregular PL.LOC',
              },
        ]
      : [];

    void ipc
      .previewInflectionParadigm({
        presetId: currentScheme,
        lexemeId: currentTarget === 'current' ? _lexId : null,
        exceptions: sampleExceptions,
        applyProjectSoundChanges: applySc,
      })
      .then((res) => {
        if (seq !== paradigmReqSeq) return;
        paradigmPreview = res;
        paradigmLoading = false;
      })
      .catch((err) => {
        if (seq !== paradigmReqSeq) return;
        paradigmLoading = false;
        paradigmError = isDiagnostic(err)
          ? formatDiagnostic(locale, err)
          : String(err);
      });
  });

  let formationReqSeq = 0;
  $effect(() => {
    if (labMode !== 'formation') return;
    const _rev = revisionKey;
    const baseId = selectedLexeme.id;
    const kind = formationKind;
    const affSp = affixSpelling;
    const affIpa = affixIpaRaw;
    const pos = resultPos;
    const anchor = formationAnchorKind;
    const useTalDemo = formationUseTalDemo;
    const secId = secondLexemeId;
    const applySc = applySoundChanges;
    void _rev;

    const seq = ++formationReqSeq;
    formationPreview = null;
    if (kind === 'compound' && !secId && !useTalDemo) {
      formationLoading = false;
      formationError = null;
      return;
    }

    formationLoading = true;
    formationError = null;

    void ipc
      .previewWordFormation({
        baseLexemeId: baseId,
        secondLexemeId: kind === 'compound' && !useTalDemo ? secId || null : null,
        overrideBaseSpelling: useTalDemo ? 'tal' : null,
        overrideBaseIpa: useTalDemo ? 't a l' : null,
        overrideSecondSpelling: kind === 'compound' && useTalDemo ? 'mir' : null,
        overrideSecondIpa: kind === 'compound' && useTalDemo ? 'm i r' : null,
        rule: formationRule(kind, pos, affSp, affIpa, anchor),
        applyProjectSoundChanges: applySc,
      })
      .then((res) => {
        if (seq !== formationReqSeq) return;
        formationPreview = res;
        formationLoading = false;
      })
      .catch((err) => {
        if (seq !== formationReqSeq) return;
        formationLoading = false;
        formationError = isDiagnostic(err)
          ? formatDiagnostic(locale, err)
          : String(err);
      });
  });

  function loadTalDemo() {
    formationUseTalDemo = true;
    formationKind = 'suffix_derivation';
    affixSpelling = 'en';
    affixIpaRaw = 'e n';
    resultPos = 'noun';
  }
</script>

<div class="morph-lab">
  <div class="morph-readonly-bar">
    <StatusBadge tone="compare" label={copy.morphReadOnlyBadge} />
  </div>

  <SegmentedControl
    options={modeOptions}
    bind:value={labMode}
    ariaLabel={copy.inspTabMorphology}
  />

  {#if labMode === 'inflection'}
    <div class="morph-controls">
      <div class="morph-field">
        <span class="morph-label">{copy.morphTargetLabel}</span>
        <SegmentedControl
          options={targetOptions}
          bind:value={targetMode}
          ariaLabel={copy.morphTargetLabel}
        />
      </div>

      <div class="morph-field">
        <span class="morph-label">{copy.morphSchemeLabel}</span>
        <div class="scheme-chip-row">
          {#each schemeChips as sc}
            <button
              type="button"
              class={['scheme-chip', schemeId === sc.id && 'active']}
              onclick={() => (schemeId = sc.id)}
            >
              {sc.label}
            </button>
          {/each}
        </div>
      </div>

      <div class="morph-toolbar">
        <SegmentedControl
          options={viewOptions}
          bind:value={viewMode}
          ariaLabel={copy.morphViewMatrix}
        />
      </div>

      <div class="morph-toggles">
        <ChipToggle
          label={copy.morphApplySoundChange}
          checked={applySoundChanges}
          onclick={() => (applySoundChanges = !applySoundChanges)}
        />
        {#if targetMode === 'sample'}
        <ChipToggle
          label={copy.morphSampleException}
          checked={includeSampleException}
          onclick={() => (includeSampleException = !includeSampleException)}
        />
        {/if}
      </div>
    </div>

    {#if paradigmLoading && !paradigmPreview}
      <div class="morph-note">{copy.morphLoading}</div>
    {:else if paradigmError}
      <div class="morph-error" role="alert">{paradigmError}</div>
    {:else if paradigmPreview}
      <div class="morph-summary-bar">
        <strong>{paradigmPreview.citationSpelling}</strong>
        <span class="morph-scheme-tag">
          {locale === 'zh-CN' ? paradigmPreview.schemeLabelZh : paradigmPreview.schemeLabelEn}
        </span>
        <span class="morph-zero-count">
          {copy.morphColNewCount}: {paradigmPreview.previewNewLexemeCount}
        </span>
      </div>

      {#if viewMode === 'matrix' && matrix}
        <div class="matrix-scroll">
          <table class="paradigm-matrix">
            <thead>
              <tr>
                <th>{matrix.rowAxisLabel}</th>
                {#each matrix.columns as col (col.key)}
                  <th>{col.label}</th>
                {/each}
              </tr>
            </thead>
            <tbody>
              {#each matrix.rows as row (row.key)}
                <tr>
                  <th scope="row">{row.label}</th>
                  {#each row.cells as cell, idx (cell?.cellKey ?? `${row.key}_${idx}`)}
                    <td>
                      {#if cell}
                        <div class={['cell-box', cell.isException && 'exception-cell']}>
                          <div class="cell-surface">{cell.surfaceSpelling ?? '—'}</div>
                          <div class="cell-meta">
                            <span>{cell.selectedStemSpelling ?? '—'}</span>
                            <span class="cell-affix">{cell.affixNotation}</span>
                          </div>
                          {#if cell.evolvedSegments}
                            <div class="cell-ipa ipa-text">/{cell.evolvedSegments.join('')}/</div>
                          {/if}
                          <div class="cell-badges">
                            {#if cell.isException}
                              <StatusBadge tone="warn" label={copy.morphExceptionTag} />
                            {:else}
                              <StatusBadge
                                tone={classifyCellBadgeTone(cell.status)}
                                label={statusLabel(cell.status)}
                              />
                            {/if}
                          </div>
                          {#if cell.isException && cell.rulePredictedSpelling}
                            <div class="cell-predicted">
                              {copy.morphRulePredictedLabel}: {cell.rulePredictedSpelling}
                            </div>
                          {/if}
                        </div>
                      {:else}
                        —
                      {/if}
                    </td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {:else}
        <div class="slot-list">
          {#each paradigmPreview.cells as cell (cell.cellKey)}
            <div class={['slot-row', cell.isException && 'exception-cell']}>
              <div class="slot-head">
                <span class="slot-feat">
                  {formatFeatureBundle(paradigmPreview.axes, cell.features, locale)}
                </span>
                {#if cell.isException}
                  <StatusBadge tone="warn" label={copy.morphExceptionTag} />
                {:else}
                  <StatusBadge
                    tone={classifyCellBadgeTone(cell.status)}
                    label={statusLabel(cell.status)}
                  />
                {/if}
              </div>
              <div class="slot-main">
                <strong class="slot-surface">{cell.surfaceSpelling ?? '—'}</strong>
                {#if cell.segmentedSpelling}
                  <code class="slot-seg">{cell.segmentedSpelling}</code>
                {/if}
                {#if cell.evolvedSegments}
                  <span class="cell-ipa ipa-text">/{cell.evolvedSegments.join('')}/</span>
                {/if}
              </div>
              <div class="slot-kv-line">
                <span>{copy.morphColStem}: <strong>{cell.selectedStemSpelling ?? '—'}</strong></span>
                <span>{copy.morphColAffix}: <code>{cell.affixNotation}</code></span>
                <span>{copy.morphColNewCount}: {cell.previewNewLexemeCount}</span>
              </div>
              {#if cell.isException && cell.rulePredictedSpelling}
                <div class="cell-predicted">
                  {copy.morphRulePredictedLabel}: {cell.rulePredictedSpelling}
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    {/if}
  {:else}
    <!-- Word Formation: Derivation & Compounding Preview -->
    <div class="morph-controls">
      <div class="morph-form-top">
        <SegmentedControl
          options={formationKindOptions}
          bind:value={formationKind}
          ariaLabel={copy.morphFormKindLabel}
        />
        <Button variant="tinted" size="sm" onclick={loadTalDemo}>
          {copy.morphDemoTalBtn}
        </Button>
      </div>

      {#if formationUseTalDemo}
        <div class="demo-pill-row">
          <StatusBadge tone="brand" label="Demo: tal (/t a l/)" />
          <Button variant="ghost" size="sm" onclick={() => (formationUseTalDemo = false)}>
            {interpolate(copy.morphTargetCurrent, { word: selectedLexeme.citationSpelling })}
          </Button>
        </div>
      {/if}

      {#if formationKind === 'compound'}
        {#if !formationUseTalDemo}
          <label class="morph-field">
            <span class="morph-label">{copy.morphSecondLexLabel}</span>
            <select class="morph-select" bind:value={secondLexemeId}>
              {#each activeOtherLexemes as lex}
                <option value={lex.id}>
                  {lex.citationSpelling} {lex.underlyingIpa ? `(/${lex.underlyingIpa}/)` : ''}
                </option>
              {/each}
            </select>
          </label>
        {/if}
      {:else}
        <div class="morph-two-col">
          <TextInput
            id="morph-affix-sp"
            label={copy.morphAffixSpellingLabel}
            bind:value={affixSpelling}
            mono
          />
          <TextInput
            id="morph-affix-ipa"
            label={copy.morphAffixIpaLabel}
            bind:value={affixIpaRaw}
            ipa
          />
        </div>
        <div class="morph-note">{copy.morphIpaHint}</div>
      {/if}

      <div class="morph-two-col">
        <TextInput
          id="morph-res-pos"
          label={copy.morphResultPosLabel}
          bind:value={resultPos}
        />
        <label class="morph-field">
          <span class="morph-label">{copy.morphAnchorLabel}</span>
          <select class="morph-select" bind:value={formationAnchorKind}>
            <option value="stage_start">{copy.morphAnchorEarly}</option>
            <option value="stage_end">{copy.morphAnchorLate}</option>
          </select>
        </label>
      </div>
      <div class="morph-note">{copy.morphAnchorHint}</div>

      <ChipToggle
        label={copy.morphApplySoundChange}
        checked={applySoundChanges}
        onclick={() => (applySoundChanges = !applySoundChanges)}
      />
    </div>

    {#if formationLoading && !formationPreview}
      <div class="morph-note">{copy.morphLoading}</div>
    {:else if formationError}
      <div class="morph-error" role="alert">{formationError}</div>
    {:else if formationPreview}
      <div class="formation-result-card">
        <div class="slot-head">
          <span class="morph-label">{copy.morphResultHeading}</span>
          <StatusBadge
            tone={classifyCellBadgeTone(formationPreview.status)}
            label={statusLabel(formationPreview.status)}
          />
        </div>
        <div class="slot-main">
          <strong class="formation-hero">{formationPreview.derivedSpelling}</strong>
          <code class="slot-seg">{formationPreview.segmentedSpelling}</code>
          <StatusBadge tone="muted" label={formationPreview.resultPos} />
        </div>
        {#if formationPreview.underlyingSegments}
          <div class="slot-kv-line ipa-text">
            <span>/{formationPreview.underlyingSegments.join(' ')}/</span>
            {#if formationPreview.evolvedSegments}
              <span>→</span>
              <strong>/{formationPreview.evolvedSegments.join('')}/</strong>
            {/if}
          </div>
        {/if}
        {#if formationPreview.morphemeSpans.length > 0}
          <div class="span-chips">
            <span class="morph-label">{copy.morphSpansLabel}:</span>
            {#each formationPreview.morphemeSpans as sp}
              <span class="span-pill">
                {sp.label} [{sp.start}..{sp.end}]
              </span>
            {/each}
          </div>
        {/if}
        <div class="slot-kv-line">
          <span>{locale === 'zh-CN' ? formationPreview.glossZh : formationPreview.glossEn}</span>
          <span>{copy.morphColNewCount}: {formationPreview.previewNewLexemeCount}</span>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .morph-lab {
    min-width: 0;
    overflow-wrap: anywhere;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .morph-readonly-bar,
  .morph-toolbar,
  .morph-toggles,
  .morph-form-top,
  .demo-pill-row,
  .span-chips {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .morph-controls {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .morph-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .morph-label {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--ink-muted);
  }

  .scheme-chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .scheme-chip {
    min-height: 26px;
    border: 1px solid var(--hairline-strong);
    background: var(--surface-canvas);
    color: var(--ink-secondary);
    border-radius: var(--radius-pill);
    padding: 3px 9px;
    font-size: 11.5px;
    font-family: var(--font-ui);
    cursor: pointer;
  }

  .scheme-chip.active,
  .scheme-chip:hover {
    border-color: var(--brand-ink);
    background: var(--brand-wash);
    color: var(--brand-ink);
    font-weight: 600;
  }

  .morph-summary-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 6px 9px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    font-size: 12px;
  }

  .morph-scheme-tag {
    color: var(--brand-ink);
    font-weight: 500;
  }

  .morph-zero-count {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--ink-muted);
  }

  .matrix-scroll {
    overflow-x: auto;
  }

  .paradigm-matrix {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }

  .paradigm-matrix th,
  .paradigm-matrix td {
    border: 1px solid var(--hairline-subtle);
    padding: 6px;
    vertical-align: top;
    text-align: left;
  }

  .paradigm-matrix thead th,
  .paradigm-matrix tbody th {
    background: var(--surface-canvas);
    color: var(--ink-secondary);
    font-weight: 600;
    font-size: 11px;
  }

  .cell-box {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .exception-cell {
    background: color-mix(in srgb, var(--status-warn-bg) 55%, transparent);
  }

  .cell-surface,
  .slot-surface {
    font-weight: 600;
    color: var(--ink-primary);
    font-size: 13px;
  }

  .cell-meta,
  .slot-kv-line {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    font-size: 11px;
    color: var(--ink-muted);
  }

  .cell-affix,
  .slot-seg {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--brand-ink);
  }

  .cell-ipa {
    font-size: 12px;
    color: var(--ink-secondary);
  }

  .cell-badges {
    margin-top: 2px;
  }

  .cell-predicted {
    font-size: 11px;
    color: var(--ink-muted);
    border-top: 1px dashed var(--hairline-subtle);
    padding-top: 2px;
  }

  .slot-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .slot-row,
  .formation-result-card {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
  }

  .slot-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .slot-feat {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--ink-secondary);
  }

  .slot-main {
    display: flex;
    align-items: baseline;
    gap: 8px;
    flex-wrap: wrap;
  }

  .formation-hero {
    font-size: 15px;
    color: var(--brand-ink);
  }

  .morph-two-col {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 135px), 1fr));
    gap: 8px;
  }

  .morph-two-col :global(.field) {
    min-width: 0;
  }

  .morph-two-col .morph-label {
    line-height: 18px;
  }

  .morph-select {
    width: 100%;
    min-width: 0;
    max-width: 100%;
    height: var(--h-control-md);
    padding: 0 28px 0 10px;
    appearance: none;
    cursor: pointer;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background:
      linear-gradient(45deg, transparent 44%, var(--ink-secondary) 45% 65%, transparent 66%) right 15px center / 5px 5px no-repeat,
      linear-gradient(-45deg, transparent 44%, var(--ink-secondary) 45% 65%, transparent 66%) right 11px center / 5px 5px no-repeat,
      var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 13px;
  }

  .span-pill {
    padding: 1px 6px;
    border-radius: var(--radius-pill);
    background: var(--surface-mat);
    border: 1px solid var(--hairline-subtle);
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--ink-secondary);
  }

  .morph-note {
    font-size: 12px;
    color: var(--ink-muted);
  }

  .morph-error {
    padding: 8px;
    border-radius: var(--radius-sm);
    background: var(--status-warn-bg);
    font-size: 12px;
    color: var(--ink-primary);
  }
</style>
