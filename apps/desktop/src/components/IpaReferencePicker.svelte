<script lang="ts">
  import SegmentedControl from './SegmentedControl.svelte';
  import { t, type UiLocale } from '../lib/i18n';
  import type { IpaReferenceEntry, PhonologyProfile } from '../lib/ipc';

  interface Props {
    locale: UiLocale;
    catalog: IpaReferenceEntry[];
    phonology: PhonologyProfile;
    activeSymbols?: readonly string[];
    mode?: 'insert' | 'inventory';
    onInsert: (symbol: string) => void;
    onToggleEntry?: (entry: IpaReferenceEntry) => void;
  }

  let {
    locale,
    catalog,
    phonology,
    activeSymbols,
    mode = 'insert',
    onInsert,
    onToggleEntry,
  }: Props = $props();

  const copy = $derived(t(locale));
  let scope = $state<'active' | 'all'>('all');
  let hovered = $state<IpaReferenceEntry | null>(null);

  const scopeOptions = $derived([
    { value: 'active', label: copy.ipaScopeActive },
    { value: 'all', label: copy.ipaScopeAll },
  ]);

  const activeSet = $derived(
    new Set(activeSymbols ?? [...phonology.consonants, ...phonology.vowels]),
  );

  function handleKeyClick(entry: IpaReferenceEntry) {
    if (mode === 'inventory' && onToggleEntry) {
      onToggleEntry(entry);
    } else {
      onInsert(entry.symbol);
    }
  }

  const visibleEntries = $derived.by(() => {
    if (scope === 'all') return catalog;
    return catalog.filter((e) => activeSet.has(e.symbol));
  });

  const groupedEntries = $derived.by(() => {
    const map = new Map<string, IpaReferenceEntry[]>();
    for (const entry of visibleEntries) {
      const groupName = locale === 'zh-CN' ? entry.groupZh : entry.groupEn;
      const list = map.get(groupName) ?? [];
      list.push(entry);
      map.set(groupName, list);
    }
    return Array.from(map.entries());
  });
</script>

<div class="ipa-drawer">
  <div class="drawer-top">
    <SegmentedControl
      options={scopeOptions}
      bind:value={scope}
      ariaLabel={copy.ipaPickerToggle}
    />
    <div class="hint-bar">
      {#if hovered}
        <strong class="ipa-text hint-sym">/{hovered.symbol}/</strong>
        <span class="hint-sp">({hovered.defaultSpelling})</span>
        <span>{locale === 'zh-CN' ? hovered.hintZh : hovered.hintEn}</span>
      {:else}
        <span class="hint-muted">{copy.ipaHintFallback}</span>
      {/if}
    </div>
  </div>

  <div class="groups-grid">
    {#each groupedEntries as [groupTitle, entries]}
      <div class="ipa-group">
        <div class="group-title">{groupTitle}</div>
        <div class="chip-grid">
          {#each entries as entry}
            <button
              type="button"
              class={[
                'ipa-key',
                activeSet.has(entry.symbol) && 'in-inventory',
                mode === 'inventory' && activeSet.has(entry.symbol) && 'inventory-selected',
              ]}
              aria-pressed={mode === 'inventory' ? activeSet.has(entry.symbol) : undefined}
              onmouseenter={() => (hovered = entry)}
              onfocus={() => (hovered = entry)}
              onclick={() => handleKeyClick(entry)}
              title={locale === 'zh-CN' ? entry.hintZh : entry.hintEn}
            >
              <span class="ipa-text sym">{entry.symbol}</span>
              <span class="sp-sub">{entry.defaultSpelling}</span>
            </button>
          {/each}
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  .ipa-drawer {
    padding: 14px 16px;
    border-radius: var(--radius-md);
    border: 1px solid var(--brand-border);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .drawer-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .hint-bar {
    flex: 1;
    min-width: 240px;
    padding: 6px 10px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    font-size: 12.5px;
    color: var(--ink-primary);
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .hint-sym {
    color: var(--brand-ink);
    font-size: 14px;
  }

  .hint-sp {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .hint-muted {
    color: var(--ink-muted);
  }

  .groups-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: 12px;
  }

  .ipa-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .group-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--ink-muted);
    letter-spacing: 0.04em;
  }

  .chip-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .ipa-key {
    min-width: 42px;
    height: 36px;
    padding: 2px 7px;
    border-radius: 6px;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: var(--control-transition);
  }

  .ipa-key.in-inventory {
    border-color: var(--brand-border);
    background: var(--surface-raised);
  }

  .ipa-key.inventory-selected {
    border-color: var(--brand-ink);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .ipa-key:hover {
    border-color: var(--brand-accent);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .sym {
    font-size: 14px;
    font-weight: 600;
    line-height: 1.1;
  }

  .sp-sub {
    font-family: var(--font-mono);
    font-size: 9.5px;
    color: var(--ink-muted);
    line-height: 1;
  }
</style>
