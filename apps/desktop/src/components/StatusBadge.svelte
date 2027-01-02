<script lang="ts">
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

<span class={['badge', `tone-${tone}`]} role="status">
  <span class="shape" aria-hidden="true">{SHAPE[tone]}</span>
  <span>{label}</span>
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    max-width: 100%;
    padding: 2px 5px;
    border-radius: 3px;
    font-size: 11.5px;
    font-weight: 500;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-elevated);
    color: var(--ink-secondary);
    overflow-wrap: anywhere;
  }

  .shape {
    font-size: 8.5px;
    line-height: 1;
  }

  .tone-ok {
    background: var(--status-ok-bg);
    border-color: color-mix(in srgb, var(--status-ok) 30%, transparent);
    color: var(--status-ok);
  }

  .tone-warn {
    background: var(--status-warn-bg);
    border-color: color-mix(in srgb, var(--status-warn) 34%, transparent);
    color: var(--status-warn);
  }

  .tone-danger {
    background: var(--status-danger-bg);
    border-color: color-mix(in srgb, var(--status-danger) 34%, transparent);
    color: var(--status-danger);
  }

  .tone-brand {
    background: var(--brand-wash);
    border-color: var(--brand-border);
    color: var(--brand-ink);
  }

  .tone-compare {
    background: var(--track-compare-bg);
    border-color: color-mix(in srgb, var(--track-compare) 30%, transparent);
    color: var(--track-compare);
  }

  .tone-muted {
    background: var(--surface-subtle);
    color: var(--ink-muted);
  }
</style>
