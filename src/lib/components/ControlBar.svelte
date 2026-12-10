<script lang="ts">
  import { anemone } from '../stores/anemone.svelte';
  import type { AppState, PendingReason } from '../types';
  import AppStatusIcon from './AppStatusIcon.svelte';
  import ControlIcon from './ControlIcon.svelte';
  import ThemePicker from './ThemePicker.svelte';

  const expanded = $derived(anemone.config.barExpanded);
  const hasShortcuts = $derived(anemone.filteredApps.length > 0 || anemone.pendingApps.length > 0);
  const expandAction = $derived(anemone.t(expanded ? 'bar.collapse' : 'bar.expand'));
  let appsButton: HTMLButtonElement;
  let appsMenu: HTMLElement;
  let confirmPendingDelete = $state<string | null>(null);

  function pendingReasonLabel(reason: PendingReason): string {
    if (reason === 'duplicate-id') return anemone.t('pending.reasonDuplicate');
    if (reason === 'invalid-manifest') return anemone.t('pending.reasonInvalid');
    return anemone.t('pending.reasonMissing');
  }

  function appLabel(name: string, state: AppState): string {
    const key = state === 'active' ? 'bar.appOpen' : state === 'idle' ? 'bar.appClosed' : 'bar.background';
    return `${name} · ${anemone.t(key)}`;
  }

  function positionAppsMenu() {
    const bounds = appsButton.getBoundingClientRect();
    appsMenu.style.setProperty('--popover-x', `${bounds.left}px`);
    appsMenu.style.setProperty('--popover-y', `${bounds.bottom}px`);
  }
</script>

<svelte:window onresize={positionAppsMenu} />

