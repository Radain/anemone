<script lang="ts">
  import ControlIcon from './ControlIcon.svelte';
  import { api } from '../api';
  import { anemone } from '../stores/anemone.svelte';
  import type { GitHubBranchInfo } from '../types';

  const OFFICIAL_REPO = 'Radain/anemone-apps';

  let repoInput = $state(OFFICIAL_REPO);
  let directBranch = $state('');
  let branches = $state<GitHubBranchInfo[]>([]);
  let loadedRepoLabel = $state('');
  let loadingBranches = $state(false);
  let installingBranch = $state<string | null>(null);
  let statusError = $state<string | null>(null);
  let installedFolders = $state<Record<string, string>>({});

  let wasOpen = false;

  $effect(() => {
    const open = anemone.githubImportOpen;
    if (open && !wasOpen) {
      statusError = null;
      if (!loadedRepoLabel) {
        void loadBranches();
      }
    }
    wasOpen = open;
  });

  function isBranchInstalled(branchName: string): boolean {
    if (installedFolders[branchName]) return true;
    const lower = branchName.toLowerCase();
    return (
      anemone.apps.some(
        (a) => a.folderName.toLowerCase() === lower || a.manifest.id.toLowerCase() === lower
      ) || anemone.pendingApps.some((p) => p.folderName.toLowerCase() === lower)
    );
  }

  async function loadBranches(): Promise<void> {
    const query = repoInput.trim();
    if (!query) return;
    loadingBranches = true;
    statusError = null;
    try {
      const res = await api.listGitHubRepoBranches(query);
      loadedRepoLabel = `${res.owner}/${res.repo}`;
      branches = res.branches;
      if (res.requestedBranch) {
        directBranch = res.requestedBranch;
      }
    } catch (err) {
      branches = [];
      loadedRepoLabel = '';
      statusError = String(err);
    } finally {
      loadingBranches = false;
    }
  }

  async function installBranch(branchName?: string): Promise<void> {
    const targetBranch = (branchName ?? directBranch).trim();
    const key = targetBranch || '__default__';
    installingBranch = key;
    statusError = null;
    try {
      const folder = await anemone.importFromGitHub(
        repoInput.trim(),
        targetBranch || undefined
      );
      installedFolders = { ...installedFolders, [targetBranch || folder]: folder };
    } catch (err) {
      statusError = String(err);
    } finally {
      installingBranch = null;
    }
  }

  function selectOfficial(): void {
    repoInput = OFFICIAL_REPO;
    directBranch = '';
    void loadBranches();
  }

  function close(): void {
    anemone.githubImportOpen = false;
  }
</script>

