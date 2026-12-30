<script lang="ts">
  interface Props {
    id: string;
    label: string;
    value: string;
    placeholder?: string;
    hint?: string;
    multiline?: boolean;
    mono?: boolean;
    ipa?: boolean;
    rows?: number;
    disabled?: boolean;
    oninput?: () => void;
  }

  let {
    id,
    label,
    value = $bindable(),
    placeholder = '',
    hint,
    multiline = false,
    mono = false,
    ipa = false,
    rows = 3,
    disabled = false,
    oninput,
  }: Props = $props();
</script>

<div class="field">
  <label class="label" for={id}>{label}</label>
  {#if multiline}
    <textarea
      {id}
      class={['control', mono && 'mono', ipa && 'ipa-text']}
      bind:value
      {placeholder}
      {rows}
      {disabled}
      {oninput}
    ></textarea>
  {:else}
    <input
      {id}
      type="text"
      class={['control', mono && 'mono', ipa && 'ipa-text']}
      bind:value
      {placeholder}
      {disabled}
      {oninput}
    />
  {/if}
  {#if hint}
    <span class="hint">{hint}</span>
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .label {
    font-size: 12px;
    font-weight: 500;
    color: var(--ink-secondary);
  }

  .control {
    width: 100%;
    background: var(--surface-elevated);
    color: var(--ink-primary);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    padding: 8px 11px;
    font-family: var(--font-ui);
    font-size: 13.5px;
    line-height: 1.55;
    resize: vertical;
    box-shadow: var(--shadow-xs);
    transition: border-color var(--dur-micro) ease, box-shadow var(--dur-micro) ease;
  }

  .control::placeholder {
    color: var(--ink-muted);
    opacity: 0.78;
  }

  .control:hover:not(:disabled) {
    border-color: var(--brand-border);
  }

  .control:focus {
    border-color: var(--brand-accent);
    box-shadow: var(--focus-ring);
  }

  .control:disabled {
    background: var(--surface-subtle);
    color: var(--ink-muted);
  }

  .control.mono {
    font-family: var(--font-mono);
    font-size: 12.5px;
  }

  .hint {
    font-size: 11.5px;
    color: var(--ink-muted);
  }
</style>
