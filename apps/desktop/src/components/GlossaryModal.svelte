<script lang="ts">
  import { tick } from 'svelte';
  import Button from './Button.svelte';
  import Icons from './Icons.svelte';
  import { t, type UiLocale } from '../lib/i18n';
  import { createImeGuard } from '../lib/ime';
  import {
    computeTrappedFocusIndex,
    getFocusableElements,
  } from '../lib/navigationFocus';

  interface Props {
    locale: UiLocale;
    open: boolean;
    onClose: () => void;
  }

  let { locale, open, onClose }: Props = $props();
  const copy = $derived(t(locale));

  let query = $state('');
  let dialogEl = $state<HTMLDivElement | null>(null);
  let searchInputEl = $state<HTMLInputElement | null>(null);
  let previousFocus: HTMLElement | null = null;
  let wasOpen = false;
  const imeGuard = createImeGuard();

  $effect(() => {
    if (open && !wasOpen) {
      wasOpen = true;
      previousFocus =
        typeof document !== 'undefined' && document.activeElement instanceof HTMLElement
          ? document.activeElement
          : null;
      void tick().then(() => {
        searchInputEl?.focus();
      });
    } else if (!open && wasOpen) {
      wasOpen = false;
      const restore = previousFocus;
      previousFocus = null;
      void tick().then(() => {
        restore?.focus();
      });
    }
  });

  interface GlossaryEntry {
    termZh: string;
    termEn: string;
    bodyZh: string;
    bodyEn: string;
    exampleZh?: string;
    exampleEn?: string;
  }

  const ENTRIES: GlossaryEntry[] = [
    {
      termZh: '晚借词 / 晚借人名',
      termEn: 'Late Borrowing',
      bodyZh: '在某条历史音变已经结束之后，才从外族或邻国借入的新词或人名，因此不会追溯经历早年的音变。',
      bodyEn: 'A word or personal name borrowed after a sound change has finished operating, so it keeps its original pronunciation.',
      exampleZh: '例：古词 apa 经元音间浊化变为 /aba/，但后来借入的人名 Apa 仍读 /apa/。',
      exampleEn: 'Example: Ancient apa voiced to /aba/, while later-borrowed name Apa stays /apa/.',
    },
    {
      termZh: '形成锚点',
      termEn: 'Formation Anchor',
      bodyZh: '记录一个词在语言史中的入词时机（某条音变之前或之后），确保无论先录现代词还是后补古词，推导结果始终一致。',
      bodyEn: 'Marks when a word entered the language relative to historical sound-change events, independent of data entry order.',
    },
    {
      termZh: '底层读音（Underlying IPA）',
      termEn: 'Underlying IPA',
      bodyZh: '词条在历史音变发生之前的原始国际音标。修改音变规则绝不会覆写底层读音，方便随时推演和回退。',
      bodyEn: 'The base pronunciation before diachronic rules apply. Sound-change edits never overwrite underlying IPA.',
    },
    {
      termZh: '正式方案 A 与 临时候选 B',
      termEn: 'Formal A vs. Candidate B',
      bodyZh: '正式 A 是当前生效的历史音变；候选 B 是隔离试验田，可自由修改或停用规则对照影响，满意后再采纳为正式 A，随时可撤销。',
      bodyEn: 'Formal A is your active rule set; Candidate B is an isolated sandbox to compare changes before adopting or discarding.',
    },
    {
      termZh: '同音碰撞',
      termEn: 'Homophony Merger',
      bodyZh: '原本读音不同的两个词，经过音变后变成了相同读音。这在自然语言中很常见，不是报错，系统会提示供你决定保留或调整。',
      bodyEn: 'Two distinct words converging on the same pronunciation after a sound change; flagged as a creative decision cue.',
    },
    {
      termZh: '所指（Referent）',
      termEn: 'Referent',
      bodyZh: '世界观中的具体实体（人物、城邦、王朝、器物）。把“所指”与“词条”分离，就能把同拼写的城名 Apa 与旅人 Apa 清晰区分。',
      bodyEn: 'A concrete worldbuilding entity (person, place, polity, artifact), kept distinct from lexemes so homonyms never collide.',
    },
    {
      termZh: '语域（Register）',
      termEn: 'Register',
      bodyZh: '词义的社会与文体层次，如古语、雅语、俗语、仪式/典籍、借词或自动生成起手词。',
      bodyEn: 'Stylistic or social layer of a sense: archaic, literary, colloquial, ritual, loanword, or auto-generated starter.',
    },
    {
      termZh: '拼写已定 / 读音待考',
      termEn: 'Confirmed Spelling / Unknown IPA',
      bodyZh: '写故事时可先锁定地图上的地名拼写（如 Neve），暂不编造词源与读音，等日后补齐音系再连接词条。',
      bodyEn: 'Lets you lock a canon spelling (like Neve) while honestly leaving pronunciation unknown until etymology is ready.',
    },
    {
      termZh: '音段切分（最长音段优先）',
      termEn: 'Longest-Match Segmentation',
      bodyZh: '像 t͡ʃ（ch）或长元音 aː 虽然由多个字符组成，但算作 1 个完整音段，在音变和检索中不会被拆散。',
      bodyEn: 'Treats multi-codepoint IPA units like affricate t͡ʃ or long vowel aː as one atomic segment across rules and search.',
    },
    {
      termZh: 'Canon 约束与关注例句',
      termEn: 'Canon & Watched Passages',
      bodyZh: 'Canon 独立核验拼写与读音设定；关注例句仅对你勾选的属性（拼写/读音/所指）报变，绝不刷屏误报。',
      bodyEn: 'Canon checks spelling and pronunciation independently; Watched Passages alert strictly on attributes you opt to watch.',
    },
    {
      termZh: '不可变出版物（E1）',
      termEn: 'Immutable Edition (E1)',
      bodyZh: '把某一修订下的正文、绑定与词典封蜡固化为独立卷。此后无论怎样改词或撤销，旧卷始终原样可读。',
      bodyEn: 'Pins a frozen snapshot of prose, bindings, and lexicon so future edits or undo can never alter published volumes.',
    },
  ];

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return ENTRIES;
    return ENTRIES.filter(
      (e) =>
        e.termZh.toLowerCase().includes(q) ||
        e.termEn.toLowerCase().includes(q) ||
        e.bodyZh.toLowerCase().includes(q) ||
        e.bodyEn.toLowerCase().includes(q),
    );
  });

  function handleWindowKeydown(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') {
      if (imeGuard.shouldIgnoreEscape(e)) return;
      e.preventDefault();
      onClose();
      return;
    }
    if (e.key === 'Tab') {
      const focusables = getFocusableElements(dialogEl);
      if (focusables.length === 0) return;
      const active = document.activeElement as HTMLElement | null;
      const currentIdx = active ? focusables.indexOf(active) : -1;
      const nextIdx = computeTrappedFocusIndex(currentIdx, focusables.length, e.shiftKey);
      if (nextIdx >= 0) {
        e.preventDefault();
        focusables[nextIdx].focus();
      }
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

{#if open}
  <div
    class="glossary-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
  >
    <div
      bind:this={dialogEl}
      class="glossary-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={copy.glossaryTitle}
    >
      <header class="glossary-head">
        <div>
          <h2 class="glossary-title">{copy.glossaryTitle}</h2>
          <p class="glossary-sub">{copy.glossarySubtitle}</p>
        </div>
        <Button variant="ghost" size="sm" onclick={onClose} title={copy.blockCancelBtn}>
          <Icons name="close" size={16} />
        </Button>
      </header>

      <div class="glossary-search-wrap">
        <input
          bind:this={searchInputEl}
          type="text"
          class="glossary-search"
          bind:value={query}
          placeholder={copy.glossarySearchPlaceholder}
          oncompositionstart={imeGuard.onCompositionStart}
          oncompositionend={imeGuard.onCompositionEnd}
        />
      </div>

      <div class="glossary-list">
        {#each filtered as entry}
          <article class="glossary-item">
            <div class="term-row">
              <strong>{locale === 'zh-CN' ? entry.termZh : entry.termEn}</strong>
              <span class="term-alt">{locale === 'zh-CN' ? entry.termEn : entry.termZh}</span>
            </div>
            <p class="term-body">{locale === 'zh-CN' ? entry.bodyZh : entry.bodyEn}</p>
            {#if entry.exampleZh && entry.exampleEn}
              <p class="term-example">{locale === 'zh-CN' ? entry.exampleZh : entry.exampleEn}</p>
            {/if}
          </article>
        {/each}
      </div>
    </div>
  </div>
{/if}

<style>
  .glossary-backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: var(--surface-backdrop);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
  }

  .glossary-dialog {
    width: min(680px, 100%);
    max-height: min(82vh, 720px);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-md);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .glossary-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    padding: 16px 20px 12px;
    background: var(--surface-elevated);
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .glossary-title {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 18px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .glossary-sub {
    margin: 3px 0 0;
    font-size: 12.5px;
    color: var(--ink-muted);
  }

  .glossary-search-wrap {
    padding: 10px 20px;
    background: var(--surface-mat);
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .glossary-search {
    width: 100%;
    height: var(--h-control-md);
    padding: 0 12px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 13px;
  }

  .glossary-list {
    overflow-y: auto;
    padding: 12px 20px 18px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .glossary-item {
    padding: 11px 14px;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .term-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .term-row strong {
    font-size: 14px;
    color: var(--brand-ink);
  }

  .term-alt {
    font-size: 12px;
    color: var(--ink-muted);
  }

  .term-body {
    margin: 0;
    font-size: 13px;
    line-height: 1.55;
    color: var(--ink-primary);
  }

  .term-example {
    margin: 2px 0 0;
    font-size: 12.5px;
    color: var(--ink-secondary);
    padding-left: 10px;
    border-left: 2px solid var(--brand-border);
  }
</style>
