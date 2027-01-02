<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Button from './Button.svelte';
  import SegmentedControl from './SegmentedControl.svelte';
  import { formatDiagnostic, type UiLocale } from '../lib/i18n';
  import { isDiagnostic } from '../lib/ipc';
  import {
    companions, demoWords, fromPrimary, newRound, prepareTrial, previewLinkedChanges, primaries, shares, sourceFor,
    type Draft, type Scope, type Trace,
  } from '../lib/linked';

  let { locale, vowels, currentRule, blocked, expanded }: {
    locale: UiLocale; vowels: string[]; currentRule: string; blocked: boolean; expanded: boolean;
  } = $props();

  const t = (zh: string, en: string) => locale === 'zh-CN' ? zh : en;
  // The parent keys this component by project and exact draft. The first rule
  // can only be changed in the main editor.
  const initial = untrack(() => fromPrimary(currentRule));
  let panel: HTMLDivElement;

  let seed = $state<number | undefined>(42);
  let scope = $state<Scope>('event');
  let savedSamples = $state<string | null>(null);
  let customSamples = $state<string | null>(demoWords([initial]) ? null : '');
  let rounds = $state<Draft[]>([initial]);
  let nextKey = 2;
  let busy = $state(false);
  let finished = $state.raw<{ fingerprint: string; rows?: Trace[]; error?: string }>();
  const demo = $derived(demoWords(rounds));
  const samples = $derived(customSamples ?? demo);
  const compact = (s: string) => s.replaceAll(' ', '');
  const items = $derived(rounds.map(step => ({ step, example: sourceFor(step), parts: shares(step) })));
  const prepared = $derived(prepareTrial(scope, seed, samples, vowels, rounds));
  const fingerprint = $derived(JSON.stringify(prepared.request));
  const result = $derived(finished?.fingerprint === fingerprint ? finished : undefined);
  const invalid = $derived.by(() => {
    switch (prepared.problem) {
      case 'seed': return t('种子需为 0–4294967295 的整数。', 'Use an integer seed from 0 to 4294967295.');
      case 'words': return t('请填写 1–32 个试词，每行一词。', 'Enter 1–32 sample words, one per line.');
      case 'chance': return t(`第 ${prepared.at} 轮需填 0–100 的整数概率。`, `Round ${prepared.at} needs whole percentages from 0 to 100.`);
      case 'blank': return t(`请补全第 ${prepared.at} 轮的规则和结果。`, `Complete the rule and output for round ${prepared.at}.`);
      default: return '';
    }
  });

  async function append(custom = false) {
    const key = nextKey++;
    const unused = primaries.filter(p => !rounds.some(r => r.rule === p.rule));
    const followsNasal = rounds.some(r => sourceFor(r)?.id === 'nasal');
    const preset = (followsNasal && unused.find(p => p.id === 'register')) || unused[0];
    rounds.push(newRound(key, custom ? undefined : preset));
    if (custom && customSamples === null) customSamples = demo;
    await tick();
    panel.querySelector<HTMLElement>(custom ? `#linked-rule-${key}` : `#linked-choice-${key}`)?.focus();
  }

  function move(i: number, delta: number) {
    const copy = [...rounds];
    const [step] = copy.splice(i, 1);
    copy.splice(i + delta, 0, step);
    rounds = copy;
  }

  function choose(step: Draft, rule: string) {
    const template = primaries.find(p => p.rule === rule);
    if (!template) return;
    // Selecting another example must not silently enable a new companion.
    step.rule = template.rule;
    step.output = template.output;
    step.enabled = false;
  }

  function changeRule(step: Draft, value: string) {
    if (sourceFor(step)) {
      if (customSamples === null) customSamples = demo;
      step.enabled = false;
      step.output = '';
    }
    step.rule = value;
  }

  async function run() {
    if (busy || !prepared.request) return;
    const snapshot = prepared.request;
    const sent = fingerprint;
    busy = true;
    finished = undefined;
    try {
      finished = { fingerprint: sent, rows: await previewLinkedChanges(snapshot) };
    } catch (err) {
      let error = t('试演未完成，请检查输入后重试。', 'Trial failed. Check the inputs and try again.');
      if (isDiagnostic(err)) {
        const i = snapshot.steps.findIndex(s => String(s.key) === err.params.step);
        error = (i < 0 ? '' : t(`第 ${i + 1} 轮 · `, `Round ${i + 1} · `)) + formatDiagnostic(locale, err);
      }
      finished = { fingerprint: sent, error };
    } finally {
      busy = false;
      await tick();
      if (expanded && sent === fingerprint) {
        panel?.querySelector<HTMLElement>('.result-count, .trial .error')?.scrollIntoView({ block: 'nearest' });
      }
    }
  }
