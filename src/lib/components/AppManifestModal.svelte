<script lang="ts">
  import ControlIcon from './ControlIcon.svelte';
  import { anemone } from '../stores/anemone.svelte';
  import type { AppManifest, AppRuntime, FolderAccess } from '../types';

  let id = $state('');
  let name = $state('');
  let description = $state('');
  let tagsText = $state('');
  let runtime = $state<AppRuntime>('web');
  let entry = $state('index.html');
  let command = $state('');
  let portText = $state('');
  let mode = $state<'web' | 'console'>('console');
  let allowBackground = $state(true);
  let folders = $state<Array<{ path: string; access: FolderAccess }>>([]);
  let confirmDelete = $state(false);

  $effect(() => {
    const editing = anemone.editingManifest;
    if (!editing) return;
    confirmDelete = false;
    const m = editing.manifest;
    id = m.id;
    name = m.name;
    description = m.description ?? '';
    tagsText = (m.tags ?? []).join(', ');
    runtime = m.runtime;
    entry = m.entry ?? 'index.html';
    command = m.command ?? '';
    portText = m.port ? String(m.port) : '';
    mode = m.mode === 'web' ? 'web' : 'console';
    allowBackground = m.allowBackground ?? true;
    folders = (m.permissions?.folders ?? []).map((f) => ({ ...f }));
  });

  function close() {
    anemone.editingManifest = null;
  }

  function addFolderPerm() {
    const editing = anemone.editingManifest;
    const fallback = editing ? `data/${editing.folderName}` : 'shared';
    folders = [...folders, { path: fallback, access: 'read-write' }];
  }

  function removeFolderPerm(index: number) {
    folders = folders.filter((_, i) => i !== index);
  }

  async function handleSave(e: SubmitEvent) {
    e.preventDefault();
    const editing = anemone.editingManifest;
    if (!editing) return;

    const parsedPort = portText.trim() ? Number(portText.trim()) : null;
    const cleanTags = tagsText
      .split(',')
      .map((t) => t.trim())
      .filter(Boolean);

    const manifest: AppManifest = {
      id: id.trim(),
      name: name.trim(),
      version: editing.manifest.version || '0.1.0',
      description: description.trim(),
      tags: cleanTags,
      runtime,
      entry: runtime === 'web' ? entry.trim() || 'index.html' : null,
      command: runtime === 'process' ? command.trim() || null : null,
      port: runtime === 'process' && parsedPort && Number.isFinite(parsedPort) ? parsedPort : null,
      mode: runtime === 'process' ? mode : null,
      allowBackground,
      permissions: {
        folders: folders
          .map((f) => ({ path: f.path.trim(), access: f.access }))
          .filter((f) => f.path.length > 0),
      },
    };

    await anemone.saveManifest(editing.folderName, manifest);
  }
</script>