{#if anemone.githubImportOpen}
  <div
    class="modal-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) close();
    }}
  >
    <div
      class="modal-panel"
      role="dialog"
      aria-modal="true"
      aria-label={anemone.t('github.title')}
    >
      <header class="modal-head">
        <h2>{anemone.t('github.title')}</h2>
        <button
          type="button"
          class="close-x"
          aria-label={anemone.t('common.dismiss')}
          onclick={close}
        >
          <ControlIcon name="close" />
        </button>
      </header>

      <div class="modal-body">
        <p class="intro-note">{anemone.t('github.subtitle')}</p>

        <form
          class="repo-form"
          onsubmit={(e) => {
            e.preventDefault();
            void loadBranches();
          }}
        >
          <label class="field-label" for="gh-repo-input">
            {anemone.t('github.repoLabel')}
          </label>
          <div class="input-row">
            <input
              id="gh-repo-input"
              type="text"
              bind:value={repoInput}
              placeholder={OFFICIAL_REPO}
              spellcheck="false"
            />
            <button type="submit" class="action-btn primary" disabled={loadingBranches}>
              <ControlIcon name="scan" />
              {anemone.t('github.loadBranches')}
            </button>
          </div>
          <div class="quick-row">
            <button
              type="button"
              class="mini-btn"
              onclick={selectOfficial}
              disabled={loadingBranches}
            >
              <ControlIcon name="git-branch" />
              {anemone.t('github.officialBtn')} ({OFFICIAL_REPO})
            </button>
          </div>
        </form>

        {#if statusError}
          <div class="error-box" role="alert">{statusError}</div>
        {/if}

        <div class="branches-section">
          <div class="section-head">
            <span>
              {anemone.t('github.branchesTitle')}
              {#if loadedRepoLabel}
                <code>{loadedRepoLabel}</code>
              {/if}
            </span>
          </div>

          {#if loadingBranches}
            <p class="empty-note">{anemone.t('github.loading')}</p>
          {:else if branches.length === 0}
            <p class="empty-note">{anemone.t('github.noBranches')}</p>
          {:else}
            <ul class="branch-list">
              {#each branches as branch (branch.name)}
                {@const installed = isBranchInstalled(branch.name)}
                {@const busy = installingBranch === branch.name}
                <li class="branch-row">
                  <div class="branch-meta">
                    <ControlIcon name="git-branch" />
                    <span class="branch-name">{branch.name}</span>
                    {#if branch.isDefault}
                      <span class="badge">{anemone.t('github.defaultBranch')}</span>
                    {/if}
                  </div>
                  <button
                    type="button"
                    class="action-btn"
                    class:primary={!branch.isDefault && !installed}
                    disabled={installingBranch !== null}
                    onclick={() => void installBranch(branch.name)}
                  >
                    <ControlIcon name={installed ? 'check' : 'download'} />
                    {#if busy}
                      {anemone.t('github.installing')}
                    {:else if installed}
                      {anemone.t('github.installed')}
                    {:else}
                      {anemone.t('github.install')}
                    {/if}
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </div>

        <form
          class="direct-form"
          onsubmit={(e) => {
            e.preventDefault();
            void installBranch();
          }}
        >
          <label class="field-label" for="gh-branch-input">
            {anemone.t('github.directBranchLabel')}
          </label>
          <div class="input-row">
            <input
              id="gh-branch-input"
              type="text"
              bind:value={directBranch}
              placeholder="marin-elefan"
              spellcheck="false"
            />
            <button
              type="submit"
              class="action-btn"
              disabled={installingBranch !== null || !repoInput.trim()}
            >
              <ControlIcon name="download" />
              {installingBranch !== null
                ? anemone.t('github.installing')
                : anemone.t('github.install')}
            </button>
          </div>
        </form>

        <p class="helper-note">{anemone.t('github.tip')}</p>
      </div>

      <footer class="modal-foot">
        <button type="button" class="action-btn" onclick={close}>
          {anemone.t('github.close')}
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
    width: 540px;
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

  .close-x:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .modal-body {
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    overflow-y: auto;
  }

  .intro-note {
    margin: 0;
    font-size: var(--font-size-sm);
    color: var(--text-secondary);
    line-height: 1.4;
  }

  .repo-form,
  .direct-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .field-label {
    font-size: var(--font-size-xs);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .input-row {
    display: flex;
    gap: 6px;
  }

  .input-row input {
    flex: 1;
    min-width: 0;
    font-family: var(--font-mono);
    font-size: var(--font-size-sm);
  }

  .quick-row {
    display: flex;
    gap: 6px;
  }

  .mini-btn {
    padding: 4px 8px;
    border: 1px solid var(--border-color);
    background: var(--bg-canvas);
    color: var(--text-secondary);
    font-size: var(--font-size-xs);
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .mini-btn:hover {
    border-color: var(--accent);
    color: var(--text-primary);
  }

  .error-box {
    padding: 8px 10px;
    border: 1px solid var(--danger);
    background: rgba(220, 60, 60, 0.1);
    color: var(--text-primary);
    font-size: var(--font-size-xs);
    line-height: 1.4;
    word-break: break-word;
  }

  .branches-section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .section-head {
    font-size: var(--font-size-xs);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
    border-bottom: 1px solid var(--border-color);
    padding-bottom: 4px;
  }

  .section-head code {
    margin-left: 6px;
    text-transform: none;
    font-family: var(--font-mono);
    color: var(--text-secondary);
  }

  .branch-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 210px;
    overflow-y: auto;
  }

  .branch-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 6px 8px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-color);
  }

  .branch-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .branch-name {
    font-family: var(--font-mono);
    font-size: var(--font-size-sm);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .badge {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    padding: 2px 5px;
    border: 1px solid var(--border-color);
    color: var(--text-muted);
  }

  .empty-note,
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
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }

  .action-btn:hover:not(:disabled) {
    border-color: var(--accent);
  }

  .action-btn.primary {
    border-color: var(--accent);
    background: var(--accent-muted);
  }

  .action-btn:disabled {
    opacity: 0.55;
    cursor: default;
  }
</style>
