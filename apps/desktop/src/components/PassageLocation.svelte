<script lang="ts">
  import { t, type UiLocale } from '../lib/i18n';
  import type { SurfaceSpanMatch } from '../lib/inlineSpans';
  import Button from './Button.svelte';

  interface Props {
    locale: UiLocale;
    matches: SurfaceSpanMatch[];
    start: number | null;
    disabled: boolean;
  }

  let { locale, matches, start = $bindable(), disabled }: Props = $props();
  const copy = $derived(t(locale));
  const name = $props.id();
  let limit = $state(12);
</script>

<fieldset class="passage-location" {disabled}>
  <legend>{copy.bindChooseLocation}</legend>
  {#if matches.length}
    <div class="locations">
      {#each matches.slice(0, limit) as match (match.start)}
        <label class={['location', start === match.start && 'chosen']}>
          <input type="radio" {name} value={match.start} bind:group={start} />
          <span class="ordinal">#{match.index + 1}</span>
          <bdi class="excerpt">{match.excerpt}</bdi>
        </label>
      {/each}
      {#if matches.length > limit}
        <Button variant="ghost" size="sm" onclick={() => (limit += 12)}>{copy.bindMore}</Button>
      {/if}
    </div>
  {:else}
    <p role="status">{copy.bindNoLocation}</p>
  {/if}
</fieldset>

<style>
  .passage-location {
    margin: 2px 0;
    padding: 0;
    border: 0;
    min-width: 0;
    color: var(--ink-secondary);
    font-size: 12px;
  }
  legend { padding: 0 0 6px; font-weight: 600; }
  .locations {
    max-height: 210px;
    overflow-y: auto;
    overscroll-behavior: contain;
    display: grid;
    gap: 5px;
  }
  .location {
    display: grid;
    grid-template-columns: auto auto minmax(0, 1fr);
    gap: 7px;
    align-items: center;
    min-height: var(--h-control-md);
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-elevated);
    border-radius: var(--radius-sm);
    padding: 7px 8px;
    cursor: pointer;
  }
  .location:hover, .location:focus-within { border-color: var(--brand-ink); }
  .chosen { background: var(--brand-tint); color: var(--brand-ink); border-color: var(--brand-border); }
  .ordinal { color: var(--ink-muted); font-variant-numeric: tabular-nums; }
  input { accent-color: var(--brand-fill); margin: 0; }
  .excerpt { white-space: pre-wrap; overflow-wrap: anywhere; font-family: var(--font-ipa); }
  p { background: var(--surface-subtle); border-radius: var(--radius-sm); padding: 9px; margin: 0; }
</style>
