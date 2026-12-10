<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import logo from '../../../src-tauri/icons/128x128.png';
  import { anemone } from '../stores/anemone.svelte';
  import ControlBar from './ControlBar.svelte';
  import ControlIcon from './ControlIcon.svelte';

  let maximized = $state(false);
  const maximizeLabel = $derived(anemone.t(maximized ? 'titlebar.restore' : 'titlebar.maximize'));

  function reportError(error: unknown) {
    anemone.errorBanner = String(error);
  }

  function runWindowAction(action: 'minimize' | 'toggleMaximize' | 'close') {
    void getCurrentWindow()[action]().catch(reportError);
  }

  onMount(() => {
    const appWindow = getCurrentWindow();
    const refresh = () => {
      void appWindow.isMaximized().then((value) => (maximized = value)).catch(reportError);
    };
    const unlisten = appWindow.onResized(refresh);
    void unlisten.catch(reportError);
    refresh();
    return () => {
      void unlisten.then((stop) => stop(), () => {});
    };
  });
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region>
    <img src={logo} alt="" draggable="false" />
    <span>{anemone.t('appName')}</span>
  </div>

  <ControlBar />

  <div class="window-actions" data-tauri-drag-region>
    <button type="button" aria-label={anemone.t('titlebar.minimize')} title={anemone.t('titlebar.minimize')}
      onclick={() => runWindowAction('minimize')}>
      <ControlIcon name="minus" />
    </button>
    <button type="button" aria-label={maximizeLabel} title={maximizeLabel}
      onclick={() => runWindowAction('toggleMaximize')}>
      <ControlIcon name={maximized ? 'window-restore' : 'window-maximize'} />
    </button>
    <button type="button" class="window-close" aria-label={anemone.t('titlebar.close')} title={anemone.t('titlebar.close')}
      onclick={() => runWindowAction('close')}>
      <ControlIcon name="close" />
    </button>
  </div>
</header>

<style>
  .titlebar {
    --side-min-width: calc(3 * var(--titlebar-action-width));
    display: grid;
    grid-template-columns: minmax(var(--side-min-width), 1fr) minmax(0, max-content)
      minmax(var(--side-min-width), 1fr);
    align-items: stretch;
    height: var(--titlebar-height);
    flex: none;
    background: var(--bg-header);
    border-bottom: 1px solid var(--border-color);
  }

  .brand,
  .window-actions {
    display: flex;
    align-items: center;
  }

  .brand {
    padding-inline: var(--space-sm);
    gap: var(--space-sm);
    font-weight: 600;
  }

  .brand > * {
    pointer-events: none;
  }

  .brand img {
    width: var(--titlebar-logo-size);
    height: var(--titlebar-logo-size);
    flex: none;
  }

  .brand span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .window-actions {
    justify-content: flex-end;
  }

  .window-actions button {
    width: var(--titlebar-action-width);
    height: 100%;
    background: transparent;
  }

  .window-actions button:hover {
    background: var(--control-hover);
  }

  .window-actions .window-close:hover {
    background: var(--danger);
    color: #fff;
  }
</style>
