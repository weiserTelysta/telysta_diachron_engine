<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    main: Snippet;
    inspector: Snippet;
    inspectorWidth?: string;
  }

  let { main, inspector, inspectorWidth = '340px' }: Props = $props();
</script>

<div class="split" style={`--inspector-w: ${inspectorWidth}`}>
  <section class="pane-main">
    {@render main()}
  </section>
  <aside class="pane-inspector">
    {@render inspector()}
  </aside>
</div>

<style>
  .split {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr) var(--inspector-w);
    background: var(--surface-void);
    gap: 1px;
  }

  .pane-main {
    background: var(--surface-canvas);
    overflow: auto;
    min-width: 0;
  }

  .pane-inspector {
    background: var(--surface-panel);
    overflow: auto;
    border-left: 1px solid var(--hairline-subtle);
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  @media (max-width: 860px) {
    .split {
      grid-template-columns: 1fr;
    }

    .pane-inspector {
      border-left: none;
      border-top: 1px solid var(--hairline-subtle);
    }
  }
</style>
