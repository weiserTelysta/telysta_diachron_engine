<script lang="ts">
  import Button from '../components/Button.svelte';
  import Icons from '../components/Icons.svelte';
  import IpaReferencePicker from '../components/IpaReferencePicker.svelte';
  import SegmentedControl from '../components/SegmentedControl.svelte';
  import StatusBadge from '../components/StatusBadge.svelte';
  import TextInput from '../components/TextInput.svelte';
  import { interpolate, t, type UiLocale } from '../lib/i18n';
  import { createImeGuard } from '../lib/ime';
  import {
    generateId,
    ipc,
    type IpaReferenceEntry,
    type Lexeme,
    type LexiconSearchMode,
    type ProjectSnapshot,
  } from '../lib/ipc';
  import {
    createLexemeSubmitGuard,
    type LexemeCommitOutcome,
    type LexemeDraftInput,
  } from '../lib/lexemeSubmit';

  interface Props {
    locale: UiLocale;
    snapshot: ProjectSnapshot;
    ipaCatalog: IpaReferenceEntry[];
    selectedLexemeId: string | null;
    onSelectLexeme: (lex: Lexeme) => void;
    onCommitLexeme: (
      payload: LexemeDraftInput & { operationId: string },
    ) => Promise<LexemeCommitOutcome>;
    onRetryRefresh: () => Promise<boolean>;
  }

  let {
    locale,
    snapshot,
    ipaCatalog,
    selectedLexemeId,
    onSelectLexeme,
    onCommitLexeme,
    onRetryRefresh,
  }: Props = $props();

  const copy = $derived(t(locale));

  // Search state (3 independent search modes, B03 / C25)
  let searchMode = $state<LexiconSearchMode>('gloss_contains');
  let lexiconQuery = $state('');
  let matchedIds = $state<Set<string> | null>(null);

  // Add Lexeme state
  let lexSpelling = $state('');
  let lexIpa = $state('');
  let glossZh = $state('');
  let glossEn = $state('');
  let register = $state('');
  let semanticNote = $state('');
  let privateNote = $state('');
  let showIpaPicker = $state(false);
  let submitting = $state(false);
  let lockedRevisionId = $state<string | null>(null);

  const imeGuard = createImeGuard();
  const submitGuard = createLexemeSubmitGuard(() => generateId('op'));

  let lastProjectKey = '';
  $effect(() => {
    const key = `${snapshot.projectId}:${snapshot.sessionToken ?? 0}`;
    if (key !== lastProjectKey) {
      lastProjectKey = key;
      submitGuard.reset();
      lockedRevisionId = null;
      submitting = false;
    }
  });

  const searchOptions = $derived([
    { value: 'gloss_contains', label: copy.searchModeGloss },
    { value: 'exact_literal', label: copy.searchModeExact },
    { value: 'phoneme_sequence', label: copy.searchModePhoneme },
  ]);

  let searchSeq = 0;
  $effect(() => {
    const q = lexiconQuery.trim();
    const m = searchMode;
    const _rev = snapshot.currentRevision;
    void _rev;
    if (!q) {
      matchedIds = null;
      return;
    }
    const seq = ++searchSeq;
    void (async () => {
      try {
        const ids = await ipc.searchLexicon(m, q);
        if (seq === searchSeq) {
          matchedIds = new Set(ids);
        }
      } catch {
        if (seq === searchSeq) matchedIds = null;
      }
    })();
  });

  const filteredLexemes = $derived.by(() => {
    if (!matchedIds) return snapshot.lexemes;
    return snapshot.lexemes.filter((l) => matchedIds?.has(l.id));
  });

  function findSenses(lexemeId: string) {
    return snapshot.senses.filter((s) => s.lexemeId === lexemeId && !s.retired);
  }

  function joinGlosses(lexemeId: string, lang: 'zh-CN' | 'en'): string {
    return findSenses(lexemeId)
      .map((s) => s.glosses[lang]?.trim())
      .filter((v): v is string => Boolean(v))
      .join(lang === 'zh-CN' ? '；' : '; ');
  }

  function formatRegister(raw: string | null | undefined): string {
    if (!raw) return '';
    const map = copy.registerTags as Record<string, string>;
    return map[raw] ?? raw;
  }

  function insertIpaSymbol(sym: string) {
    lexIpa = lexIpa.trim() ? `${lexIpa.trim()} ${sym}` : sym;
  }

  async function guessIpaFromCurrentSpelling() {
    if (!lexSpelling.trim()) return;
    try {
      const segs = await ipc.guessIpaFromSpelling(lexSpelling);
      if (segs.length > 0) {
        lexIpa = segs.join(' ');
      }
    } catch {
      // ignore in web preview
    }
  }

  function clearFormInputs() {
    lexSpelling = '';
    lexIpa = '';
    glossZh = '';
    glossEn = '';
    register = '';
    semanticNote = '';
    privateNote = '';
  }

  async function submitLexeme() {
    if (!lexSpelling.trim() || submitting || lockedRevisionId) return;
    submitting = true;
    try {
      const outcome = await submitGuard.submit((operationId) =>
        onCommitLexeme({
          operationId,
          spelling: lexSpelling,
          ipa: lexIpa,
          zh: glossZh,
          en: glossEn,
          register,
          semanticNote,
          privateNote,
        }),
      );
      if (outcome.status === 'committed') {
        lockedRevisionId = null;
        clearFormInputs();
      } else if (outcome.status === 'committed_refresh_failed') {
        lockedRevisionId = outcome.revisionId;
      }
      // On `commit_failed`, intentionally KEEP all form inputs & focus for retry!
    } finally {
      submitting = false;
    }
  }

  async function handleRetryRefreshClick() {
    const ok = await onRetryRefresh();
    if (ok) {
      submitGuard.markRefreshRecovered();
      lockedRevisionId = null;
      clearFormInputs();
    }
  }

  function handleFormKeydown(event: KeyboardEvent) {
    if (event.key !== 'Enter') return;
    if (imeGuard.shouldIgnoreEnter(event)) return;
    event.preventDefault();
    void submitLexeme();
  }
