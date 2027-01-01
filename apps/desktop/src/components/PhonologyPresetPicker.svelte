<script lang="ts">
  import { tick } from 'svelte';
  import Icons from './Icons.svelte';
  import type { PhonologyStylePreset } from '../lib/ipc';
  import { t, type UiLocale } from '../lib/i18n';

  interface Props {
    presets: PhonologyStylePreset[];
    locale: UiLocale;
    label: string;
    value: string;
  }

  let { presets, locale, label, value = $bindable() }: Props = $props();
  const id = $props.id();
  let root: HTMLDivElement;
  let trigger: HTMLButtonElement;
  let expanded = $state(false);
  let active = $state(0);
  const choices = $derived(presets.map((p) => {
    const name = locale === 'zh-CN' ? p.nameZh : p.nameEn;
    const parts = name.match(/^(.+?)\s*[（(](.+)[)）]$/);
    return {
      id: p.id, name, title: parts?.[1] ?? name, detail: parts?.[2],
      counts: `${p.consonants.length}C · ${p.vowels.length}V`,
    };
  }));
  const selected = $derived(choices.find((p) => p.id === value));

  function show(index = choices.findIndex((p) => p.id === value)) {
    if (!choices.length) return;
    trigger.focus({ preventScroll: true });
    expanded = true;
    active = Math.min(choices.length - 1, Math.max(index, 0));
    void tick().then(() => {
      if (expanded) document.getElementById(`${id}-item-${active}`)?.scrollIntoView({ block: 'nearest' });
    });
  }

  function select(index: number) {
    if (choices[index]) value = choices[index].id;
    expanded = false;
    trigger.focus({ preventScroll: true });
  }

  function dismiss(event: Event) {
    if (expanded && !root.contains(event.target as Node)) expanded = false;
  }

  function keys(event: KeyboardEvent) {
    if (event.isComposing || event.metaKey || event.ctrlKey) return;
    switch (event.key) {
      case 'Escape':
        if (!expanded) return;
        expanded = false;
        break;
      case 'Tab':
        if (expanded) select(active);
        return;
      case 'Enter':
      case ' ':
        if (expanded) select(active);
        else show();
        break;
      case 'ArrowDown':
      case 'ArrowUp':
        if (expanded) show(active + (event.key === 'ArrowDown' ? 1 : -1));
        else show();
        break;
      case 'Home': show(0); break;
      case 'End': show(choices.length - 1); break;
      default: {
        if (event.key.length !== 1) return;
        const match = choices.findIndex((p) => p.title.toLowerCase().startsWith(event.key.toLowerCase()));
        if (match < 0) return;
        show(match);
      }
    }
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<svelte:window onpointerdown={dismiss} onfocusin={dismiss} onblur={() => (expanded = false)} />

<div class="preset-picker" bind:this={root}>
  <button
    type="button"
    role="combobox"
    bind:this={trigger}
    aria-label={label}
    aria-controls={id}
    aria-expanded={expanded}
    aria-haspopup="listbox"
    aria-activedescendant={expanded ? `${id}-item-${active}` : undefined}
    title={selected?.name}
    disabled={!choices.length}
    class="preset-trigger"
    onclick={() => { if (expanded) expanded = false; else show(); }}
    onkeydown={keys}
  >
    <span class="preset-title">{selected?.title ?? (choices.length ? label : t(locale).phonPresetEmpty)}</span>
    <span class="counts">{selected?.counts}</span>
    <span class="chevron" aria-hidden="true"></span>
  </button>

  <div class="preset-menu" {id} role="listbox" aria-label={label} hidden={!expanded}>
    {#each choices as choice, i (choice.id)}
      <button
        type="button"
        id={`${id}-item-${i}`}
        role="option"
        aria-selected={choice.id === value}
        tabindex="-1"
        class={['preset-option', i === active && 'highlighted']}
        onmousedown={(event) => event.preventDefault()}
        onclick={() => select(i)}
      >
        <span class="marker">{#if choice.id === value}<Icons name="check" size={16} />{/if}</span>
        <span class="preset-title">{choice.title}</span>
        <span class="counts">{choice.counts}</span>
        {#if choice.detail}<span class="detail">{choice.detail}</span>{/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .preset-picker {
    position: relative;
    min-width: 0;
    flex: 1;
  }

  .preset-trigger, .preset-option {
    display: grid;
    align-items: center;
    width: 100%;
    gap: 3px 7px;
    text-align: left;
    font: 500 13px/1.4 var(--font-ui);
    color: var(--ink-primary);
    background: var(--surface-elevated);
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .preset-trigger {
    height: var(--h-control-md);
    grid-template-columns: minmax(0, 1fr) auto 12px;
    padding: 0 12px;
    border-color: var(--hairline-strong);
    box-shadow: var(--shadow-xs);
    transition: border-color var(--dur-micro) ease;
  }

  .preset-trigger:hover, .preset-trigger[aria-expanded="true"] {
    border-color: var(--brand-ink);
  }

  .preset-trigger:focus-visible {
    outline-offset: -1px;
    box-shadow: none;
  }

  .preset-trigger:disabled {
    cursor: not-allowed;
    background: var(--surface-subtle);
    color: var(--ink-secondary);
  }

  .preset-trigger .preset-title {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .counts {
    font: 400 11.5px/1.4 var(--font-mono);
    color: var(--ink-muted);
    white-space: nowrap;
  }

  .chevron {
    width: 7px;
    height: 7px;
    border-right: 1.5px solid var(--ink-secondary);
    border-bottom: 1.5px solid var(--ink-secondary);
    transform: translate(2px, -2px) rotate(45deg);
  }

  [aria-expanded="true"] .chevron {
    transform: translate(2px, 2px) rotate(225deg);
  }

  .preset-menu {
    position: absolute;
    z-index: 6;
    inset: calc(100% + 5px) 0 auto;
    border-radius: var(--radius-md);
    padding: 4px;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-elevated);
    box-shadow: var(--shadow-md);
    max-height: 45vh;
    overflow-y: auto;
  }

  .preset-option {
    grid-template-columns: 16px minmax(0, 1fr) auto;
    padding: 9px 10px;
    column-gap: 6px;
    overflow-wrap: anywhere;
  }

  .preset-option[aria-selected="true"] {
    color: var(--brand-ink);
  }

  .preset-option.highlighted {
    background: var(--brand-tint);
    border-color: var(--brand-border);
  }

  .preset-option:hover:not(.highlighted) {
    background: var(--surface-subtle);
  }

  .marker {
    display: flex;
    grid-row: 1 / span 2;
  }

  .detail {
    grid-column: 2 / -1;
    color: var(--ink-muted);
    font-size: 12px;
    font-weight: 400;
  }
</style>
