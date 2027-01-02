<script lang="ts">
  import Button from './Button.svelte';
  import Icons from './Icons.svelte';
  import TextInput from './TextInput.svelte';
  import { t, type UiLocale } from '../lib/i18n';

  interface Props {
    locale: UiLocale;
    busy: boolean;
    onCreateWithDialog: (name: string) => void;
    onOpenWithDialog: () => void;
    onLoadDemo: () => void;
    onCreateAtPath: (path: string, name: string) => void;
    onOpenAtPath: (path: string) => void;
  }

  let {
    locale,
    busy,
    onCreateWithDialog,
    onOpenWithDialog,
    onLoadDemo,
    onCreateAtPath,
    onOpenAtPath,
  }: Props = $props();

  const copy = $derived(t(locale));
  let projectName = $state('');
  let manualPath = $state('/tmp/telysta_studio.telysta');
  let showManual = $state(false);

  const effectiveName = $derived(
    projectName.trim() || (locale === 'zh-CN' ? '长域纪年' : 'Long-Reach Chronicle'),
  );
</script>

<main class="welcome-stage">
  <div class="welcome-shell">
    <header>
      <img src="/brand/Portrait.svg" alt="" width="84" height="84" />
      <h1>Telysta</h1>
      <span>{copy.appSubtitle}</span>
    </header>
    <section aria-label={copy.navSectionWorkspace}>
      <button type="button" class="sheet-row" disabled={busy} onclick={onOpenWithDialog}>
        <Icons name="folder" size={17} />
        {copy.welcomeOpenTitle}…
      </button>
      <div class="create">
        <h2>{copy.welcomeNewTitle}</h2>
        <div class="create-inline">
          <TextInput id="welcome-proj-name" label={copy.welcomeNameLabel}
            bind:value={projectName} placeholder={copy.welcomeNamePlaceholder} />
          <Button variant="primary" size="md" disabled={busy} onclick={() => onCreateWithDialog(effectiveName)}>
            {copy.welcomeCreateBtn}
          </Button>
        </div>
      </div>
      <button type="button" class="sheet-row demo-row" disabled={busy} onclick={onLoadDemo}>
        <Icons name="book" size={17} />
        <span>{copy.welcomeDemoTitle}<small>{copy.welcomeDemoDesc}</small></span>
      </button>
      <div class="sheet-footer">
        <button type="button" class="manual-toggle" aria-expanded={showManual} onclick={() => (showManual = !showManual)}>
          <Icons name="code" size={13} />
          <span>{copy.welcomePathFallback}</span>
        </button>

        {#if showManual}
          <div class="manual-row">
            <div class="manual-input">
              <TextInput id="manual-path" label=".telysta" bind:value={manualPath} mono />
            </div>
            <Button
              variant="secondary"
              size="md"
              disabled={busy}
              onclick={() => onCreateAtPath(manualPath, effectiveName)}
            >
              {copy.welcomeCreateBtn}
            </Button>
            <Button
              variant="secondary"
              size="md"
              disabled={busy}
              onclick={() => onOpenAtPath(manualPath)}
            >
              {copy.welcomeOpenBtn}
            </Button>
          </div>
        {/if}
      </div>
    </section>
  </div>
</main>

<style>
  .welcome-stage {
    --radius-sm: 4px;
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    padding: 24px;
  }
  .welcome-shell {
    margin: auto;
    display: grid;
    grid-template-columns: 210px minmax(0, 1fr);
    gap: 32px;
    align-items: center;
    width: min(100%, 690px);
  }
  header {
    display: flex;
    align-items: center;
    flex-direction: column;
    gap: 8px;
    text-align: center;
    color: var(--ink-secondary);
  }
  h1 { margin: 0; font: 42px/1.15 var(--font-wordmark); color: var(--brand-ink); }
  h2 { margin: 0; font: 600 14px var(--font-ui); }
  section { min-width: 0; padding-left: 32px; border-left: 1px solid var(--hairline-strong); }
  .create { border-block: 1px solid var(--hairline-subtle); padding-block: 20px; }
  .create-inline, .manual-row { display: flex; align-items: end; gap: 12px; margin-top: 12px; flex-wrap: wrap; }
  .manual-input { flex-basis: 100%; }
  .sheet-row, .manual-toggle {
    color: var(--ink-primary); font: 550 14px var(--font-ui); cursor: pointer;
    display: flex; align-items: baseline; gap: 10px; width: 100%; padding: 18px 0;
    border: none; background: transparent; text-align: left;
  }
  .sheet-row :global(svg) { align-self: flex-start; }
  .sheet-row:hover:not(:disabled), .manual-toggle:hover { color: var(--brand-ink); }
  small, .manual-toggle { font: 12px/1.6 var(--font-ui); color: var(--ink-muted); }
  small { display: block; margin-top: 5px; }
  .manual-toggle { padding: 6px 0; align-items: center; }
  button:disabled { opacity: 0.55; cursor: wait; }
  @media (max-width: 650px) {
    .welcome-shell { grid-template-columns: 1fr; gap: 12px; }
    section { border-left: none; padding: 0; }
  }
</style>
