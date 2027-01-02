<script lang="ts">
  import { tick } from 'svelte';
  import Button from './Button.svelte';
  import Icons from './Icons.svelte';
  import TextInput from './TextInput.svelte';
  import { t, type UiLocale } from '../lib/i18n';
  import { ipc, isTauriRuntime, pickProjectsDirectory } from '../lib/ipc';
  import { createImeGuard } from '../lib/ime';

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
  const inTauri = isTauriRuntime();
  const DIR_STORAGE_KEY = 'telysta:projectsDir';
  const ime = createImeGuard();

  let createModalOpen = $state(false);
  let projectName = $state('');
  let targetDir = $state('');
  let dirLoaded = $state(false);

  // Browser-only non-Tauri fallback (never rendered in desktop app!)
  let devPath = $state('/tmp/telysta_studio.telysta');
  let showDevFallback = $state(false);

  const sanitizedFileStem = $derived.by(() => {
    const raw = projectName.trim() || (locale === 'zh-CN' ? '新语言项目' : 'new-language');
    const cleaned = raw.replace(/[\\/:*?"<>|]+/g, '-').replace(/\s+/g, ' ').trim();
    return cleaned || 'telysta-project';
  });

  const resolvedCreatePath = $derived.by(() => {
    const dir = targetDir.trim().replace(/[\\/]+$/, '');
    if (!dir) return '';
    const sep = dir.includes('\\') ? '\\' : '/';
    return `${dir}${sep}${sanitizedFileStem}.telysta`;
  });

  async function ensureTargetDir() {
    if (dirLoaded) return;
    dirLoaded = true;
    try {
      const saved = typeof localStorage !== 'undefined' ? localStorage.getItem(DIR_STORAGE_KEY) : null;
      if (saved && saved.trim()) {
        targetDir = saved.trim();
        return;
      }
    } catch {
      // ignore storage restrictions
    }
    if (inTauri) {
      try {
        const def = await ipc.defaultProjectsDir();
        if (def && def.trim()) targetDir = def.trim();
      } catch {
        targetDir = '';
      }
    }
  }

  async function openCreateModal() {
    createModalOpen = true;
    await ensureTargetDir();
    await tick();
    const input = document.getElementById('welcome-proj-name') as HTMLInputElement | null;
    input?.focus();
    input?.select();
  }

  function closeCreateModal() {
    if (busy) return;
    createModalOpen = false;
  }

  async function chooseFolder() {
    const picked = await pickProjectsDirectory(
      locale === 'zh-CN' ? '选择项目保存文件夹' : 'Choose project folder',
    );
    if (!picked) return;
    targetDir = picked;
    try {
      localStorage.setItem(DIR_STORAGE_KEY, picked);
    } catch {
      // ignore
    }
  }

  function submitCreate() {
    if (busy) return;
    const name = projectName.trim() || (locale === 'zh-CN' ? '新语言项目' : 'New Language');
    if (resolvedCreatePath) {
      createModalOpen = false;
      onCreateAtPath(resolvedCreatePath, name);
    } else {
      createModalOpen = false;
      onCreateWithDialog(name);
    }
  }

  function handleModalKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      closeCreateModal();
    } else if (event.key === 'Enter' && !ime.shouldIgnoreEnter(event)) {
      event.preventDefault();
      submitCreate();
    }
  }
</script>

