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
  const selected = $derived(items.find(c => c.id === selectedId));
  let input: HTMLInputElement;
  let expanded = $state(false);
  let query = $state('');
  let active = $state(0);
  const options = $derived(filterRules(items, query));
  let height = $state(300);
  let above = $state(false);

  function sizeMenu() {
    if (!expanded) return;
    const rect = input.getBoundingClientRect();
    const room = window.innerHeight - rect.bottom;
    above = room < 230 && rect.top > room;
    height = Math.max(120, Math.min(320, (above ? rect.top : room) - 28));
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
    void highlight(items.findIndex(c => c.id === selectedId));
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
    if (e.key === 'Tab') { close(); return; }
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
      if (e.key !== ' ') { query = e.key; void highlight(0); }
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<svelte:window onresize={sizeMenu} onblur={close} />

<div class="chooser">
  <div class={['trigger', expanded && 'expanded']}>
    <input bind:this={input} {disabled} role="combobox" autocomplete="off"
      spellcheck="false" aria-label={zh ? '选择音变规则' : 'Choose a sound change'}
      aria-controls={id} aria-expanded={expanded} aria-autocomplete="list"
      aria-activedescendant={expanded && options[active] ? `${id}-${active}` : undefined}
      value={expanded ? query : selected?.name ?? (zh ? '自定义规则' : 'Custom rule')}
      placeholder={zh ? '搜索术语、音标或词例' : 'Find a term, sound or example'}
      onclick={open} onfocus={e => e.currentTarget.select()} onblur={close} onkeydown={handleKey}
      oncompositionstart={() => { open(); ime.onCompositionStart(); }}
      oncompositionend={ime.onCompositionEnd}
      oninput={e => { open(); query = e.currentTarget.value; void highlight(0); }}
    />
    {#if !expanded && selected}<span class="example">{selected.example}</span>{/if}
  </div>
  <div role="listbox" {id} aria-label={zh ? '音变规则' : 'Sound changes'}
    class={['menu', above && 'above']} hidden={!expanded} style:max-height={height + 'px'}>
    {#each options as item, index (item.id)}
      {#if options[index - 1]?.group !== item.group}
        <div class="category" role="presentation">{item.group}</div>
      {/if}
      <button type="button" role="option" id={`${id}-${index}`} tabindex="-1"
        aria-selected={item.id === selectedId} class={{current: index === active}}
        onmousedown={e => e.preventDefault()} onclick={() => choose(item)}>
        <span>{item.name}</span>
        <span class="example">{item.example}</span>
        {#if item.id === selectedId}<Icons name="check" size={15} />{/if}
      </button>
    {:else}
      <p role="status">{zh ? '没有匹配的规则，试试词例或音标。' : 'No match. Try a word or sound.'}</p>
    {/each}
  </div>
</div>

<style>
  .chooser { position: relative; min-width: 0; }
  .trigger { display: flex; align-items: center; position: relative; }
  input {
    width: 100%; height: var(--h-control-md); min-width: 0; padding: 0 39% 0 13px;
    background: var(--surface-elevated); color: var(--ink-primary); font: 550 14px var(--font-ui);
    border-radius: var(--radius-md); border: 1px solid var(--hairline-strong);
    text-overflow: ellipsis; cursor: pointer; caret-color: transparent;
  }
  input:hover { border-color: var(--brand-border); }
  input:disabled { color: var(--ink-muted); cursor: not-allowed; }
  .expanded input { padding-right: 38px; caret-color: auto; cursor: text; border-color: var(--brand-ink); }
  .trigger::after {
    content: ''; position: absolute; right: 15px; top: 13px;
    width: 6px; height: 6px; border: solid var(--ink-secondary); border-width: 0 1.5px 1.5px 0;
    pointer-events: none; transform: rotate(45deg);
  }
  .expanded::after { top: 16px; transform: rotate(225deg); }
  .example { font: 16px var(--font-ipa); color: var(--brand-ink); white-space: nowrap; }
  .trigger .example { position: absolute; pointer-events: none; right: 37px; max-width: 30%; text-overflow: ellipsis; overflow: hidden; }
  .menu {
    background: var(--surface-elevated); position: absolute; z-index: 8; inset: calc(100% + 5px) 0 auto;
    border: 1px solid var(--hairline-subtle); border-radius: var(--radius-md); box-shadow: var(--shadow-md);
    padding: 5px; overflow-y: auto; overscroll-behavior: contain;
  }
  .menu.above { inset: auto 0 calc(100% + 5px); }
  .category, p { padding: 6px 10px; font-size: 12px; color: var(--ink-muted); }
  button {
    width: 100%; display: grid; align-items: center; grid-template-columns: 1fr auto 16px; gap: 12px;
    min-height: 36px; padding: 6px 10px; font: 13px var(--font-ui); text-align: start; cursor: pointer;
    border: 0; color: var(--ink-primary); background: transparent; border-radius: var(--radius-sm);
  }
  button[aria-selected=true] { color: var(--brand-ink); font-weight: 600; }
  button:hover, button.current { background: var(--brand-tint); }
</style>
