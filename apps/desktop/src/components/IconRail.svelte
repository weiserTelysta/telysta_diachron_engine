<script lang="ts">
  export interface RailItem {
    id: string;
    label: string;
    glyph: string;
  }

  interface Props {
    items: RailItem[];
    activeId: string;
    onSelect: (id: string) => void;
  }

  let { items, activeId, onSelect }: Props = $props();
</script>

<nav class="rail" aria-label="Workspace modes">
  {#each items as item}
    <button
      type="button"
      class={['rail-btn', activeId === item.id && 'active']}
      aria-pressed={activeId === item.id}
      title={item.label}
      onclick={() => onSelect(item.id)}
    >
      <span class="glyph" aria-hidden="true">{item.glyph}</span>
      <span class="sr-only">{item.label}</span>
    </button>
  {/each}
</nav>

<style>
  .rail {
    width: var(--rail-width);
    flex-shrink: 0;
    background: var(--surface-panel);
    border-left: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 8px 0;
    gap: 6px;
  }

  .rail-btn {
    width: 30px;
    height: 30px;
    border-radius: var(--radius-sm);
    border: 1px solid transparent;
    background: transparent;
    color: var(--ink-muted);
    cursor: pointer;
    display: grid;
    place-items: center;
    font-size: 13px;
    font-family: var(--font-mono);
  }

  .rail-btn:hover {
    background: var(--surface-elevated);
    color: var(--ink-primary);
  }

  .rail-btn.active {
    background: var(--brand-fill);
    border-color: var(--brand-accent);
    color: var(--brand-fill-ink);
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
  }
</style>
