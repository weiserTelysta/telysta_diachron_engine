<script lang="ts">
  import { onMount } from 'svelte';
  import Button from './components/Button.svelte';
  import Icons, { type IconName } from './components/Icons.svelte';
  import RuleBuilder from './components/RuleBuilder.svelte';
  import SegmentedControl from './components/SegmentedControl.svelte';
  import StatusBadge from './components/StatusBadge.svelte';
  import TextInput from './components/TextInput.svelte';
  import WelcomeLauncher from './components/WelcomeLauncher.svelte';
  import { formatDiagnostic, interpolate, t, type EngineInfo, type UiLocale } from './lib/i18n';
  import {
    generateId,
    ipc,
    isDiagnostic,
    isTauriRuntime,
    pickOpenProjectPath,
    pickSaveProjectPath,
    type BlockKind,
    type Lexeme,
    type Mutation,
    type Occurrence,
    type ProjectSnapshot,
  } from './lib/ipc';

  type SectionId = 'story' | 'lexicon' | 'rules' | 'editions';

  let locale = $state<UiLocale>('zh-CN');
  let activeSection = $state<SectionId>('story');
  let showInspector = $state(true);
  let busy = $state(false);

  let info = $state<EngineInfo | null>(null);
  let snapshot = $state<ProjectSnapshot | null>(null);
  let diskConfirmed = $state(false);
  let notice = $state<{ tone: 'ok' | 'danger' | 'warn'; text: string } | null>(null);

  // Contextual inspector selection
  let selectedOccurrence = $state<Occurrence | null>(null);
  let selectedLexeme = $state<Lexeme | null>(null);

  // Writer form state (starts blank — placeholders localize automatically!)
  let blockKind = $state<BlockKind>('paragraph');
  let blockText = $state('');
  let undecidedSurface = $state('');

  // Lexicon search & quick-add state
  let lexiconQuery = $state('');
  let lexSpelling = $state('');
  let lexIpa = $state('');
  let glossZh = $state('');
  let glossEn = $state('');

  const copy = $derived(t(locale));

  const navItems = $derived<{ id: SectionId; label: string; icon: IconName; count?: number }[]>([
    { id: 'story', label: copy.navStory, icon: 'book', count: snapshot?.blocks.length },
    { id: 'lexicon', label: copy.navLexicon, icon: 'dictionary', count: snapshot?.lexemes.length },
    { id: 'rules', label: copy.navRules, icon: 'wave' },
    { id: 'editions', label: copy.navEditions, icon: 'bookmark', count: snapshot?.editions.length },
  ]);

  const blockKindOptions = $derived([
    { value: 'paragraph', label: copy.blockKindParagraph },
    { value: 'gazetteer_row', label: copy.blockKindGazetteer },
  ]);

  const activeDraftContent = $derived(
    snapshot?.drafts.find((d) => d.key === 'rule_draft')?.content ?? 'p -> b / V _ V',
  );

  const filteredLexemes = $derived.by(() => {
    if (!snapshot) return [];
    const q = lexiconQuery.trim().toLowerCase();
    if (!q) return snapshot.lexemes;
    return snapshot.lexemes.filter((lex) => {
      const sense = snapshot?.senses.find((s) => s.lexemeId === lex.id);
      return (
        lex.citationSpelling.toLowerCase().includes(q) ||
        (lex.underlyingIpa ?? '').toLowerCase().includes(q) ||
        (sense?.glosses['zh-CN'] ?? '').toLowerCase().includes(q) ||
        (sense?.glosses.en ?? '').toLowerCase().includes(q)
      );
    });
  });

  function selectSection(next: SectionId) {
    activeSection = next;
    // On standard laptop screens, give the dual-column RuleBuilder full breathing room by default.
    if (next === 'rules' && typeof window !== 'undefined' && window.innerWidth < 1440) {
      showInspector = false;
    }
  }

  function findPrimarySense(lexemeId: string) {
    return snapshot?.senses.find((s) => s.lexemeId === lexemeId);
  }

  function findReferentLabel(refId: string | null): string | null {
    if (!refId || !snapshot) return null;
    const ref = snapshot.referents.find((r) => r.id === refId);
    if (!ref) return null;
    return ref.labels[locale] ?? ref.labels['zh-CN'] ?? ref.labels.en ?? null;
  }

  function showError(err: unknown) {
    diskConfirmed = false;
    if (isDiagnostic(err)) {
      notice = { tone: 'danger', text: formatDiagnostic(locale, err) };
    } else {
      notice = { tone: 'danger', text: String(err) };
    }
  }

  async function refreshSnapshot() {
    snapshot = await ipc.getSnapshot();
  }

  async function handleCreateWithDialog(name: string) {
    try {
      busy = true;
      notice = null;
      const chosen = await pickSaveProjectPath(name, copy.welcomeNewTitle);
      if (!chosen) return;
      snapshot = await ipc.createProject(chosen, name, locale);
      diskConfirmed = true;
      selectedOccurrence = null;
      selectedLexeme = null;
    } catch (err) {
      showError(err);
    } finally {
      busy = false;
    }
  }

  async function handleOpenWithDialog() {
    try {
      busy = true;
      notice = null;
      const chosen = await pickOpenProjectPath(copy.welcomeOpenTitle);
      if (!chosen) return;
      snapshot = await ipc.openProject(chosen);
      diskConfirmed = true;
      selectedOccurrence = null;
      selectedLexeme = null;
    } catch (err) {
      showError(err);
    } finally {
      busy = false;
    }
  }

  async function handleCreateAtPath(path: string, name: string) {
    try {
      busy = true;
      notice = null;
      snapshot = await ipc.createProject(path, name, locale);
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    } finally {
      busy = false;
    }
  }

  async function handleOpenAtPath(path: string) {
    try {
      busy = true;
      notice = null;
      snapshot = await ipc.openProject(path);
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    } finally {
      busy = false;
    }
  }

  async function handleLoadDemo() {
    try {
      busy = true;
      notice = null;
      snapshot = await ipc.seedApaDemo(locale);
      diskConfirmed = true;
      selectedOccurrence = snapshot.occurrences[0] ?? null;
      selectedLexeme = null;
      notice = { tone: 'ok', text: copy.noticeDemoReady };
    } catch (err) {
      showError(err);
    } finally {
      busy = false;
    }
  }

  async function handleCloseProject() {
    try {
      notice = null;
      await ipc.closeProject();
      snapshot = null;
      selectedOccurrence = null;
      selectedLexeme = null;
      diskConfirmed = false;
    } catch (err) {
      showError(err);
    }
  }

  async function handleCommitBlock() {
    if (!snapshot || !blockText.trim()) return;
    try {
      notice = null;
      const mutations: Mutation[] = [];
      let docId = snapshot.documents[0]?.id;
      if (!docId) {
        docId = generateId('doc');
        mutations.push({
          op: 'upsert_document',
          data: {
            id: docId,
            titles: { 'zh-CN': snapshot.name, en: snapshot.name },
            defaultLang: locale,
          },
        });
      }
      const blkId = generateId('blk');
      mutations.push({
        op: 'upsert_block',
        data: {
          id: blkId,
          documentId: docId,
          position: snapshot.blocks.length,
          kind: blockKind,
          rawText: blockText,
          langTag: locale,
        },
      });

      const surface = undecidedSurface.trim();
      if (surface.length > 0) {
        const refId = generateId('ref');
        mutations.push({
          op: 'upsert_referent',
          data: {
            id: refId,
            kind: 'place',
            labels: { [locale]: surface },
            privateNote: null,
          },
        });
        mutations.push({
          op: 'upsert_occurrence',
          data: {
            id: generateId('occ'),
            blockId: blkId,
            surface,
            spellingConfirmed: true,
            lexemeId: null,
            senseId: null,
            referentId: refId,
            needsReview: false,
          },
        });
      }

      await ipc.commitOperation({
        operationId: generateId('op'),
        expectedRevision: snapshot.currentRevision,
        summary: 'add block',
        mutations,
      });
      blockText = '';
      undecidedSurface = '';
      await refreshSnapshot();
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handleCommitLexeme() {
    if (!snapshot || !lexSpelling.trim()) return;
    try {
      notice = null;
      const lexId = generateId('lex');
      const glosses: Record<string, string> = {};
      if (glossZh.trim()) glosses['zh-CN'] = glossZh.trim();
      if (glossEn.trim()) glosses.en = glossEn.trim();

      await ipc.commitOperation({
        operationId: generateId('op'),
        expectedRevision: snapshot.currentRevision,
        summary: `add lexeme ${lexSpelling.trim()}`,
        mutations: [
          {
            op: 'upsert_lexeme',
            data: {
              id: lexId,
              citationSpelling: lexSpelling.trim(),
              underlyingIpa: lexIpa.trim() ? lexIpa.trim() : null,
              pos: 'noun',
              retired: false,
              privateNote: null,
            },
          },
          {
            op: 'upsert_sense',
            data: {
              id: generateId('sns'),
              lexemeId: lexId,
              glosses,
              register: null,
              retired: false,
            },
          },
        ],
      });
      lexSpelling = '';
      lexIpa = '';
      glossZh = '';
      glossEn = '';
      await refreshSnapshot();
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handleSaveRuleDraft(rawDsl: string) {
    if (!snapshot) return;
    try {
      notice = null;
      await ipc.saveDraft('rule_draft', rawDsl);
      await refreshSnapshot();
      diskConfirmed = true;
      notice = { tone: 'ok', text: copy.noticeDraftSaved };
    } catch (err) {
      showError(err);
    }
  }

  async function handleUndo() {
    try {
      notice = null;
      await ipc.undoFormal();
      await refreshSnapshot();
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handleRedo() {
    try {
      notice = null;
      await ipc.redoFormal();
      await refreshSnapshot();
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handlePublishEdition() {
    if (!snapshot) return;
    try {
      notice = null;
      const nextNum = snapshot.editions.length + 1;
      const label = `E${nextNum}`;
      await ipc.publishEdition(`ed_e${nextNum}`, label);
      await refreshSnapshot();
      diskConfirmed = true;
      notice = { tone: 'ok', text: interpolate(copy.noticePublishedOk, { label }) };
    } catch (err) {
      showError(err);
    }
  }

  async function handleExportBackup() {
    if (!snapshot) return;
    try {
      notice = null;
      const dest = await pickSaveProjectPath(`${snapshot.name}_backup`, copy.topbarBackup);
      if (!dest) return;
      const summary = await ipc.exportBackup(dest);
      notice = {
        tone: 'ok',
        text: interpolate(copy.noticeBackupOk, {
          lex: summary.lexemeCount,
          blk: summary.blockCount,
        }),
      };
    } catch (err) {
      showError(err);
    }
  }

  onMount(async () => {
    try {
      info = await ipc.engineInfo();
    } catch {
      info = { version: '0.2.0-dev', storageFormat: 1, bundledManifestCount: 3 };
    }
  });
</script>

<div class="studio-root">
  <!-- Unified Camellia Topbar (48px) -->
  <header class={['topbar', !snapshot && 'topbar-welcome']}>
    <div class="topbar-left">
      {#if snapshot}
        <div class="brand-lockup">
          <img src="/brand/Emblem.svg" alt="Telysta" width="22" height="22" />
          <span class="brand-wordmark">Telysta</span>
        </div>
        <span class="topbar-sep" aria-hidden="true">/</span>
        <span class="project-pill">{snapshot.name}</span>
      {/if}

      <StatusBadge tone="brand" label={copy.offlineBadge} />

      {#if !isTauriRuntime()}
        <StatusBadge tone="warn" label={copy.statusWebPreview} />
      {:else if snapshot && diskConfirmed}
        <StatusBadge tone="ok" label={copy.statusSavedDisk} />
      {:else if snapshot}
        <StatusBadge tone="warn" label={copy.statusUnsaved} />
      {/if}
    </div>

    <div class="topbar-right">
      {#if snapshot}
        <Button variant="ghost" size="sm" onclick={handleUndo} title={copy.topbarUndo}>
          <Icons name="undo" size={15} />
          <span>{copy.topbarUndo}</span>
        </Button>
        <Button variant="ghost" size="sm" onclick={handleRedo} title={copy.topbarRedo}>
          <Icons name="redo" size={15} />
          <span>{copy.topbarRedo}</span>
        </Button>
        <Button variant="secondary" size="sm" onclick={handleExportBackup}>
          <Icons name="download" size={14} />
          <span>{copy.topbarBackup}</span>
        </Button>
        <Button variant="tinted" size="sm" onclick={handlePublishEdition}>
          <Icons name="bookmark" size={14} />
          <span>{copy.topbarPublish}</span>
        </Button>
        <Button
          variant="ghost"
          size="sm"
          onclick={() => (showInspector = !showInspector)}
          title={copy.toggleInspector}
        >
          <Icons name="panel" size={15} />
        </Button>
      {/if}

      <Button
        variant="secondary"
        size="sm"
        onclick={() => (locale = locale === 'zh-CN' ? 'en' : 'zh-CN')}
      >
        <Icons name="globe" size={14} />
        <span>{copy.localeToggle}</span>
      </Button>
    </div>
  </header>

  {#if notice}
    <div class="toast-float" role="alert">
      <StatusBadge tone={notice.tone} label={notice.text} />
      <button type="button" class="toast-close" onclick={() => (notice = null)} aria-label="Dismiss">
        <Icons name="close" size={14} />
      </button>
    </div>
  {/if}

  {#if !snapshot}
    <WelcomeLauncher
      {locale}
      {busy}
      onCreateWithDialog={handleCreateWithDialog}
      onOpenWithDialog={handleOpenWithDialog}
      onLoadDemo={handleLoadDemo}
      onCreateAtPath={handleCreateAtPath}
      onOpenAtPath={handleOpenAtPath}
    />
  {:else}
    <!-- Full-Width Adaptive 3-Pane Camellia Studio -->
    <div class={['studio-grid', !showInspector && 'no-inspector']}>
      <!-- Pane 1: Left Navigation & Live Entity Outline (#FCF2E2 Warm Pearl) -->
      <aside class="sidebar">
        <div class="nav-group">
          <div class="nav-heading">{copy.navSectionWorkspace}</div>
          {#each navItems as item}
            <button
              type="button"
              class={['nav-item', activeSection === item.id && 'active']}
              onclick={() => selectSection(item.id)}
            >
              <Icons name={item.icon} size={16} />
              <span class="nav-label">{item.label}</span>
              {#if item.count !== undefined}
                <span class="nav-count">{item.count}</span>
              {/if}
            </button>
          {/each}
        </div>

        <div class="outline-group">
          {#if activeSection === 'story'}
            <div class="nav-heading">{copy.navOutlineBlocks}</div>
            {#each snapshot.blocks as blk, idx}
              <div class="outline-item">
                <span class="outline-idx">#{idx + 1}</span>
                <span class="outline-text">{blk.rawText.slice(0, 26)}</span>
              </div>
            {/each}
          {:else if activeSection === 'lexicon'}
            <div class="nav-heading">{copy.navOutlineLexemes}</div>
            {#each snapshot.lexemes as lex}
              <button
                type="button"
                class={['outline-btn', selectedLexeme?.id === lex.id && 'selected']}
                onclick={() => {
                  selectedLexeme = lex;
                  selectedOccurrence = null;
                  showInspector = true;
                }}
              >
                <strong>{lex.citationSpelling}</strong>
                <span class="ipa-text">{lex.underlyingIpa ?? '—'}</span>
              </button>
            {/each}
          {:else if activeSection === 'editions'}
            <div class="nav-heading">{copy.navOutlineEditions}</div>
            {#each snapshot.editions as ed}
              <div class="outline-item">
                <StatusBadge tone="ok" label={ed.label} />
                <code>{ed.pinnedRevision.slice(0, 10)}</code>
              </div>
            {/each}
          {/if}
        </div>

        <div class="sidebar-footer">
          {#if info}
            <div class="engine-meta">
              {copy.engineVersion} {info.version} · v{info.storageFormat}
            </div>
          {/if}
          <Button variant="danger" size="sm" fullWidth onclick={handleCloseProject}>
            {copy.topbarClose}
          </Button>
        </div>
      </aside>

      <!-- Pane 2: Fluid Center Canvas (#FCF7EF Porcelain, full width utilized) -->
      <main class="center-canvas">
        {#if activeSection === 'story'}
          <header class="page-header">
            <h1 class="serif-title">{copy.storyHeading}</h1>
            <p>{copy.storySubheading}</p>
          </header>

          <div class="story-two-col">
            <section class="story-stream">
              {#if snapshot.blocks.length === 0}
                <div class="empty-card">{copy.emptyBlocks}</div>
              {:else}
                {#each snapshot.blocks as blk}
                  <article class={['prose-card', blk.kind === 'gazetteer_row' && 'gazetteer']}>
                    <div class="prose-meta">
                      <StatusBadge
                        tone={blk.kind === 'gazetteer_row' ? 'compare' : 'muted'}
                        label={blk.kind === 'gazetteer_row'
                          ? copy.blockKindGazetteer
                          : copy.blockKindParagraph}
                      />
                      <span class="lang-pill">{blk.langTag}</span>
                    </div>
                    <p class="prose-body ipa-text">{blk.rawText}</p>
                    {#if snapshot.occurrences.some((o) => o.blockId === blk.id)}
                      <div class="occ-strip">
                        {#each snapshot.occurrences.filter((o) => o.blockId === blk.id) as occ}
                          <button
                            type="button"
                            class={['occ-pill', selectedOccurrence?.id === occ.id && 'selected']}
                            onclick={() => {
                              selectedOccurrence = occ;
                              selectedLexeme = null;
                              showInspector = true;
                            }}
                          >
                            <span class="occ-surface">{occ.surface}</span>
                            {#if occ.spellingConfirmed}
                              <span class="occ-tag">{copy.spellingConfirmedTag}</span>
                            {/if}
                            {#if !occ.lexemeId}
                              <span class="occ-unknown">{copy.pronunciationUnknown}</span>
                            {/if}
                          </button>
                        {/each}
                      </div>
                    {/if}
                  </article>
                {/each}
              {/if}
            </section>

            <section class="composer-panel">
              <h2 class="panel-title">{copy.storyComposerTitle}</h2>
              <SegmentedControl
                options={blockKindOptions}
                bind:value={blockKind}
                ariaLabel={copy.storyComposerTitle}
              />
              <TextInput
                id="story-block-input"
                label={copy.blockTextLabel}
                bind:value={blockText}
                placeholder={copy.blockTextPlaceholder}
                multiline
                ipa
                rows={4}
              />
              <TextInput
                id="story-surface-input"
                label={copy.undecidedSurfaceLabel}
                bind:value={undecidedSurface}
                placeholder={copy.undecidedSurfacePlaceholder}
                hint={copy.undecidedSurfaceHint}
              />
              <div class="panel-actions">
                <Button variant="primary" disabled={!blockText.trim()} onclick={handleCommitBlock}>
                  <Icons name="plus" size={14} />
                  <span>{copy.commitBlockBtn}</span>
                </Button>
              </div>
            </section>
          </div>
        {:else if activeSection === 'lexicon'}
          <header class="page-header">
            <h1 class="serif-title">{copy.lexiconHeading}</h1>
            <p>{copy.lexiconSubheading}</p>
          </header>

          <section class="lex-add-card">
            <h2 class="panel-title">{copy.addLexemeTitle}</h2>
            <div class="lex-form-grid">
              <TextInput
                id="lex-sp"
                label={copy.spellingLabel}
                bind:value={lexSpelling}
                placeholder={copy.spellingPlaceholder}
              />
              <TextInput
                id="lex-ipa"
                label={copy.ipaLabel}
                bind:value={lexIpa}
                placeholder={copy.ipaPlaceholder}
                ipa
              />
              <TextInput
                id="lex-zh"
                label={copy.glossZhLabel}
                bind:value={glossZh}
                placeholder={copy.glossZhPlaceholder}
              />
              <TextInput
                id="lex-en"
                label={copy.glossEnLabel}
                bind:value={glossEn}
                placeholder={copy.glossEnPlaceholder}
              />
            </div>
            <div class="panel-actions">
              <Button variant="primary" disabled={!lexSpelling.trim()} onclick={handleCommitLexeme}>
                <Icons name="plus" size={14} />
                <span>{copy.commitLexemeBtn}</span>
              </Button>
            </div>
          </section>

          <section class="lex-table-card">
            <div class="lex-toolbar">
              <div class="search-wrap">
                <TextInput
                  id="lex-search"
                  label={copy.lexiconSearchLabel}
                  bind:value={lexiconQuery}
                  placeholder={copy.lexiconSearchPlaceholder}
                />
              </div>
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
                      <th>{copy.colPos}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each filteredLexemes as lex}
                      <tr
                        class={[selectedLexeme?.id === lex.id && 'row-selected']}
                        onclick={() => {
                          selectedLexeme = lex;
                          selectedOccurrence = null;
                          showInspector = true;
                        }}
                      >
                        <td><strong class="spelling-cell">{lex.citationSpelling}</strong></td>
                        <td class="ipa-text">{lex.underlyingIpa ? `/${lex.underlyingIpa}/` : '—'}</td>
                        <td>
                          {#if findPrimarySense(lex.id)?.glosses['zh-CN']}
                            {findPrimarySense(lex.id)?.glosses['zh-CN']}
                          {:else}
                            <StatusBadge tone="muted" label={copy.missingTranslation} />
                          {/if}
                        </td>
                        <td>
                          {#if findPrimarySense(lex.id)?.glosses.en}
                            {findPrimarySense(lex.id)?.glosses.en}
                          {:else}
                            <StatusBadge tone="muted" label={copy.missingTranslation} />
                          {/if}
                        </td>
                        <td><code>{lex.pos ?? '—'}</code></td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
          </section>
        {:else if activeSection === 'rules'}
          <header class="page-header">
            <h1 class="serif-title">{copy.rulesHeading}</h1>
            <p>{copy.rulesSubheading}</p>
          </header>

          <RuleBuilder
            {locale}
            lexemes={snapshot.lexemes}
            initialDraft={activeDraftContent}
            onSaveDraft={handleSaveRuleDraft}
          />
        {:else}
          <header class="page-header">
            <h1 class="serif-title">{copy.editionsHeading}</h1>
            <p>{copy.editionsSubheading}</p>
          </header>

          <div class="editions-grid">
            <article class="action-panel">
              <h2 class="panel-title">{copy.editionsPublishCard}</h2>
              <p class="panel-desc">{copy.editionsPublishDesc}</p>
              <Button variant="primary" onclick={handlePublishEdition}>
                <Icons name="bookmark" size={14} />
                <span>{copy.topbarPublish}</span>
              </Button>
            </article>

            <article class="action-panel">
              <h2 class="panel-title">{copy.editionsBackupCard}</h2>
              <p class="panel-desc">{copy.editionsBackupDesc}</p>
              <Button variant="tinted" onclick={handleExportBackup}>
                <Icons name="download" size={14} />
                <span>{copy.topbarBackup}</span>
              </Button>
            </article>
          </div>

          {#if snapshot.editions.length === 0}
            <div class="empty-card">{copy.editionsEmpty}</div>
          {:else}
            <div class="editions-list">
              {#each snapshot.editions as ed}
                <article class="edition-card">
                  <div class="edition-top">
                    <StatusBadge tone="ok" label={ed.label} />
                    <code>{ed.pinnedRevision}</code>
                  </div>
                  <p class="edition-meta">{ed.id}</p>
                </article>
              {/each}
            </div>
          {/if}
        {/if}
      </main>

      <!-- Pane 3: Collapsible Right Context Inspector (#FFFFFF Crisp White) -->
      {#if showInspector}
        <aside class="inspector">
          <div class="inspector-header">
            <h2>{copy.inspectorTitle}</h2>
          </div>

          {#if selectedOccurrence}
            <section class="insp-card highlight-card">
              <div class="insp-label">{copy.inspectorSelectedOccurrence}</div>
              <div class="insp-hero">{selectedOccurrence.surface}</div>
              <div class="insp-badges">
                {#if selectedOccurrence.spellingConfirmed}
                  <StatusBadge tone="brand" label={copy.spellingConfirmedTag} />
                {/if}
                {#if !selectedOccurrence.lexemeId}
                  <StatusBadge tone="compare" label={copy.pronunciationUnknown} />
                {/if}
              </div>
              {#if findReferentLabel(selectedOccurrence.referentId)}
                <div class="insp-kv">
                  <span>Referent</span>
                  <strong>{findReferentLabel(selectedOccurrence.referentId)}</strong>
                </div>
              {/if}
              <div class="insp-kv">
                <span>ID</span>
                <code>{selectedOccurrence.id.slice(0, 14)}</code>
              </div>
            </section>
          {:else if selectedLexeme}
            <section class="insp-card highlight-card">
              <div class="insp-label">{copy.inspectorSelectedLexeme}</div>
              <div class="insp-hero">{selectedLexeme.citationSpelling}</div>
              <div class="insp-kv">
                <span>IPA</span>
                <span class="ipa-text">
                  {selectedLexeme.underlyingIpa ? `/${selectedLexeme.underlyingIpa}/` : '—'}
                </span>
              </div>
              <div class="insp-kv">
                <span>zh-CN</span>
                <span>{findPrimarySense(selectedLexeme.id)?.glosses['zh-CN'] ?? copy.missingTranslation}</span>
              </div>
              <div class="insp-kv">
                <span>en</span>
                <span>{findPrimarySense(selectedLexeme.id)?.glosses.en ?? copy.missingTranslation}</span>
              </div>
              <div class="insp-kv">
                <span>ID</span>
                <code>{selectedLexeme.id.slice(0, 14)}</code>
              </div>
            </section>
          {:else}
            <section class="insp-card muted-card">
              <p class="insp-empty">{copy.inspectorNoSelection}</p>
            </section>
          {/if}

          <section class="insp-card">
            <div class="insp-label">{copy.inspectorCounts}</div>
            <div class="stat-grid">
              <div class="stat-box">
                <strong>{snapshot.blocks.length}</strong>
                <span>{copy.inspectorBlocks}</span>
              </div>
              <div class="stat-box">
                <strong>{snapshot.lexemes.length}</strong>
                <span>{copy.inspectorLexemes}</span>
              </div>
              <div class="stat-box">
                <strong>{snapshot.occurrences.length}</strong>
                <span>{copy.inspectorOccurrences}</span>
              </div>
              <div class="stat-box">
                <strong>{snapshot.editions.length}</strong>
                <span>{copy.inspectorEditions}</span>
              </div>
            </div>
          </section>

          <section class="insp-card">
            <div class="insp-label">{copy.inspectorDraftStatus}</div>
            <code class="draft-snippet">{activeDraftContent}</code>
          </section>

          <section class="insp-card">
            <div class="insp-label">{copy.inspectorRevision}</div>
            <code class="rev-code">{snapshot.currentRevision}</code>
          </section>
        </aside>
      {/if}
    </div>
  {/if}
</div>

<style>
  .studio-root {
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--surface-canvas);
    color: var(--ink-primary);
  }

  .topbar {
    height: var(--topbar-height);
    flex-shrink: 0;
    padding: 0 18px;
    background: var(--surface-elevated);
    border-bottom: 1px solid var(--hairline-subtle);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    box-shadow: var(--shadow-xs);
    z-index: 10;
  }

  .topbar-welcome {
    background: transparent;
    border-bottom-color: transparent;
    box-shadow: none;
  }

  .topbar-left,
  .topbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .brand-lockup {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .brand-wordmark {
    font-family: var(--font-wordmark);
    font-size: 24px;
    line-height: 1;
    color: var(--brand-ink);
    padding-top: 2px;
  }

  .topbar-sep {
    color: var(--hairline-strong);
  }

  .project-pill {
    font-weight: 600;
    font-size: 13.5px;
    color: var(--ink-primary);
    max-width: 240px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .toast-float {
    position: fixed;
    right: 20px;
    bottom: 20px;
    z-index: 40;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-md);
  }

  .toast-close {
    border: none;
    background: transparent;
    color: var(--ink-muted);
    cursor: pointer;
    padding: 4px;
    border-radius: var(--radius-sm);
    display: grid;
    place-items: center;
  }

  .toast-close:hover {
    background: var(--brand-tint);
    color: var(--brand-ink);
  }

  .studio-grid {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: var(--sidebar-width) minmax(0, 1fr) var(--inspector-width);
  }

  .studio-grid.no-inspector {
    grid-template-columns: var(--sidebar-width) minmax(0, 1fr);
  }

  .sidebar {
    height: 100%;
    min-height: 0;
    background: var(--surface-mat);
    border-right: 1px solid var(--hairline-subtle);
    padding: 14px 12px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    overflow: hidden;
  }

  .nav-group {
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .outline-group {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .nav-heading {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--ink-muted);
    padding: 0 10px 4px;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 9px 11px;
    border-radius: 8px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--ink-secondary);
    font-family: var(--font-ui);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    text-align: left;
    transition: all var(--dur-micro) ease;
  }

  .nav-item:hover {
    background: var(--brand-tint);
    color: var(--brand-ink);
  }

  .nav-item.active {
    background: var(--surface-elevated);
    border-color: var(--brand-border);
    color: var(--brand-ink);
    font-weight: 600;
    box-shadow: var(--shadow-xs);
  }

  .nav-label {
    flex: 1;
  }

  .nav-count {
    font-size: 11px;
    padding: 1px 7px;
    border-radius: var(--radius-pill);
    background: var(--surface-canvas);
    color: var(--ink-muted);
  }

  .nav-item.active .nav-count {
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .outline-item,
  .outline-btn {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 10px;
    border-radius: var(--radius-sm);
    font-size: 12px;
    color: var(--ink-secondary);
    border: 1px solid transparent;
    background: transparent;
    text-align: left;
  }

  .outline-btn {
    cursor: pointer;
    font-family: var(--font-ui);
  }

  .outline-btn:hover,
  .outline-btn.selected {
    background: var(--surface-elevated);
    border-color: var(--brand-border);
    color: var(--brand-ink);
  }

  .outline-idx {
    color: var(--ink-muted);
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .outline-text {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sidebar-footer {
    flex-shrink: 0;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .engine-meta {
    font-size: 11px;
    color: var(--ink-muted);
    text-align: center;
    font-family: var(--font-mono);
  }

  .center-canvas {
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    container-type: inline-size;
    container-name: canvas;
    padding: 24px 28px 36px;
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .page-header {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .page-header h1 {
    margin: 0;
    font-size: 23px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .page-header p {
    margin: 0;
    font-size: 13px;
    color: var(--ink-muted);
  }

  .story-two-col {
    display: grid;
    grid-template-columns: minmax(0, 1.3fr) minmax(0, 0.95fr);
    gap: 18px;
    align-items: start;
  }

  .story-stream {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .prose-card {
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-lg);
    padding: 18px 20px;
    box-shadow: var(--shadow-sm);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .prose-card.gazetteer {
    border-left: 4px solid var(--track-compare);
  }

  .prose-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .lang-pill {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--ink-muted);
  }

  .prose-body {
    margin: 0;
    font-size: 16px;
    line-height: 1.85;
    color: var(--ink-primary);
  }

  .occ-strip {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .occ-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--brand-border);
    background: var(--surface-canvas);
    font-family: var(--font-ui);
    font-size: 12px;
    cursor: pointer;
    transition: all var(--dur-micro) ease;
  }

  .occ-pill:hover,
  .occ-pill.selected {
    background: var(--brand-wash);
    border-color: var(--brand-ink);
  }

  .occ-surface {
    font-weight: 700;
    color: var(--brand-ink);
    border-bottom: 1.5px dashed var(--brand-accent);
  }

  .occ-tag {
    font-size: 11px;
    color: var(--ink-secondary);
  }

  .occ-unknown {
    font-size: 11px;
    color: var(--track-compare);
    font-weight: 500;
  }

  .composer-panel,
  .lex-add-card,
  .lex-table-card,
  .action-panel,
  .edition-card {
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-lg);
    padding: 18px 20px;
    box-shadow: var(--shadow-sm);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .panel-title {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 16px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .panel-desc {
    margin: 0;
    font-size: 13px;
    color: var(--ink-muted);
    line-height: 1.6;
  }

  .panel-actions {
    display: flex;
    justify-content: flex-end;
    padding-top: 4px;
  }

  .lex-form-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 12px;
    align-items: end;
  }

  .search-wrap {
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

  .spelling-cell {
    color: var(--brand-ink);
  }

  .editions-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
  }

  .editions-list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 14px;
  }

  .edition-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .edition-meta {
    margin: 0;
    font-size: 12px;
    color: var(--ink-muted);
    font-family: var(--font-mono);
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

  .inspector {
    background: var(--surface-elevated);
    border-left: 1px solid var(--hairline-subtle);
    padding: 18px 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    overflow: auto;
  }

  .inspector-header h2 {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 15px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .insp-card {
    padding: 14px;
    border-radius: var(--radius-md);
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .highlight-card {
    border-color: var(--brand-border);
    background: var(--surface-raised);
  }

  .muted-card {
    border-style: dashed;
  }

  .insp-label {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--ink-muted);
  }

  .insp-hero {
    font-family: var(--font-serif);
    font-size: 20px;
    font-weight: 600;
    color: var(--brand-ink);
  }

  .insp-badges {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .insp-kv {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
    color: var(--ink-secondary);
  }

  .insp-empty {
    margin: 0;
    font-size: 12.5px;
    color: var(--ink-muted);
    line-height: 1.6;
  }

  .stat-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
  }

  .stat-box {
    padding: 10px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .stat-box strong {
    font-size: 18px;
    color: var(--brand-ink);
  }

  .stat-box span {
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .draft-snippet,
  .rev-code {
    font-size: 12px;
    padding: 7px 9px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    color: var(--brand-ink);
    word-break: break-all;
  }

  @container canvas (max-width: 820px) {
    .story-two-col,
    .editions-grid {
      grid-template-columns: 1fr;
    }

    .lex-form-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @container canvas (max-width: 520px) {
    .lex-form-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
