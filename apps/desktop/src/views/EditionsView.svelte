<script lang="ts">
  import { tick } from 'svelte';
  import Button from '../components/Button.svelte';
  import Icons from '../components/Icons.svelte';
  import StatusBadge from '../components/StatusBadge.svelte';
  import { interpolate, t, type UiLocale } from '../lib/i18n';
  import { parseEditionSnapshot, type ParsedEditionFolio } from '../lib/editionFolio';
  import type { PublishedEdition } from '../lib/ipc';

  interface Props {
    locale: UiLocale;
    editions: PublishedEdition[];
    publishing: boolean;
    nextLabel: string;
    onPublish: () => void;
    backupBusy: boolean;
    onExportBackup: () => void;
  }

  let { locale, editions, publishing, nextLabel, onPublish, backupBusy, onExportBackup }: Props = $props();

  const copy = $derived(t(locale));
  let viewingEdition = $state<PublishedEdition | null>(null);

  const parsedFrozenSnapshot = $derived.by<ParsedEditionFolio | null>(() => {
    if (!viewingEdition) return null;
    return parseEditionSnapshot(viewingEdition.snapshotJson);
  });

  let readerTitle = $state<HTMLHeadingElement>();
  let editionList = $state<HTMLElement>();
  export async function openEdition(id: string) {
    const ed = editions.find(e => e.id === id);
    if (!ed) return;
    viewingEdition = ed;
    await tick();
    if (viewingEdition?.id === ed.id) {
      readerTitle?.focus();
      readerTitle?.scrollIntoView({ block: 'start' });
    }
  }

  async function closeEdition() {
    const id = viewingEdition?.id;
    viewingEdition = null;
    await tick();
    if (id) editionList?.querySelector<HTMLButtonElement>(`[data-edition="${CSS.escape(id)}"] button`)?.focus();
  }

  function findFrozenSense(lexemeId: string) {
    return parsedFrozenSnapshot?.senses.find((s) => s.lexemeId === lexemeId && !s.retired)
      ?? parsedFrozenSnapshot?.senses.find((s) => s.lexemeId === lexemeId);
  }
</script>

