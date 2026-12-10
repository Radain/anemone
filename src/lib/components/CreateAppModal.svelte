<script lang="ts">
  import ControlIcon from './ControlIcon.svelte';
  import { anemone } from '../stores/anemone.svelte';

  let folderName = $state('');
  let displayName = $state('');
  let runtime = $state<'web' | 'process'>('web');

  function close() {
    anemone.createAppOpen = false;
    folderName = '';
    displayName = '';
    runtime = 'web';
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const cleanFolder = folderName.trim().toLowerCase().replace(/[^a-z0-9-_]/g, '-');
    const cleanName = displayName.trim() || cleanFolder;
    if (!cleanFolder) return;
    await anemone.createBlankApp(cleanFolder, cleanName, runtime);
    folderName = '';
    displayName = '';
  }
</script>

{#if anemone.createAppOpen}
  <div
    class="modal-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) close();
    }}
  >
    <form class="modal-panel" onsubmit={submit}>
      <header class="modal-head">
        <h2>{anemone.t('create.title')}</h2>
        <button type="button" class="close-x" aria-label={anemone.t('common.dismiss')} onclick={close}><ControlIcon name="close" /></button>
      </header>

      <div class="modal-body">
        <label class="col-field">
          <span>{anemone.t('create.folderName')}</span>
          <input bind:value={folderName} placeholder="my-gallery" required />
        </label>

        <label class="col-field">
          <span>{anemone.t('create.displayName')}</span>
          <input bind:value={displayName} placeholder="My Gallery" required />
        </label>

        <label class="col-field">
          <span>{anemone.t('create.runtime')}</span>
          <select bind:value={runtime}>
            <option value="web">{anemone.t('manifest.runtimeWeb')}</option>
            <option value="process">{anemone.t('manifest.runtimeProcess')}</option>
          </select>
        </label>
      </div>

      <footer class="modal-foot">
        <button type="button" class="action-btn" onclick={close}>
          <ControlIcon name="close" />
          {anemone.t('manifest.cancel')}
        </button>
        <button type="submit" class="action-btn primary">
          <ControlIcon name="app-add" />
          {anemone.t('create.create')}
        </button>
      </footer>
    </form>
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
    width: 400px;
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

  .modal-body {
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .col-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: var(--font-size-xs);
    color: var(--text-secondary);
  }

  .modal-foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 10px 14px;
    border-top: 1px solid var(--border-color);
    background: var(--bg-header);
  }

  .action-btn {
    padding: 6px 12px;
    border: 1px solid var(--border-strong);
    background: var(--control-bg);
    font-size: var(--font-size-sm);
  }

  .action-btn.primary {
    border-color: var(--accent);
    background: var(--accent-muted);
  }
</style>
