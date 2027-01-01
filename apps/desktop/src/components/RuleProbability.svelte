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

  let { locale, vowels, currentRule, blocked }: {
    locale: UiLocale; vowels: string[]; currentRule: string; blocked: boolean;
  } = $props();

  const t = (zh: string, en: string) => locale === 'zh-CN' ? zh : en;
  // The parent keys this component by project and exact draft. The first rule
  // can only be changed in the main editor.
  const initial = untrack(() => fromPrimary(currentRule));
  let panel: HTMLDetailsElement;
  let expanded = $state(false);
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


<details class="extension" bind:this={panel} bind:open={expanded}>
  <summary>{t('概率与伴随变化', 'Probability and linked changes')} <small>{t('可选 · 只读试演', 'Optional · trial only')}</small></summary>
  {#if expanded && blocked}
    <p>{t('试演需要启用一条完整的规则。暂不支持插入或并行映射。', 'Enable one complete rule. Insertions and parallel mappings are unsupported.')}</p>
  {:else if expanded}
  <p>{t('沿用上方主规则。概率由你设定，只用于试演。切换主规则或离开编辑器会清空试演。', 'Uses the rule above. Probabilities are yours and apply only to this trial. Changing the rule or leaving the editor clears it.')}</p>
  <div class="columns">
    <section aria-label={t('演化步骤', 'History steps')}>
      {#each items as { step, example, parts }, i (step.key)}
        <article aria-label={t(`第 ${i + 1} 轮`, `Round ${i + 1}`)}>
          <div class="row">
            <h3>{t(`第 ${i + 1} 轮`, `Round ${i + 1}`)}</h3>
            {#if i > 0}
              <div class="actions">
                <Button size="sm" variant="ghost" disabled={i === 1} onclick={() => move(i, -1)}>{t('上移', 'Up')}</Button>
                <Button size="sm" variant="ghost" disabled={i === rounds.length - 1} onclick={() => move(i, 1)}>{t('下移', 'Down')}</Button>
                <Button size="sm" variant="ghost" onclick={() => rounds.splice(i, 1)}>{t('移除', 'Remove')}</Button>
              </div>
            {/if}
          </div>
          <div class="row">
            {#if i === 0}
              <strong>{example ? t(example.zh, example.en) : currentRule}</strong>
            {:else}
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
            <fieldset>
              <legend>{t('主变化发生时', 'When the primary occurs')}</legend>
              <label class="choice">
                <input type="radio" name={`mode-${step.key}`} checked={!step.enabled} onchange={() => step.enabled = false} />
                {t('仅主变化', 'Primary only')}
                <span class="ipa-text">{compact(example.sample)} → {compact(example.primary)}</span>
              </label>
              {#each companions(step.rule) as option}
                <label class="choice">
                  <input type="radio" name={`mode-${step.key}`} checked={step.enabled && option.id === example.id}
                    onchange={() => { step.output = option.output; step.enabled = true; }} />
                  {t(option.alsoZh, option.alsoEn)}
                  <span class="ipa-text">{compact(option.sample)} → {compact(option.joint)}</span>
                </label>
              {/each}
            </fieldset>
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
          {#if parts}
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
          {#if example}
            <div class="source">
              {#if step.enabled}
                <p>{t(example.explainZh, example.explainEn)}</p>
              {/if}
              <details>
                <summary>{t('音理依据', 'Evidence')} · {example.source}</summary>
                <p>{t(example.noteZh, example.noteEn)}</p>
              </details>
            </div>
          {/if}
          <details class="advanced" open={!example && (i > 0 || step.enabled)}>
            <summary>{t('高级 · 音标与规则', 'Advanced · IPA and rules')}</summary>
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
      <p>{t('最多 8 轮，每轮使用上一轮的实际结果。', 'Up to 8 rounds. Each uses the previous result.')}</p>
    </section>

    <section class="trial" aria-label={t('试演结果', 'Trial result')}>
      <div class="row">
        <h3>{t('试词', 'Samples')}</h3>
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
      {#if customSamples === null}
        <div class="sample-list">
          {#each samples.split('\n') as word}
            <span class="ipa-text">{compact(word)}</span>
          {/each}
        </div>
        <p>{t('示例随主规则更新。请核对实际匹配范围。', 'Samples follow the rules. Check which words match.')}</p>
      {:else}
        <label>{t('每行一词，用空格分音段', 'One per line, space-separated IPA')}
          <textarea rows="3" class="ipa-text" aria-label={t('试词', 'Samples')} spellcheck="false" bind:value={customSamples}></textarea>
        </label>
      {/if}
      <div class="row controls">
        <SegmentedControl ariaLabel={t('抽取范围', 'Draw scope')}
          options={[{ value: 'event', label: t('整轮共享', 'Per round') }, { value: 'site', label: t('逐处抽取', 'Per site') }]}
          value={scope} onchange={v => scope = v as Scope} />
        <label>{t('种子', 'Seed')}<input type="number" min="0" max="4294967295" step="1" bind:value={seed} /></label>
      </div>
      <p>{scope === 'event'
        ? t('同一轮的所有匹配处共用一次决定。', 'All matches in a round share one decision.')
        : t('按原词形与本轮位置抽取。相同的试词共享结果。', 'Draw by original form and current offset. Identical forms share results.')}</p>
      <div class="row">
        <Button variant="primary" disabled={busy || !!invalid} onclick={run}>
          {busy ? t('试演中…', 'Running…') : t('试演这段历史', 'Run history')}
        </Button>
        <Button variant="ghost" size="sm" disabled={busy || seed === undefined || !!invalid}
          onclick={() => { seed = ((seed ?? 0) + 1) >>> 0; void run(); }}>
          {t('换个种子试演', 'Try next seed')}
        </Button>
      </div>
      <div aria-live="polite">
        {#if invalid || result?.error}
          <p class="error">{invalid || result?.error}</p>
        {:else if result?.rows}
          <h3>{t('演化轨迹', 'History')} · {result.rows.length}</h3>
          {#each result.rows as trace}
            <details>
              <summary><span class="ipa-text">{compact(trace.input)} → {compact(trace.steps.at(-1)?.output || '∅')}</span>
                <small>{!trace.steps.some(s => s.hits.length)
                  ? t('未匹配', 'No match')
                  : trace.steps.some(s => s.hits.some(h => h.outcome === 'linked'))
                    ? t('含伴随', 'Linked') : t('看过程', 'Inspect')}</small>
              </summary>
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
          <p>{t('展开看抽值 / 阈值。抽值不超过阈值即发生。', 'Expand for draw / threshold. A draw at or below its threshold passes.')}</p>
        {:else if finished}
          <p>{t('输入已变，请重新试演。', 'Inputs changed. Run again.')}</p>
        {/if}
      </div>
    </section>
  </div>
  {/if}
</details>

<style>
  .extension { padding: 0; border: 0; overflow-wrap: anywhere; container-type: inline-size; }
  .extension > summary { font-weight: 500; }
  .extension > summary small { display: inline; color: var(--ink-muted); margin-left: 8px; font-weight: 400; }
  .extension > p { margin: 8px 0 12px; }
  .row, .actions, .legend, .controls label { display: flex; align-items: center; gap: 8px; }
  .row, .legend { justify-content: space-between; }
  .columns {
    display: grid;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-raised); border-radius: var(--radius-md);
  }
  section { min-width: 0; padding: 14px; }
  .trial { background: var(--surface-elevated); border-top: 1px solid var(--hairline-subtle); }
  h3, p { margin: 0; }
  h3 { font-size: 15px; }
  p, small { font-size: 12px; color: var(--ink-muted); }
  small { display: block; }
  article { padding-bottom: 16px; }
  article + article { padding-top: 16px; border-top: 1px solid var(--hairline-subtle); }
  article > * + *, .trial > * + * { margin-top: 11px; }
  .actions { flex-wrap: wrap; gap: 4px; }
  .actions + p { margin-top: 8px; }
  .probability { display: flex; align-items: center; gap: 10px; font-size: 12.5px; }
  .probability label { display: flex; align-items: center; }
  .probability input[type=number] { width: 66px; height: var(--h-control-sm); }
  .probability input[type=range] {
    flex: 1; min-width: 45px; height: 26px; padding: 0; margin: 0;
    accent-color: var(--brand-fill); cursor: pointer; border: 0; background: transparent;
  }
  fieldset { padding: 0; margin: 10px 0 0; min-width: 0; border: none; }
  legend { padding: 0; font-size: 12px; color: var(--ink-secondary); }
  .choice {
    display: flex; gap: 9px; align-items: center; padding: 6px 10px; margin-top: 6px;
    cursor: pointer; background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle); border-radius: var(--radius-sm);
  }
  .choice:has(:checked) { background: var(--brand-tint); color: var(--brand-ink); border-color: var(--brand-border); }
  .choice input[type=radio] { width: 15px; flex: none; height: 15px; margin: 0; accent-color: var(--brand-fill); }
  .choice span { margin-left: auto; flex: none; }
  .sample-list { display: flex; gap: 8px; flex-wrap: wrap; }
  .sample-list span { padding: 3px 12px; border-radius: var(--radius-sm); background: var(--surface-subtle); }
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
  .source { padding-left: 11px; border-left: 2px solid var(--brand-border); }
  .source > p { font-size: 13px; color: var(--ink-primary); }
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
  details + p { margin-top: 10px; }
  @container (min-width: 735px) {
    .columns { grid-template-columns: 1.12fr 1fr; }
    .trial { border-top: 0; border-left: 1px solid var(--hairline-subtle); }
  }
  @container (max-width: 360px) {
    .probability, .row { flex-wrap: wrap; }
    .choice { flex-wrap: wrap; }
  }
</style>
