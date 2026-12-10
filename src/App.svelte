<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { anemone } from './lib/stores/anemone.svelte';
  import WorkspaceGrid from './lib/components/WorkspaceGrid.svelte';
  import TitleBar from './lib/components/TitleBar.svelte';
  import TerminalDock from './lib/components/TerminalDock.svelte';
  import SettingsModal from './lib/components/SettingsModal.svelte';
  import AppManifestModal from './lib/components/AppManifestModal.svelte';
  import CreateAppModal from './lib/components/CreateAppModal.svelte';
  import GitHubImportModal from './lib/components/GitHubImportModal.svelte';
  import ControlIcon from './lib/components/ControlIcon.svelte';

  function handleKeydown(e: KeyboardEvent) {
    if (e.ctrlKey && !e.altKey && !e.metaKey && (e.key === '`' || e.code === 'Backquote')) {
      e.preventDefault();
      anemone.toggleTerminalDock();
    }
  }

  onMount(() => {
    window.addEventListener('keydown', handleKeydown, true);
    void anemone.init();
  });

  onDestroy(() => {
    window.removeEventListener('keydown', handleKeydown, true);
    anemone.dispose();
  });
</script>

<div class="anemone-shell">
  <TitleBar />
  <div class="main-area" class:dock-right={anemone.config.terminalDock === 'right'}>
    <WorkspaceGrid />
    <TerminalDock />
  </div>
</div>

{#if anemone.errorBanner}
  <div class="error-toast" role="alert">
    <span>{anemone.errorBanner}</span>
    <button type="button" aria-label={anemone.t('common.dismiss')}
      onclick={() => (anemone.errorBanner = null)}>
      <ControlIcon name="close" />
    </button>
  </div>
{/if}

<SettingsModal />
<AppManifestModal />
<CreateAppModal />
<GitHubImportModal />

<style>
  .anemone-shell {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--bg-canvas);
  }

  .main-area {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .main-area.dock-right {
    flex-direction: row;
  }

  .error-toast {
    position: fixed;
    right: 12px;
    bottom: 12px;
    z-index: 2000;
    background: var(--bg-surface);
    border: 1px solid var(--danger);
    padding: 8px 12px;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: 440px;
    box-shadow: var(--shadow-floating);
    font-size: var(--font-size-sm);
  }

  .error-toast button {
    color: var(--text-secondary);
    font-size: 15px;
  }
</style>
