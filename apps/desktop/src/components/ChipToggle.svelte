<script lang="ts">
  import Icons from './Icons.svelte';

  interface Props {
    label: string;
    checked: boolean;
    ipa?: boolean;
    removable?: boolean;
    removeLabel?: string;
    onclick: () => void;
  }

  let { label, checked, ipa = false, removable = false, removeLabel, onclick }: Props = $props();
</script>

{#if removable}
  <button
    type="button"
    class={['chip', 'removable', ipa && 'ipa-text']}
    aria-label={removeLabel ?? label}
    title={removeLabel ?? label}
    {onclick}
  >
    <span class="chip-sym">{label}</span>
    <span class="remove-badge" aria-hidden="true">×</span>
  </button>
{:else}
  <button
    type="button"
    role="checkbox"
    aria-checked={checked}
    class={['chip', checked && 'checked', ipa && 'ipa-text']}
    {onclick}
  >
    <span class="check-dot" aria-hidden="true">
      {#if checked}
        <Icons name="check" size={11} />
      {/if}
    </span>
    <span>{label}</span>
  </button>
{/if}

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 29px;
    padding: 0 11px 0 8px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-secondary);
    font-family: var(--font-ui);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    transition:
      background-color var(--dur-micro) ease,
      border-color var(--dur-micro) ease,
      color var(--dur-micro) ease,
      transform var(--dur-micro) var(--ease-editorial);
  }

  @media (prefers-reduced-motion: no-preference) {
    .chip:active {
      transform: scale(0.97);
    }
  }

  .chip:hover {
    border-color: var(--brand-border);
    color: var(--brand-ink);
  }

  .chip.checked {
    background: var(--brand-wash);
    border-color: var(--brand-ink);
    color: var(--brand-ink);
  }

  .check-dot {
    width: 15px;
    height: 15px;
    border-radius: 50%;
    border: 1px solid var(--hairline-strong);
    background: var(--surface-canvas);
    display: grid;
    place-items: center;
  }

  .chip.checked .check-dot {
    border-color: var(--brand-ink);
    background: var(--brand-fill);
    color: var(--brand-fill-ink);
  }

  .chip.removable {
    padding: 0 4px 0 8px;
    min-width: 40px;
    height: 32px;
    gap: 4px;
    border-radius: var(--radius-sm);
    border-color: transparent;
    background: var(--surface-subtle);
    color: var(--ink-primary);
  }

  .chip.removable .chip-sym {
    font-size: 17px;
    line-height: 1;
  }

  .remove-badge {
    font: 13px var(--font-ui);
    color: var(--ink-muted);
  }

  .chip.removable:hover,
  .chip.removable:focus-visible {
    border-color: var(--status-danger);
    background: var(--status-danger-bg);
    color: var(--status-danger);
  }

  .chip.removable:hover .remove-badge,
  .chip.removable:focus-visible .remove-badge {
    color: var(--status-danger);
  }
</style>
