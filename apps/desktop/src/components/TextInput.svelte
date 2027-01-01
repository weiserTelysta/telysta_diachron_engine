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
    onfocus?: (event: FocusEvent) => void;
    onselect?: (event: Event) => void;
    onkeyup?: (event: KeyboardEvent) => void;
    onclick?: (event: MouseEvent) => void;
    onkeydown?: (event: KeyboardEvent) => void;
    oncompositionstart?: () => void;
    oncompositionend?: () => void;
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
    onfocus,
    onselect,
    onkeyup,
    onclick,
    onkeydown,
    oncompositionstart,
    oncompositionend,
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
      {onfocus}
      {onselect}
      {onkeyup}
      {onclick}
      {onkeydown}
      {oncompositionstart}
      {oncompositionend}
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
      {onfocus}
      {onselect}
      {onkeyup}
      {onclick}
      {onkeydown}
      {oncompositionstart}
      {oncompositionend}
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
    line-height: 18px;
    min-height: 18px;
    color: var(--ink-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .control {
    width: 100%;
    background: var(--surface-elevated);
    color: var(--ink-primary);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    padding: 0 11px;
    font-family: var(--font-ui);
    font-size: 13px;
    line-height: 1.5;
    box-shadow: var(--shadow-xs);
    transition: border-color var(--dur-micro) ease, box-shadow var(--dur-micro) ease;
  }

  input.control {
    height: var(--h-control-md);
  }

  textarea.control {
    padding: 8px 11px;
    resize: vertical;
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
    outline-offset: -1px;
    box-shadow: none;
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