</script>

{#snippet probability(step: Draft, field: 'chance' | 'conditional', label: string)}
  <div class="probability">
    <span>{label}</span>
    <input type="range" aria-label={label} min="0" max="100" step="1" bind:value={step[field]} />
    <label>
      <input aria-label={label + ' %'} type="number" min="0" max="100" step="1" bind:value={step[field]} />%
    </label>
  </div>
{/snippet}


<div class="extension" bind:this={panel} hidden={!expanded}>
  {#if expanded && blocked}
    <p>{t('试演需要启用一条完整的规则。暂不支持插入或并行映射。', 'Enable one complete rule. Insertions and parallel mappings are unsupported.')}</p>
  {:else if expanded}
  <div class="columns">
    <section aria-label={t('演化步骤', 'History steps')}>
      {#each items as { step, example, parts }, i (step.key)}
        <article aria-label={t(`第 ${i + 1} 轮`, `Round ${i + 1}`)}>
          <div class="row">
            <h3>{t(`第 ${i + 1} 轮`, `Round ${i + 1}`)}{i === 0 ? ' · ' + (example ? t(example.zh, example.en) : currentRule) : ''}</h3>
            {#if i > 0}
              <div class="actions">
                <Button size="sm" variant="ghost" disabled={i === 1} onclick={() => move(i, -1)}>{t('上移', 'Up')}</Button>
                <Button size="sm" variant="ghost" disabled={i === rounds.length - 1} onclick={() => move(i, 1)}>{t('下移', 'Down')}</Button>
                <Button size="sm" variant="ghost" onclick={() => rounds.splice(i, 1)}>{t('移除', 'Remove')}</Button>
              </div>
            {/if}
          </div>
          <div class="row">
            {#if i > 0}
            <div class="picker">
              <select id={`linked-choice-${step.key}`} aria-label={t('选择主变化', 'Choose a primary change')}
                value={example?.rule ?? ''} onchange={e => choose(step, e.currentTarget.value)}>
                <option value="" disabled>{t('自拟规则 · 选择示例', 'Custom · choose example')}</option>
                {#each primaries as preset}
                  <option value={preset.rule}>{t(preset.zh, preset.en)}　{compact(preset.sample)} → {compact(preset.primary)}</option>
                {/each}
              </select>
            </div>
            {/if}
            {#if customSamples !== null && example && !samples.split('\n').some(s => s.trim() === example.sample)}
              <Button size="sm" onclick={() => customSamples = [samples.trim(), example.sample].filter(Boolean).join('\n')}>
                + {compact(example.sample)}
              </Button>
            {/if}
          </div>
          {@render probability(step, 'chance', t('主变化概率', 'Primary probability'))}
          {#if example}
            <label class="companion">
              {t('伴随变化', 'Companion')}
              <span class="picker">
                <select value={step.enabled ? example.id : ''}
                  onchange={e => {
                    const picked = companions(step.rule).find(p => p.id === e.currentTarget.value);
                    step.enabled = !!picked;
                    if (picked) step.output = picked.output;
                  }}>
                  <option value="">{t('仅主变化', 'Primary only')} · {compact(example.sample)} → {compact(example.primary)}</option>
                  {#each companions(step.rule) as option}
                    <option value={option.id}>{t(option.alsoZh, option.alsoEn)} · {compact(option.sample)} → {compact(option.joint)}</option>
                  {/each}
                </select>
              </span>
            </label>
          {:else}
            <p>{t('当前规则暂无匹配的文献示例。可只设主变化概率。', 'No matching evidence example. You can set the primary probability alone.')}</p>
            <label class="toggle">
              <input type="checkbox" bind:checked={step.enabled} />
              {t('自定义伴随结果', 'Define a custom companion')}
            </label>
          {/if}
          {#if step.enabled}
            {@render probability(step, 'conditional', t('伴随条件概率', 'Conditional probability'))}
          {/if}
          {#if parts && step.enabled}
            <div class="distribution">
              <div class="bar" aria-hidden="true">
                <i style:width={parts.linked + '%'}></i><i style:width={parts.primary + '%'}></i>
              </div>
              <div class="legend">
                {#if step.enabled}<strong>{t('同时发生', 'Both')} {parts.linked}%</strong>{/if}
                <span>{t('仅主变化', 'Primary only')} {parts.primary}%</span>
                <span>{t('不发生', 'Neither')} {parts.skipped}%</span>
              </div>
            </div>
          {/if}
          {#if example && step.enabled}<p>{t(example.explainZh, example.explainEn)}</p>{/if}
          <details class="advanced" open={!example && (i > 0 || step.enabled)}>
            <summary>{example ? t('音理依据与规则', 'Evidence and rule') : t('自定义规则', 'Custom rule')}</summary>
            {#if example}
              <p>{t(example.noteZh, example.noteEn)}</p>
              <small>{example.source}</small>
            {/if}
            <label>{t('主变化规则', 'Primary rule')}
              <input id={`linked-rule-${step.key}`} class="ipa-text" spellcheck="false" readonly={i === 0}
                placeholder="k -> kʲ / * _ i" value={step.rule}
                oninput={e => changeRule(step, e.currentTarget.value)} />
            </label>
            {#if step.enabled}
              <label>{t('两者同时发生时的完整替换', 'Full replacement when both occur')}
                <input class="ipa-text" spellcheck="false" placeholder="t͡ʃ" value={step.output}
                  oninput={e => {
                    if (customSamples === null) customSamples = demo;
                    step.output = e.currentTarget.value;
                  }} />
              </label>
            {/if}
            <p>{t('用空格分音段，0 表示删除。修改示例主规则会取消原有伴随。', 'Separate segments with spaces. Use 0 to delete. Editing a template rule clears its companion.')}</p>
            <p>V = {vowels.join(' ') || '∅'}</p>
          </details>
        </article>
      {/each}
      <div class="actions">
        <Button size="sm" disabled={rounds.length >= 8} onclick={() => append()}>+ {t('下一轮', 'Add round')}</Button>
        <Button size="sm" variant="ghost" disabled={rounds.length >= 8}
          onclick={() => append(true)}>{t('自定义下一轮', 'Custom round')}</Button>
      </div>

    </section>

    <section class="trial" aria-label={t('试演结果', 'Trial result')}>
      <div class="row">
        <h3>{t('试词结果', 'Sample results')}</h3>
        <Button size="sm" variant="ghost" disabled={!demo} onclick={() => {
          if (customSamples === null) customSamples = savedSamples ?? demo;
          else {
            savedSamples = customSamples;
            customSamples = null;
          }
        }}>
          {customSamples === null ? t('使用自己的词', 'Use my words') : t('恢复示例', 'Use examples')}
        </Button>
      </div>
      <p>{t('仅试演，不写入词库。更换主规则或离开音变页会清空。', 'Trial only. Changing the rule or leaving Evolve clears this trial.')}</p>
      {#if customSamples === null}
        <div class="sample-list">
          {#each samples.split('\n') as word}
            <span class="ipa-text">{compact(word)}</span>
          {/each}
        </div>

      {:else}
        <label>{t('每行一词，用空格分音段', 'One per line, space-separated IPA')}
          <textarea rows="3" class="ipa-text" aria-label={t('试词', 'Samples')} spellcheck="false" bind:value={customSamples}></textarea>
        </label>
      {/if}
      <details class="sampling" open={seed === undefined || prepared.problem === 'seed'}>
        <summary>{scope === 'site' ? t('逐处抽取', 'Per site') : t('整轮共享', 'Per round')} · {t('种子', 'Seed')} {seed ?? '—'}</summary>
      <div class="row controls">
        <SegmentedControl ariaLabel={t('抽取范围', 'Draw scope')}
          options={[{ value: 'event', label: t('整轮共享', 'Per round') }, { value: 'site', label: t('逐处抽取', 'Per site') }]}
          value={scope} onchange={v => scope = v as Scope} />
        <label>{t('种子', 'Seed')}<input type="number" min="0" max="4294967295" step="1" bind:value={seed} /></label>
      </div>
      <p>{scope === 'event'
        ? t('同一轮的所有匹配处共用一次决定。', 'All matches in a round share one decision.')
        : t('按原词形与本轮位置抽取。相同的试词共享结果。', 'Draw by original form and current offset. Identical forms share results.')}</p>
      </details>
      <div class="row">
        <Button variant="primary" disabled={busy || !!invalid} onclick={run}>
          {busy ? t('试演中…', 'Running…') : t('试演这段历史', 'Run history')}
        </Button>
        <Button variant="ghost" size="sm" disabled={busy || seed === undefined || !!invalid}
          onclick={() => { seed = ((seed ?? 0) + 1) >>> 0; void run(); }}>
          {t('换个种子试演', 'Try next seed')}
        </Button>
      </div>
      <div class="trial-output" aria-live="polite">
        {#if invalid || result?.error}
          <p class="error">{invalid || result?.error}</p>
        {:else if result?.rows}
          <div class="result-count">{result.rows.filter(row => row.input !== row.steps.at(-1)?.output).length} / {result.rows.length} {t('试词有变化', 'samples changed')}</div>
          {#each result.rows as trace}
            <details>
              <summary><span class="ipa-text">{compact(trace.input)} → {compact(trace.steps.at(-1)?.output || '∅')}</span>
                <small>{!trace.steps.some(s => s.hits.length)
                  ? t('未匹配', 'No match')
                  : trace.steps.some(s => s.hits.some(h => h.outcome === 'linked'))
                    ? t('含伴随', 'Linked') : t('看过程', 'Inspect')}</small>
              </summary>
              <p>{t('抽值 / 阈值，抽值不超过阈值即发生。', 'Draw / threshold. A draw at or below its threshold passes.')}</p>
              {#each trace.steps as round, j}
                <p>{j + 1} · {round.output || '∅'} <small>#{round.key}</small>
                  {#if !round.hits.length} · {t('未匹配', 'No match')}{/if}
                </p>
                {#each round.hits as hit}
                  <small>
                    {t('位置', 'Position')} {hit.offset + 1} ·
                    {hit.outcome === 'skipped' ? t('主变化未发生', 'Skipped') : hit.outcome === 'primary' ? t('仅主变化', 'Primary only') : t('同时发生', 'Both')} ·
                    {t('主', 'Primary')} {hit.primaryRoll}/{rounds[j].chance}
                    {#if hit.companionRoll !== null} · {t('伴随', 'Linked')} {hit.companionRoll}/{rounds[j].conditional}{/if}
                  </small>
                {/each}
              {/each}
            </details>
          {/each}

        {:else if finished}
          <p>{t('输入已变，请重新试演。', 'Inputs changed. Run again.')}</p>
        {:else if !busy}
          <p>{t('运行后在这里查看每个词的变化。', 'Run the trial to see each outcome here.')}</p>
        {/if}
      </div>
    </section>
  </div>
  {/if}
</div>

<style>
  .extension { padding: 0; border: 0; overflow-wrap: anywhere; container-type: inline-size; }
  .result-count { font-weight: 600; color: var(--brand-ink); margin: 12px 0 6px; }
  .sampling { padding: 4px 0; border: 0; }
  .sampling .controls { margin: 8px 0; }
  .sampling summary { color: var(--ink-secondary); font-size: 13px; }
  .extension > p { margin: 8px 0 12px; }
.row, .actions, .legend, .controls label { display: flex; align-items: center; gap: 8px; }
  .row, .legend { justify-content: space-between; }
  .columns {
    display: grid;
    gap: 16px;
  }
  section { min-width: 0; padding: 10px 0; }
  .trial { background: var(--surface-elevated); border-top: 1px solid var(--hairline-subtle); }
  h3, p { margin: 0; }
  h3 { font-size: 15px; }
  p, small { font-size: 12px; color: var(--ink-muted); }
  small { display: block; }
  article { padding-bottom: 16px; }
  article + article { padding-top: 16px; border-top: 1px solid var(--hairline-subtle); }
  article > * + *, .trial > * + * { margin-top: 11px; }
  .actions { flex-wrap: wrap; gap: 4px; }
  .probability { display: flex; align-items: center; gap: 10px; font-size: 12.5px; }
  .probability label { display: flex; align-items: center; }
  .probability input[type=number] { width: 66px; height: var(--h-control-sm); }
  .probability input[type=range] {
    flex: 1; min-width: 45px; height: 26px; padding: 0; margin: 0;
    accent-color: var(--brand-fill); cursor: pointer; border: 0; background: transparent;
  }
  .companion { grid-template-columns: auto 1fr; align-items: center; gap: 12px; }
  .sample-list { display: flex; gap: 8px; flex-wrap: wrap; }
  .sample-list span { margin-right: 12px; font-size: 18px; }
  .advanced label { margin: 8px 0; }
  label { display: grid; gap: 4px; font-weight: 500; font-size: 12.5px; color: var(--ink-secondary); }
  input, select, textarea {
    width: 100%; min-width: 0;
    font: inherit;
    font-size: 13.5px;
    font-variant-numeric: tabular-nums;
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    padding: 5px 9px;
    height: var(--h-control-md);
    color: var(--ink-primary);
    background: var(--surface-elevated);
  }
  .ipa-text { font-family: var(--font-ipa); font-size: 16px; }
  .picker { position: relative; flex: 1; min-width: 0; }
  select {
    appearance: none;
    color: var(--brand-ink);
    background: var(--surface-subtle);
    border-color: var(--hairline-subtle);
    font-weight: 500;
    padding-right: 30px;
    text-overflow: ellipsis;
    cursor: pointer;
  }
  .picker::after {
    content: ''; position: absolute; right: 14px; top: 13px; width: 6px; height: 6px;
    border: solid var(--brand-ink); border-width: 0 1.5px 1.5px 0;
    transform: rotate(45deg); pointer-events: none;
  }
  .toggle { display: flex; align-items: center; gap: 8px; cursor: pointer; min-height: 28px; }
  input[type=checkbox] { width: 16px; height: 16px; margin: 0; accent-color: var(--brand-fill); }
  .bar { display: flex; height: 5px; border-radius: var(--radius-pill); background: var(--hairline-subtle); overflow: hidden; }
  i { background: var(--brand-ink); }
  i + i { background: var(--track-compare); }
  .legend { flex-wrap: wrap; margin-top: 5px; font-variant-numeric: tabular-nums; color: var(--ink-secondary); font-size: 12px; }
  strong { color: var(--brand-ink); }
  .legend span:first-of-type { color: var(--track-compare); }
  article details { padding: 3px 0; font-size: 12px; border: 0; }
  article details summary { color: var(--ink-secondary); }
  textarea { height: auto; resize: vertical; display: block; }
  .controls, .trial .row { flex-wrap: wrap; }
  .controls input { width: 116px; }
  .error { color: var(--status-danger); }
  details { border-bottom: 1px solid var(--hairline-subtle); padding: 8px 0; }
  summary { cursor: pointer; color: var(--brand-ink); }
  summary small { float: right; line-height: 25px; }
  details p { color: var(--ink-secondary); margin-top: 5px; }
  details p small { display: inline; }
  @container canvas (min-width: 735px) {
    .extension:not([hidden]) { flex: 1; min-height: 260px; display: flex; flex-direction: column; }
    .columns {
      min-height: 0;
      flex: 1;
      grid-template-columns: minmax(320px, 0.9fr) minmax(0, 1.2fr);
      grid-template-rows: minmax(0, 1fr);
      gap: 18px;
    }
    .columns > section { overflow: auto; padding: 8px 6px; }
    .columns > section:first-child > .actions {
      position: sticky;
      bottom: -8px;
      padding: 8px 0;
      border-top: 1px solid var(--hairline-subtle);
      background: var(--surface-elevated);
    }
    .columns > section:first-child { scroll-padding-bottom: 58px; }
    .trial {
      display: flex;
      flex-direction: column;
      padding-left: 18px;
      border-top: 0;
      border-left: 1px solid var(--hairline-subtle);
    }
    .trial > * { flex: none; }
    .trial .trial-output { flex: 1; min-height: 110px; overflow: auto; padding: 0 4px; }
    .sample-list { max-height: 85px; overflow: auto; }
    .columns > section.trial { padding-left: 18px; }

  }
  @container (max-width: 360px) {
    .probability, .row { flex-wrap: wrap; }
    .companion { grid-template-columns: 1fr; gap: 4px; }
  }
</style>
