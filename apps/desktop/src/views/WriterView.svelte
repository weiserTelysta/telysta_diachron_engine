<script lang="ts">
  import { tick } from 'svelte';
  import Button from '../components/Button.svelte';
  import Icons from '../components/Icons.svelte';
  import SegmentedControl from '../components/SegmentedControl.svelte';
  import StatusBadge from '../components/StatusBadge.svelte';
  import TextInput from '../components/TextInput.svelte';
  import { interpolate, t, type UiLocale } from '../lib/i18n';
  import { sliceBlockInlineSpans } from '../lib/inlineSpans';
  import {
    resolveSurfaceBindingPlan,
    type NewBlockDraft,
    type SurfaceReferentMode,
  } from '../lib/formProvenance';
  import { createJumpNonceGuard, type FocusOccurrenceRequest } from '../lib/navigationFocus';
  import type {
    DocumentBlock,
    Occurrence,
    ProjectSnapshot,
    ReferentKind,
    WatchedPassageEval,
  } from '../lib/ipc';

  interface Props {
    locale: UiLocale;
    snapshot: ProjectSnapshot;
    watchedEvals: WatchedPassageEval[];
    watchedEvalError?: string | null;
    onRetryWatched?: () => void;
    returnContextLabel?: string | null;
    onReturnToLexicon?: () => void;
    onDismissReturnBar?: () => void;
    focusOccurrenceRequest?: FocusOccurrenceRequest | null;
    selectedOccurrenceId: string | null;
    newBlockDraft: NewBlockDraft;
    newBlockSubmitting: boolean;
    newBlockLockedRev: string | null;
    newBlockOutcomeUncertain: boolean;
    onNewBlockEdited: () => void;
    onSubmitNewBlock: () => void;
    onRetryNewBlockRefresh: () => void;
    onReloadCheckNewBlock: () => void;
    editBlockDraft: { blockId: string | null; text: string };
    editBlockSubmitting: boolean;
    editBlockLockedRev: string | null;
    editBlockOutcomeUncertain: boolean;
    onEditBlockEdited: () => void;
    onBeginEditBlock: (blk: DocumentBlock) => void;
    onCancelEditBlock: () => void;
    onSaveEditBlock: () => void;
    onRetryEditBlockRefresh: () => void;
    onReloadCheckEditBlock: () => void;
    onSelectOccurrence: (occ: Occurrence) => void;
    onSplitBlock: (block: DocumentBlock) => void;
    onDuplicateBlock: (blockId: string) => void;
    onMoveBlock: (blockId: string, moveUp: boolean) => void;
  }

  let {
    locale,
    snapshot,
    watchedEvals,
    watchedEvalError = null,
    onRetryWatched,
    returnContextLabel = null,
    onReturnToLexicon,
    onDismissReturnBar,
    focusOccurrenceRequest = null,
    selectedOccurrenceId,
    newBlockDraft = $bindable(),
    newBlockSubmitting,
    newBlockLockedRev,
    newBlockOutcomeUncertain,
    onNewBlockEdited,
    onSubmitNewBlock,
    onRetryNewBlockRefresh,
    onReloadCheckNewBlock,
    editBlockDraft = $bindable(),
    editBlockSubmitting,
    editBlockLockedRev,
    editBlockOutcomeUncertain,
    onEditBlockEdited,
    onBeginEditBlock,
    onCancelEditBlock,
    onSaveEditBlock,
    onRetryEditBlockRefresh,
    onReloadCheckEditBlock,
    onSelectOccurrence,
    onSplitBlock,
    onDuplicateBlock,
    onMoveBlock,
  }: Props = $props();

  const copy = $derived(t(locale));
  const blockKindOptions = $derived([
    { value: 'paragraph', label: copy.blockKindParagraph },
    { value: 'gazetteer_row', label: copy.blockKindGazetteer },
  ]);

  const surfacePlan = $derived(resolveSurfaceBindingPlan(newBlockDraft));
  const referentKindOptions: ReferentKind[] = [
    'person',
    'place',
    'polity',
    'era',
    'artifact',
    'other',
  ];

  let editField = $state<HTMLTextAreaElement>();

  async function beginEdit(block: DocumentBlock) {
    onBeginEditBlock(block);
    await tick();
    // A blocked switch returns the author to the unfinished paragraph.
    editField?.focus();
  }

  async function cancelEdit(event: MouseEvent) {
    const origin = (event.currentTarget as HTMLElement).closest('article');
    onCancelEditBlock();
    await tick();
    if (!editBlockDraft.blockId) origin?.querySelector<HTMLButtonElement>('.edit-block')?.focus();
  }

  const jumpGuard = createJumpNonceGuard();
  let missingTargetOccurrenceId = $state<string | null>(null);

  function findOccurrenceElement(occId: string): HTMLElement | null {
    if (typeof document === 'undefined') return null;
    const inlineBtn = Array.from(document.querySelectorAll<HTMLElement>('[data-occurrence-id]')).find(
      (el) => el.dataset.occurrenceId === occId,
    );
    if (inlineBtn) return inlineBtn;
    return (
      Array.from(document.querySelectorAll<HTMLElement>('[data-occ-pill-id]')).find(
        (el) => el.dataset.occPillId === occId,
      ) ?? null
    );
  }

  function focusComposer() {
    const input = document.getElementById('story-block-input') as HTMLTextAreaElement | null;
    const target = input && !input.disabled ? input : document.getElementById('composer-title');
    target?.focus({ preventScroll: true });
    target?.scrollIntoView({ block: 'center' });
  }

  function scrollAndFocusOccurrence(occId: string) {
    const exists = snapshot.occurrences.some((o) => o.id === occId);
    const el = exists ? findOccurrenceElement(occId) : null;
    if (!el) {
      missingTargetOccurrenceId = occId;
      return;
    }
    missingTargetOccurrenceId = null;
    const group = el.closest('details');
    if (group) group.open = true;
    el.scrollIntoView({ block: 'center', behavior: 'instant' });
    el.focus({ preventScroll: true });
    if (typeof requestAnimationFrame === 'function') {
      requestAnimationFrame(() => {
        el.scrollIntoView({ block: 'center', behavior: 'instant' });
      });
    }
  }

  $effect(() => {
    const req = focusOccurrenceRequest;
    if (!req || !jumpGuard.claim(req.nonce)) return;
    void tick().then(() => {
      if (!jumpGuard.isCurrent(req.nonce)) return;
      scrollAndFocusOccurrence(req.occurrenceId);
    });
  });

  // One pass per snapshot. Editing a paragraph should not rescan the entire
  // project for each block, its inline tokens and its review strip.
  const writerBlocks = $derived.by(() => {
    const result = new Map<string, Occurrence[]>();
    for (const occ of snapshot.occurrences) {
      const group = result.get(occ.blockId);
      if (group) group.push(occ);
      else result.set(occ.blockId, [occ]);
    }
    return snapshot.blocks.map(blk => {
      const blockOccurrences = result.get(blk.id) ?? [];
      let reviewCount = 0;
      let unresolved = 0;
      for (const occurrence of blockOccurrences) {
        if (occurrence.needsReview) reviewCount++;
        if (!occurrence.lexemeId) unresolved++;
      }
      return { blk, blockOccurrences, reviewCount, unresolved };
    });
  });

  function jumpToWatched(occurrenceId: string) {
    const found = snapshot.occurrences.find((o) => o.id === occurrenceId);
    if (found) {
      missingTargetOccurrenceId = null;
      onSelectOccurrence(found);
      void tick().then(() => scrollAndFocusOccurrence(found.id));
    } else {
      missingTargetOccurrenceId = occurrenceId;
    }
  }

  function hasWatchEvalError(w: WatchedPassageEval): boolean {
    return Boolean(w.formalAEvalError || w.tempBEvalError);
  }
