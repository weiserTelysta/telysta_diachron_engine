<script lang="ts">
  /**
   * StatusBadge always pairs text + distinct geometric shape + semantic color
   * so status never relies on color alone (DESIGN_SYSTEM.md).
   */
  interface Props {
    tone: 'ok' | 'warn' | 'danger' | 'brand' | 'compare' | 'muted';
    label: string;
  }

  let { tone, label }: Props = $props();

  const SHAPE: Record<Props['tone'], string> = {
    ok: '●',
    warn: '▲',
    danger: '■',
    brand: '◆',
    compare: '◇',
    muted: '○',
  };
</script>

<span class={`badge tone-${tone}`} role="status">
  <span class="shape" aria-hidden="true">{SHAPE[tone]}</span>
  <span>{label}</span>
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 8px;
    border-radius: var(--radius-sm);
    font-size: 11px;
    font-weight: 500;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    white-space: nowrap;
  }

  .shape {
    font-size: 9px;
    line-height: 1;
  }

  .tone-ok {
    border-color: var(--status-ok);
    color: var(--status-ok);
  }

  .tone-warn {
    border-color: var(--status-warn);
    color: var(--status-warn);
  }

  .tone-danger {
    border-color: var(--status-danger);
    color: var(--status-danger);
  }

  .tone-brand {
    background: var(--brand-fill);
    border-color: var(--brand-accent);
    color: var(--brand-fill-ink);
  }

  .tone-compare {
    border-color: var(--track-compare);
    color: var(--track-compare);
  }

  .tone-muted {
    color: var(--ink-muted);
  }
</style>
