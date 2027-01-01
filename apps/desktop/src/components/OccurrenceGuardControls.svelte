<script lang="ts">
  import Button from './Button.svelte';
  import ChipToggle from './ChipToggle.svelte';
  import StatusBadge from './StatusBadge.svelte';
  import { t, type UiLocale } from '../lib/i18n';
  import {
    generateId,
    ipc,
    type FormAttribute,
    type Occurrence,
    type PersistedCanonRule,
    type WatchedPassage,
    type WatchedPassageEval,
  } from '../lib/ipc';
  import {
    buildDeleteCanonCommitRequest,
    buildDeleteWatchCommitRequest,
    buildUpsertCanonCommitRequest,
    buildUpsertWatchCommitRequest,
  } from '../lib/authoringControls';

  interface Props {
    locale: UiLocale;
    occurrence: Occurrence;
    currentRevision: string;
    watchedPassages: WatchedPassage[];
    watchedEvals: WatchedPassageEval[];
    canonRules: PersistedCanonRule[];
    boundLexemeUnderlyingIpa: string | null;
    onCommitted: (noticeText: string) => Promise<void> | void;
    onError: (err: unknown) => void;
  }

  let {
    locale,
    occurrence,
    currentRevision,
    watchedPassages,
    watchedEvals,
    canonRules,
    boundLexemeUnderlyingIpa,
    onCommitted,
    onError,
  }: Props = $props();

  const copy = $derived(t(locale));

  const existingWatch = $derived(
    watchedPassages.find((w) => w.occurrenceId === occurrence.id) ?? null,
  );
  const existingWatchEval = $derived(
    existingWatch ? (watchedEvals.find((w) => w.watchId === existingWatch.id) ?? null) : null,
  );
  const occCanonRules = $derived(
    canonRules.filter((c) => c.occurrenceId === occurrence.id),
  );

  let showWatchForm = $state(false);
  let watchLabel = $state('');
  let watchSpelling = $state(false);
  let watchPronunciation = $state(true);
  let watchReferent = $state(false);

  let showCanonForm = $state(false);
  let canonAttr = $state<FormAttribute>('spelling');
  let canonExpected = $state('');
  let busy = $state(false);

  let lastOccId = '';
  $effect(() => {
    if (occurrence.id !== lastOccId) {
      lastOccId = occurrence.id;
      showWatchForm = false;
      showCanonForm = false;
      canonAttr = 'spelling';
      canonExpected = occurrence.surface;
    }
  });

  function openWatchForm() {
    watchLabel = existingWatch?.label ?? occurrence.surface;
    watchSpelling = existingWatch?.watchSpelling ?? false;
    watchPronunciation = existingWatch?.watchPronunciation ?? true;
    watchReferent = existingWatch?.watchReferent ?? false;
    showWatchForm = true;
  }

  function openCanonForm() {
    canonAttr = 'spelling';
    canonExpected = occurrence.surface;
    showCanonForm = true;
  }

  async function saveWatch() {
    // Capture observed baseline verbatim (formal evaluated pron if known, else bound underlying IPA, else null).
    const observedPron =
      existingWatchEval?.formalAPronunciation ??
      (boundLexemeUnderlyingIpa?.trim() || null);
    const req = buildUpsertWatchCommitRequest({
      operationId: generateId('op'),
      expectedRevision: currentRevision,
      occurrence,
      existingWatch,
      newWatchId: generateId('wat'),
      values: {
        label: watchLabel,
        watchSpelling,
        watchPronunciation,
        watchReferent,
      },
      observedFormalPronunciation: observedPron,
    });
    if (!req) return;
    busy = true;
    try {
      await ipc.commitOperation(req);
      showWatchForm = false;
      await onCommitted(copy.watchSavedNotice);
    } catch (err) {
      onError(err);
    } finally {
      busy = false;
    }
  }

  async function removeWatch(w: WatchedPassage) {
    busy = true;
    try {
      await ipc.commitOperation(
        buildDeleteWatchCommitRequest({
          operationId: generateId('op'),
          expectedRevision: currentRevision,
          watchId: w.id,
          label: w.label,
        }),
      );
      showWatchForm = false;
      await onCommitted(copy.watchRemovedNotice);
    } catch (err) {
      onError(err);
    } finally {
      busy = false;
    }
  }

  async function saveCanon() {
    const req = buildUpsertCanonCommitRequest({
      operationId: generateId('op'),
      expectedRevision: currentRevision,
      occurrenceId: occurrence.id,
      newConstraintId: generateId('cst'),
      values: {
        attribute: canonAttr,
        expectedText: canonExpected,
      },
    });
    if (!req) return;
    busy = true;
    try {
      await ipc.commitOperation(req);
      showCanonForm = false;
      await onCommitted(copy.canonAddedNotice);
    } catch (err) {
      onError(err);
    } finally {
      busy = false;
    }
  }

  async function removeCanon(rule: PersistedCanonRule) {
    busy = true;
    try {
      await ipc.commitOperation(
        buildDeleteCanonCommitRequest({
          operationId: generateId('op'),
          expectedRevision: currentRevision,
          constraintId: rule.id,
        }),
      );
      await onCommitted(copy.canonRemovedNotice);
    } catch (err) {
      onError(err);
    } finally {
      busy = false;
    }
  }
</script>

