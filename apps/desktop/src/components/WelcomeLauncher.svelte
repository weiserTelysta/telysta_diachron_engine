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
  <div class="welcome-shell">
    <!-- Left Editorial Showcase -->
    <section class="editorial-col">
      <div class="brand-header">
        <div class="portrait-frame">
          <img src="/brand/telysta-camellia-avatar.png" alt="Telysta Camellia" />
        </div>
        <div class="brand-titles">
          <div class="wordmark">Telysta</div>
          <p class="subtitle">{copy.appSubtitle}</p>
        </div>
      </div>

      <div class="brand-rule"></div>

      <p class="tagline">{copy.welcomeTagline}</p>

      <ul class="pillars">
        <li>
          <span class="pillar-mark" aria-hidden="true">01</span>
          <span>{copy.welcomePillar1}</span>
        </li>
        <li>
          <span class="pillar-mark" aria-hidden="true">02</span>
          <span>{copy.welcomePillar2}</span>
        </li>
        <li>
          <span class="pillar-mark" aria-hidden="true">03</span>
          <span>{copy.welcomePillar3}</span>
        </li>
      </ul>
    </section>

    <!-- Right Unified Studio Action Sheet -->
    <section class="action-sheet">
      <!-- Featured Quick-Start Demo Row -->
      <button type="button" class="sheet-row demo-row" disabled={busy} onclick={onLoadDemo}>
        <div class="row-copy">
          <div class="row-title-line">
            <span class="demo-dot" aria-hidden="true"></span>
            <h2>{copy.welcomeDemoTitle}</h2>
          </div>
          <p>{copy.welcomeDemoDesc}</p>
        </div>
        <span class="row-cta">
          <span>{copy.welcomeDemoBtn}</span>
          <Icons name="arrowRight" size={15} />
        </span>
      </button>

      <div class="sheet-divider"></div>

      <!-- Create New Project Block -->
      <div class="sheet-block">
        <div class="row-copy">
          <h2>{copy.welcomeNewTitle}</h2>
          <p>{copy.welcomeNewDesc}</p>
        </div>
        <div class="create-inline">
          <div class="create-input">
            <TextInput
              id="welcome-proj-name"
              label={copy.welcomeNameLabel}
              bind:value={projectName}
              placeholder={copy.welcomeNamePlaceholder}
            />
          </div>
          <Button
            variant="primary"
            size="md"
            disabled={busy}
            onclick={() => onCreateWithDialog(effectiveName)}
          >
            <Icons name="plus" size={15} />
            <span>{copy.welcomeCreateBtn}</span>
          </Button>
        </div>
      </div>

      <div class="sheet-divider"></div>

      <!-- Open Existing Project Row -->
      <button type="button" class="sheet-row" disabled={busy} onclick={onOpenWithDialog}>
        <div class="row-copy">
          <h2>{copy.welcomeOpenTitle}</h2>
          <p>{copy.welcomeOpenDesc}</p>
        </div>
        <span class="row-cta muted-cta">
          <span>{copy.welcomeOpenBtn}</span>
          <Icons name="arrowRight" size={15} />
        </span>
      </button>

      <div class="sheet-footer">
        <button type="button" class="manual-toggle" onclick={() => (showManual = !showManual)}>
          <Icons name="code" size={13} />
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
    flex: 1;
    min-height: 0;
    overflow: auto;
    background-color: var(--surface-canvas);
    background-image: var(--surface-atmosphere);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 40px 44px;
  }

  .welcome-shell {
    width: 100%;
    max-width: 1080px;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.08fr);
    gap: 52px;
    align-items: center;
  }

  .editorial-col {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .brand-header {
    display: flex;
    align-items: center;
    gap: 18px;
  }

  .portrait-frame {
    width: 76px;
    height: 76px;
    border-radius: 50%;
    padding: 3px;
    background: var(--surface-elevated);
    border: 1px solid var(--brand-border);
    box-shadow: var(--shadow-sm);
    flex-shrink: 0;
    overflow: hidden;
  }

  .portrait-frame img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    border-radius: 50%;
    display: block;
  }

  .brand-titles {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .wordmark {
    font-family: var(--font-wordmark);
    font-size: 52px;
    line-height: 1;
    color: var(--brand-ink);
  }

  .subtitle {
    margin: 0;
    font-size: 13.5px;
    font-weight: 500;
    color: var(--ink-secondary);
    letter-spacing: 0.03em;
  }

  .brand-rule {
    width: 56px;
    height: 2px;
    background: var(--brand-accent);
    border-radius: 99px;
  }

  .tagline {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 16.5px;
    line-height: 1.75;
    color: var(--ink-primary);
  }

  .pillars {
    list-style: none;
    margin: 4px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .pillars li {
    display: flex;
    align-items: baseline;
    gap: 12px;
    font-size: 13px;
    color: var(--ink-secondary);
    line-height: 1.55;
  }

  .pillar-mark {
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 600;
    color: var(--brand-accent);
    flex-shrink: 0;
  }

  .action-sheet {
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: 16px;
    box-shadow: var(--shadow-md);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .sheet-row {
    width: 100%;
    border: none;
    background: transparent;
    padding: 22px 24px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    text-align: left;
    cursor: pointer;
    font-family: var(--font-ui);
    transition: background-color var(--dur-micro) ease;
  }

  .sheet-row:hover:not(:disabled) {
    background: var(--surface-subtle);
  }

  .demo-row {
    background: linear-gradient(90deg, var(--surface-raised) 0%, var(--surface-elevated) 100%);
  }

  .demo-row:hover:not(:disabled) {
    background: var(--brand-wash);
  }

  .sheet-block {
    padding: 22px 24px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .sheet-divider {
    height: 1px;
    background: var(--hairline-subtle);
  }

  .row-copy {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .row-title-line {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .demo-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--brand-accent);
    flex-shrink: 0;
  }

  .row-copy h2 {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 16.5px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .row-copy p {
    margin: 0;
    font-size: 12.5px;
    color: var(--ink-muted);
    line-height: 1.55;
  }

  .row-cta {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    font-weight: 600;
    color: var(--brand-ink);
    white-space: nowrap;
    flex-shrink: 0;
  }

  .muted-cta {
    color: var(--ink-secondary);
  }

  .sheet-row:hover .muted-cta {
    color: var(--brand-ink);
  }

  .create-inline {
    display: flex;
    align-items: flex-end;
    gap: 10px;
  }

  .create-input {
    flex: 1;
    min-width: 0;
  }

  .sheet-footer {
    background: var(--surface-canvas);
    border-top: 1px solid var(--hairline-subtle);
    padding: 12px 24px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .manual-toggle {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: none;
    background: transparent;
    color: var(--ink-muted);
    font-family: var(--font-ui);
    font-size: 12px;
    cursor: pointer;
    padding: 4px 6px;
    border-radius: var(--radius-sm);
  }

  .manual-toggle:hover {
    color: var(--brand-ink);
    background: var(--brand-tint);
  }

  .manual-row {
    display: flex;
    align-items: flex-end;
    gap: 8px;
    flex-wrap: wrap;
  }

  .manual-input {
    flex: 1;
    min-width: 180px;
  }

  @media (max-width: 920px) {
    .welcome-shell {
      grid-template-columns: 1fr;
      gap: 28px;
    }
  }
</style>
