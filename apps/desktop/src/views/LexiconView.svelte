<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Button from '../components/Button.svelte';
  import Icons from '../components/Icons.svelte';
  import IpaReferencePicker from '../components/IpaReferencePicker.svelte';
  import TextInput from '../components/TextInput.svelte';
  import { formatDiagnostic, interpolate, t, type UiLocale } from '../lib/i18n';
  import { createImeGuard } from '../lib/ime';
  import {
    ipc,
    isDiagnostic,
    type IpaReferenceEntry,
    type Lexeme,
    type LexiconSearchMode,
    type ProjectSnapshot,
    type Sense,
  } from '../lib/ipc';
  import { createSearchCoordinator, paginateItems } from '../lib/lexiconQuery';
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
  import {
    computeSpellingFallbackCount,
    createIpaGuessTracker,
  } from '../lib/formProvenance';
  import type { LexemeDraftInput } from '../lib/lexemeSubmit';
  import { LEXEME_POS_OPTIONS } from '../lib/authoringControls';
  import {
    createJumpNonceGuard,
    resolvePageForItem,
    type FocusLexemeRequest,
  } from '../lib/navigationFocus';

  interface Props {
    locale: UiLocale;
    snapshot: ProjectSnapshot;
    ipaCatalog: IpaReferenceEntry[];
    selectedLexemeId: string | null;
    focusLexemeRequest?: FocusLexemeRequest | null;
    lexiconQuery?: string;
    searchMode?: LexiconSearchMode;
    page?: number;
    pageSize?: number;
    autoFitPageSize?: boolean;
    showAddDrawer?: boolean;
    draft: LexemeDraftInput;
    submitting: boolean;
    lockedRevisionId: string | null;
    outcomeUncertain: boolean;
    onDraftEdited: () => void;
    onSelectLexeme: (lex: Lexeme) => void;
    onSubmitLexeme: () => void;
    onRetryRefresh: () => void;
    onReloadCheckUncertain: () => void;
  }

  let {
    locale,
    snapshot,
    ipaCatalog,
    selectedLexemeId,
    focusLexemeRequest = null,
    lexiconQuery = $bindable(''),
    searchMode = $bindable<LexiconSearchMode>('gloss_contains'),
    page = $bindable(1),
    pageSize = $bindable(25),
    autoFitPageSize = $bindable(true),
    showAddDrawer = $bindable(false),
    draft = $bindable(),
    submitting,
    lockedRevisionId,
    outcomeUncertain,
    onDraftEdited,
    onSelectLexeme,
    onSubmitLexeme,
    onRetryRefresh,
    onReloadCheckUncertain,
  }: Props = $props();

  const copy = $derived(t(locale));
  let showIpaPicker = $state(false);
  let tableWrapEl = $state<HTMLDivElement | null>(null);
  let autoMeasuredRows = $state(12);
  let formalPronError = $state(false);

  // Stale-safe search state (3 modes via compact dropdown, P1-4 / C25)
  let matchedIds = $state<Set<string> | null>(null);
  let searching = $state(false);
  let searchError = $state<string | null>(null);

  // Formal evolved pronunciation lookup map (indexed by lexemeId)
  let formalPronMap = $state<Map<string, string | null>>(new Map());

  const imeGuard = createImeGuard();
  const ipaGuessTracker = createIpaGuessTracker();
  let ipaGuessIsAuto = $state(false);
  let ipaManualReviewHint = $state(false);
  let ipaGuessNotice = $state<string | null>(null);

  const searchPlaceholder = $derived(
    searchMode === 'exact_literal'
      ? copy.lexSearchPlaceholderExact
      : searchMode === 'phoneme_sequence'
        ? copy.lexSearchPlaceholderPhoneme
        : copy.lexSearchPlaceholderGloss,
  );

  const searchCoordinator = createSearchCoordinator<LexiconSearchMode>(
    (mode, query) => ipc.searchLexicon(mode, query),
    (state) => {
      matchedIds = state.matchedIds;
      searching = state.searching;
      searchError = state.error
        ? isDiagnostic(state.error)
          ? formatDiagnostic(locale, state.error)
          : copy.lexSearchError
        : null;
    },
  );

  // Reset search state & IPA guess provenance cleanly ONLY when switching to a genuinely different project
  let lastProjectKey = '';
  $effect(() => {
    const key = `${snapshot.projectId}:${snapshot.sessionToken ?? 0}`;
    if (lastProjectKey && key !== lastProjectKey) {
      searchCoordinator.invalidate();
      ipaGuessTracker.reset();
      ipaGuessIsAuto = false;
      ipaManualReviewHint = false;
      ipaGuessNotice = null;
      lexiconQuery = '';
      page = 1;
    }
    lastProjectKey = key;
  });

  // Reset tracker when draft clears after a committed submission
  $effect(() => {
    if (!draft.spelling.trim() && !draft.ipa.trim()) {
      ipaGuessTracker.reset();
      ipaGuessIsAuto = false;
      ipaManualReviewHint = false;
    }
  });

  // Run stale-safe search whenever query, mode, or revision changes (preserve page across same query/mode roundtrip!)
  let lastSearchKey = '';
  $effect(() => {
    const q = lexiconQuery;
    const m = searchMode;
    const _rev = snapshot.currentRevision;
    void _rev;
    const nextSearchKey = `${m}::${q}`;
    if (lastSearchKey && nextSearchKey !== lastSearchKey) {
      page = 1;
    }
    lastSearchKey = nextSearchKey;
    void searchCoordinator.run(m, q);
  });

  // Load current stage Formal A pronunciations once per revision for table display
  let pronEvalSeq = 0;
  $effect(() => {
    const _rev = snapshot.currentRevision;
    const _proj = snapshot.projectId;
    void _rev;
    void _proj;
    const seq = ++pronEvalSeq;
    void (async () => {
      try {
        const rep = await ipc.evaluateProjectEvolution(null);
        if (seq !== pronEvalSeq) return;
        const map = new Map<string, string | null>();
        for (const row of rep.rows) {
          map.set(
            row.lexemeId,
            row.formalASegments && row.formalASegments.length > 0
              ? row.formalASegments.join('')
              : null,
          );
        }
        formalPronMap = map;
        formalPronError = false;
      } catch {
        if (seq === pronEvalSeq) {
          formalPronMap = new Map();
          formalPronError = true;
        }
      }
    })();
  });

  // Pre-index active senses in O(M) instead of scanning all senses per row
  const sensesByLexeme = $derived.by(() => {
    const map = new Map<string, Sense[]>();
    for (const s of snapshot.senses) {
      if (s.retired) continue;
      const list = map.get(s.lexemeId);
      if (list) list.push(s);
      else map.set(s.lexemeId, [s]);
    }
    return map;
  });

  const activeLexemes = $derived(snapshot.lexemes.filter((l) => !l.retired));

  const filteredLexemes = $derived.by(() => {
    if (searchError) return [];
    if (!matchedIds) return activeLexemes;
    return activeLexemes.filter((l) => matchedIds?.has(l.id));
  });

  const effectivePageSize = $derived(autoFitPageSize ? autoMeasuredRows : pageSize);
  const pageSlice = $derived(paginateItems(filteredLexemes, page, effectivePageSize));
  const spellingFallbackHits = $derived(
    searchMode === 'gloss_contains' &&
      !searching &&
      lexiconQuery.trim().length > 0 &&
      pageSlice.items.length === 0
      ? computeSpellingFallbackCount(snapshot.lexemes, lexiconQuery)
      : 0,
  );

  // Measure outer `.table-wrap` height for non-scrolling viewport pagination (`UX01` + `UX03`)
  $effect(() => {
    const el = tableWrapEl;
    if (!el || !autoFitPageSize) return;
    const handle = createViewportCapacityObserver(
      el,
      ({ height }) =>
        computePageCapacity({
          availableHeight: height,
          reservedHeight: 42,
          rowHeight: 41,
          minRows: 3,
        }),
      (nextSize) => {
        const currentItems = untrack(() => filteredLexemes);
        const currentPage = untrack(() => page);
        const curSlice = paginateItems(currentItems, currentPage, untrack(() => autoMeasuredRows));
        const visibleIds = curSlice.items.map((item) => item.id);
        const anchorId = pickVisibleResizeAnchor(
          visibleIds,
          untrack(() => selectedLexemeId),
        );
        autoMeasuredRows = nextSize;
        page = resolvePageAfterResize({
          items: currentItems,
          getId: (item) => item.id,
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
    const el = tableWrapEl;
    if (!el) return;
    return attachPageKeyNav(el, handleTableKeydown);
  });

  function handleTableKeydown(event: KeyboardEvent) {
    if (shouldIgnorePageKeyNav(event)) return;
    if (event.key === 'PageDown' && pageSlice.page < pageSlice.totalPages) {
      event.preventDefault();
      const idx = captureFocusedItemIndex(tableWrapEl, '[data-lexeme-btn]');
      page += 1;
      void tick().then(() => restoreFocusAfterPageTurn(tableWrapEl, '[data-lexeme-btn]', idx));
    } else if (event.key === 'PageUp' && pageSlice.page > 1) {
      event.preventDefault();
      const idx = captureFocusedItemIndex(tableWrapEl, '[data-lexeme-btn]');
      page -= 1;
      void tick().then(() => restoreFocusAfterPageTurn(tableWrapEl, '[data-lexeme-btn]', idx));
    }
  }

  $effect(() => {
    if (!searching && !searchError && page > pageSlice.totalPages) {
      page = pageSlice.totalPages;
    }
  });

  // Restore exact row scroll & keyboard focus on return from Texts or jump from Evolution (`3B10`, `3BR08`).
  // Waits for any initial filtered search (`searching === true`) to settle so filtered page & row focus never race!
  const lexJumpGuard = createJumpNonceGuard();
  $effect(() => {
    const req = focusLexemeRequest;
    const isSearchingNow = searching;
    if (!req || isSearchingNow) return;
    if (!lexJumpGuard.claim(req.nonce)) return;
    void (async () => {
      if (
        req.clearFilterIfHidden &&
        lexiconQuery.trim() &&
        !filteredLexemes.some((l) => l.id === req.lexemeId) &&
        activeLexemes.some((l) => l.id === req.lexemeId)
      ) {
        lexiconQuery = '';
        await tick();
      }
      if (!lexJumpGuard.isCurrent(req.nonce)) return;
      const targetPage = resolvePageForItem(filteredLexemes, req.lexemeId, effectivePageSize);
      if (targetPage !== null && targetPage !== page) {
        page = targetPage;
      }
      await tick();
      if (!lexJumpGuard.isCurrent(req.nonce) || typeof document === 'undefined') return;
      const btn = Array.from(document.querySelectorAll<HTMLElement>('[data-lexeme-btn]')).find(
        (el) => el.dataset.lexemeBtn === req.lexemeId,
      );
      const row =
        btn ??
        Array.from(document.querySelectorAll<HTMLElement>('[data-lexeme-id]')).find(
          (el) => el.dataset.lexemeId === req.lexemeId,
        );
      if (row) {
        row.scrollIntoView({ block: 'center', behavior: 'instant' });
        row.focus({ preventScroll: true });
      }
    })();
  });

  function findSenses(lexemeId: string): Sense[] {
    return sensesByLexeme.get(lexemeId) ?? [];
  }

  function getFormalPron(lexemeId: string): string | null {
    return formalPronMap.get(lexemeId) ?? null;
  }

  function isPronEvolved(lex: Lexeme): boolean {
    const formal = formalPronMap.get(lex.id) ?? null;
    const underlyingCompact = lex.underlyingIpa ? lex.underlyingIpa.replace(/\s+/g, '') : null;
    return Boolean(formal && formal !== underlyingCompact);
  }

  function primaryGloss(lexemeId: string, lang: 'zh-CN' | 'en'): string {
    return findSenses(lexemeId)
      .map((s) => s.glosses[lang]?.trim())
      .filter((v): v is string => Boolean(v))
      .slice(0, 2)
      .join(lang === 'zh-CN' ? '；' : '; ');
  }

  function formatRegister(raw: string | null | undefined): string {
    if (!raw) return '';
    const map = copy.registerTags as Record<string, string>;
    return map[raw] ?? raw;
  }

  function insertIpaSymbol(sym: string) {
    draft.ipa = draft.ipa.trim() ? `${draft.ipa.trim()} ${sym}` : sym;
    ipaGuessTracker.onUserEditedIpa(draft.spelling, draft.ipa);
    ipaGuessIsAuto = false;
    ipaManualReviewHint = false;
    ipaGuessNotice = null;
    onDraftEdited();
  }

  function handleSpellingInput() {
    ipaGuessNotice = null;
    const res = ipaGuessTracker.onSpellingChanged(draft.spelling, draft.ipa);
    if (res.clearIpa) {
      draft.ipa = '';
      ipaGuessIsAuto = false;
    }
    ipaManualReviewHint = res.staleManualWarning;
    onDraftEdited();
  }

  function handleIpaInput() {
    ipaGuessNotice = null;
    ipaGuessTracker.onUserEditedIpa(draft.spelling, draft.ipa);
    ipaGuessIsAuto = false;
    ipaManualReviewHint = false;
    onDraftEdited();
  }

  async function guessIpaFromCurrentSpelling() {
    const spellingAtRequest = draft.spelling.trim();
    if (!spellingAtRequest) return;
    const projKey = `${snapshot.projectId}:${snapshot.sessionToken ?? 0}`;
    const phonRev = snapshot.currentRevision;
    // Explicitly clicking Guess relinquishes stale manual ownership for this new suggestion
    ipaGuessTracker.reset();
    ipaGuessIsAuto = false;
    ipaManualReviewHint = false;
    ipaGuessNotice = null;
    const ctx = ipaGuessTracker.beginGuess(spellingAtRequest, phonRev, projKey);
    try {
      const segs = await ipc.guessIpaFromSpelling(spellingAtRequest);
      const currentProjKey = `${snapshot.projectId}:${snapshot.sessionToken ?? 0}`;
      const applied = ipaGuessTracker.applyGuessResult(
        ctx,
        draft.spelling,
        snapshot.currentRevision,
        currentProjKey,
        segs.join(' '),
      );
      if (applied.accepted && applied.ipa) {
        draft.ipa = applied.ipa;
        ipaGuessIsAuto = true;
        ipaManualReviewHint = false;
        onDraftEdited();
      }
    } catch {
      // ignore in web preview
    }
  }

  function trySubmitLexeme() {
    const projKey = `${snapshot.projectId}:${snapshot.sessionToken ?? 0}`;
    const check = ipaGuessTracker.validateBeforeSubmit(
      draft.spelling,
      draft.ipa,
      snapshot.currentRevision,
      projKey,
    );
    if (!check.ok) {
      draft.ipa = '';
      ipaGuessIsAuto = false;
      ipaGuessNotice = copy.ipaGuessStaleBlocked;
      onDraftEdited();
      return;
    }
    ipaGuessNotice = null;
    onSubmitLexeme();
  }

  function handleFormKeydown(event: KeyboardEvent) {
    if (event.key !== 'Enter') return;
    if (imeGuard.shouldIgnoreEnter(event)) return;
    event.preventDefault();
    trySubmitLexeme();
  }
</script>

<!-- Compact Table-First Lexicon Header & Toolbar (`Step 7`) -->
<div class="lex-toolbar">
  <div class="lex-title-cluster">
    <h1 class="serif-title">{copy.navLexicon}</h1>
    <span class="lex-count" role="status">
      {#if searching}…{:else if searchError}—{:else if lexiconQuery.trim()}
        {filteredLexemes.length} / {activeLexemes.length}
      {:else}{activeLexemes.length}{/if}
    </span>
  </div>

  <div class="lex-search-cluster">
    <div class="search-input-box">
      <input
        id="lex-search"
        type="text"
        class="search-input"
        bind:value={lexiconQuery}
        placeholder={searchPlaceholder}
        aria-label={copy.lexiconSearchLabel}
      />
      {#if lexiconQuery}
        <button
          type="button"
          class="clear-btn"
          onclick={() => (lexiconQuery = '')}
          aria-label={copy.lexSearchClearBtn}
        >
          ×
        </button>
      {/if}
    </div>

    <select
      class="mode-select"
      bind:value={searchMode}
      aria-label={locale === 'zh-CN' ? '搜索字段' : 'Search field'}
    >
      <option value="gloss_contains">{copy.searchModeGloss}</option>
      <option value="exact_literal">{copy.searchModeExact}</option>
      <option value="phoneme_sequence">{copy.searchModePhoneme}</option>
    </select>

    <Button
      variant={showAddDrawer ? 'secondary' : 'primary'}
      size="md"
      onclick={() => (showAddDrawer = !showAddDrawer)}
    >
      <Icons name={showAddDrawer ? 'close' : 'plus'} size={14} />
      <span>{showAddDrawer ? copy.lexCloseDrawerBtn : copy.lexAddDrawerBtn}</span>
    </Button>
  </div>
</div>

<!-- Collapsible New-Lexeme Form Drawer (keeps inputs intact across collapse or failure!) -->
{#if showAddDrawer}
  <section class="lex-add-drawer">
    <div class="card-top-row">
      <h2 class="panel-title">{copy.addLexemeTitle}</h2>
      <div class="ipa-helpers">
        <Button
          variant="ghost"
          size="sm"
          disabled={!draft.spelling.trim() || Boolean(lockedRevisionId) || outcomeUncertain}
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
        bind:value={draft.spelling}
        placeholder={copy.spellingPlaceholder}
        disabled={Boolean(lockedRevisionId) || outcomeUncertain}
        oninput={handleSpellingInput}
        onkeydown={handleFormKeydown}
        oncompositionstart={imeGuard.onCompositionStart}
        oncompositionend={imeGuard.onCompositionEnd}
      />
      <TextInput
        id="lex-ipa"
        label={copy.ipaLabel}
        bind:value={draft.ipa}
        placeholder={copy.ipaPlaceholder}
        hint={ipaGuessNotice ?? (ipaManualReviewHint ? copy.ipaGuessManualReviewHint : ipaGuessIsAuto ? copy.ipaGuessAutoBadge : undefined)}
        ipa
        disabled={Boolean(lockedRevisionId) || outcomeUncertain}
        oninput={handleIpaInput}
        onkeydown={handleFormKeydown}
        oncompositionstart={imeGuard.onCompositionStart}
        oncompositionend={imeGuard.onCompositionEnd}
      />
      <TextInput
        id="lex-zh"
        label={copy.glossZhLabel}
        bind:value={draft.zh}
        placeholder={copy.glossZhPlaceholder}
        disabled={Boolean(lockedRevisionId) || outcomeUncertain}
        oninput={onDraftEdited}
        onkeydown={handleFormKeydown}
        oncompositionstart={imeGuard.onCompositionStart}
        oncompositionend={imeGuard.onCompositionEnd}
      />
      <TextInput
        id="lex-en"
        label={copy.glossEnLabel}
        bind:value={draft.en}
        placeholder={copy.glossEnPlaceholder}
        disabled={Boolean(lockedRevisionId) || outcomeUncertain}
        oninput={onDraftEdited}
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
      <label class="pos-field">
        <span>{copy.posLabel}</span>
        <select
          id="lex-pos"
          class="mode-select pos-select"
          value={draft.pos ?? 'noun'}
          disabled={Boolean(lockedRevisionId) || outcomeUncertain}
          onchange={(e) => {
            draft.pos = (e.currentTarget as HTMLSelectElement).value;
            onDraftEdited();
          }}
        >
          {#each LEXEME_POS_OPTIONS as opt}
            <option value={opt}>{copy.posLabels[opt] ?? opt}</option>
          {/each}
        </select>
      </label>
      <TextInput
        id="lex-reg"
        label={copy.registerLabel}
        bind:value={draft.register}
        placeholder={copy.registerPlaceholder}
        disabled={Boolean(lockedRevisionId) || outcomeUncertain}
        oninput={onDraftEdited}
      />
      <TextInput
        id="lex-sem"
        label={copy.semanticNoteLabel}
        bind:value={draft.semanticNote}
        placeholder={copy.semanticNotePlaceholder}
        disabled={Boolean(lockedRevisionId) || outcomeUncertain}
        oninput={onDraftEdited}
      />
      <TextInput
        id="lex-priv"
        label={copy.privateNoteLabel}
        bind:value={draft.privateNote}
        placeholder={copy.privateNotePlaceholder}
        disabled={Boolean(lockedRevisionId) || outcomeUncertain}
        oninput={onDraftEdited}
      />
    </div>

    {#if lockedRevisionId}
      <div class="refresh-lock-banner" role="alert">
        <span>{interpolate(copy.lexRefreshFailedBanner, { rev: lockedRevisionId.slice(0, 12) })}</span>
        <Button variant="primary" size="sm" onclick={onRetryRefresh}>
          {copy.lexRetryRefreshBtn}
        </Button>
      </div>
    {:else if outcomeUncertain}
      <div class="refresh-lock-banner" role="alert">
        <span>{copy.submitUncertainBanner}</span>
        <div class="ipa-helpers">
          <Button variant="primary" size="sm" disabled={submitting} onclick={onSubmitLexeme}>
            {copy.submitRetrySameBtn}
          </Button>
          <Button variant="secondary" size="sm" onclick={onReloadCheckUncertain}>
            {copy.submitReloadCheckBtn}
          </Button>
        </div>
      </div>
    {/if}

    <div class="panel-actions">
      <Button
        variant="primary"
        disabled={!draft.spelling.trim() || submitting || Boolean(lockedRevisionId)}
        onclick={trySubmitLexeme}
      >
        <Icons name="plus" size={14} />
        <span>{copy.commitLexemeBtn}</span>
      </Button>
    </div>
  </section>
{/if}

<!-- Main Paginated Lexicon Table -->
<section class="lex-table-shell">
  {#if searchError}
    <div class="search-error-bar" role="alert">
      <span>{searchError}</span>
      <Button variant="secondary" size="sm" onclick={() => void searchCoordinator.run(searchMode, lexiconQuery)}>
        {copy.lexSearchRetryBtn}
      </Button>
    </div>
  {:else if searching}
    <div class="empty-card" role="status">{locale === 'zh-CN' ? '正在检索词典…' : 'Searching the lexicon…'}</div>
  {:else if pageSlice.items.length === 0}
    <div class="empty-card">
      {#if lexiconQuery.trim() && activeLexemes.length}
        <span>{locale === 'zh-CN' ? '当前字段没有匹配的词条。' : 'No matching entries in this field.'}</span>
        <Button size="sm" onclick={() => { lexiconQuery = ''; document.getElementById('lex-search')?.focus(); }}>
          {copy.lexSearchClearBtn}
        </Button>
      {:else}
        <span>{copy.emptyLexemes}</span>
      {/if}
      {#if spellingFallbackHits > 0}
        <div class="fallback-search-row">
          <Button
            variant="tinted"
            size="sm"
            onclick={() => {
              searchMode = 'exact_literal';
              page = 1;
            }}
          >
            {interpolate(copy.lexSearchSwitchToSpelling, {
              q: lexiconQuery.trim(),
              n: spellingFallbackHits,
            })}
          </Button>
        </div>
      {/if}
    </div>
  {:else}
    <div
      class="table-wrap"
      role="region"
      aria-label={copy.navLexicon}
      bind:this={tableWrapEl}
    >
      <table class="lex-table">
        <thead>
          <tr>
            <th>{copy.colSpelling}</th>
            <th>{copy.colIpa}</th>
            <th>{copy.colFormalPron}</th>
            <th>{copy.colZh}</th>
            <th class="col-en">{copy.colEn}</th>
            <th class="col-register">{copy.registerLabel}</th>
          </tr>
        </thead>
        <tbody>
          {#each pageSlice.items as lex (lex.id)}
            <tr
              data-lexeme-id={lex.id}
              class={[selectedLexemeId === lex.id && 'row-selected']}
              onclick={() => onSelectLexeme(lex)}
            >
              <td>
                <div class="spelling-wrap">
                  <button
                    type="button"
                    class="lex-row-btn"
                    data-lexeme-btn={lex.id}
                    onclick={(e) => {
                      e.stopPropagation();
                      onSelectLexeme(lex);
                    }}
                  >
                    <strong class="spelling-cell">{lex.citationSpelling}</strong>
                  </button>
                  {#if findSenses(lex.id).length > 1}
                    <span class="multi-badge">
                      {interpolate(copy.sensesCountTag, { n: findSenses(lex.id).length })}
                    </span>
                  {/if}
                </div>
              </td>
              <td
                class="ipa-cell ipa-text"
                title={lex.underlyingIpa ? `/${lex.underlyingIpa}/` : undefined}
              >
                {lex.underlyingIpa ? `/${lex.underlyingIpa.replace(/\s+/g, '')}/` : '—'}
              </td>
              <td class={['ipa-cell', 'ipa-text', isPronEvolved(lex) && 'pron-evolved']}>
                {#if formalPronError}
                  <span class="pron-err-tag" title={copy.lexSearchError}>
                    {locale === 'zh-CN' ? '待重算' : 'Eval err'}
                  </span>
                {:else}
                  {getFormalPron(lex.id) ? `/${getFormalPron(lex.id)}/` : '—'}
                {/if}
              </td>
              <td class="gloss-cell" title={primaryGloss(lex.id, 'zh-CN') ?? undefined}>
                {#if primaryGloss(lex.id, 'zh-CN')}
                  {primaryGloss(lex.id, 'zh-CN')}
                {:else}
                  <span class="missing-txt">{copy.missingTranslation}</span>
                {/if}
              </td>
              <td class="gloss-cell col-en" title={primaryGloss(lex.id, 'en') ?? undefined}>
                {#if primaryGloss(lex.id, 'en')}
                  {primaryGloss(lex.id, 'en')}
                {:else}
                  <span class="missing-txt">{copy.missingTranslation}</span>
                {/if}
              </td>
              <td class="col-register">
                {#if findSenses(lex.id)[0]?.register}
                  <span class="register-name">{formatRegister(findSenses(lex.id)[0]?.register)}</span>
                {:else}
                  <span class="pos-muted">{lex.pos ?? '—'}</span>
                {/if}
              </td>
            </tr>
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
  .lex-toolbar {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .lex-title-cluster {
    display: inline-flex;
    align-items: baseline;
    gap: 8px;
  }

  .lex-title-cluster h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .lex-count {
    font-size: 12.5px;
    color: var(--ink-muted);
    font-variant-numeric: tabular-nums;
  }

  .lex-search-cluster {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    flex: 1;
    justify-content: flex-end;
    min-width: 240px;
  }

  .search-input-box {
    position: relative;
    flex: 1;
    min-width: 180px;
    max-width: 340px;
  }

  .search-input {
    width: 100%;
    height: var(--h-control-md);
    padding: 0 28px 0 11px;
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 13px;
  }

  .clear-btn {
    position: absolute;
    right: 6px;
    top: 50%;
    transform: translateY(-50%);
    border: none;
    background: transparent;
    color: var(--ink-muted);
    font-size: 16px;
    line-height: 1;
    cursor: pointer;
    padding: 2px 5px;
  }

  .mode-select {
    height: var(--h-control-md);
    padding: 0 10px;
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 12.5px;
    max-width: 190px;
  }

  .lex-add-drawer {
    border-block: 1px solid var(--hairline-subtle);
    padding: 14px 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .card-top-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .panel-title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .ipa-helpers {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .lex-form-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
  }

  .lex-meta-grid {
    display: grid;
    grid-template-columns: minmax(120px, 0.8fr) repeat(3, minmax(0, 1fr));
    gap: 10px;
    align-items: end;
  }

  .pos-field {
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 12px;
    font-weight: 500;
    color: var(--ink-secondary);
  }

  .pos-select {
    width: 100%;
    height: var(--h-control-md);
  }

  .panel-actions {
    display: flex;
    justify-content: flex-end;
  }

  .refresh-lock-banner,
  .search-error-bar {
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

  .search-error-bar {
    background: var(--status-danger-bg);
    border-color: color-mix(in srgb, var(--status-danger) 35%, transparent);
  }

  .lex-table-shell {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 0;
  }

  .table-wrap {
    flex: 1;
    min-height: 105px;
    border-top: 1px solid var(--hairline-subtle);
    overflow: auto;
  }

  .lex-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13.5px;
  }

  .lex-table th {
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

  .lex-table tbody tr {
    height: 40px;
    cursor: pointer;
    border-bottom: 1px solid var(--hairline-subtle);
    transition: background-color var(--dur-micro) ease;
  }

  .lex-table td {
    padding: 7px 12px;
    vertical-align: middle;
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

  .lex-row-btn {
    border: none;
    background: transparent;
    padding: 2px 4px;
    margin-left: -4px;
    border-radius: var(--radius-sm);
    font: inherit;
    cursor: pointer;
    text-align: left;
  }

  .lex-row-btn:focus-visible {
    outline: 2px solid var(--brand-accent);
    outline-offset: 1px;
  }

  .ipa-cell {
    font-size: 14.5px;
    white-space: nowrap;
  }

  .pron-evolved {
    color: var(--brand-ink);
    font-weight: 600;
  }

  .pron-err-tag {
    font-family: var(--font-ui);
    font-size: 11.5px;
    font-weight: 500;
    color: var(--status-warn);
  }

  .gloss-cell {
    color: var(--ink-primary);
    max-width: 220px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .missing-txt,
  .pos-muted {
    font-size: 12px;
    color: var(--ink-muted);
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

  .empty-card {
    padding: 28px;
    text-align: center;
    background: var(--surface-elevated);
    border: 1px dashed var(--hairline-strong);
    border-radius: var(--radius-md);
    color: var(--ink-muted);
    font-size: 13.5px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
  }

  .fallback-search-row {
    display: flex;
    justify-content: center;
  }

  .register-name { color: var(--ink-secondary); font-size: 12px; white-space: nowrap; }
  @container canvas (max-width: 820px) {
    .lex-table .col-register { display: none; }
  }
  @container canvas (max-width: 680px) {
    .lex-table td, .lex-table th { padding-inline: 8px; }
    .lex-table .col-en { display: none; }
    .lex-table .gloss-cell { max-width: 150px; }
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
