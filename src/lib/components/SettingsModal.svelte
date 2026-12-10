<script lang="ts">
  import ControlIcon from './ControlIcon.svelte';
  import { api } from '../api';
  import { AVAILABLE_LOCALES } from '../i18n';
  import { anemone } from '../stores/anemone.svelte';
  import type { TerminalDockPosition } from '../types';

  const selectedThemeValue = $derived(
    anemone.activeCustomTheme
      ? `custom:${anemone.activeCustomTheme.id}`
      : anemone.config.theme === 'light'
        ? 'builtin:light'
        : 'builtin:dark'
  );

  function close() {
    anemone.settingsOpen = false;
  }
</script>

{#if anemone.settingsOpen}
  <div
    class="modal-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) close();
    }}
  >
    <div class="modal-panel" role="dialog" aria-modal="true" aria-label={anemone.t('settings.title')}>
      <header class="modal-head">
        <h2>{anemone.t('settings.title')}</h2>
        <button type="button" class="close-x" aria-label={anemone.t('common.dismiss')} onclick={close}><ControlIcon name="close" /></button>
      </header>

      <div class="modal-body">
        <div class="field-group">
          <div class="group-title">{anemone.t('settings.appearance')}</div>

          <label class="row-field">
            <span>{anemone.t('settings.theme')}</span>
            <select
              value={selectedThemeValue}
              onchange={(e) => anemone.selectThemeChoice(e.currentTarget.value)}
            >
              <optgroup label={anemone.t('settings.builtinThemes')}>
                <option value="builtin:dark">{anemone.t('settings.themeDark')}</option>
                <option value="builtin:light">{anemone.t('settings.themeLight')}</option>
              </optgroup>
              {#if anemone.themes.length > 0}
                <optgroup label={anemone.t('settings.customThemes')}>
                  {#each anemone.themes as theme (theme.id)}
                    <option value={`custom:${theme.id}`}>
                      {theme.name} [{theme.style === 'pixel' ? 'Pixel' : 'HD'}]
                    </option>
                  {/each}
                </optgroup>
              {/if}
            </select>
          </label>

          <div class="inline-actions">
            <button
              type="button"
              class="action-btn"
              onclick={() => api.openWorkspaceFolder('themes')}
            >
              <ControlIcon name="folder" />
              {anemone.t('settings.openThemesFolder')}
            </button>
            <button
              type="button"
              class="action-btn"
              onclick={() => anemone.rescan()}
            >
              <ControlIcon name="scan" />
              {anemone.t('settings.refreshThemes')}
            </button>
          </div>
          <p class="helper-note">{anemone.t('settings.themesNote')}</p>

          <label class="row-field">
            <span>{anemone.t('settings.windowGap')}</span>
            <div class="range-control">
              <input
                type="range"
                min="0"
                max="16"
                step="2"
                value={anemone.config.windowGap ?? 6}
                oninput={(e) => {
                  const val = Number(e.currentTarget.value);
                  anemone.config.windowGap = val;
                  document.documentElement.style.setProperty('--window-gap', `${val}px`);
                }}
                onchange={(e) =>
                  anemone.updateConfig({ windowGap: Number(e.currentTarget.value) })}
              />
              <span class="range-value">{anemone.config.windowGap ?? 6}px</span>
            </div>
          </label>

          <label class="row-field">
            <span>{anemone.t('settings.terminalPosition')}</span>
            <select
              value={anemone.config.terminalDock}
              onchange={(e) =>
                anemone.updateConfig({
                  terminalDock: e.currentTarget.value as TerminalDockPosition,
                })}
            >
              <option value="bottom">{anemone.t('settings.terminalBottom')}</option>
              <option value="right">{anemone.t('settings.terminalRight')}</option>
            </select>
          </label>

          <label class="row-field">
            <span>{anemone.t('settings.language')}</span>
            <select
              value={anemone.config.language}
              onchange={(e) => anemone.updateConfig({ language: e.currentTarget.value })}
            >
              {#each AVAILABLE_LOCALES as loc (loc.code)}
                <option value={loc.code}>{loc.label}</option>
              {/each}
            </select>
          </label>
          <p class="helper-note">{anemone.t('settings.languageNote')}</p>
        </div>

        <div class="field-group">
          <div class="group-title">{anemone.t('settings.workspace')}</div>

          <div class="path-box">
            <span class="path-label">{anemone.t('settings.workspacePath')}</span>
            <code class="path-value">{anemone.rootPath}</code>
            <button
              type="button"
              class="action-btn"
              onclick={() => api.openWorkspaceFolder()}
            >
              <ControlIcon name="folder" />
              {anemone.t('settings.openFolder')}
            </button>
          </div>

          <p class="helper-note">{anemone.t('settings.customizationNote')}</p>
        </div>
      </div>

      <footer class="modal-foot">
        <button type="button" class="action-btn primary" onclick={close}>
          <ControlIcon name="check" />
          {anemone.t('settings.close')}
        </button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .modal-panel {
    width: 480px;
    max-width: calc(100vw - 32px);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow-floating);
    display: flex;
    flex-direction: column;
  }

  .modal-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 14px;
    border-bottom: 1px solid var(--border-color);
    background: var(--bg-header);
  }

  .modal-head h2 {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .close-x {
    width: var(--control-size);
    height: var(--control-size);
    font-size: 16px;
    color: var(--text-secondary);
  }

  .close-x:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .modal-body {
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .field-group {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .group-title {
    font-size: var(--font-size-xs);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    border-bottom: 1px solid var(--border-color);
    padding-bottom: 4px;
  }

  .row-field {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: var(--font-size-sm);
  }

  .row-field select {
    min-width: 190px;
  }

  .range-control {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 190px;
  }

  .range-control input[type='range'] {
    flex: 1;
    padding: 0;
    border: none;
    background: transparent;
    accent-color: var(--accent);
    cursor: pointer;
  }

  .range-value {
    min-width: 34px;
    text-align: right;
    font-family: var(--font-mono);
    font-size: var(--font-size-xs);
    color: var(--text-secondary);
  }

  .inline-actions {
    display: flex;
    gap: 6px;
  }

  .path-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .path-label {
    font-size: var(--font-size-sm);
  }

  .path-value {
    padding: 6px 8px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-color);
    font-family: var(--font-mono);
    font-size: 11px;
    word-break: break-all;
    user-select: text;
  }

  .helper-note {
    margin: 0;
    font-size: var(--font-size-xs);
    color: var(--text-muted);
    line-height: 1.4;
  }

  .modal-foot {
    display: flex;
    justify-content: flex-end;
    padding: 10px 14px;
    border-top: 1px solid var(--border-color);
    background: var(--bg-header);
  }

  .action-btn {
    padding: 6px 12px;
    border: 1px solid var(--border-strong);
    background: var(--control-bg);
    font-size: var(--font-size-sm);
    align-self: flex-start;
  }

  .action-btn:hover {
    border-color: var(--accent);
  }

  .action-btn.primary {
    border-color: var(--accent);
    background: var(--accent-muted);
  }
</style>
