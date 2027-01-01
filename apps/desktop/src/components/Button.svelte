<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    variant?: 'primary' | 'tinted' | 'secondary' | 'ghost' | 'danger';
    size?: 'sm' | 'md' | 'lg';
    disabled?: boolean;
    type?: 'button' | 'submit' | 'reset';
    title?: string;
    fullWidth?: boolean;
    onclick?: (event: MouseEvent) => void;
    children: Snippet;
  }

  let {
    variant = 'secondary',
    size = 'md',
    disabled = false,
    type = 'button',
    title,
    fullWidth = false,
    onclick,
    children,
  }: Props = $props();
</script>

<button
  class={['btn', `btn-${variant}`, `btn-${size}`, fullWidth && 'btn-full']}
  {type}
  {disabled}
  {title}
  {onclick}
>
  {@render children()}
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: var(--radius-sm);
    border: 1px solid transparent;
    font-family: var(--font-ui);
    font-weight: 500;
    letter-spacing: 0.01em;
    cursor: pointer;
    white-space: nowrap;
    transition:
      background-color var(--dur-micro) ease,
      border-color var(--dur-micro) ease,
      color var(--dur-micro) ease,
      box-shadow var(--dur-micro) ease,
      transform var(--dur-micro) var(--ease-editorial);
  }

  @media (prefers-reduced-motion: no-preference) {
    .btn:active:not(:disabled) {
      transform: scale(0.98);
    }
  }

  .btn:disabled {
    opacity: 0.44;
    cursor: not-allowed;
    box-shadow: none;
  }

  .btn-full {
    width: 100%;
  }

  .btn-sm {
    height: var(--h-control-sm);
    padding: 0 11px;
    font-size: 12.5px;
  }

  .btn-md {
    height: var(--h-control-md);
    padding: 0 14px;
    font-size: 13px;
  }

  .btn-lg {
    height: var(--h-control-lg);
    padding: 0 18px;
    font-size: 13.5px;
    border-radius: 8px;
  }

  .btn-primary {
    background: var(--brand-fill);
    border-color: var(--brand-fill);
    color: var(--brand-fill-ink);
    box-shadow: var(--shadow-xs);
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--brand-fill-hover);
    border-color: var(--brand-fill-hover);
    box-shadow: var(--shadow-sm);
  }

  .btn-tinted {
    background: var(--brand-tint);
    border-color: var(--brand-border);
    color: var(--brand-ink);
  }

  .btn-tinted:hover:not(:disabled) {
    background: var(--brand-tint-strong);
    border-color: var(--brand-ink);
  }

  .btn-secondary {
    background: var(--surface-elevated);
    border-color: var(--hairline-strong);
    color: var(--ink-primary);
    box-shadow: var(--shadow-xs);
  }

  .btn-secondary:hover:not(:disabled) {
    background: var(--surface-subtle);
    border-color: var(--brand-border);
    color: var(--brand-ink);
  }

  .btn-ghost {
    background: transparent;
    border-color: transparent;
    color: var(--ink-secondary);
  }

  .btn-ghost:hover:not(:disabled) {
    background: var(--brand-tint);
    color: var(--brand-ink);
  }

  .btn-danger {
    background: var(--status-danger-bg);
    border-color: color-mix(in srgb, var(--status-danger) 35%, transparent);
    color: var(--status-danger);
  }

  .btn-danger:hover:not(:disabled) {
    background: color-mix(in srgb, var(--status-danger) 16%, var(--surface-elevated));
    border-color: var(--status-danger);
  }
</style>