</script>

{#if returnContextLabel && onReturnToLexicon}
  <div class="return-lexicon-bar">
    <Button variant="tinted" size="sm" onclick={onReturnToLexicon}>
      {interpolate(copy.returnToLexiconBar, { context: returnContextLabel })}
    </Button>
    {#if onDismissReturnBar}
      <button
        type="button"
        class="return-dismiss"
        onclick={onDismissReturnBar}
        aria-label={copy.blockCancelBtn}
      >
        ×
      </button>
    {/if}
  </div>
{/if}

{#if missingTargetOccurrenceId}
  <div class="watched-error-bar" role="alert">
    <StatusBadge tone="warn" label={copy.jumpTargetMissingBanner} />
    <div class="inline-edit-actions">
      {#if onReturnToLexicon}
        <Button variant="secondary" size="sm" onclick={onReturnToLexicon}>
          {copy.evoGoToLexiconBtn}
        </Button>
      {/if}
      <Button variant="ghost" size="sm" onclick={() => (missingTargetOccurrenceId = null)}>
        {copy.blockCancelBtn}
      </Button>
    </div>
  </div>
{/if}

<header class="page-header">
  <div class="story-toolbar">
    <h1 class="serif-title">{copy.storyHeading}</h1>
    <button class="to-composer" type="button" onclick={focusComposer}>{copy.storyComposerTitle} ↓</button>
  </div>
  {#if !snapshot.blocks.length}<p>{copy.storySubheading}</p>{/if}
</header>

<div class="story-two-col">
  <section class="story-stream">
    {#if snapshot.blocks.length === 0}
      <div class="empty-card">{copy.emptyBlocks}</div>
    {:else}
      {#each writerBlocks as { blk, blockOccurrences, reviewCount, unresolved }, idx (blk.id)}
        <article class={['prose-card', blk.kind === 'gazetteer_row' && 'gazetteer']} data-block-id={blk.id} tabindex="-1">
          <div class="prose-meta">
            <div class="meta-left">
              <span class="block-number">{idx + 1} · {blk.kind === 'gazetteer_row' ? copy.blockKindGazetteer : copy.blockKindParagraph}</span>
              <span class="lang-pill">{blk.langTag}</span>
            </div>
            <div class="block-tools">
              <button type="button" class="tool-btn edit-block" onclick={() => beginEdit(blk)}>
                {copy.blockEditBtn}
              </button>
              <details class="paragraph-tools" name="paragraph-tools">
                <summary>{locale === 'zh-CN' ? '更多' : 'More'}</summary>
                <div class="paragraph-actions">
                  <button
                    type="button"
                    class="tool-btn"
                    disabled={editBlockDraft.blockId === blk.id || Array.from(blk.rawText).length < 4}
                    onclick={() => onSplitBlock(blk)}
                  >
                    {copy.blockSplitBtn}
                  </button>
                  <button type="button" class="tool-btn" disabled={editBlockDraft.blockId === blk.id} onclick={() => onDuplicateBlock(blk.id)}>
                    {copy.blockDuplicateBtn}
                  </button>
                  <button
                    type="button"
                    class="tool-btn"
                    disabled={idx === 0}
                    onclick={() => onMoveBlock(blk.id, true)}
                  >
                    {copy.blockMoveUpBtn}
                  </button>
                  <button
                    type="button"
                    class="tool-btn"
                    disabled={idx === snapshot.blocks.length - 1}
                    onclick={() => onMoveBlock(blk.id, false)}
                  >
                    {copy.blockMoveDownBtn}
                  </button>
                </div>
              </details>
            </div>
          </div>

          {#if editBlockDraft.blockId === blk.id}
            <div class="inline-edit-box">
              <textarea
                class="inline-textarea ipa-text"
                bind:this={editField}
                aria-label={copy.blockEditBtn}
                spellcheck={false}
                rows={3}
                bind:value={editBlockDraft.text}
                disabled={Boolean(editBlockLockedRev) || editBlockOutcomeUncertain}
                oninput={onEditBlockEdited}
              ></textarea>
              {#if editBlockLockedRev}
                <div class="block-lock-banner" role="alert">
                  <span>{interpolate(copy.blockRefreshFailedBanner, { rev: editBlockLockedRev.slice(0, 12) })}</span>
                  <Button variant="primary" size="sm" onclick={onRetryEditBlockRefresh}>
                    {copy.lexRetryRefreshBtn}
                  </Button>
                </div>
              {:else if editBlockOutcomeUncertain}
                <div class="block-lock-banner" role="alert">
                  <span>{copy.submitUncertainBanner}</span>
                  <div class="inline-edit-actions">
                    <Button variant="primary" size="sm" disabled={editBlockSubmitting} onclick={onSaveEditBlock}>
                      {copy.submitRetrySameBtn}
                    </Button>
                    <Button variant="secondary" size="sm" onclick={onReloadCheckEditBlock}>
                      {copy.submitReloadCheckBtn}
                    </Button>
                  </div>
                </div>
              {/if}
              <div class="inline-edit-actions">
                <Button variant="ghost" size="sm" onclick={cancelEdit}
                  disabled={editBlockSubmitting || editBlockOutcomeUncertain || Boolean(editBlockLockedRev)}>
                  {copy.blockCancelBtn}
                </Button>
                <Button
                  variant="primary"
                  size="sm"
                  disabled={!editBlockDraft.text.trim() || editBlockSubmitting || editBlockOutcomeUncertain || Boolean(editBlockLockedRev)}
                  onclick={onSaveEditBlock}
                >
                  {copy.blockSaveEditBtn}
                </Button>
              </div>
            </div>
          {:else}
            <p class="prose-body ipa-text">
              {#each sliceBlockInlineSpans(blk.rawText, blockOccurrences) as seg}
                {#if seg.kind === 'text'}
                  {seg.text}
                {:else}
                  <button
                    type="button"
                    data-occurrence-id={seg.occurrence.id}
                    class={[
                      'inline-token',
                      selectedOccurrenceId === seg.occurrence.id && 'selected',
                      seg.occurrence.needsReview && 'needs-review',
                    ]}
                    onclick={() => onSelectOccurrence(seg.occurrence)}
                  >
                    {seg.text}
                  </button>
                {/if}
              {/each}
            </p>
          {/if}

          {#if blockOccurrences.length > 0}
            <details class="annotations" open={reviewCount > 0}>
              <summary>
                {locale === 'zh-CN' ? '词形标记' : 'Annotations'} {blockOccurrences.length}
                {#if reviewCount}<span class="occ-review"> · {copy.needsReviewTag} {reviewCount}</span>{/if}
                {#if unresolved}<span class="occ-unknown"> · {copy.pronunciationUnknown} {unresolved}</span>{/if}
              </summary>
              <div class="occ-strip">
              {#each blockOccurrences as occ}
                <button
                  type="button"
                  data-occ-pill-id={occ.id}
                  class={[
                    'occ-pill',
                    selectedOccurrenceId === occ.id && 'selected',
                    occ.needsReview && 'review-pill',
                  ]}
                  onclick={() => onSelectOccurrence(occ)}
                >
                  <span class="occ-surface">{occ.surface}</span>
                  {#if occ.needsReview}
                    <span class="occ-review">{copy.needsReviewTag}</span>
                  {:else if occ.spellingConfirmed}
                    <span class="occ-tag">{copy.spellingConfirmedTag}</span>
                  {/if}
                  {#if !occ.lexemeId}
                    <span class="occ-unknown">{copy.pronunciationUnknown}</span>
                  {/if}
                </button>
              {/each}
              </div>
            </details>
          {/if}
        </article>
      {/each}
    {/if}

    <!-- Watched Passages Regression Strip (A06 / C23) -->
    <section class="watched-card">
      <div class="watched-header">
        <div>
          <h2 class="panel-title">{copy.watchedHeading}</h2>
          <p class="panel-sub">{copy.watchedSubheading}</p>
        </div>
      </div>

      {#if watchedEvalError}
        <div class="watched-error-bar" role="alert">
          <StatusBadge tone="danger" label={copy.watchedRequestFailed} />
          <Button variant="secondary" size="sm" onclick={() => onRetryWatched?.()}>
            {copy.watchedRetryBtn}
          </Button>
        </div>
      {/if}

      {#if watchedEvals.length === 0 && !watchedEvalError}
        <p class="empty-inline">{copy.watchedEmpty}</p>
      {:else if watchedEvals.length > 0}
        <div class="watched-list">
          {#each watchedEvals as w}
            <button
              type="button"
              class={['watched-row', w.anyWatchedAlert && 'alert-row']}
              onclick={() => jumpToWatched(w.occurrenceId)}
            >
              <div class="watched-main">
                <strong>{w.label}</strong>
                <div class="watched-attrs">
                  {#if w.watchSpelling}
                    <span class="attr-chip">{copy.sandboxCanonSpelling}: ⟨{w.currentSpelling}⟩</span>
                  {/if}
                  {#if w.watchPronunciation}
                    <span class="attr-chip ipa-text">
                      {copy.sandboxCanonPron}: {w.formalAPronunciation === '' ? '∅' : `/${w.formalAPronunciation ?? '?'}/`}
                      {#if w.tempBEvalError}
                        → B: !
                      {:else if w.tempBPronunciation === ''}
                        → B: ∅
                      {:else if w.tempBPronunciation}
                        → B: /{w.tempBPronunciation}/
                      {/if}
                    </span>
                  {/if}
                  {#if w.watchReferent}
                    <span class="attr-chip">Referent</span>
                  {/if}
                </div>
              </div>
              <StatusBadge
                tone={w.needsReview || hasWatchEvalError(w)
                  ? 'danger'
                  : w.pronunciationDiffersAVsB
                    ? 'compare'
                    : w.anyWatchedAlert
                      ? 'warn'
                      : 'ok'}
                label={w.needsReview
                  ? copy.needsReviewTag
                  : hasWatchEvalError(w)
                    ? copy.watchedEvalError
                    : w.pronunciationDiffersAVsB
                      ? copy.watchedDiffB
                      : w.anyWatchedAlert
                        ? copy.watchedChanged
                        : copy.watchedOk}
              />
            </button>
          {/each}
        </div>
      {/if}
    </section>
  </section>

  <!-- Right Column: Add Block Composer (Session-preserved & frozen-commit guarded, `3B04`) -->
  <section class="composer-panel">
    <h2 id="composer-title" tabindex="-1" class="panel-title">{copy.storyComposerTitle}</h2>
    <SegmentedControl
      options={blockKindOptions}
      bind:value={newBlockDraft.kind}
      ariaLabel={copy.storyComposerTitle}
      onchange={() => onNewBlockEdited()}
    />
    <div class="lang-select-field">
      <label class="field-mini-label" for="story-block-lang">{copy.blockLangLabel}</label>
      <select
        id="story-block-lang"
        class="composer-select"
        bind:value={newBlockDraft.langTag}
        disabled={Boolean(newBlockLockedRev) || newBlockOutcomeUncertain}
        onchange={onNewBlockEdited}
      >
        <option value="zh-CN">{copy.blockLangZh}</option>
        <option value="en">{copy.blockLangEn}</option>
        <option value="und">{copy.blockLangUnd}</option>
      </select>
    </div>
    <TextInput
      id="story-block-input"
      label={copy.blockTextLabel}
      bind:value={newBlockDraft.rawText}
      placeholder={copy.blockTextPlaceholder}
      multiline
      ipa
      rows={4}
      disabled={Boolean(newBlockLockedRev) || newBlockOutcomeUncertain}
      oninput={() => {
        newBlockDraft.selectedMatchIndex = null;
        onNewBlockEdited();
      }}
    />
    <TextInput
      id="story-surface-input"
      label={copy.undecidedSurfaceLabel}
      bind:value={newBlockDraft.surface}
      placeholder={copy.undecidedSurfacePlaceholder}
      hint={copy.undecidedSurfaceHint}
      disabled={Boolean(newBlockLockedRev) || newBlockOutcomeUncertain}
      oninput={() => {
        newBlockDraft.selectedMatchIndex = null;
        onNewBlockEdited();
      }}
    />
    {#if surfacePlan.status === 'not_found'}
      <div class="surface-hint-box warn" role="status">
        {copy.surfaceNotFoundNotice}
      </div>
    {:else if surfacePlan.status === 'needs_selection'}
      <div class="surface-hint-box" role="group" aria-label={copy.surfaceChooseMatchLabel}>
        <span class="field-mini-label">{copy.surfaceChooseMatchLabel}</span>
        <div class="match-choice-list">
          {#each surfacePlan.matches as m}
            <button
              type="button"
              class={['match-choice-btn', newBlockDraft.selectedMatchIndex === m.index && 'active']}
              onclick={() => {
                newBlockDraft.selectedMatchIndex = m.index;
                onNewBlockEdited();
              }}
            >
              <strong>#{m.index + 1}</strong>
              <span>{m.excerpt}</span>
            </button>
          {/each}
        </div>
      </div>
    {:else if surfacePlan.status === 'ready'}
      {#if surfacePlan.matches.length > 1}
        <div class="surface-hint-box" role="group" aria-label={copy.surfaceChooseMatchLabel}>
          <span class="field-mini-label">{copy.surfaceChooseMatchLabel}</span>
          <div class="match-choice-list">
            {#each surfacePlan.matches as m}
              <button
                type="button"
                class={['match-choice-btn', newBlockDraft.selectedMatchIndex === m.index && 'active']}
                onclick={() => {
                  newBlockDraft.selectedMatchIndex = m.index;
                  onNewBlockEdited();
                }}
              >
                <strong>#{m.index + 1}</strong>
                <span>{m.excerpt}</span>
              </button>
            {/each}
          </div>
        </div>
      {/if}
      <div class="surface-ref-panel">
        <label class="field-mini-label" for="story-ref-mode">{copy.surfaceReferentModeLabel}</label>
        <select
          id="story-ref-mode"
          class="composer-select"
          value={newBlockDraft.referentMode}
          disabled={Boolean(newBlockLockedRev) || newBlockOutcomeUncertain}
          onchange={(e) => {
            newBlockDraft.referentMode = (e.currentTarget as HTMLSelectElement)
              .value as SurfaceReferentMode;
            onNewBlockEdited();
          }}
        >
          <option value="none">{copy.surfaceRefNone}</option>
          {#if snapshot.referents.length > 0}
            <option value="existing">{copy.surfaceRefExisting}</option>
          {/if}
          <option value="new">{copy.surfaceRefNew}</option>
        </select>

        {#if newBlockDraft.referentMode === 'existing' && snapshot.referents.length > 0}
          <select
            class="composer-select"
            bind:value={newBlockDraft.existingReferentId}
            disabled={Boolean(newBlockLockedRev) || newBlockOutcomeUncertain}
            onchange={onNewBlockEdited}
          >
            <option value="">—</option>
            {#each snapshot.referents as ref}
              <option value={ref.id}>
                {ref.labels[locale] ?? ref.labels['zh-CN'] ?? ref.labels.en ?? ref.id} ({ref.kind})
              </option>
            {/each}
          </select>
        {:else if newBlockDraft.referentMode === 'new'}
          <label class="field-mini-label" for="story-ref-kind">{copy.surfaceRefKindLabel}</label>
          <select
            id="story-ref-kind"
            class="composer-select"
            bind:value={newBlockDraft.newReferentKind}
            disabled={Boolean(newBlockLockedRev) || newBlockOutcomeUncertain}
            onchange={onNewBlockEdited}
          >
            {#each referentKindOptions as rk}
              <option value={rk}>{rk}</option>
            {/each}
          </select>
        {/if}
      </div>
    {/if}
    {#if newBlockLockedRev}
      <div class="block-lock-banner" role="alert">
        <span>{interpolate(copy.blockRefreshFailedBanner, { rev: newBlockLockedRev.slice(0, 12) })}</span>
        <Button variant="primary" size="sm" onclick={onRetryNewBlockRefresh}>
          {copy.lexRetryRefreshBtn}
        </Button>
      </div>
    {:else if newBlockOutcomeUncertain}
      <div class="block-lock-banner" role="alert">
        <span>{copy.submitUncertainBanner}</span>
        <div class="inline-edit-actions">
          <Button variant="primary" size="sm" disabled={newBlockSubmitting} onclick={onSubmitNewBlock}>
            {copy.submitRetrySameBtn}
          </Button>
          <Button variant="secondary" size="sm" onclick={onReloadCheckNewBlock}>
            {copy.submitReloadCheckBtn}
          </Button>
        </div>
      </div>
    {/if}
    <div class="panel-actions">
      <Button
        variant="primary"
        disabled={!newBlockDraft.rawText.trim() ||
          surfacePlan.status === 'needs_selection' ||
          newBlockSubmitting ||
          Boolean(newBlockLockedRev)}
        onclick={onSubmitNewBlock}
      >
        <Icons name="plus" size={14} />
        <span>{copy.commitBlockBtn}</span>
      </Button>
    </div>
  </section>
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
    font-size: 22px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .page-header p {
    margin: 0;
    font-size: 13px;
    color: var(--ink-muted);
  }

  .story-toolbar { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .to-composer {
    display: none; padding: 5px; border: none; background: transparent;
    color: var(--brand-ink); font: 500 13px var(--font-ui); cursor: pointer;
  }
  .block-number, .annotations summary { color: var(--ink-muted); font-size: 12px; }
  .annotations summary { cursor: pointer; width: fit-content; padding: 2px 0; }

  .story-two-col {
    display: grid;
    grid-template-columns: minmax(0, 1.35fr) minmax(0, 0.9fr);
    gap: 18px;
    align-items: start;
  }

  .story-stream {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0;
  }

  .prose-card,
  .watched-card,
  .composer-panel {
    min-width: 0;
    padding: 8px 4px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .prose-card { gap: 5px; scroll-margin: 12px; }
  .watched-card { border-top: 1px solid var(--hairline-subtle); }

  @container canvas (min-width: 821px) {
    .story-two-col {
      flex: 1;
      min-height: 240px;
      grid-template-rows: minmax(0, 1fr);
      grid-template-columns: minmax(0, 1fr) clamp(310px, 34%, 500px);
      align-items: stretch;
    }
    .story-stream, .composer-panel {
      min-height: 0;
      overflow: auto;
      scroll-padding-block: 8px;
    }
    .story-stream { padding: 4px; }
    .prose-card, .watched-card, .composer-panel > :global(*) { flex-shrink: 0; }
    .composer-panel {
      padding: 8px 8px 16px 20px;
      border-left: 1px solid var(--hairline-subtle);
    }
  }

  .prose-card.gazetteer {
    padding-left: 12px;
    border-left: 4px solid var(--track-compare);
  }

  .prose-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }

  .meta-left {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .lang-pill {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--ink-muted);
  }

  .block-tools {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-wrap: wrap;
  }

  .paragraph-tools summary {
    color: var(--ink-secondary);
    font-size: 12px;
    cursor: pointer;
    padding: 4px 6px;
  }
  .paragraph-tools[open] summary { color: var(--brand-ink); }
  .paragraph-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    border-left: 1px solid var(--hairline-subtle);
    padding-left: 6px;
  }
  .prose-card:focus { outline: 2px solid var(--brand-border); outline-offset: 2px; }
  .tool-btn {
    border: 1px solid transparent;
    background: transparent;
    color: var(--ink-muted);
    font-family: var(--font-ui);
    font-size: 11.5px;
    padding: 3px 7px;
    border-radius: 5px;
    cursor: pointer;
    transition: var(--control-transition);
  }

  .tool-btn:hover:not(:disabled) {
    background: var(--brand-tint);
    color: var(--brand-ink);
  }

  .tool-btn:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .prose-body {
    margin: 0;
    max-width: 72ch;
    font-family: var(--font-serif);
    font-size: 17px;
    line-height: 1.9;
    color: var(--ink-primary);
  }

  .inline-token {
    display: inline;
    padding: 0 2px;
    margin: 0 1px;
    border: none;
    border-bottom: 1.5px dashed var(--brand-accent);
    border-radius: 3px 3px 0 0;
    background: color-mix(in srgb, var(--camellia-shell) 20%, transparent);
    color: var(--brand-ink);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
    transition: background-color var(--dur-micro) ease;
  }

  .inline-token:hover,
  .inline-token.selected {
    background: var(--brand-wash);
    border-bottom-style: solid;
  }

  .inline-token.needs-review {
    border-bottom-color: var(--status-warn);
    background: var(--status-warn-bg);
    color: var(--status-warn);
  }

  .inline-edit-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .inline-textarea {
    width: 100%;
    padding: 9px 11px;
    border: 1px solid var(--brand-accent);
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    color: var(--ink-primary);
    font-size: 15px;
    line-height: 1.75;
    resize: vertical;
  }

  .inline-edit-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  .occ-strip {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
    padding-top: 8px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .occ-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px;
    border: 1px solid transparent;
    background: transparent;
    font-family: var(--font-ui);
    font-size: 12px;
    cursor: pointer;
    transition: var(--control-transition);
  }

  .occ-pill:hover,
  .occ-pill.selected {
    background: var(--brand-wash);
    border-color: var(--brand-ink);
  }

  .occ-pill.review-pill {
    border-color: var(--status-warn);
    background: var(--status-warn-bg);
  }

  .occ-surface {
    font-weight: 700;
    color: var(--brand-ink);
  }

  .occ-tag {
    font-size: 11px;
    color: var(--ink-secondary);
  }

  .occ-review {
    font-size: 11px;
    font-weight: 600;
    color: var(--status-warn);
  }

  .occ-unknown {
    font-size: 11px;
    color: var(--track-compare);
    font-weight: 500;
  }

  .panel-title {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 16px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .panel-sub {
    margin: 3px 0 0;
    font-size: 12px;
    color: var(--ink-muted);
  }

  .watched-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .watched-row {
    width: 100%;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    text-align: left;
    cursor: pointer;
    font-family: var(--font-ui);
    transition: border-color var(--dur-micro) ease;
  }

  .watched-row:hover {
    border-color: var(--brand-border);
  }

  .watched-row.alert-row {
    border-color: color-mix(in srgb, var(--track-compare) 45%, var(--hairline-subtle));
    background: var(--track-compare-bg);
  }

  .watched-main {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .watched-main strong {
    font-size: 13px;
    color: var(--ink-primary);
  }

  .watched-attrs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .attr-chip {
    font-size: 11.5px;
    color: var(--ink-secondary);
  }

  .return-lexicon-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 7px 12px;
    border-radius: var(--radius-sm);
    background: var(--brand-wash);
    border: 1px solid var(--brand-border);
  }

  .return-dismiss {
    border: none;
    background: transparent;
    color: var(--ink-muted);
    font-size: 16px;
    cursor: pointer;
    padding: 2px 6px;
  }

  .watched-error-bar,
  .block-lock-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 9px 12px;
    border-radius: var(--radius-sm);
    background: var(--status-warn-bg);
    border: 1px solid color-mix(in srgb, var(--status-warn) 35%, transparent);
    font-size: 12px;
    color: var(--ink-primary);
  }

  .watched-error-bar {
    background: var(--status-danger-bg);
    border-color: color-mix(in srgb, var(--status-danger) 35%, transparent);
  }

  .empty-card {
    padding: 28px;
    text-align: center;
    background: var(--surface-elevated);
    border: 1px dashed var(--hairline-strong);
    border-radius: var(--radius-lg);
    color: var(--ink-muted);
    font-size: 13.5px;
  }

  .empty-inline {
    margin: 0;
    font-size: 12.5px;
    color: var(--ink-muted);
  }

  .lang-select-field,
  .surface-ref-panel {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .field-mini-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--ink-secondary);
  }

  .composer-select {
    height: var(--h-control-md);
    padding: 0 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-size: 12.5px;
    font-family: var(--font-ui);
  }

  .surface-hint-box {
    padding: 9px 11px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-subtle);
    font-size: 12px;
    color: var(--ink-primary);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .surface-hint-box.warn {
    background: var(--status-warn-bg);
    border-color: color-mix(in srgb, var(--status-warn) 35%, transparent);
  }

  .match-choice-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .match-choice-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    text-align: left;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-size: 12px;
    cursor: pointer;
  }

  .match-choice-btn.active {
    border-color: var(--brand-accent);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .panel-actions {
    display: flex;
    justify-content: flex-end;
    padding-top: 4px;
  }

  @container canvas (max-width: 820px) {
    .to-composer { display: block; }
    .story-two-col {
      grid-template-columns: 1fr;
    }
  }
</style>
