<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Button from './Button.svelte';
  import StatusBadge from './StatusBadge.svelte';
  import { alignFormalAVsCandidateB } from '../lib/diffAlignment';
  import {
    classifyEvolutionRow,
    summarizeAttribution,
  } from '../lib/evolutionAttribution';
  import { interpolate, t, type UiLocale } from '../lib/i18n';
  import type { ProjectEvolutionReport, ProjectEvolutionRow } from '../lib/ipc';
  import { reviewOrder } from '../lib/evolutionOrder';
  import { paginateItems } from '../lib/lexiconQuery';
  import {
    attachPageKeyNav,
    captureFocusedItemIndex,
    computePageCapacity,
    createViewportCapacityObserver,
    pickVisibleResizeAnchor,
    resolvePageAfterResize,
    restoreFocusAfterPageTurn,
    shouldIgnorePageKeyNav,
  } from '../lib/viewportPagination';

  export type DiffFilter = 'all' | 'changed' | 'missing_ipa' | 'needs_anchor_review';

  interface Props {
    locale: UiLocale;
    report: ProjectEvolutionReport | null;
    loading?: boolean;
    error?: string | null;
    activeFilter?: DiffFilter;
    expandedLexemeId?: string | null;
    page?: number;
    pageSize?: number;
    autoFitPageSize?: boolean;
    onJumpToLexeme?: (lexemeId: string) => void;
    onGoToForge?: () => void;
    onGoToLexicon?: () => void;
  }

  let {
    locale,
    report,
    loading = false,
    error = null,
    activeFilter = $bindable<DiffFilter>('all'),
    expandedLexemeId = $bindable<string | null>(null),
    page = $bindable(1),
    pageSize = $bindable(25),
    autoFitPageSize = $bindable(true),
    onJumpToLexeme,
    onGoToForge,
    onGoToLexicon,
  }: Props = $props();

  const copy = $derived(t(locale));
  let diffWrapEl = $state<HTMLDivElement | null>(null);
  let autoMeasuredRows = $state(12);

  const attributionSummary = $derived(summarizeAttribution(report?.rows ?? []));

  const filteredRows = $derived.by(() => {
    const rows = report?.rows ?? [];
    if (activeFilter === 'changed') {
      return rows.filter((r) => r.differsAVsB);
    }
    if (activeFilter === 'missing_ipa') {
      return rows.filter((r) => r.status === 'missing_ipa');
    }
    if (activeFilter === 'needs_anchor_review') {
      return rows.filter((r) => r.status === 'needs_anchor_review');
    }
    return reviewOrder(rows);
  });

  const effectivePageSize = $derived(autoFitPageSize ? autoMeasuredRows : pageSize);
  const pageSlice = $derived(paginateItems(filteredRows, page, effectivePageSize));

  $effect(() => {
    const el = diffWrapEl;
    if (!el || !autoFitPageSize) return;
    const handle = createViewportCapacityObserver(
      el,
      ({ height }) =>
        computePageCapacity({
          availableHeight: height,
          reservedHeight: 38,
          rowHeight: 42,
          minRows: 3,
        }),
      (nextSize) => {
        const currentItems = untrack(() => filteredRows);
        const currentPage = untrack(() => page);
        const curSlice = paginateItems(currentItems, currentPage, untrack(() => autoMeasuredRows));
        const visibleIds = curSlice.items.map((row) => row.lexemeId);
        const anchorId = pickVisibleResizeAnchor(
          visibleIds,
          untrack(() => expandedLexemeId),
        );
        autoMeasuredRows = nextSize;
        page = resolvePageAfterResize({
          items: currentItems,
          getId: (row) => row.lexemeId,
          anchorId,
          fallbackId: visibleIds[0] ?? null,
          currentPage,
          newPageSize: nextSize,
        });
      },
    );
    return () => handle.disconnect();
  });

  $effect(() => {
    const el = diffWrapEl;
    if (!el) return;
    return attachPageKeyNav(el, handleDiffTableKeydown);
  });

  function handleDiffTableKeydown(event: KeyboardEvent) {
    if (shouldIgnorePageKeyNav(event)) return;
    if (event.key === 'PageDown' && pageSlice.page < pageSlice.totalPages) {
      event.preventDefault();
      const idx = captureFocusedItemIndex(diffWrapEl, 'tbody button[aria-expanded]');
      page += 1;
      void tick().then(() =>
        restoreFocusAfterPageTurn(diffWrapEl, 'tbody button[aria-expanded]', idx),
      );
    } else if (event.key === 'PageUp' && pageSlice.page > 1) {
      event.preventDefault();
      const idx = captureFocusedItemIndex(diffWrapEl, 'tbody button[aria-expanded]');
      page -= 1;
      void tick().then(() =>
        restoreFocusAfterPageTurn(diffWrapEl, 'tbody button[aria-expanded]', idx),
      );
    }
  }
  const alignmentsByLexeme = $derived.by(() => {
    const map = new Map<string, ReturnType<typeof alignFormalAVsCandidateB>>();
    for (const row of pageSlice.items) {
      map.set(row.lexemeId, alignFormalAVsCandidateB(row));
    }
    return map;
  });

  $effect(() => {
    if (report && !loading && !error && page > pageSlice.totalPages) {
      page = pageSlice.totalPages;
    }
  });

  function setFilter(next: DiffFilter) {
    activeFilter = next;
    page = 1;
  }

  function toggleRow(id: string) {
    expandedLexemeId = expandedLexemeId === id ? null : id;
  }

  function shortGloss(row: ProjectEvolutionRow): string {
    if (locale === 'zh-CN') {
      return row.shortGlossZh ?? row.shortGlossEn ?? '';
    }
    return row.shortGlossEn ?? row.shortGlossZh ?? '';
  }

  function formatSegments(segs: string[] | null): string {
    if (!segs) return '—';
    if (segs.length === 0) return '∅';
    return `/${segs.join('')}/`;
  }

  function rowReason(row: ProjectEvolutionRow): string {
    const kind = classifyEvolutionRow(row);
    if (kind === 'needs_anchor_review') {
      return row.anchorResolution
        ? copy.anchorNotes[row.anchorResolution]
        : copy.evoNeedsAnchorReview;
    }
    if (kind === 'missing_ipa') return copy.evoMissingIpa;
    if (kind === 'eval_error') return copy.evoEvalError;
    if (kind === 'direct_hit_diff') {
      return locale === 'zh-CN'
        ? '当前规则直接命中此词，导致候选 B 与正式版 A 读音不同'
        : 'Directly matched by the current rule, differing from Formal A';
    }
    if (kind === 'replaced_rule_diff') {
      const missDetail = row.nonMatchReasonB ? `（${copy.nonMatch[row.nonMatchReasonB]}）` : '';
      return locale === 'zh-CN'
        ? `未命中当前规则${missDetail}；差异来自候选方案替换了正式版 A 原先应用的规则`
        : `Not matched by this rule; differs from Formal A because the candidate replaces an earlier formal rule`;
    }
    if (kind === 'direct_hit_same') {
      return locale === 'zh-CN'
        ? '当前规则命中此词，但终态读音与正式版 A 相同'
        : 'Matched by this rule, with the same final pronunciation as Formal A';
    }
    if (row.nonMatchReasonB) return copy.nonMatch[row.nonMatchReasonB];
    return copy.sandboxUnchanged;
  }

  function rowAlignment(row: ProjectEvolutionRow) {
    return alignmentsByLexeme.get(row.lexemeId) ?? alignFormalAVsCandidateB(row);
  }
