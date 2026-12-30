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
    projectName.trim() || (locale === 'zh-CN' ? '阿帕编年' : 'Apa Chronicle'),
  );
</script>

<main class="welcome-stage">
  <div class="welcome-inner">
    <header class="hero">
      <div class="emblem-halo">
        <img src="/brand/Emblem.svg" alt="Telysta Camellia" width="52" height="52" />
      </div>
      <div class="wordmark">Telysta</div>
      <p class="subtitle">{copy.appSubtitle}</p>
      <p class="tagline">{copy.welcomeTagline}</p>
    </header>

    <section class="action-grid">
      <article class="launch-card featured">
        <div class="card-icon featured-icon">
          <Icons name="sparkle" size={20} />
        </div>
        <h2>{copy.welcomeDemoTitle}</h2>
        <p>{copy.welcomeDemoDesc}</p>
        <div class="card-footer">
          <Button variant="primary" size="lg" fullWidth disabled={busy} onclick={onLoadDemo}>
            <Icons name="sparkle" size={15} />
            <span>{copy.welcomeDemoBtn}</span>
          </Button>
        </div>
      </article>

      <article class="launch-card">
        <div class="card-icon">
          <Icons name="plus" size={20} />
        </div>
        <h2>{copy.welcomeNewTitle}</h2>
        <p>{copy.welcomeNewDesc}</p>
        <div class="card-input">
          <TextInput
            id="welcome-proj-name"
            label={copy.appName}
            bind:value={projectName}
            placeholder={copy.welcomeNamePlaceholder}
          />
        </div>
        <div class="card-footer">
          <Button
            variant="tinted"
            size="lg"
            fullWidth
            disabled={busy}
            onclick={() => onCreateWithDialog(effectiveName)}
          >
            <Icons name="plus" size={15} />
            <span>{copy.welcomeCreateBtn}</span>
          </Button>
        </div>
      </article>

      <article class="launch-card">
        <div class="card-icon">
          <Icons name="folder" size={20} />
        </div>
        <h2>{copy.welcomeOpenTitle}</h2>
        <p>{copy.welcomeOpenDesc}</p>
        <div class="card-footer">
          <Button
            variant="secondary"
            size="lg"
            fullWidth
            disabled={busy}
            onclick={onOpenWithDialog}
          >
            <Icons name="folder" size={15} />
            <span>{copy.welcomeOpenBtn}</span>
          </Button>
        </div>
      </article>
    </section>

    <section class="manual-box">
      <button type="button" class="manual-toggle" onclick={() => (showManual = !showManual)}>
        <Icons name="code" size={14} />
        <span>{copy.welcomePathFallback}</span>
      </button>
      {#if showManual}
        <div class="manual-row">
          <div class="manual-input">
            <TextInput id="manual-path" label=".telysta" bind:value={manualPath} mono />
          </div>
          <Button
            variant="tinted"
            size="md"
            disabled={busy}
            onclick={() => onCreateAtPath(manualPath, effectiveName)}
          >
            {copy.welcomeNewTitle}
          </Button>
          <Button
            variant="secondary"
            size="md"
            disabled={busy}
            onclick={() => onOpenAtPath(manualPath)}
          >
            {copy.welcomeOpenTitle}
          </Button>
        </div>
      {/if}
    </section>
  </div>
</main>

<style>
  .welcome-stage {
    flex: 1;
    min-height: 0;
    overflow: auto;
    background-color: var(--surface-canvas);
    background-image: var(--surface-atmosphere);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 40px 32px;
  }

  .welcome-inner {
    width: 100%;
    max-width: 980px;
    display: flex;
    flex-direction: column;
    gap: 28px;
  }

  .hero {
    text-align: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }

  .emblem-halo {
    width: 72px;
    height: 72px;
    border-radius: 50%;
    background: var(--surface-elevated);
    border: 1px solid var(--brand-border);
    box-shadow: var(--shadow-sm);
    display: grid;
    place-items: center;
    margin-bottom: 4px;
  }

  .wordmark {
    font-family: var(--font-wordmark);
    font-size: 48px;
    line-height: 1.08;
    color: var(--brand-ink);
    letter-spacing: 0.01em;
  }

  .subtitle {
    margin: 0;
    font-size: 14px;
    font-weight: 500;
    color: var(--ink-secondary);
    letter-spacing: 0.04em;
  }

  .tagline {
    margin: 4px 0 0;
    max-width: 56ch;
    font-size: 13.5px;
    color: var(--ink-muted);
    line-height: 1.65;
  }

  .action-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 18px;
  }

  .launch-card {
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-lg);
    padding: 22px;
    box-shadow: var(--shadow-sm);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .launch-card.featured {
    border-color: var(--brand-border);
    background: linear-gradient(180deg, var(--surface-elevated) 0%, var(--surface-raised) 100%);
    box-shadow: var(--shadow-md);
  }

  .card-icon {
    width: 38px;
    height: 38px;
    border-radius: 10px;
    background: var(--surface-mat);
    color: var(--brand-ink);
    display: grid;
    place-items: center;
  }

  .featured-icon {
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .launch-card h2 {
    margin: 4px 0 0;
    font-family: var(--font-serif);
    font-size: 17px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .launch-card p {
    margin: 0;
    font-size: 13px;
    color: var(--ink-muted);
    line-height: 1.6;
  }

  .card-input {
    margin-top: 4px;
  }

  .card-footer {
    margin-top: auto;
    padding-top: 10px;
  }

  .manual-box {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }

  .manual-toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: none;
    background: transparent;
    color: var(--ink-muted);
    font-family: var(--font-ui);
    font-size: 12px;
    cursor: pointer;
    padding: 4px 8px;
    border-radius: var(--radius-sm);
  }

  .manual-toggle:hover {
    color: var(--brand-ink);
    background: var(--brand-tint);
  }

  .manual-row {
    width: 100%;
    max-width: 760px;
    display: flex;
    align-items: flex-end;
    gap: 10px;
    padding: 14px 16px;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-xs);
  }

  .manual-input {
    flex: 1;
  }

  @media (max-width: 900px) {
    .action-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