</script>

<header class="page-header">
  <h1 class="serif-title">{copy.lexiconHeading}</h1>
  <p>{copy.lexiconSubheading}</p>
</header>

<section class="lex-add-card">
  <div class="card-top-row">
    <h2 class="panel-title">{copy.addLexemeTitle}</h2>
    <div class="ipa-helpers">
      <Button
        variant="ghost"
        size="sm"
        disabled={!lexSpelling.trim()}
        onclick={guessIpaFromCurrentSpelling}
      >
        <Icons name="sparkle" size={14} />
        <span>{copy.ipaGuessBtn}</span>
      </Button>
      <Button variant="tinted" size="sm" onclick={() => (showIpaPicker = !showIpaPicker)}>
        <Icons name="sliders" size={14} />
        <span>{showIpaPicker ? copy.ipaPickerHide : copy.ipaPickerToggle}</span>
      </Button>
    </div>
  </div>

  <div class="lex-form-grid">
    <TextInput
      id="lex-sp"
      label={copy.spellingLabel}
      bind:value={lexSpelling}
      placeholder={copy.spellingPlaceholder}
      disabled={Boolean(lockedRevisionId)}
      onkeydown={handleFormKeydown}
      oncompositionstart={imeGuard.onCompositionStart}
      oncompositionend={imeGuard.onCompositionEnd}
    />
    <TextInput
      id="lex-ipa"
      label={copy.ipaLabel}
      bind:value={lexIpa}
      placeholder={copy.ipaPlaceholder}
      ipa
      disabled={Boolean(lockedRevisionId)}
      onkeydown={handleFormKeydown}
      oncompositionstart={imeGuard.onCompositionStart}
      oncompositionend={imeGuard.onCompositionEnd}
    />
    <TextInput
      id="lex-zh"
      label={copy.glossZhLabel}
      bind:value={glossZh}
      placeholder={copy.glossZhPlaceholder}
      disabled={Boolean(lockedRevisionId)}
      onkeydown={handleFormKeydown}
      oncompositionstart={imeGuard.onCompositionStart}
      oncompositionend={imeGuard.onCompositionEnd}
    />
    <TextInput
      id="lex-en"
      label={copy.glossEnLabel}
      bind:value={glossEn}
      placeholder={copy.glossEnPlaceholder}
      disabled={Boolean(lockedRevisionId)}
      onkeydown={handleFormKeydown}
      oncompositionstart={imeGuard.onCompositionStart}
      oncompositionend={imeGuard.onCompositionEnd}
    />
  </div>

  {#if showIpaPicker}
    <IpaReferencePicker
      {locale}
      catalog={ipaCatalog}
      phonology={snapshot.phonology}
      onInsert={insertIpaSymbol}
    />
  {/if}

  <div class="lex-meta-grid">
    <TextInput
      id="lex-reg"
      label={copy.registerLabel}
      bind:value={register}
      placeholder={copy.registerPlaceholder}
    />
    <TextInput
      id="lex-sem"
      label={copy.semanticNoteLabel}
      bind:value={semanticNote}
      placeholder={copy.semanticNotePlaceholder}
    />
    <TextInput
      id="lex-priv"
      label={copy.privateNoteLabel}
      bind:value={privateNote}
      placeholder={copy.privateNotePlaceholder}
    />
  </div>

  {#if lockedRevisionId}
    <div class="refresh-lock-banner" role="alert">
      <span>{interpolate(copy.lexRefreshFailedBanner, { rev: lockedRevisionId.slice(0, 12) })}</span>
      <Button variant="primary" size="sm" onclick={handleRetryRefreshClick}>
        {copy.lexRetryRefreshBtn}
      </Button>
    </div>
  {/if}

  <div class="panel-actions">
    <Button
      variant="primary"
      disabled={!lexSpelling.trim() || submitting || Boolean(lockedRevisionId)}
      onclick={submitLexeme}
    >
      <Icons name="plus" size={14} />
      <span>{copy.commitLexemeBtn}</span>
    </Button>
  </div>
</section>

<section class="lex-table-card">
  <div class="search-toolbar">
    <div class="search-wrap">
      <TextInput
        id="lex-search"
        label={copy.lexiconSearchLabel}
        bind:value={lexiconQuery}
        placeholder={copy.lexiconSearchPlaceholder}
      />
    </div>
    <SegmentedControl
      options={searchOptions}
      bind:value={searchMode}
      ariaLabel={copy.lexiconSearchLabel}
    />
  </div>

  {#if filteredLexemes.length === 0}
    <div class="empty-card">{copy.emptyLexemes}</div>
  {:else}
    <div class="table-wrap">
      <table class="lex-table">
        <thead>
          <tr>
            <th>{copy.colSpelling}</th>
            <th>{copy.colIpa}</th>
            <th>{copy.colZh}</th>
            <th>{copy.colEn}</th>
            <th>{copy.registerLabel}</th>
          </tr>
        </thead>
        <tbody>
          {#each filteredLexemes as lex}
            <tr
              class={[selectedLexemeId === lex.id && 'row-selected']}
              onclick={() => onSelectLexeme(lex)}
            >
              <td>
                <div class="spelling-wrap">
                  <strong class="spelling-cell">{lex.citationSpelling}</strong>
                  {#if findSenses(lex.id).length > 1}
                    <span class="multi-badge">
                      {interpolate(copy.sensesCountTag, { n: findSenses(lex.id).length })}
                    </span>
                  {/if}
                </div>
              </td>
              <td class="ipa-text">{lex.underlyingIpa ? `/${lex.underlyingIpa}/` : '—'}</td>
              <td>
                {#if joinGlosses(lex.id, 'zh-CN')}
                  {joinGlosses(lex.id, 'zh-CN')}
                {:else}
                  <StatusBadge tone="muted" label={copy.missingTranslation} />
                {/if}
              </td>
              <td>
                {#if joinGlosses(lex.id, 'en')}
                  {joinGlosses(lex.id, 'en')}
                {:else}
                  <StatusBadge tone="muted" label={copy.missingTranslation} />
                {/if}
              </td>
              <td>
                {#if findSenses(lex.id)[0]?.register}
                  <StatusBadge
                    tone={findSenses(lex.id)[0]?.register === 'auto_generated' ? 'compare' : 'muted'}
                    label={formatRegister(findSenses(lex.id)[0]?.register)}
                  />
                {:else}
                  <code>{lex.pos ?? '—'}</code>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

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
    font-size: 22px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .page-header p {
    margin: 0;
    font-size: 13px;
    color: var(--ink-muted);
  }

  .lex-add-card,
  .lex-table-card {
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-lg);
    padding: 18px 20px;
    box-shadow: var(--shadow-sm);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .card-top-row,
  .search-toolbar {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .ipa-helpers {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .panel-title {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 16px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .lex-form-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 12px;
    align-items: end;
  }

  .lex-meta-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
    align-items: end;
  }

  .panel-actions {
    display: flex;
    justify-content: flex-end;
    padding-top: 4px;
  }

  .search-wrap {
    flex: 1;
    min-width: 240px;
    max-width: 420px;
  }

  .table-wrap {
    overflow-x: auto;
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
  }

  .lex-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13.5px;
  }

  .lex-table th {
    background: var(--surface-mat);
    color: var(--ink-secondary);
    font-size: 12px;
    font-weight: 600;
    text-align: left;
    padding: 10px 14px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .lex-table td {
    padding: 11px 14px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .lex-table tbody tr {
    cursor: pointer;
    transition: background-color var(--dur-micro) ease;
  }

  .lex-table tbody tr:hover {
    background: var(--surface-subtle);
  }

  .lex-table tbody tr.row-selected {
    background: var(--brand-wash);
  }

  .spelling-wrap {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }

  .spelling-cell {
    color: var(--brand-ink);
  }

  .multi-badge {
    display: inline-flex;
    align-items: center;
    white-space: nowrap;
    flex-shrink: 0;
    font-size: 11px;
    font-weight: 500;
    padding: 1px 7px;
    border-radius: var(--radius-pill);
    background: var(--brand-wash);
    border: 1px solid var(--brand-border);
    color: var(--brand-ink);
  }

  .refresh-lock-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 9px 12px;
    border-radius: var(--radius-sm);
    background: var(--status-warn-bg);
    border: 1px solid color-mix(in srgb, var(--status-warn) 38%, transparent);
    color: var(--ink-primary);
    font-size: 12.5px;
  }

  .empty-card {
    padding: 28px;
    text-align: center;
    background: var(--surface-canvas);
    border: 1px dashed var(--hairline-strong);
    border-radius: var(--radius-md);
    color: var(--ink-muted);
    font-size: 13.5px;
  }

  @container canvas (max-width: 860px) {
    .lex-form-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .lex-meta-grid {
      grid-template-columns: 1fr;
    }
  }

  @container canvas (max-width: 520px) {
    .lex-form-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
