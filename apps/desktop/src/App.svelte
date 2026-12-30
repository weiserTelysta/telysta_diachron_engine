<script lang="ts">
  import { onMount } from 'svelte';
  import Button from './components/Button.svelte';
  import IconRail, { type RailItem } from './components/IconRail.svelte';
  import SplitPane from './components/SplitPane.svelte';
  import StatusBadge from './components/StatusBadge.svelte';
  import TextInput from './components/TextInput.svelte';
  import { formatDiagnostic, t, type EngineInfo, type UiLocale } from './lib/i18n';
  import {
    generateId,
    ipc,
    isDiagnostic,
    isTauriRuntime,
    type BlockKind,
    type Mutation,
    type ProjectSnapshot,
  } from './lib/ipc';

  let locale = $state<UiLocale>('zh-CN');
  let mode = $state<'writer' | 'linguist'>('writer');
  let readerTheme = $state<'dark' | 'ivory'>('dark');
  let info = $state<EngineInfo | null>(null);
  let snapshot = $state<ProjectSnapshot | null>(null);
  let diskConfirmed = $state(false);
  let notice = $state<{ tone: 'ok' | 'danger' | 'warn'; text: string } | null>(null);

  // Project session form state
  let projectPath = $state('/tmp/telysta_apa_demo.telysta');
  let projectName = $state('Apa Chronicle');
  let backupPath = $state('/tmp/telysta_apa_backup.telysta');

  // Writer form state (mixed Unicode/IPA + undecided surface form)
  let blockKind = $state<BlockKind>('paragraph');
  let blockText = $state('从 Apa 出发，Apa 遇见了守门人。石碑上的 apa 意为渡口（a\u0301 / t\u0361ʃ）。');
  let undecidedSurface = $state('Apa');

  // Linguist form state
  let lexSpelling = $state('apa');
  let lexIpa = $state('a p a');
  let glossZh = $state('渡口');
  let glossEn = $state('ford');
  let draftText = $state('p -> b / V _ V');

  const copy = $derived(t(locale));
  const railItems = $derived<RailItem[]>([
    { id: 'writer', label: copy.modeWriter, glyph: '¶' },
    { id: 'linguist', label: copy.modeLinguist, glyph: 'æ' },
  ]);

  function findPrimarySense(lexemeId: string) {
    return snapshot?.senses.find((s) => s.lexemeId === lexemeId);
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
    const existingDraft = snapshot.drafts.find((d) => d.key === 'rule_draft');
    if (existingDraft) {
      draftText = existingDraft.content;
    }
  }

  async function handleCreateProject() {
    try {
      notice = null;
      snapshot = await ipc.createProject(projectPath, projectName, locale);
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handleOpenProject() {
    try {
      notice = null;
      snapshot = await ipc.openProject(projectPath);
      const existingDraft = snapshot.drafts.find((d) => d.key === 'rule_draft');
      if (existingDraft) {
        draftText = existingDraft.content;
      }
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handleCloseProject() {
    try {
      notice = null;
      await ipc.closeProject();
      snapshot = null;
      diskConfirmed = false;
    } catch (err) {
      showError(err);
    }
  }

  async function handleCommitBlock() {
    if (!snapshot) return;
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
            titles: { 'zh-CN': '第一卷 · 阿帕编年', en: 'Volume I · Apa Chronicle' },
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
            labels: { 'zh-CN': surface, en: surface },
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
        summary: 'add story/gazetteer block',
        mutations,
      });
      await refreshSnapshot();
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handleCommitLexeme() {
    if (!snapshot) return;
    try {
      notice = null;
      const lexId = generateId('lex');
      const glosses: Record<string, string> = {};
      if (glossZh.trim()) glosses['zh-CN'] = glossZh.trim();
      if (glossEn.trim()) glosses.en = glossEn.trim();

      const mutations: Mutation[] = [
        {
          op: 'upsert_lexeme',
          data: {
            id: lexId,
            citationSpelling: lexSpelling,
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
      ];

      await ipc.commitOperation({
        operationId: generateId('op'),
        expectedRevision: snapshot.currentRevision,
        summary: `add lexeme ${lexSpelling}`,
        mutations,
      });
      await refreshSnapshot();
      diskConfirmed = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handleSaveDraft() {
    if (!snapshot) return;
    try {
      notice = null;
      await ipc.saveDraft('rule_draft', draftText);
      await refreshSnapshot();
      diskConfirmed = true;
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
      await ipc.publishEdition(`ed_e${nextNum}`, `Edition E${nextNum}`);
      await refreshSnapshot();
      diskConfirmed = true;
      notice = { tone: 'ok', text: copy.publishedSucceeded };
    } catch (err) {
      showError(err);
    }
  }

  async function handleExportBackup() {
    try {
      notice = null;
      const summary = await ipc.exportBackup(backupPath);
      notice = {
        tone: 'ok',
        text: `${copy.backupSucceeded}: ${summary.lexemeCount} lex / ${summary.blockCount} blk`,
      };
    } catch (err) {
      showError(err);
    }
  }

  onMount(async () => {
    try {
      info = await ipc.engineInfo();
    } catch {
      info = { version: '0.2.0-dev (web-preview)', storageFormat: 1, bundledManifestCount: 3 };
    }
  });
</script>

<div class="app-shell">
  <header class="topbar">
    <div class="topbar-group">
      <img src="/brand/Emblem.svg" alt="Telysta Camellia" width="22" height="22" />
      <span class="app-title">{copy.appTitle}</span>
      <StatusBadge tone="brand" label={copy.offlineBadge} />
      {#if !isTauriRuntime()}
        <StatusBadge tone="warn" label={copy.statusWebPreview} />
      {:else if !snapshot}
        <StatusBadge tone="muted" label={copy.statusNoProject} />
      {:else if diskConfirmed}
        <StatusBadge tone="ok" label={copy.statusSavedDisk} />
      {:else}
        <StatusBadge tone="warn" label={copy.statusUnsaved} />
      {/if}
    </div>

    <div class="topbar-group">
      {#if snapshot}
        <Button size="sm" onclick={handleUndo}>{copy.undoBtn}</Button>
        <Button size="sm" onclick={handleRedo}>{copy.redoBtn}</Button>
        <Button size="sm" variant="primary" onclick={handlePublishEdition}>
          {copy.publishBtn}
        </Button>
      {/if}
      <Button
        size="sm"
        variant="ghost"
        onclick={() => (readerTheme = readerTheme === 'dark' ? 'ivory' : 'dark')}
      >
        {readerTheme === 'dark' ? copy.readerThemeIvory : copy.readerThemeDark}
      </Button>
      <Button
        size="sm"
        onclick={() => (locale = locale === 'zh-CN' ? 'en' : 'zh-CN')}
      >
        {copy.localeToggle}
      </Button>
    </div>
  </header>

  {#if notice}
    <div class="banner" role="alert">
      <StatusBadge tone={notice.tone} label={notice.text} />
    </div>
  {/if}

  <div class="workspace-body">
    <SplitPane>
      {#snippet main()}
        <div
          class="canvas-wrap"
          data-reader-theme={mode === 'writer' && readerTheme === 'ivory' ? 'ivory' : undefined}
        >
          {#if mode === 'writer'}
            <article class="reader-column">
              <h1 class="section-heading">{copy.writerHeading}</h1>

              {#if snapshot && snapshot.blocks.length > 0}
                <div class="block-list">
                  {#each snapshot.blocks as blk}
                    <div class={['block-card', blk.kind === 'gazetteer_row' && 'gazetteer']}>
                      <div class="block-meta">
                        <code>{blk.kind}</code>
                        <span>{blk.langTag}</span>
                      </div>
                      <p class="reader-prose ipa-text">{blk.rawText}</p>
                      {#each snapshot.occurrences.filter((o) => o.blockId === blk.id) as occ}
                        <div class="occurrence-row">
                          <span class="conlang-anchor">{occ.surface}</span>
                          {#if occ.spellingConfirmed}
                            <StatusBadge tone="brand" label={copy.spellingConfirmedTag} />
                          {/if}
                          {#if !occ.lexemeId}
                            <StatusBadge tone="compare" label={copy.pronunciationUnknown} />
                          {/if}
                        </div>
                      {/each}
                    </div>
                  {/each}
                </div>
              {:else}
                <p class="muted-note">{copy.emptyBlocks}</p>
              {/if}

              <section class="editor-card">
                <h2 class="card-title">{copy.addBlockHeading}</h2>
                <div class="radio-row">
                  <label>
                    <input type="radio" name="blockKind" value="paragraph" bind:group={blockKind} />
                    {copy.blockKindParagraph}
                  </label>
                  <label>
                    <input
                      type="radio"
                      name="blockKind"
                      value="gazetteer_row"
                      bind:group={blockKind}
                    />
                    {copy.blockKindGazetteer}
                  </label>
                </div>
                <TextInput
                  id="block-text"
                  label={copy.blockTextLabel}
                  bind:value={blockText}
                  multiline
                  ipa
                  rows={3}
                />
                <TextInput
                  id="undecided-surface"
                  label={copy.undecidedSurfaceLabel}
                  bind:value={undecidedSurface}
                />
                <div class="actions-row">
                  <Button variant="primary" disabled={!snapshot} onclick={handleCommitBlock}>
                    {copy.commitBlockBtn}
                  </Button>
                </div>
              </section>
            </article>
          {:else}
            <div class="linguist-column">
              <h1 class="section-heading">{copy.linguistHeading}</h1>

              {#if snapshot && snapshot.lexemes.length > 0}
                <table class="data-table">
                  <thead>
                    <tr>
                      <th>ID</th>
                      <th>{copy.spellingLabel}</th>
                      <th>IPA</th>
                      <th>zh-CN</th>
                      <th>en</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each snapshot.lexemes as lex}
                      <tr>
                        <td><code>{lex.id.slice(0, 12)}</code></td>
                        <td><strong>{lex.citationSpelling}</strong></td>
                        <td class="ipa-text">{lex.underlyingIpa ?? '—'}</td>
                        <td>{findPrimarySense(lex.id)?.glosses['zh-CN'] ?? '—'}</td>
                        <td>{findPrimarySense(lex.id)?.glosses.en ?? '—'}</td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              {:else}
                <p class="muted-note">{copy.emptyLexemes}</p>
              {/if}

              <section class="editor-card">
                <h2 class="card-title">{copy.addLexemeHeading}</h2>
                <div class="grid-two">
                  <TextInput id="lex-spelling" label={copy.spellingLabel} bind:value={lexSpelling} />
                  <TextInput id="lex-ipa" label={copy.ipaLabel} bind:value={lexIpa} ipa />
                  <TextInput id="gloss-zh" label={copy.glossZhLabel} bind:value={glossZh} />
                  <TextInput id="gloss-en" label={copy.glossEnLabel} bind:value={glossEn} />
                </div>
                <div class="actions-row">
                  <Button variant="primary" disabled={!snapshot} onclick={handleCommitLexeme}>
                    {copy.commitLexemeBtn}
                  </Button>
                </div>
              </section>

              <section class="editor-card">
                <h2 class="card-title">{copy.draftHeading}</h2>
                <TextInput
                  id="rule-draft"
                  label={copy.draftLabel}
                  bind:value={draftText}
                  multiline
                  mono
                  rows={2}
                />
                <div class="actions-row">
                  <Button disabled={!snapshot} onclick={handleSaveDraft}>
                    {copy.saveDraftBtn}
                  </Button>
                </div>
              </section>
            </div>
          {/if}
        </div>
      {/snippet}

      {#snippet inspector()}
        <section class="inspector-card">
          <h2 class="card-title">{copy.projectSection}</h2>
          <TextInput id="proj-path" label={copy.projectPathLabel} bind:value={projectPath} mono />
          <TextInput id="proj-name" label={copy.projectNameLabel} bind:value={projectName} />
          <div class="actions-row">
            <Button variant="primary" size="sm" onclick={handleCreateProject}>
              {copy.createProjectBtn}
            </Button>
            <Button size="sm" onclick={handleOpenProject}>{copy.openProjectBtn}</Button>
            <Button size="sm" variant="danger" disabled={!snapshot} onclick={handleCloseProject}>
              {copy.closeProjectBtn}
            </Button>
          </div>
        </section>

        <section class="inspector-card">
          <TextInput
            id="backup-path"
            label={copy.backupPathLabel}
            bind:value={backupPath}
            mono
          />
          <div class="actions-row">
            <Button size="sm" disabled={!snapshot} onclick={handleExportBackup}>
              {copy.exportBackupBtn}
            </Button>
          </div>
        </section>

        {#if snapshot}
          <section class="inspector-card">
            <h2 class="card-title">{copy.revisionLabel}</h2>
            <p class="mono-line"><code>{snapshot.currentRevision}</code></p>
            <h3 class="card-subtitle">{copy.editionsHeading}</h3>
            {#if snapshot.editions.length === 0}
              <p class="muted-note">—</p>
            {:else}
              <ul class="edition-list">
                {#each snapshot.editions as ed}
                  <li>
                    <StatusBadge tone="ok" label={ed.label} />
                    <code>{ed.pinnedRevision.slice(0, 12)}</code>
                  </li>
                {/each}
              </ul>
            {/if}
          </section>
        {/if}

        {#if info}
          <section class="inspector-card meta-box">
            <div>{copy.engineVersion}: <code>{info.version}</code></div>
            <div>{copy.storageFormat}: <code>v{info.storageFormat}</code></div>
            <div>{copy.manifestsLoaded}: <code>{info.bundledManifestCount}</code></div>
          </section>
        {/if}
      {/snippet}
    </SplitPane>

    <IconRail
      items={railItems}
      activeId={mode}
      onSelect={(id) => (mode = id === 'linguist' ? 'linguist' : 'writer')}
    />
  </div>
</div>

<style>
  .app-shell {
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--surface-void);
    color: var(--ink-primary);
  }

  .topbar {
    height: var(--topbar-height);
    flex-shrink: 0;
    padding: 0 12px;
    background: var(--surface-panel);
    border-bottom: 1px solid var(--hairline-subtle);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .topbar-group {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .app-title {
    font-weight: 600;
    font-size: 13px;
    white-space: nowrap;
  }

  .banner {
    padding: 6px 12px;
    background: var(--surface-panel);
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .workspace-body {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  .canvas-wrap {
    min-height: 100%;
    background: var(--surface-canvas);
    color: var(--ink-primary);
    padding: 20px 24px;
  }

  .reader-column {
    max-width: var(--reader-measure);
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .linguist-column {
    max-width: 860px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .section-heading {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    border-left: 3px solid var(--brand-accent);
    padding-left: 10px;
  }

  .block-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .block-card {
    padding: 14px 16px;
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-panel);
  }

  .block-card.gazetteer {
    border-left: 3px solid var(--track-compare);
  }

  .block-meta {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--ink-muted);
    margin-bottom: 6px;
  }

  .reader-prose {
    margin: 0;
    font-size: 15px;
    line-height: var(--reader-line-height);
  }

  .occurrence-row {
    margin-top: 10px;
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .conlang-anchor {
    border-bottom: 1px dashed var(--brand-ink);
    padding-bottom: 1px;
    font-weight: 600;
  }

  .editor-card,
  .inspector-card {
    padding: 12px;
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-panel);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .card-title {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--ink-muted);
  }

  .card-subtitle {
    margin: 4px 0 0;
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .radio-row,
  .actions-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .grid-two {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }

  .data-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12.5px;
    border: 1px solid var(--hairline-subtle);
  }

  .data-table th,
  .data-table td {
    padding: 7px 10px;
    border-bottom: 1px solid var(--hairline-subtle);
    text-align: left;
  }

  .data-table th {
    background: var(--surface-panel);
    color: var(--ink-muted);
    font-weight: 600;
  }

  .muted-note {
    margin: 0;
    color: var(--ink-muted);
    font-size: 12.5px;
  }

  .mono-line {
    margin: 0;
    font-size: 11.5px;
    word-break: break-all;
  }

  .edition-list {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .edition-list li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .meta-box {
    font-size: 11.5px;
    color: var(--ink-muted);
    gap: 4px;
  }
</style>