<main class="welcome-stage">
  <div class="welcome-shell">
    <header class="brand-col">
      <img src="/brand/Portrait.svg" alt="" width="88" height="88" draggable="false" />
      <h1 class="wordmark">Telysta</h1>
    </header>

    <section class="action-col" aria-label={copy.navSectionWorkspace}>
      <div class="primary-action">
        <Button variant="primary" size="md" fullWidth disabled={busy} onclick={() => void openCreateModal()}>
          <Icons name="plus" size={16} />
          <span>{locale === 'zh-CN' ? '新建项目' : 'New Project'}</span>
        </Button>
      </div>

      <button type="button" class="action-row" disabled={busy} onclick={onOpenWithDialog}>
        <Icons name="folder" size={16} />
        <span>{locale === 'zh-CN' ? '打开已有项目…' : 'Open Project…'}</span>
      </button>

      <button type="button" class="action-row demo-row" disabled={busy} onclick={onLoadDemo}>
        <Icons name="book" size={16} />
        <span>{locale === 'zh-CN' ? '《长域纪年》示例' : 'Long-Reach Chronicles Demo'}</span>
      </button>

      {#if !inTauri}
        <div class="dev-fallback">
          <button
            type="button"
            class="dev-toggle"
            aria-expanded={showDevFallback}
            onclick={() => (showDevFallback = !showDevFallback)}
          >
            {locale === 'zh-CN' ? '浏览器调试路径' : 'Browser debug path'}
          </button>
          {#if showDevFallback}
            <div class="dev-row">
              <TextInput id="manual-path" label=".telysta" bind:value={devPath} mono />
              <div class="dev-btns">
                <Button variant="secondary" size="sm" disabled={busy} onclick={() => onCreateAtPath(devPath, sanitizedFileStem)}>
                  {locale === 'zh-CN' ? '创建' : 'Create'}
                </Button>
                <Button variant="secondary" size="sm" disabled={busy} onclick={() => onOpenAtPath(devPath)}>
                  {locale === 'zh-CN' ? '打开' : 'Open'}
                </Button>
              </div>
            </div>
          {/if}
        </div>
      {/if}
    </section>
  </div>

  {#if createModalOpen}
    <div class="modal-backdrop" role="presentation" onclick={closeCreateModal}>
      <div
        class="create-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="create-dialog-title"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
        onkeydown={handleModalKeydown}
      >
        <div class="dialog-head">
          <h2 id="create-dialog-title">{locale === 'zh-CN' ? '新建项目' : 'New Project'}</h2>
          <button
            type="button"
            class="dialog-close"
            aria-label={locale === 'zh-CN' ? '关闭' : 'Close'}
            onclick={closeCreateModal}
          >
            ×
          </button>
        </div>

        <div class="dialog-body">
          <TextInput
            id="welcome-proj-name"
            label={locale === 'zh-CN' ? '项目名称' : 'Project name'}
            bind:value={projectName}
            placeholder={locale === 'zh-CN' ? '例如：长域纪年' : 'e.g. Long-Reach Chronicle'}
            oncompositionstart={ime.onCompositionStart}
            oncompositionend={ime.onCompositionEnd}
          />

          <div class="location-field">
            <span class="location-label">{locale === 'zh-CN' ? '保存位置' : 'Location'}</span>
            <div class="location-row">
              <span class="location-path" title={resolvedCreatePath || targetDir}>
                {#if targetDir}
                  {targetDir}
                {:else}
                  {locale === 'zh-CN' ? '创建时选择文件夹…' : 'Choose folder on create…'}
                {/if}
              </span>
              {#if inTauri}
                <Button variant="secondary" size="sm" disabled={busy} onclick={() => void chooseFolder()}>
                  {locale === 'zh-CN' ? '更改位置…' : 'Change…'}
                </Button>
              {/if}
            </div>
          </div>
        </div>

        <div class="dialog-foot">
          <Button variant="ghost" size="md" disabled={busy} onclick={closeCreateModal}>
            {locale === 'zh-CN' ? '取消' : 'Cancel'}
          </Button>
          <Button variant="primary" size="md" disabled={busy} onclick={submitCreate}>
            {locale === 'zh-CN' ? '创建项目' : 'Create'}
          </Button>
        </div>
      </div>
    </div>
  {/if}
</main>

<style>
  .welcome-stage {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    padding: 32px 24px;
  }

  .welcome-shell {
    margin: auto;
    display: grid;
    grid-template-columns: 196px minmax(0, 1fr);
    gap: 40px;
    align-items: center;
    width: min(100%, 560px);
  }

  .brand-col {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    user-select: none;
    -webkit-user-select: none;
  }

  .brand-col img {
    pointer-events: none;
  }

  .wordmark {
    margin: 0;
    font: 42px/1.1 var(--font-wordmark);
    color: var(--brand-ink);
    letter-spacing: 0.01em;
    user-select: none;
    -webkit-user-select: none;
  }

  .action-col {
    min-width: 0;
    padding-left: 36px;
    border-left: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .primary-action {
    margin-bottom: 10px;
  }

  .action-row {
    width: 100%;
    height: 40px;
    padding: 0 12px;
    border-radius: var(--radius-sm);
    border: 1px solid transparent;
    background: transparent;
    color: var(--ink-primary);
    font: 500 14px var(--font-ui);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    cursor: pointer;
    transition: background-color var(--dur-micro) ease, color var(--dur-micro) ease, border-color var(--dur-micro) ease;
  }

  .action-row:hover:not(:disabled) {
    background: var(--surface-subtle);
    border-color: var(--hairline-subtle);
    color: var(--brand-ink);
  }

  .action-row:focus-visible {
    outline: 2px solid var(--brand-accent);
    outline-offset: 2px;
  }

  .action-row:disabled {
    opacity: 0.55;
    cursor: wait;
  }

  .dev-fallback {
    margin-top: 12px;
    padding-top: 8px;
    border-top: 1px dashed var(--hairline-subtle);
  }

  .dev-toggle {
    border: 0;
    background: transparent;
    padding: 2px 0;
    font: 12px var(--font-ui);
    color: var(--ink-muted);
    cursor: pointer;
  }

  .dev-row {
    margin-top: 8px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .dev-btns {
    display: flex;
    gap: 8px;
  }

  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: color-mix(in srgb, var(--ink-primary) 24%, transparent);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
  }

  .create-dialog {
    width: min(100%, 420px);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-popover);
    padding: 20px 22px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .dialog-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .dialog-head h2 {
    margin: 0;
    font: 600 16px var(--font-ui);
    color: var(--ink-primary);
  }

  .dialog-close {
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--ink-muted);
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
  }

  .dialog-close:hover {
    background: var(--surface-subtle);
    color: var(--ink-primary);
  }

  .dialog-body {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .location-field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .location-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--ink-secondary);
  }

  .location-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-height: 36px;
    padding: 4px 4px 4px 10px;
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
  }

  .location-path {
    min-width: 0;
    flex: 1;
    font: 12.5px var(--font-mono);
    color: var(--ink-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .dialog-foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding-top: 4px;
  }

  @media (max-width: 620px) {
    .welcome-shell {
      grid-template-columns: 1fr;
      gap: 20px;
    }

    .action-col {
      border-left: none;
      padding-left: 0;
    }
  }
</style>
