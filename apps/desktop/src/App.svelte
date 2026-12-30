<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { t, type EngineInfo, type UiLocale } from './lib/i18n';

  let locale = $state<UiLocale>('zh-CN');
  let info = $state<EngineInfo | null>(null);

  const copy = $derived(t(locale));

  function toggleLocale() {
    locale = locale === 'zh-CN' ? 'en' : 'zh-CN';
  }

  onMount(async () => {
    try {
      info = await invoke<EngineInfo>('engine_info');
    } catch {
      info = { version: '0.2.0-dev (web-preview)', storageFormat: 1, bundledManifestCount: 3 };
    }
  });
</script>

<main class="shell">
  <header class="topbar">
    <div class="brand">
      <img src="/brand/Emblem.svg" alt="Telysta Camellia" width="22" height="22" />
      <span>{copy.appTitle}</span>
      <span class="badge">{copy.offlineBadge}</span>
    </div>
    <button type="button" onclick={toggleLocale}>{copy.localeToggle}</button>
  </header>
  <section class="status">
    {#if info}
      <p>{copy.engineVersion}: <code>{info.version}</code></p>
      <p>{copy.storageFormat}: <code>v{info.storageFormat}</code></p>
      <p>{copy.manifestsLoaded}: <code>{info.bundledManifestCount}</code></p>
    {/if}
  </section>
</main>

<style>
  :global(body) {
    margin: 0;
    background: #16171a;
    color: #e6e7ea;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }
  .shell {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }
  .topbar {
    height: 44px;
    padding: 0 14px;
    background: #24262a;
    border-bottom: 1px solid #363940;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
    font-weight: 600;
  }
  .badge {
    font-size: 11px;
    padding: 2px 7px;
    border-radius: 3px;
    background: #700724;
    color: #fcf7ef;
  }
  button {
    background: #2c2f35;
    color: #e6e7ea;
    border: 1px solid #363940;
    border-radius: 3px;
    padding: 4px 10px;
    cursor: pointer;
  }
  .status {
    padding: 20px;
    font-size: 13px;
  }
</style>
