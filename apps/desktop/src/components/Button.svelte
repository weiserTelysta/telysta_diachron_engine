<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    size?: 'sm' | 'md';
    disabled?: boolean;
    type?: 'button' | 'submit' | 'reset';
    title?: string;
    onclick?: (event: MouseEvent) => void;
    children: Snippet;
  }

  let {
    variant = 'secondary',
    size = 'md',
    disabled = false,
    type = 'button',
    title,
    onclick,
    children,
  }: Props = $props();
</script>

<button class={`btn btn-${variant} btn-${size}`} {type} {disabled} {title} {onclick}>
  {@render children()}
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-subtle);
    font-family: var(--font-ui);
    font-weight: 500;
    cursor: pointer;
    transition: background-color 120ms ease, border-color 120ms ease;
    white-space: nowrap;
  }

  .btn:disabled {
    opacity: 0.48;
    cursor: not-allowed;
  }

  .btn-sm {
    height: 26px;
    padding: 0 9px;
    font-size: 12px;
  }

  .btn-md {
    height: 30px;
    padding: 0 12px;
    font-size: 12.5px;
  }

  .btn-primary {
    background: var(--brand-fill);
    border-color: var(--brand-accent);
    color: var(--brand-fill-ink);
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--brand-accent);
  }

  .btn-secondary {
    background: var(--surface-elevated);
    color: var(--ink-primary);
  }

  .btn-secondary:hover:not(:disabled) {
    border-color: var(--brand-ink);
  }

  .btn-ghost {
    background: transparent;
    border-color: transparent;
    color: var(--ink-muted);
  }

  .btn-ghost:hover:not(:disabled) {
    background: var(--surface-elevated);
    color: var(--ink-primary);
  }

  .btn-danger {
    background: transparent;
    border-color: var(--status-danger);
    color: var(--status-danger);
  }

  .btn-danger:hover:not(:disabled) {
    background: var(--surface-elevated);
  }
</style>