<nav class="workspace-controls" aria-label={anemone.t('bar.controls')}>
  <div class="primary-controls">
    <ThemePicker />
    <button type="button" class="floating-control" title={anemone.t('bar.apps')}
      aria-label={anemone.t('bar.apps')} popovertarget="workspace-apps" bind:this={appsButton}>
      <ControlIcon name="apps" />
    </button>
    <button type="button" class="floating-control" title={anemone.t('bar.scan')}
      aria-label={anemone.t('bar.scan')} onclick={() => anemone.rescan()}>
      <ControlIcon name="scan" />
    </button>
    <button type="button" class="floating-control" title={anemone.t('bar.newApp')}
      aria-label={anemone.t('bar.newApp')} onclick={() => (anemone.createAppOpen = true)}>
      <ControlIcon name="app-add" />
    </button>
    <button type="button" class="floating-control" title={anemone.t('bar.import')}
      aria-label={anemone.t('bar.import')} onclick={() => anemone.importFolder()}>
      <ControlIcon name="import" />
    </button>
    <button type="button" class="floating-control" title={anemone.t('bar.githubImport')}
      aria-label={anemone.t('bar.githubImport')} onclick={() => (anemone.githubImportOpen = true)}>
      <ControlIcon name="download" />
    </button>
    <button type="button" class="floating-control" aria-pressed={anemone.terminalOpen}
      title={`${anemone.t('bar.terminal')} (Ctrl+\`)`} aria-label={anemone.t('bar.terminal')}
      onclick={() => anemone.toggleTerminalDock()}>
      <ControlIcon name="terminal" />
    </button>
    <button type="button" class="floating-control" title={anemone.t('bar.settings')}
      aria-label={anemone.t('bar.settings')} onclick={() => (anemone.settingsOpen = true)}>
      <ControlIcon name="settings" />
    </button>
    {#if hasShortcuts}
      <button type="button" class="floating-control" title={expandAction} aria-label={expandAction}
        aria-expanded={expanded} aria-controls="workspace-shortcuts" onclick={() => anemone.toggleBarExpanded()}>
        <ControlIcon name={expanded ? 'left' : 'right'} />
      </button>
    {/if}
  </div>

  <div class="shortcuts" id="workspace-shortcuts" hidden={!expanded || !hasShortcuts}>
    {#each anemone.filteredApps as app (app.manifest.id)}
      {@const state = anemone.getAppState(app.manifest.id)}
      {@const label = appLabel(app.manifest.name, state)}
      <button type="button" class="floating-control app-shortcut" title={label} aria-label={label}
        onclick={() => anemone.openApp(app)}>
        <span aria-hidden="true">{Array.from(app.manifest.name).slice(0, 2).join('').toUpperCase()}</span>
        <span class="shortcut-status"><AppStatusIcon {state} /></span>
      </button>
    {/each}
    {#if anemone.pendingApps.length}
      <button type="button" class="floating-control pending" title={anemone.t('bar.pending')}
        aria-label={anemone.t('bar.pending')} onclick={() => appsButton.click()}>
        <ControlIcon name="review" />
      </button>
    {/if}
  </div>

  <section id="workspace-apps" class="apps-menu floating-popover" popover="auto"
    aria-labelledby="workspace-apps-title" bind:this={appsMenu} onbeforetoggle={positionAppsMenu}>
    <h2 id="workspace-apps-title">{anemone.t('bar.apps')}</h2>

    {#if anemone.allTags.length || anemone.selectedTag}
      <div class="tags">
        {#each [null, ...anemone.allTags] as tag (tag)}
          <button type="button" aria-pressed={anemone.selectedTag === tag}
            onclick={() => (anemone.selectedTag = anemone.selectedTag === tag ? null : tag)}>
            <ControlIcon name="check" />
            {tag ?? anemone.t('bar.allTags')}
          </button>
        {/each}
      </div>
    {/if}

    {#if !anemone.apps.length}
      <p>{anemone.t('bar.noApps')}</p>
    {:else if !anemone.filteredApps.length}
      <p role="status">{anemone.t('bar.noMatchingApps')}</p>
      <button type="button" onclick={() => (anemone.selectedTag = null)}>
        <ControlIcon name="filter-clear" />
        {anemone.t('bar.clearTag')}
      </button>
    {/if}

    {#each anemone.filteredApps as app (app.manifest.id)}
      {@const state = anemone.getAppState(app.manifest.id)}
      {@const label = appLabel(app.manifest.name, state)}
      <div class="menu-row">
        <button type="button" title={label} aria-label={label}
          onclick={() => { appsMenu.hidePopover(); void anemone.openApp(app); }}>
          <AppStatusIcon {state} />
          <span>{app.manifest.name}</span>
        </button>
        <button type="button" title={anemone.t('bar.configureApp')}
          aria-label={`${anemone.t('bar.configureApp')}: ${app.manifest.name}`}
          onclick={() => { appsMenu.hidePopover(); anemone.openAppConfig(app); }}>
          <ControlIcon name="more" />
        </button>
      </div>
    {/each}

    {#if anemone.pendingApps.length}
      <h3>{anemone.t('bar.pending')}</h3>
      {#each anemone.pendingApps as pending (pending.folderName)}
        {@const confirming = confirmPendingDelete === pending.folderName}
        <div class="menu-row">
          <button type="button" title={pendingReasonLabel(pending.reason)}
            onclick={() => { confirmPendingDelete = null; appsMenu.hidePopover(); anemone.openPendingReview(pending); }}>
            <ControlIcon name="review" />
            <span>{pending.folderName} · {pendingReasonLabel(pending.reason)}</span>
          </button>
          <button
            type="button"
            class:danger-confirm={confirming}
            title={anemone.t(confirming ? 'bar.deleteConfirm' : 'bar.deletePending')}
            aria-label={`${anemone.t(confirming ? 'bar.deleteConfirm' : 'bar.deletePending')}: ${pending.folderName}`}
            onclick={() => {
              if (confirming) {
                confirmPendingDelete = null;
                void anemone.deleteAppFolder(pending.folderName);
              } else {
                confirmPendingDelete = pending.folderName;
              }
            }}
          >
            <ControlIcon name={confirming ? 'check' : 'trash'} />
          </button>
        </div>
      {/each}
    {/if}

    {#if anemone.backgroundWindows.length}
      <h3>{anemone.t('bar.background')}</h3>
      {#each anemone.backgroundWindows as win (win.uid)}
        <div class="menu-row">
          <button type="button" aria-label={`${anemone.t('bar.restore')}: ${win.title}`}
            onclick={() => { appsMenu.hidePopover(); anemone.restoreFromBackground(win.uid); }}>
            <AppStatusIcon state="background" />
            <span>{win.title}</span>
          </button>
          <button type="button" title={anemone.t('bar.stop')}
            aria-label={`${anemone.t('bar.stop')}: ${win.title}`}
            onclick={() => anemone.closeWindow(win.uid)}>
            <ControlIcon name="close" />
          </button>
        </div>
      {/each}
    {/if}
  </section>
</nav>

<style>
  .workspace-controls {
    display: flex;
    align-items: center;
    justify-content: safe center;
    gap: var(--floating-control-gap);
    overflow: auto;
    scrollbar-width: none;
    min-width: 0;
  }

  .primary-controls,
  .shortcuts {
    display: flex;
    align-items: center;
    gap: var(--floating-control-gap);
    padding: var(--capsule-padding);
    border-radius: var(--control-radius);
    background: var(--capsule-bg);
    border: 1px solid var(--capsule-border);
    backdrop-filter: blur(10px);
    min-width: 0;
    min-height: 0;
    overflow: auto;
    scrollbar-width: none;
  }

  .primary-controls {
    flex: 0 0 auto;
  }

  .shortcuts {
    flex: 0 1 auto;
    min-width: var(--shortcut-group-min-size);
  }

  .shortcuts[hidden] {
    display: none;
  }

  .app-shortcut {
    position: relative;
    font-weight: 600;
  }

  .shortcut-status {
    position: absolute;
    inset: auto var(--floating-status-inset) var(--floating-status-inset) auto;
    display: flex;
  }

  .shortcut-status :global(.app-status) {
    width: var(--rail-status-size);
    height: var(--rail-status-size);
  }

  .pending {
    color: var(--warning);
  }

  .danger-confirm {
    color: var(--danger);
    border-color: var(--danger);
  }

  .apps-menu {
    width: min(var(--app-picker-width), calc(100vw - var(--space-md)));
    left: clamp(var(--space-sm), calc(var(--popover-x) + var(--space-sm)),
      calc(100vw - var(--app-picker-width) - var(--space-sm)));
  }

  .tags,
  .menu-row {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  h2,
  h3,
  p {
    font-size: var(--font-size-sm);
  }

  h3,
  p {
    color: var(--text-secondary);
  }

  .tags {
    flex-wrap: wrap;
    margin-bottom: var(--space-sm);
  }

  .tags button[aria-pressed='false'] :global(svg) {
    visibility: hidden;
  }

  .menu-row + .menu-row {
    margin-top: var(--space-xs);
  }

  .menu-row button:first-child {
    flex: 1;
    min-width: 0;
    justify-content: flex-start;
  }

  .menu-row span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