{#if viewingEdition && parsedFrozenSnapshot}
  <!-- Full-Width Immutable Book Reader for Published Edition (A07 / C10 / C24) -->
  <header class="reader-top">
    <div>
      <div class="reader-title-row">
        <StatusBadge tone="ok" label={viewingEdition.label} />
        <h1 bind:this={readerTitle} tabindex="-1" class="serif-title">{parsedFrozenSnapshot.name}</h1>
      </div>
      <p class="reader-banner">{copy.editionReaderBanner}</p>
    </div>
    <Button variant="secondary" size="sm" onclick={closeEdition}>
      {copy.editionCloseReaderBtn}
    </Button>
  </header>

  <div class="frozen-grid">
    <section class="frozen-folio">
      <h2 class="folio-heading">{copy.editionFrozenProse}</h2>
      {#each parsedFrozenSnapshot.blocks as blk}
        <article class="folio-block">
          <p class="folio-prose ipa-text">{blk.rawText}</p>
          <div class="folio-occs">
            {#each parsedFrozenSnapshot.occurrences.filter((o) => o.blockId === blk.id) as occ}
              <span class="folio-chip">
                <strong>{occ.surface}</strong>
                <span>{occ.lexemeId ? copy.spellingConfirmedTag : copy.pronunciationUnknown}</span>
              </span>
            {/each}
          </div>
        </article>
      {/each}
    </section>

    <section class="frozen-lexicon">
      <h2 class="folio-heading">{copy.editionFrozenLexicon}</h2>
      {#if parsedFrozenSnapshot.format === 'legacy_snapshot'}
        <div class="legacy-banner" role="status">
          <StatusBadge tone="warn" label={copy.editionLegacyNotice} />
        </div>
      {/if}
      <div class="table-wrap">
        <table class="folio-table">
          <thead>
            <tr>
              <th>{copy.colSpelling}</th>
              <th>{copy.colIpa}</th>
              <th>{copy.editionColFrozenFormal}</th>
              <th>{copy.colZh}</th>
              <th>{copy.colEn}</th>
            </tr>
          </thead>
          <tbody>
            {#each parsedFrozenSnapshot.lexemes as lex}
              <tr>
                <td><strong>{lex.citationSpelling}</strong></td>
                <td class="ipa-text">{lex.underlyingIpa ? `/${lex.underlyingIpa}/` : '—'}</td>
                <td class="ipa-text">
                  {#if lex.formalPronStatus === 'legacy_unavailable'}
                    <span class="legacy-pron-note">{copy.editionLegacyPronCell}</span>
                  {:else if lex.formalPronStatus === 'eval_error'}
                    <StatusBadge tone="danger" label={copy.editionPronEvalError} />
                  {:else if lex.frozenFormalIpa}
                    <strong class="frozen-formal-ipa">/{lex.frozenFormalIpa}/</strong>
                  {:else}
                    <span class="legacy-pron-note">—</span>
                  {/if}
                </td>
                <td>{findFrozenSense(lex.id)?.glosses['zh-CN'] ?? copy.missingTranslation}</td>
                <td>{findFrozenSense(lex.id)?.glosses.en ?? copy.missingTranslation}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <div class="pinned-meta">
        <span>Pinned Revision</span>
        <code>{viewingEdition.pinnedRevision}</code>
      </div>
    </section>
  </div>
{:else}
  <header class="page-header">
    <h1 class="serif-title">{copy.editionsHeading}</h1>
    <Button variant="primary" disabled={publishing} onclick={(event) => { if (event.detail < 2) onPublish(); }}>
      <Icons name="bookmark" size={14} />
      {interpolate(copy.topbarPublish, { label: nextLabel })}
    </Button>
  </header>
  <p class="panel-desc">{copy.editionsPublishDesc}</p>
  {#if viewingEdition && !parsedFrozenSnapshot}
    <p role="alert">{locale === 'zh-CN' ? '无法读取此卷的冻结内容。' : 'Cannot read this frozen edition.'}</p>
  {/if}
  <section class="editions-list" bind:this={editionList}>
    <h2 class="panel-title">{locale === 'zh-CN' ? '已封卷' : 'Frozen editions'} · {editions.length}</h2>
    {#each editions as ed (ed.id)}
      <article class="edition-card" data-edition={ed.id}>
        <bdi class="edition-title">{ed.label}</bdi>
        <details>
          <summary>{locale === 'zh-CN' ? '修订信息' : 'Revision details'}</summary>
          <code>{ed.pinnedRevision}</code>
          <code>{ed.id}</code>
        </details>
        <Button variant="ghost" size="sm" onclick={() => openEdition(ed.id)}>
          <Icons name="book" size={14} />{copy.editionOpenReaderBtn}
        </Button>
      </article>
    {:else}
      <div class="empty-card">{copy.editionsEmpty}</div>
    {/each}
  </section>
  <section class="backup">
    <div>
      <h2 class="panel-title">{copy.editionsBackupCard}</h2>
      <p class="panel-desc">{copy.editionsBackupDesc}</p>
    </div>
    <Button disabled={backupBusy} onclick={onExportBackup}>
      <Icons name="download" size={14} />{backupBusy ? copy.backupBusy : copy.topbarBackup}
    </Button>
  </section>
{/if}

<style>
  .page-header,
  .reader-top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
    padding-bottom: 14px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .page-header { flex-wrap: wrap; align-items: center; }

  .page-header h1,
  .reader-title-row h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .reader-banner {
    margin: 4px 0 0;
    font-size: 13px;
    color: var(--ink-muted);
  }

  .reader-title-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .frozen-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
    align-items: start;
  }

  .frozen-folio,
  .frozen-lexicon {
    min-width: 0;
    background: var(--surface-elevated);
    padding: 12px 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .panel-title,
  .folio-heading {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 16.5px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .panel-desc {
    margin: 0;
    font-size: 13px;
    color: var(--ink-muted);
    line-height: 1.6;
  }

  .editions-list { display: grid; gap: 0; }
  .editions-list h2 { padding: 10px 0; }
  .edition-card {
    display: grid;
    grid-template-columns: minmax(80px, .5fr) minmax(0, 1fr) auto;
    align-items: center; gap: 12px; border-top: 1px solid var(--hairline-subtle);
    padding: 10px 0;
  }
  .edition-title { font: 600 17px var(--font-serif); overflow-wrap: anywhere; }
  .edition-card summary { color: var(--ink-secondary); font-size: 12px; cursor: pointer; }
  .edition-card code { display: block; font-size: 11px; overflow-wrap: anywhere; }
  .backup {
    display: flex; align-items: center; flex-wrap: wrap; gap: 18px;
    padding: 18px 0; border-top: 1px solid var(--hairline-strong);
  }
  .backup div { flex: 1 1 260px; }
  .backup .panel-desc { margin-top: 4px; }
  .folio-block {
    padding: 14px 16px;
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .folio-prose {
    margin: 0;
    max-width: 72ch;
    font-size: 15.5px;
    line-height: 1.85;
  }

  .folio-occs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .folio-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 8px;
    border-radius: var(--radius-pill);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    font-size: 11.5px;
    color: var(--ink-secondary);
  }

  .folio-chip strong {
    color: var(--brand-ink);
  }

  .table-wrap {
    overflow-x: auto;
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
  }

  .folio-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }

  .folio-table th {
    background: var(--surface-mat);
    padding: 8px 10px;
    text-align: left;
    font-size: 12px;
    color: var(--ink-secondary);
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .folio-table td {
    padding: 9px 10px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .legacy-banner {
    display: flex;
    align-items: center;
  }

  .legacy-pron-note {
    font-family: var(--font-ui);
    font-size: 12px;
    color: var(--ink-muted);
  }

  .frozen-formal-ipa {
    color: var(--brand-ink);
  }

  .pinned-meta {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 11.5px;
    color: var(--ink-muted);
    padding-top: 6px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .empty-card {
    padding: 28px;
    text-align: center;
    background: var(--surface-elevated);
    border-top: 1px solid var(--hairline-subtle);
    color: var(--ink-muted);
    font-size: 13.5px;
  }

  .editions-list { min-height: 120px; overflow: auto; }
  .page-header, .backup, .reader-top { flex: none; }
  @container canvas (min-width: 821px) {
    .frozen-grid {
      flex: 1;
      min-height: 240px;
      grid-template-rows: minmax(0, 1fr);
      align-items: stretch;
    }
    .frozen-folio, .frozen-lexicon { overflow: auto; padding: 4px; }
    .folio-block, .folio-heading, .pinned-meta { flex: none; }
    .table-wrap { min-height: 100px; overflow: auto; }
  }

  @container canvas (max-width: 820px) {
      .frozen-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