</script>

<section class="diff-shell" aria-label={copy.evoTableAria}>
  <div class="diff-top">
      {#if report && report.retiredExcluded > 0}
        <span class="retired-note">
          {interpolate(copy.evoRetiredExcluded, { n: report.retiredExcluded })}
        </span>
      {/if}

    {#if report}
      <div class="filter-pills" role="group" aria-label={copy.evoHeading}>
        <button
          type="button"
          aria-pressed={activeFilter === 'all'}
          class={['filter-pill', activeFilter === 'all' && 'active']}
          onclick={() => setFilter('all')}
        >
          {copy.evoFilterAll} ({report.activeTotal})
        </button>
        <button
          type="button"
          aria-pressed={activeFilter === 'changed'}
          class={['filter-pill', activeFilter === 'changed' && 'active']}
          onclick={() => setFilter('changed')}
        >
          {copy.evoFilterChanged} ({report.changedAVsB})
        </button>
        <button
          type="button"
          aria-pressed={activeFilter === 'missing_ipa'}
          class={['filter-pill', activeFilter === 'missing_ipa' && 'active']}
          onclick={() => setFilter('missing_ipa')}
        >
          {copy.evoFilterMissingIpa} ({report.missingIpaCount})
        </button>
        {#if activeFilter === 'needs_anchor_review' || (report.needsAnchorReviewCount ?? 0) > 0}
          <button
            type="button"
            aria-pressed={activeFilter === 'needs_anchor_review'}
            class={['filter-pill', activeFilter === 'needs_anchor_review' && 'active']}
            onclick={() => setFilter('needs_anchor_review')}
          >
            {copy.evoFilterNeedsAnchor} ({report.needsAnchorReviewCount ?? 0})
          </button>
        {/if}
        {#if attributionSummary.totalDiff > 0}
          <span class="attr-breakdown" aria-live="polite">
            {locale === 'zh-CN'
              ? `直接命中 ${attributionSummary.directHitDiff} · 替换旧规则差异 ${attributionSummary.replacedRuleDiff}`
              : `Direct hits ${attributionSummary.directHitDiff} · Replaced-rule diff ${attributionSummary.replacedRuleDiff}`}
          </span>
        {/if}
      </div>
    {/if}
  </div>

  {#if error}
    <div class="diff-banner danger" role="alert">{error}</div>
  {:else if report?.candidateBError}
    <div class="diff-banner warn" role="alert">
      {copy.evoBrokenDraftNotice} ({report.candidateBError})
    </div>
  {/if}

  {#if error || report?.candidateBError}
    <!-- An invalid evaluation must never fall through to the empty-lexicon CTA. -->
  {:else if loading && !report}
    <div class="diff-empty">{copy.evoLoading}</div>
  {:else if !report || report.activeTotal === 0}
    <div class="diff-empty">
      <p>{copy.evoEmptyLexicon}</p>
      <div class="empty-actions">
        {#if onGoToForge}
          <Button variant="primary" size="sm" onclick={onGoToForge}>
            {copy.evoGoToForgeBtn}
          </Button>
        {/if}
        {#if onGoToLexicon}
          <Button variant="secondary" size="sm" onclick={onGoToLexicon}>
            {copy.evoGoToLexiconBtn}
          </Button>
        {/if}
      </div>
    </div>
  {:else if pageSlice.items.length === 0}
    <div class="diff-empty">{copy.evoEmptyFilter}</div>
  {:else}
    <div
      class="diff-table-wrap"
      role="region"
      aria-label={copy.evoTableAria}
      bind:this={diffWrapEl}
    >
      <table class="diff-table">
        <thead>
          <tr>
            <th>{copy.evoColEntry}</th>
            <th>{copy.evoColFormalA}</th>
            <th class="col-b-head">{copy.evoColCandidateB}</th>
            <th>{copy.evoColReason}</th>
          </tr>
        </thead>
        <tbody>
          {#each pageSlice.items as row (row.lexemeId)}
            <tr
              class={[
                'diff-row',
                expandedLexemeId === row.lexemeId && 'expanded',
                row.differsAVsB && 'has-diff',
              ]}
              onclick={() => toggleRow(row.lexemeId)}
            >
              <td class="entry-cell">
                <button
                  type="button"
                  class="row-expand-btn"
                  aria-expanded={expandedLexemeId === row.lexemeId}
                  aria-label={interpolate(copy.evoRowExpandLabel, { word: row.citationSpelling })}
                  onclick={(e) => {
                    e.stopPropagation();
                    toggleRow(row.lexemeId);
                  }}
                >
                  <span class="expand-caret" aria-hidden="true">
                    {expandedLexemeId === row.lexemeId ? '▾' : '▸'}
                  </span>
                  <span class="entry-head">{row.citationSpelling}</span>
                </button>
                {#if shortGloss(row)}
                  <span class="entry-gloss">{shortGloss(row)}</span>
                {/if}
              </td>
              <td class="ipa-cell ipa-text">
                {#if row.status === 'missing_ipa'}
                  <span class="muted-cell">—</span>
                {:else}
                  {formatSegments(row.formalASegments)}
                {/if}
              </td>
              <td class={['ipa-cell ipa-text', row.differsAVsB && 'col-b-cell']}>
                {#if row.status === 'missing_ipa'}
                  <span class="muted-cell">—</span>
                {:else if row.candidateBSegments?.length === 0}
                  ∅
                {:else if row.candidateBSegments}
                  <span class="ipa-seg-wrap">
                    /{#each row.candidateBSegments as seg, idx}<span
                        class={[
                          'ipa-seg',
                          rowAlignment(row).aligned &&
                            rowAlignment(row).candidateBChangedMask[idx] &&
                            'seg-changed',
                        ]}
                      >{seg}</span>{/each}/
                  </span>
                {:else}
                  <span class="muted-cell">!</span>
                {/if}
              </td>
              <td class="status-cell">
                {#if classifyEvolutionRow(row) === 'needs_anchor_review'}
                  <StatusBadge tone="danger" label={copy.evoNeedsAnchorReview} />
                {:else if classifyEvolutionRow(row) === 'direct_hit_diff'}
                  <StatusBadge
                    tone="compare"
                    label={locale === 'zh-CN' ? '命中当前规则' : 'Direct rule hit'}
                  />
                {:else if classifyEvolutionRow(row) === 'replaced_rule_diff'}
                  <StatusBadge
                    tone="warn"
                    label={locale === 'zh-CN' ? '替换旧规则差异' : 'Replaced-rule diff'}
                  />
                {:else if classifyEvolutionRow(row) === 'direct_hit_same'}
                  <StatusBadge
                    tone="muted"
                    label={locale === 'zh-CN' ? '命中 · 终态同 A' : 'Hit · same as A'}
                  />
                {:else if classifyEvolutionRow(row) === 'missing_ipa'}
                  <StatusBadge tone="muted" label={copy.evoMissingIpa} />
                {:else if classifyEvolutionRow(row) === 'eval_error'}
                  <StatusBadge tone="danger" label={copy.evoEvalError} />
                {:else}
                  <span class="reason-muted">{copy.sandboxUnchanged}</span>
                {/if}
              </td>
            </tr>

            {#if expandedLexemeId === row.lexemeId}
              <tr class="detail-row">
                <td colspan="4">
                  <div class="detail-panel">
                    <div class="detail-kv">
                      <span>{copy.colIpa}</span>
                      <span class="ipa-text">
                        {row.underlyingSegments.length > 0
                          ? `/${row.underlyingSegments.join(' ')}/`
                          : copy.evoMissingIpa}
                      </span>
                    </div>
                    {#if rowAlignment(row).aligned && rowAlignment(row).slots.length > 0}
                      <div class="detail-kv">
                        <span>A ↔ B</span>
                        <span class="aligned-slots ipa-text">
                          {#each rowAlignment(row).slots as slot}
                            <span
                              class={[
                                'slot-chip',
                                slot.kind === 'deleted_in_b' && 'slot-del',
                                slot.kind === 'inserted_in_b' && 'slot-ins',
                                slot.kind === 'changed' && 'slot-chg',
                              ]}
                            >
                              {slot.underlyingSegment ?? '∅'} →
                              {slot.formalASegments.length > 0 ? slot.formalASegments.join('') : '∅'} /
                              {slot.candidateBSegments.length > 0 ? slot.candidateBSegments.join('') : '∅'}
                            </span>
                          {/each}
                        </span>
                      </div>
                    {/if}
                    <div class="detail-kv">
                      <span>{copy.evoDetailTrace}</span>
                      <span>{rowReason(row)}</span>
                    </div>
                    {#if row.anchorResolution && row.anchorResolution !== 'default_stage_start'}
                      <div class="detail-kv">
                        <span>{copy.evoDetailAnchor}</span>
                        <span>{copy.anchorNotes[row.anchorResolution]}</span>
                      </div>
                    {/if}
                    <div class="detail-kv">
                      <span>{copy.evoDetailRefs}</span>
                      <span>{row.occurrenceCount}</span>
                    </div>
                    {#if onJumpToLexeme}
                      <div class="detail-actions">
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => onJumpToLexeme(row.lexemeId)}
                        >
                          {copy.evoJumpLexemeBtn}
                        </Button>
                      </div>
                    {/if}
                  </div>
                </td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
    </div>

    <div class="pagination-bar">
      <span class="page-summary">
        {locale === 'zh-CN'
          ? `第 ${pageSlice.startIndex + 1}–${pageSlice.endIndex} 项，共 ${pageSlice.totalItems} 项`
          : `${pageSlice.startIndex + 1}–${pageSlice.endIndex} of ${pageSlice.totalItems}`}
      </span>
      <div class="page-controls">
        <select
          class="page-size-select"
          aria-label={copy.pageSizeLabel}
          value={autoFitPageSize ? 'auto' : String(pageSize)}
          onchange={(e) => {
            const v = (e.currentTarget as HTMLSelectElement).value;
            if (v === 'auto') {
              autoFitPageSize = true;
            } else {
              autoFitPageSize = false;
              pageSize = Number(v);
            }
            page = 1;
          }}
        >
          <option value="auto">{locale === 'zh-CN' ? `适应窗口（${autoMeasuredRows} / ${copy.pageUnit}）` : `Fit window (${autoMeasuredRows})`}</option>
          <option value="25">25 / {copy.pageUnit}</option>
          <option value="50">50 / {copy.pageUnit}</option>
          <option value="100">100 / {copy.pageUnit}</option>
        </select>
        {#if pageSlice.totalPages > 1}
          <Button variant="ghost" size="sm" disabled={pageSlice.page <= 1} onclick={() => (page -= 1)}>
            ‹ {copy.pagePrev}
          </Button>
          <span class="page-num">{pageSlice.page} / {pageSlice.totalPages}</span>
          <Button
            variant="ghost"
            size="sm"
            disabled={pageSlice.page >= pageSlice.totalPages}
            onclick={() => (page += 1)}
          >
            {copy.pageNext} ›
          </Button>
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .diff-shell {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .diff-top {
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .attr-breakdown {
    margin-left: auto;
    align-self: center;
    font-size: 12px;
    color: var(--ink-secondary);
    font-variant-numeric: tabular-nums;
  }

  .retired-note {
    font-size: 12px;
    color: var(--ink-muted);
  }

  .filter-pills {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }

  .filter-pill {
    height: 28px;
    padding: 0 11px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--ink-secondary);
    font-family: var(--font-ui);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: var(--control-transition);
  }

  .filter-pill:hover {
    border-color: var(--brand-border);
    color: var(--ink-primary);
  }

  .filter-pill.active {
    border-color: var(--brand-ink);
    color: var(--brand-ink);
    font-weight: 600;
  }

  .diff-banner {
    padding: 8px 11px;
    border-radius: var(--radius-sm);
    font-size: 12.5px;
  }

  .diff-banner.warn {
    background: var(--status-warn-bg);
    border: 1px solid color-mix(in srgb, var(--status-warn) 35%, transparent);
    color: var(--ink-primary);
  }

  .diff-banner.danger {
    background: var(--status-danger-bg);
    border: 1px solid color-mix(in srgb, var(--status-danger) 35%, transparent);
    color: var(--status-danger);
  }

  .diff-table-wrap {
    flex: 1;
    min-height: 100px;
    border-top: 1px solid var(--hairline-subtle);
    overflow: auto;
  }

  .diff-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13.5px;
  }

  .diff-table th {
    position: sticky;
    top: 0;
    z-index: 1;
    text-align: left;
    padding: 9px 12px;
    font-size: 12px;
    font-weight: 600;
    color: var(--ink-secondary);
    background: var(--surface-mat);
    border-bottom: 1px solid var(--hairline-subtle);
    white-space: nowrap;
  }

  .diff-table th.col-b-head {
    color: var(--track-compare);
  }

  .diff-row {
    height: 41px;
    cursor: pointer;
    border-bottom: 1px solid var(--hairline-subtle);
    transition: background-color var(--dur-micro) ease;
  }

  .diff-row.has-diff {
    background: color-mix(in srgb, var(--track-compare-bg) 52%, transparent);
    box-shadow: inset 3px 0 var(--track-compare);
  }

  .diff-row:hover {
    background: var(--surface-subtle);
  }

  .diff-row.expanded {
    background: var(--brand-wash);
  }

  .diff-row td {
    padding: 7px 12px;
    vertical-align: middle;
  }

  .entry-cell {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .row-expand-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 5px 2px 2px;
    margin-left: -3px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    font-family: var(--font-ui);
    font-size: inherit;
    cursor: pointer;
    color: inherit;
  }

  .row-expand-btn:hover {
    background: var(--brand-tint);
  }

  .row-expand-btn:focus-visible {
    outline: 2px solid var(--brand-accent);
    outline-offset: 1px;
  }

  .expand-caret {
    font-size: 11px;
    color: var(--ink-muted);
    width: 12px;
    text-align: center;
  }

  .entry-head {
    font-weight: 600;
    color: var(--ink-primary);
  }

  .entry-gloss {
    font-size: 12.5px;
    color: var(--ink-muted);
  }

  .ipa-cell {
    font-size: 17px;
    white-space: nowrap;
  }

  .col-b-cell {
    color: var(--track-compare);
  }

  .ipa-seg-wrap {
    display: inline;
  }

  .seg-changed {
    color: var(--brand-ink);
    font-weight: 600;
    border-bottom: 2px solid var(--brand-accent);
    padding-bottom: 1px;
  }

  .muted-cell,
  .reason-muted {
    font-size: 12.5px;
    color: var(--ink-muted);
  }

  .detail-row td {
    padding: 0;
    background: var(--surface-canvas);
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .detail-panel {
    padding: 10px 14px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px 22px;
    font-size: 12.5px;
  }

  .detail-kv {
    display: inline-flex;
    align-items: baseline;
    gap: 6px;
    color: var(--ink-secondary);
  }

  .detail-kv span:first-child {
    color: var(--ink-muted);
  }

  .detail-actions {
    margin-left: auto;
  }

  .pagination-bar {
    flex-shrink: 0;
    margin-top: auto;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
    min-height: 40px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    font-size: 12.5px;
    color: var(--ink-muted);
    background: var(--surface-elevated);
  }

  .page-controls {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .page-size-select {
    height: var(--h-control-sm);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    padding: 0 8px;
    font-size: 12px;
  }

  .page-num {
    min-width: 44px;
    text-align: center;
    color: var(--ink-secondary);
  }

  .diff-empty {
    padding: 26px 16px;
    text-align: center;
    border: 1px dashed var(--hairline-strong);
    border-radius: var(--radius-md);
    background: var(--surface-canvas);
    color: var(--ink-muted);
    font-size: 13px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }

  .diff-empty p {
    margin: 0;
  }

  .empty-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  .aligned-slots {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .slot-chip {
    display: inline-flex;
    align-items: center;
    padding: 2px 7px;
    border-radius: 5px;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    font-size: 12px;
    color: var(--ink-secondary);
  }

  .slot-chip.slot-chg {
    border-color: var(--compare-border, var(--brand-border));
    background: var(--compare-bg, var(--brand-wash));
    color: var(--ink-primary);
  }

  .slot-chip.slot-del {
    border-color: color-mix(in srgb, var(--status-danger) 40%, transparent);
    background: var(--status-danger-bg);
    color: var(--ink-primary);
  }

  .slot-chip.slot-ins {
    border-color: color-mix(in srgb, var(--status-ok) 40%, transparent);
    background: var(--status-ok-bg);
    color: var(--ink-primary);
  }
</style>
