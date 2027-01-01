<script lang="ts">
  export interface SegmentOption {
    value: string;
    label: string;
  }

  interface Props {
    options: SegmentOption[];
    value: string;
    ariaLabel: string;
    disabled?: boolean;
    onchange?: (value: string) => void;
  }

  let { options, value = $bindable(), ariaLabel, disabled = false, onchange }: Props = $props();

  function select(next: string) {
    if (disabled) return;
    value = next;
    onchange?.(next);
  }

  function move(event: KeyboardEvent, index: number) {
    if (disabled || !options.length) return;
    const forward = event.key === 'ArrowRight' || event.key === 'ArrowDown';
    if (!forward && event.key !== 'ArrowLeft' && event.key !== 'ArrowUp') return;
    event.preventDefault();
    const target = (index + (forward ? 1 : -1) + options.length) % options.length;
    const group = (event.currentTarget as HTMLButtonElement).parentElement;
    select(options[target].value);
    group?.querySelectorAll('button')[target]?.focus();
  }
</script>

<div class="segmented" role="radiogroup" aria-label={ariaLabel}>
  {#each options as opt, index}
    <button
      type="button"
      role="radio"
      aria-checked={value === opt.value}
      class={['seg-item', value === opt.value && 'active']}
      {disabled}
      tabindex={value === opt.value || (index === 0 && !options.some((o) => o.value === value)) ? 0 : -1}
      onkeydown={(event) => move(event, index)}
      onclick={() => select(opt.value)}
    >
      {opt.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    display: inline-flex;
    align-items: center;
    height: var(--h-control-md);
    padding: 3px;
    gap: 2px;
    background: var(--surface-mat);
    border: 1px solid var(--hairline-subtle);
    border-radius: 8px;
    max-width: 100%;
    overflow-x: auto;
  }

  .seg-item {
    height: 100%;
    display: inline-flex;
    align-items: center;
    border: 1px solid transparent;
    background: transparent;
    color: var(--ink-secondary);
    font-family: var(--font-ui);
    font-size: 12.5px;
    font-weight: 500;
    padding: 0 12px;
    border-radius: 6px;
    cursor: pointer;
    white-space: nowrap;
    transition:
      background-color var(--dur-micro) ease,
      color var(--dur-micro) ease,
      box-shadow var(--dur-micro) ease;
  }

  .seg-item:hover:not(.active) {
    color: var(--brand-ink);
    background: var(--brand-tint);
  }

  .seg-item.active {
    background: var(--surface-elevated);
    color: var(--brand-ink);
    border-color: var(--brand-border);
    box-shadow: var(--shadow-xs);
  }
</style>
