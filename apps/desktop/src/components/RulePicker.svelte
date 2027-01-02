<script lang="ts">
  import { tick } from 'svelte';
  import { createImeGuard } from '../lib/ime';
  import { filterRules, ruleChoices, type RuleChoice } from '../lib/ruleChoices';
  import type { UiLocale } from '../lib/i18n';
  import Icons from './Icons.svelte';

  let { locale, selectedId, disabled, onpick }: {
    locale: UiLocale;
    selectedId?: string | null;
    disabled: boolean;
    onpick: (item: RuleChoice) => void;
  } = $props();

  const id = $props.id();
  const ime = createImeGuard();
  const zh = $derived(locale === 'zh-CN');
  const items = $derived(ruleChoices(locale));
  const selected = $derived(items.find((c) => c.id === selectedId));
  let input: HTMLInputElement;
  let expanded = $state(false);
  let query = $state('');
  let active = $state(0);
  const options = $derived(filterRules(items, query));

  let menuStyle = $state('');

  function sizeMenu() {
    if (!expanded || !input || typeof window === 'undefined') return;
    const rect = input.getBoundingClientRect();
    const margin = 12;
    const desiredWidth = Math.max(rect.width, 380);
    const width = Math.min(460, desiredWidth, window.innerWidth - margin * 2);
    const left = Math.max(margin, Math.min(rect.left, window.innerWidth - width - margin));
    const roomBelow = window.innerHeight - rect.bottom - margin;
    const roomAbove = rect.top - margin;
    const openAbove = roomBelow < 240 && roomAbove > roomBelow;
    const maxHeight = Math.max(140, Math.min(380, (openAbove ? roomAbove : roomBelow) - 8));

    if (openAbove) {
      const bottom = window.innerHeight - rect.top + 5;
      menuStyle = `left:${left}px;width:${width}px;bottom:${bottom}px;top:auto;max-height:${maxHeight}px;`;
    } else {
      const top = rect.bottom + 5;
      menuStyle = `left:${left}px;width:${width}px;top:${top}px;bottom:auto;max-height:${maxHeight}px;`;
    }
  }

  async function highlight(index: number) {
    active = Math.max(0, Math.min(options.length - 1, index));
    await tick();
    if (expanded) document.getElementById(`${id}-${active}`)?.scrollIntoView({ block: 'nearest' });
  }

  function open() {
    if (expanded || disabled) return;
    expanded = true;
    query = '';
    sizeMenu();
    const idx = items.findIndex((c) => c.id === selectedId);
    void highlight(idx >= 0 ? idx : 0);
  }

  function close() {
    expanded = false;
    query = '';
    ime.reset();
  }

  function choose(item: RuleChoice) {
    close();
    if (!disabled && item.id !== selectedId) onpick(item);
  }

  function handleKey(e: KeyboardEvent) {
    if (e.isComposing || e.keyCode === 229 || ime.isComposing()) return;
    if (e.key === 'Tab') {
      close();
      return;
    }
    if (e.key === 'Escape' && expanded) {
      if (!ime.shouldIgnoreEscape(e)) close();
    } else if (e.key === 'Enter') {
      if (ime.shouldIgnoreEnter(e)) return;
      if (!expanded) open();
      else if (options[active]) choose(options[active]);
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      if (!expanded) open();
      else void highlight(active + (e.key === 'ArrowDown' ? 1 : -1));
    } else if (expanded && !query && (e.key === 'Home' || e.key === 'End')) {
      void highlight(e.key === 'Home' ? 0 : options.length - 1);
    } else if (!expanded && (e.key === ' ' || (!e.metaKey && !e.ctrlKey && e.key.length === 1))) {
      open();
      if (e.key !== ' ') {
        query = e.key;
        void highlight(0);
      }
    } else {
      return;
    }
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<svelte:window onresize={sizeMenu} onscroll={sizeMenu} onblur={close} />

<div class="chooser">
  <div class={['trigger', expanded && 'expanded']}>
    <input
      bind:this={input}
      {disabled}
      role="combobox"
      autocomplete="off"
      spellcheck="false"
      aria-label={zh ? '选择音变规则' : 'Choose a sound change'}
      aria-controls={id}
      aria-expanded={expanded}
      aria-autocomplete="list"
      aria-activedescendant={expanded && options[active] ? `${id}-${active}` : undefined}
      value={expanded ? query : selected?.name ?? (zh ? '自定义规则' : 'Custom rule')}
      placeholder={zh ? '搜索术语、音标或词例…' : 'Find a term, sound, or example…'}
      onclick={open}
      onfocus={(e) => e.currentTarget.select()}
      onblur={close}
      onkeydown={handleKey}
      oncompositionstart={() => {
        open();
        ime.onCompositionStart();
      }}
      oncompositionend={ime.onCompositionEnd}
      oninput={(e) => {
        open();
        query = e.currentTarget.value;
        void highlight(0);
      }}
    />
  </div>

  {#if !expanded && selected}
    <div class="selected-formula ipa-text">{selected.example}</div>
  {/if}

  <div
    role="listbox"
    {id}
    aria-label={zh ? '音变规则' : 'Sound changes'}
    class="menu"
    hidden={!expanded}
    style={menuStyle}
  >
    {#each options as item, index (item.id)}
      {#if options[index - 1]?.group !== item.group}
        <div class="category" role="presentation">{item.group}</div>
      {/if}
      <button
        type="button"
        role="option"
        id={`${id}-${index}`}
        tabindex="-1"
        aria-selected={item.id === selectedId}
        class={{ current: index === active }}
        onmousedown={(e) => e.preventDefault()}
        onclick={() => choose(item)}
      >
        <span class="opt-main">
          <span class="opt-name">{item.name}</span>
          <span class="opt-example ipa-text">{item.example}</span>
        </span>
        <span class="opt-check" aria-hidden="true">
          {#if item.id === selectedId}
            <Icons name="check" size={15} />
          {/if}
        </span>
      </button>
    {:else}
      <p role="status">{zh ? '没有匹配的规则，试试词例或音标。' : 'No match. Try a word or sound.'}</p>
    {/each}
  </div>
</div>

<style>
  .chooser {
    position: relative;
    min-width: 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .trigger {
    display: flex;
    align-items: center;
    position: relative;
    width: 100%;
  }

  input {
    width: 100%;
    height: var(--h-control-md);
    min-width: 0;
    padding: 0 34px 0 12px;
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font: 550 13.5px var(--font-ui);
    border-radius: var(--radius-md);
    border: 1px solid var(--hairline-strong);
    text-overflow: ellipsis;
    cursor: pointer;
    caret-color: transparent;
  }

  input:hover {
    border-color: var(--brand-border);
  }

  input:disabled {
    color: var(--ink-muted);
    cursor: not-allowed;
  }

  .expanded input {
    caret-color: auto;
    cursor: text;
    border-color: var(--brand-ink);
  }

  .trigger::after {
    content: '';
    position: absolute;
    right: 13px;
    top: 13px;
    width: 6px;
    height: 6px;
    border: solid var(--ink-secondary);
    border-width: 0 1.5px 1.5px 0;
    pointer-events: none;
    transform: rotate(45deg);
  }

  .expanded::after {
    top: 16px;
    transform: rotate(225deg);
  }

  .selected-formula {
    font-size: 13.5px;
    line-height: 1.3;
    color: var(--brand-ink);
    padding-left: 2px;
    overflow-wrap: anywhere;
  }

  .menu {
    position: fixed;
    z-index: 60;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-md);
    padding: 6px;
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .category {
    padding: 8px 10px 4px;
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--ink-muted);
  }

  .category:not(:first-child) {
    margin-top: 4px;
    border-top: 1px solid var(--hairline-subtle);
    padding-top: 9px;
  }

  p {
    padding: 10px;
    margin: 0;
    font-size: 12.5px;
    color: var(--ink-muted);
  }

  button[role='option'] {
    width: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 18px;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    text-align: start;
    cursor: pointer;
    border: 0;
    color: var(--ink-primary);
    background: transparent;
    border-radius: var(--radius-sm);
  }

  .opt-main {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .opt-name {
    font: 500 13.5px/1.35 var(--font-ui);
    color: var(--ink-primary);
    white-space: normal;
    word-break: keep-all;
  }

  .opt-example {
    font-size: 13.5px;
    line-height: 1.3;
    color: var(--brand-ink);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .opt-check {
    display: inline-grid;
    place-items: center;
    color: var(--brand-ink);
  }

  button[role='option'][aria-selected='true'] .opt-name {
    color: var(--brand-ink);
    font-weight: 600;
  }

  button[role='option']:hover,
  button[role='option'].current {
    background: var(--brand-tint);
  }
</style>
