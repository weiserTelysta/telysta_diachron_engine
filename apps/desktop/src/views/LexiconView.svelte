<script lang="ts">
  import Button from '../components/Button.svelte';
  import Icons from '../components/Icons.svelte';
  import StatusBadge from '../components/StatusBadge.svelte';
  import TextInput from '../components/TextInput.svelte';
  import { t, type UiLocale } from '../lib/i18n';
  import type { Lexeme, ProjectSnapshot } from '../lib/ipc';

  interface Props {
    locale: UiLocale;
    snapshot: ProjectSnapshot;
    selectedLexemeId: string | null;
    onSelectLexeme: (lex: Lexeme) => void;
    onCommitLexeme: (spelling: string, ipa: string, zh: string, en: string) => void;
  }

  let { locale, snapshot, selectedLexemeId, onSelectLexeme, onCommitLexeme }: Props = $props();

  const copy = $derived(t(locale));

  let lexiconQuery = $state('');
  let lexSpelling = $state('');
  let lexIpa = $state('');
  let glossZh = $state('');
  let glossEn = $state('');

  const filteredLexemes = $derived.by(() => {
    const q = lexiconQuery.trim().toLowerCase();
    if (!q) return snapshot.lexemes;
    return snapshot.lexemes.filter((lex) => {
      const sense = snapshot.senses.find((s) => s.lexemeId === lex.id);
      return (
        lex.citationSpelling.toLowerCase().includes(q) ||
        (lex.underlyingIpa ?? '').toLowerCase().includes(q) ||
        (sense?.glosses['zh-CN'] ?? '').toLowerCase().includes(q) ||
        (sense?.glosses.en ?? '').toLowerCase().includes(q)
      );
    });
  });

  function findPrimarySense(lexemeId: string) {
    return snapshot.senses.find((s) => s.lexemeId === lexemeId);
  }

  function submitLexeme() {
    if (!lexSpelling.trim()) return;
    onCommitLexeme(lexSpelling, lexIpa, glossZh, glossEn);
    lexSpelling = '';
    lexIpa = '';
    glossZh = '';
    glossEn = '';
  }
</script>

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
    <Button variant="primary" disabled={!lexSpelling.trim()} onclick={submitLexeme}>
      <Icons name="plus" size={14} />
      <span>{copy.commitLexemeBtn}</span>
    </Button>
  </div>
</section>

<section class="lex-table-card">
  <div class="search-wrap">
    <TextInput
      id="lex-search"
      label={copy.lexiconSearchLabel}
      bind:value={lexiconQuery}
      placeholder={copy.lexiconSearchPlaceholder}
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
            <th>{copy.colPos}</th>
          </tr>
        </thead>
        <tbody>
          {#each filteredLexemes as lex}
            <tr
              class={[selectedLexemeId === lex.id && 'row-selected']}
              onclick={() => onSelectLexeme(lex)}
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

  .panel-actions {
    display: flex;
    justify-content: flex-end;
    padding-top: 4px;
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

  .empty-card {
    padding: 28px;
    text-align: center;
    background: var(--surface-canvas);
    border: 1px dashed var(--hairline-strong);
    border-radius: var(--radius-md);
    color: var(--ink-muted);
    font-size: 13.5px;
  }

  @container canvas (max-width: 820px) {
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
