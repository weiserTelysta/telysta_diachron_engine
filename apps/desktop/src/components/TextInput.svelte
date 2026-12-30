<script lang="ts">
  interface Props {
    id: string;
    label: string;
    value: string;
    placeholder?: string;
    multiline?: boolean;
    mono?: boolean;
    ipa?: boolean;
    rows?: number;
    disabled?: boolean;
  }

  let {
    id,
    label,
    value = $bindable(),
    placeholder = '',
    multiline = false,
    mono = false,
    ipa = false,
    rows = 3,
    disabled = false,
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
    ></textarea>
  {:else}
    <input
      {id}
      type="text"
      class={['control', mono && 'mono', ipa && 'ipa-text']}
      bind:value
      {placeholder}
      {disabled}
    />
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .label {
    font-size: 11.5px;
    color: var(--ink-muted);
    letter-spacing: 0.02em;
  }

  .control {
    width: 100%;
    background: var(--surface-void);
    color: var(--ink-primary);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-sm);
    padding: 6px 9px;
    font-family: var(--font-ui);
    font-size: 13px;
    line-height: 1.5;
    resize: vertical;
  }

  .control:focus {
    border-color: var(--brand-accent);
  }

  .control.mono {
    font-family: var(--font-mono);
    font-size: 12px;
  }
</style>
