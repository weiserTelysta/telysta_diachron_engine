<script lang="ts">
  import Button from './Button.svelte';
  import { t, type UiLocale } from '../lib/i18n';
  import { generateId, ipc, type Lexeme } from '../lib/ipc';
  import {
    buildUpdateLexemeCommitRequest,
    LEXEME_POS_OPTIONS,
  } from '../lib/authoringControls';

  interface Props {
    locale: UiLocale;
    lexeme: Lexeme;
    currentRevision: string;
    onCommitted: (noticeText: string) => Promise<void> | void;
    onError: (err: unknown) => void;
    onCancel: () => void;
  }

  let { locale, lexeme, currentRevision, onCommitted, onError, onCancel }: Props = $props();
  const copy = $derived(t(locale));

  let spelling = $state('');
  let ipa = $state('');
  let pos = $state('noun');
  let privateNote = $state('');
  let saving = $state(false);

  $effect(() => {
    spelling = lexeme.citationSpelling;
    ipa = lexeme.underlyingIpa ?? '';
    pos = lexeme.pos ?? 'noun';
    privateNote = lexeme.privateNote ?? '';
  });

  async function saveLexeme() {
    const req = buildUpdateLexemeCommitRequest({
      operationId: generateId('op'),
      expectedRevision: currentRevision,
      existing: lexeme,
      edits: {
        citationSpelling: spelling,
        underlyingIpa: ipa,
        pos,
        privateNote,
      },
    });
    if (!req) return;
    saving = true;
    try {
      await ipc.commitOperation(req);
      await onCommitted(copy.lexEditSavedNotice);
      onCancel();
    } catch (err) {
      onError(err);
    } finally {
      saving = false;
    }
  }
</script>

<div class="lex-edit-panel">
  <div class="lex-edit-title">{copy.lexEditTitle}</div>

  <label class="edit-field">
    <span>{copy.spellingLabel}</span>
    <input
      type="text"
      class="edit-input"
      bind:value={spelling}
      disabled={saving}
      placeholder={copy.spellingPlaceholder}
    />
  </label>

  <label class="edit-field">
    <span>{copy.ipaLabel}</span>
    <input
      type="text"
      class="edit-input ipa-text"
      bind:value={ipa}
      disabled={saving}
      placeholder={copy.ipaPlaceholder}
    />
  </label>

  <label class="edit-field">
    <span>{copy.posLabel}</span>
    <select class="edit-select" bind:value={pos} disabled={saving}>
      {#each LEXEME_POS_OPTIONS as opt}
        <option value={opt}>{copy.posLabels[opt] ?? opt}</option>
      {/each}
    </select>
  </label>

  <label class="edit-field">
    <span>{copy.privateNoteLabel}</span>
    <input
      type="text"
      class="edit-input"
      bind:value={privateNote}
      disabled={saving}
      placeholder={copy.privateNotePlaceholder}
    />
  </label>

  <div class="edit-actions">
    <Button variant="ghost" size="sm" disabled={saving} onclick={onCancel}>
      {copy.blockCancelBtn}
    </Button>
    <Button
      variant="primary"
      size="sm"
      disabled={saving || !spelling.trim()}
      onclick={() => void saveLexeme()}
    >
      {copy.lexEditSaveBtn}
    </Button>
  </div>
</div>

<style>
  .lex-edit-panel {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--brand-border);
  }

  .lex-edit-title {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--brand-ink);
  }

  .edit-field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 11.5px;
    color: var(--ink-secondary);
  }

  .edit-input,
  .edit-select {
    height: var(--h-control-sm, 32px);
    padding: 0 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 12.5px;
  }

  .edit-actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
    margin-top: 2px;
  }
</style>
