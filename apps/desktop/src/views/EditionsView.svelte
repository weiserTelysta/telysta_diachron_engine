<script lang="ts">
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
        <h1 class="serif-title">{parsedFrozenSnapshot.name}</h1>
      </div>
      <p class="reader-banner">{copy.editionReaderBanner}</p>
    </div>
    <Button variant="secondary" size="sm" onclick={() => (viewingEdition = null)}>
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
    <p>{copy.editionsSubheading}</p>
  </header>

  <div class="editions-grid">
    <article class="action-panel">
      <h2 class="panel-title">{copy.editionsPublishCard}</h2>
      <p class="panel-desc">{copy.editionsPublishDesc}</p>
      <Button variant="primary" disabled={publishing} onclick={(event) => { if (event.detail < 2) onPublish(); }}>
        <Icons name="bookmark" size={14} />
        <span>{interpolate(copy.topbarPublish, { label: nextLabel })}</span>
      </Button>
    </article>

    <article class="action-panel">
      <h2 class="panel-title">{copy.editionsBackupCard}</h2>
      <p class="panel-desc">{copy.editionsBackupDesc}</p>
      <Button variant="tinted" disabled={backupBusy} onclick={onExportBackup}>
        <Icons name="download" size={14} />
        <span>{backupBusy ? copy.backupBusy : copy.topbarBackup}</span>
      </Button>
    </article>
  </div>

  {#if editions.length === 0}
    <div class="empty-card">{copy.editionsEmpty}</div>
  {:else}
    <div class="editions-list">
      {#each editions as ed}
        <article class="edition-card">
          <div class="edition-top">
            <bdi class="edition-title">{ed.label}</bdi>
            <code title={ed.pinnedRevision}>{ed.pinnedRevision.slice(0, 14)}</code>
          </div>
          <p class="edition-meta">{ed.id}</p>
          <div class="edition-actions">
            <Button variant="tinted" size="sm" onclick={() => (viewingEdition = ed)}>
              <Icons name="book" size={14} />
              <span>{copy.editionOpenReaderBtn}</span>
            </Button>
          </div>
        </article>
      {/each}
    </div>
  {/if}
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

  .page-header {
    flex-direction: column;
    gap: 4px;
  }

  .page-header h1,
  .reader-title-row h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .page-header p,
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

  .editions-grid,
  .frozen-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
    align-items: start;
  }

  .action-panel,
  .edition-card,
  .frozen-folio,
  .frozen-lexicon {
    min-width: 0;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-lg);
    padding: 20px;
    box-shadow: var(--shadow-sm);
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

  .editions-list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 280px), 1fr));
    gap: 14px;
  }

  .editions-grid { align-items: stretch; }
  .action-panel .panel-desc { flex: 1; }
  .edition-top {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 6px 12px;
    overflow-wrap: anywhere;
  }
  .edition-title {
    font: 600 16px/1.45 var(--font-serif);
    color: var(--brand-ink);
  }
  .edition-top code {
    font-size: 11px;
    color: var(--ink-secondary);
  }

  .edition-meta {
    overflow-wrap: anywhere;
    margin: 0;
    font-size: 12px;
    color: var(--ink-muted);
    font-family: var(--font-mono);
  }

  .edition-actions {
    padding-top: 4px;
  }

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
    border: 1px dashed var(--hairline-strong);
    border-radius: var(--radius-lg);
    color: var(--ink-muted);
    font-size: 13.5px;
  }

  @container canvas (max-width: 820px) {
    .editions-grid,
    .frozen-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