<div class="guard-controls">
  <!-- Watched Passage section -->
  <div class="guard-section">
    <div class="guard-head">
      <span class="guard-title">{copy.occWatchTitle}</span>
      {#if existingWatch}
        <div class="guard-links">
          <button type="button" class="mini-link" disabled={busy} onclick={openWatchForm}>
            {copy.occEditBtn}
          </button>
          <button
            type="button"
            class="mini-link danger"
            disabled={busy}
            onclick={() => void removeWatch(existingWatch)}
          >
            {copy.occRemoveBtn}
          </button>
        </div>
      {:else if !showWatchForm}
        <button type="button" class="mini-link" disabled={busy} onclick={openWatchForm}>
          + {copy.occPinWatchBtn}
        </button>
      {/if}
    </div>

    {#if existingWatch && !showWatchForm}
      <div class="guard-summary">
        <span class="guard-label">{existingWatch.label}</span>
        <div class="guard-chips">
          {#if existingWatch.watchSpelling}
            <StatusBadge tone="muted" label={copy.canonAttrSpelling} />
          {/if}
          {#if existingWatch.watchPronunciation}
            <StatusBadge tone="compare" label={copy.canonAttrPronunciation} />
          {/if}
          {#if existingWatch.watchReferent}
            <StatusBadge tone="muted" label={copy.occWatchAttrReferent} />
          {/if}
        </div>
      </div>
    {/if}

    {#if showWatchForm}
      <div class="guard-form">
        <input
          type="text"
          class="guard-input"
          bind:value={watchLabel}
          disabled={busy}
          placeholder={copy.occWatchLabelPlaceholder}
        />
        <div class="guard-chips">
          <ChipToggle
            label={copy.canonAttrSpelling}
            checked={watchSpelling}
            onclick={() => (watchSpelling = !watchSpelling)}
          />
          <ChipToggle
            label={copy.canonAttrPronunciation}
            checked={watchPronunciation}
            onclick={() => (watchPronunciation = !watchPronunciation)}
          />
          <ChipToggle
            label={copy.occWatchAttrReferent}
            checked={watchReferent}
            onclick={() => (watchReferent = !watchReferent)}
          />
        </div>
        <div class="guard-actions">
          <Button variant="ghost" size="sm" disabled={busy} onclick={() => (showWatchForm = false)}>
            {copy.blockCancelBtn}
          </Button>
          <Button
            variant="primary"
            size="sm"
            disabled={busy || (!watchSpelling && !watchPronunciation && !watchReferent)}
            onclick={() => void saveWatch()}
          >
            {copy.occSaveWatchBtn}
          </Button>
        </div>
      </div>
    {/if}
  </div>

  <!-- Canon Constraints section -->
  <div class="guard-section">
    <div class="guard-head">
      <span class="guard-title">{copy.occCanonTitle}</span>
      {#if !showCanonForm}
        <button type="button" class="mini-link" disabled={busy} onclick={openCanonForm}>
          + {copy.occAddCanonBtn}
        </button>
      {/if}
    </div>

    {#if occCanonRules.length > 0}
      <div class="canon-list">
        {#each occCanonRules as rule (rule.id)}
          <div class="canon-item">
            <StatusBadge
              tone={rule.attribute === 'spelling' ? 'brand' : 'compare'}
              label={rule.attribute === 'spelling'
                ? copy.canonAttrSpelling
                : copy.canonAttrPronunciation}
            />
            <span class={['canon-val', rule.attribute === 'pronunciation' && 'ipa-text']}>
              {rule.attribute === 'pronunciation' ? `/${rule.expectedText}/` : `⟨${rule.expectedText}⟩`}
            </span>
            <button
              type="button"
              class="mini-link danger"
              disabled={busy}
              onclick={() => void removeCanon(rule)}
            >
              {copy.occRemoveBtn}
            </button>
          </div>
        {/each}
      </div>
    {/if}

    {#if showCanonForm}
      <div class="guard-form">
        <select
          class="guard-select"
          bind:value={canonAttr}
          disabled={busy}
          onchange={() => {
            canonExpected =
              canonAttr === 'spelling'
                ? occurrence.surface
                : (existingWatchEval?.formalAPronunciation ?? boundLexemeUnderlyingIpa ?? '');
          }}
        >
          <option value="spelling">{copy.sandboxCanonSpelling}</option>
          <option value="pronunciation">{copy.sandboxCanonPron}</option>
        </select>
        <input
          type="text"
          class={['guard-input', canonAttr === 'pronunciation' && 'ipa-text']}
          bind:value={canonExpected}
          disabled={busy}
          placeholder={canonAttr === 'spelling'
            ? copy.spellingPlaceholder
            : copy.ipaPlaceholder}
        />
        <div class="guard-actions">
          <Button variant="ghost" size="sm" disabled={busy} onclick={() => (showCanonForm = false)}>
            {copy.blockCancelBtn}
          </Button>
          <Button
            variant="primary"
            size="sm"
            disabled={busy || !canonExpected.trim()}
            onclick={() => void saveCanon()}
          >
            {copy.occSaveCanonBtn}
          </Button>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .guard-controls {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-top: 8px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .guard-section {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .guard-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .guard-title {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--ink-secondary);
  }

  .guard-links {
    display: inline-flex;
    gap: 8px;
  }

  .mini-link {
    background: none;
    border: none;
    padding: 0;
    font-size: 11.5px;
    font-family: var(--font-ui);
    color: var(--brand-ink);
    cursor: pointer;
  }

  .mini-link:hover {
    text-decoration: underline;
  }

  .mini-link.danger {
    color: var(--status-danger);
  }

  .guard-summary,
  .guard-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
  }

  .guard-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--ink-primary);
  }

  .guard-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .guard-input,
  .guard-select {
    height: var(--h-control-sm, 32px);
    padding: 0 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 12px;
  }

  .guard-actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }

  .canon-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .canon-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    font-size: 12px;
  }

  .canon-val {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--ink-primary);
    font-weight: 500;
  }
</style>