{#if anemone.editingManifest}
  <div
    class="modal-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) close();
    }}
  >
    <form class="modal-panel" onsubmit={handleSave}>
      <header class="modal-head">
        <h2>
          {anemone.editingManifest.isNew
            ? anemone.t('manifest.titleNew')
            : anemone.t('manifest.titleEdit')}
        </h2>
        <button type="button" class="close-x" aria-label={anemone.t('common.dismiss')} onclick={close}><ControlIcon name="close" /></button>
      </header>

      <div class="modal-body">
        <div class="folder-tag">
          <span>{anemone.t('manifest.folder')}:</span>
          <code>apps/{anemone.editingManifest.folderName}</code>
        </div>

        <div class="grid-two">
          <label class="col-field">
            <span>{anemone.t('manifest.id')}</span>
            <input bind:value={id} required />
          </label>
          <label class="col-field">
            <span>{anemone.t('manifest.name')}</span>
            <input bind:value={name} required />
          </label>
        </div>

        <label class="col-field">
          <span>{anemone.t('manifest.description')}</span>
          <input bind:value={description} />
        </label>

        <label class="col-field">
          <span>{anemone.t('manifest.tags')}</span>
          <input bind:value={tagsText} placeholder="tools, media, local" />
        </label>

        <label class="col-field">
          <span>{anemone.t('manifest.runtime')}</span>
          <select bind:value={runtime}>
            <option value="web">{anemone.t('manifest.runtimeWeb')}</option>
            <option value="process">{anemone.t('manifest.runtimeProcess')}</option>
          </select>
        </label>

        {#if runtime === 'web'}
          <label class="col-field">
            <span>{anemone.t('manifest.entry')}</span>
            <input bind:value={entry} placeholder="index.html" />
          </label>
        {:else}
          <label class="col-field">
            <span>{anemone.t('manifest.command')}</span>
            <input bind:value={command} placeholder="python app.py / npm run dev" required />
          </label>
          <div class="grid-two">
            <label class="col-field">
              <span>{anemone.t('manifest.port')}</span>
              <input bind:value={portText} type="number" min="1" max="65535" placeholder="3000" />
            </label>
            <label class="col-field">
              <span>{anemone.t('manifest.mode')}</span>
              <select bind:value={mode}>
                <option value="web">{anemone.t('manifest.modeWeb')}</option>
                <option value="console">{anemone.t('manifest.modeConsole')}</option>
              </select>
            </label>
          </div>
        {/if}

        <label class="check-field">
          <input type="checkbox" bind:checked={allowBackground} />
          <span>{anemone.t('manifest.allowBackground')}</span>
        </label>

        <div class="perms-block">
          <div class="perms-head">
            <span>{anemone.t('manifest.permissions')}</span>
            <button type="button" class="mini-btn" onclick={addFolderPerm}>
              <ControlIcon name="folder" />
              {anemone.t('manifest.addFolder')}
            </button>
          </div>
          {#each folders as perm, idx (idx)}
            <div class="perm-row">
              <input bind:value={perm.path} placeholder="data/my-app or shared" />
              <select bind:value={perm.access}>
                <option value="read">{anemone.t('manifest.readOnly')}</option>
                <option value="read-write">{anemone.t('manifest.readWrite')}</option>
              </select>
              <button type="button" class="mini-btn" aria-label={anemone.t('manifest.remove')}
                title={anemone.t('manifest.remove')} onclick={() => removeFolderPerm(idx)}>
                <ControlIcon name="minus" />
              </button>
            </div>
          {/each}
        </div>
      </div>

      <footer class="modal-foot">
        <button
          type="button"
          class="action-btn danger-btn"
          onclick={() => {
            if (!anemone.editingManifest) return;
            if (confirmDelete) {
              void anemone.deleteAppFolder(anemone.editingManifest.folderName);
            } else {
              confirmDelete = true;
            }
          }}
        >
          <ControlIcon name={confirmDelete ? 'check' : 'trash'} />
          {anemone.t(confirmDelete ? 'manifest.deleteConfirm' : 'manifest.delete')}
        </button>
        <div class="foot-spacer"></div>
        <button type="button" class="action-btn" onclick={close}>
          <ControlIcon name="close" />
          {anemone.t('manifest.cancel')}
        </button>
        <button type="submit" class="action-btn primary">
          <ControlIcon name="save" />
          {anemone.t('manifest.save')}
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
    width: 520px;
    max-width: calc(100vw - 32px);
    max-height: calc(100vh - 48px);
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
    overflow-y: auto;
  }

  .folder-tag {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--font-size-xs);
    color: var(--text-muted);
  }

  .folder-tag code {
    font-family: var(--font-mono);
    color: var(--text-primary);
    background: var(--bg-canvas);
    padding: 2px 6px;
    border: 1px solid var(--border-color);
  }

  .grid-two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .col-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: var(--font-size-xs);
    color: var(--text-secondary);
  }

  .check-field {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--font-size-sm);
    margin-top: 2px;
  }

  .perms-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 8px;
    border-top: 1px solid var(--border-color);
  }

  .perms-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: var(--font-size-xs);
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .perm-row {
    display: grid;
    grid-template-columns: 1fr 120px 28px;
    gap: 6px;
  }

  .mini-btn {
    border: 1px solid var(--border-color);
    background: var(--control-bg);
    padding: 2px 8px;
    font-size: 11px;
  }

  .mini-btn:hover {
    border-color: var(--accent);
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

  .action-btn.danger-btn {
    border-color: var(--danger);
    color: var(--danger);
  }

  .foot-spacer {
    flex: 1;
  }
</style>
