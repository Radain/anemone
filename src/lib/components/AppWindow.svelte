<script lang="ts">
  import { anemone } from '../stores/anemone.svelte';
  import type { WorkspaceWindow } from '../types';
  import ControlIcon from './ControlIcon.svelte';

  interface Props {
    win: WorkspaceWindow;
    tiledStyle?: string;
    getBounds: () => { width: number; height: number };
  }

  let { win, tiledStyle = '', getBounds }: Props = $props();

  let iframeEl: HTMLIFrameElement | null = $state(null);

  const regApp = $derived(anemone.getAppById(win.appId));
  const manifest = $derived(regApp?.manifest);
  const procStatus = $derived(anemone.runningProcesses[win.appId]);
  const logs = $derived(anemone.procLogs[win.appId] ?? []);
  const isActive = $derived(anemone.activeWindowUid === win.uid);
  const canBackground = $derived(manifest?.allowBackground ?? true);
  const isProcess = $derived(manifest?.runtime === 'process');
  const hasWebPort = $derived(isProcess && !!manifest?.port && manifest?.mode !== 'console');
  const isDragSource = $derived(anemone.tileDrag?.sourceUid === win.uid);
  const isDropTarget = $derived(anemone.tileDrag?.targetUid === win.uid);

  const iframeSrc = $derived.by(() => {
    if (!manifest) return '';
    if (manifest.runtime === 'web') {
      const rawEntry = (manifest.entry || 'index.html').replace(/\\/g, '/');
      const encodedEntry = rawEntry
        .split('/')
        .filter((s) => s.length > 0)
        .map((s) => encodeURIComponent(s))
        .join('/');
      return `${anemone.serverUrl}/app/${encodeURIComponent(manifest.id)}/${encodedEntry || 'index.html'}?_r=${win.reloadKey}`;
    }
    if (hasWebPort && manifest.port) {
      return `http://127.0.0.1:${manifest.port}/?anemoneAppId=${encodeURIComponent(manifest.id)}&_r=${win.reloadKey}`;
    }
    return '';
  });

  $effect(() => {
    anemone.registerIframe(win.uid, iframeEl);
    return () => anemone.registerIframe(win.uid, null);
  });

  const windowStyle = $derived.by(() => {
    if (win.background) return 'display: none;';
    if (win.mode === 'tiled') {
      return `${tiledStyle} z-index: 1;`;
    }
    return `left: ${win.rect.x}px; top: ${win.rect.y}px; width: ${win.rect.width}px; height: ${win.rect.height}px; z-index: ${win.zIndex};`;
  });

  function startWindowDrag(e: PointerEvent) {
    if (e.button !== 0 || !e.isPrimary) return;
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    anemone.focusWindow(win.uid);

    const startX = e.clientX;
    const startY = e.clientY;

    if (win.mode === 'tiled') {
      let dragging = false;

      const onMove = (ev: PointerEvent) => {
        if (ev.pointerId !== e.pointerId) return;
        const dx = ev.clientX - startX;
        const dy = ev.clientY - startY;
        if (!dragging) {
          if (Math.hypot(dx, dy) <= 6) return;
          dragging = true;
          anemone.isInteracting = true;
          anemone.tileDrag = { sourceUid: win.uid, targetUid: null };
        }

        const els = document.elementsFromPoint(ev.clientX, ev.clientY);
        let foundTarget: string | null = null;
        for (const el of els) {
          const tileSection =
            el instanceof HTMLElement ? el.closest<HTMLElement>('[data-win-mode="tiled"]') : null;
          const uid = tileSection?.dataset.winUid;
          if (uid && uid !== win.uid) {
            foundTarget = uid;
            break;
          }
        }
        if (anemone.tileDrag) {
          anemone.tileDrag = { sourceUid: win.uid, targetUid: foundTarget };
        }
      };

      const finish = (ev: PointerEvent) => {
        if (ev.pointerId !== e.pointerId) return;
        if (ev.type === 'pointerup' && dragging && anemone.tileDrag?.targetUid) {
          anemone.swapTiledWindows(win.uid, anemone.tileDrag.targetUid);
        }
        anemone.tileDrag = null;
        anemone.isInteracting = false;
        window.removeEventListener('pointermove', onMove);
        window.removeEventListener('pointerup', finish);
        window.removeEventListener('pointercancel', finish);
      };

      window.addEventListener('pointermove', onMove);
      window.addEventListener('pointerup', finish);
      window.addEventListener('pointercancel', finish);
      return;
    }

    // Floating drag stays within the canvas bounds.
    const startRect = { ...win.rect };
    anemone.isInteracting = true;

    const onMove = (ev: PointerEvent) => {
      if (ev.pointerId !== e.pointerId) return;
      const bounds = getBounds();
      const dx = ev.clientX - startX;
      const dy = ev.clientY - startY;
      const nextX = Math.max(0, Math.min(bounds.width - startRect.width, startRect.x + dx));
      const nextY = Math.max(0, Math.min(bounds.height - startRect.height, startRect.y + dy));
      anemone.updateFloatingRect(win.uid, {
        ...startRect,
        x: Math.round(nextX),
        y: Math.round(nextY),
      });
    };

    const finish = (ev: PointerEvent) => {
      if (ev.pointerId !== e.pointerId) return;
      anemone.isInteracting = false;
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', finish);
      window.removeEventListener('pointercancel', finish);
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', finish);
    window.addEventListener('pointercancel', finish);
  }

  function startResize(dir: string, e: PointerEvent) {
    if (win.mode !== 'floating') return;
    e.preventDefault();
    e.stopPropagation();
    anemone.focusWindow(win.uid);

    const startX = e.clientX;
    const startY = e.clientY;
    const startRect = { ...win.rect };
    const minW = 260;
    const minH = 180;
    anemone.isInteracting = true;

    const onMove = (ev: PointerEvent) => {
      const bounds = getBounds();
      const dx = ev.clientX - startX;
      const dy = ev.clientY - startY;

      let { x, y, width, height } = startRect;

      if (dir.includes('e')) {
        width = Math.max(minW, Math.min(bounds.width - x, startRect.width + dx));
      }
      if (dir.includes('s')) {
        height = Math.max(minH, Math.min(bounds.height - y, startRect.height + dy));
      }
      if (dir.includes('w')) {
        const maxLeft = startRect.x + startRect.width - minW;
        x = Math.max(0, Math.min(maxLeft, startRect.x + dx));
        width = startRect.x + startRect.width - x;
      }
      if (dir.includes('n')) {
        const maxTop = startRect.y + startRect.height - minH;
        y = Math.max(0, Math.min(maxTop, startRect.y + dy));
        height = startRect.y + startRect.height - y;
      }

      anemone.updateFloatingRect(win.uid, {
        x: Math.round(x),
        y: Math.round(y),
        width: Math.round(width),
        height: Math.round(height),
      });
    };

    const onUp = () => {
      anemone.isInteracting = false;
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }
</script>

<section
  class="anemone-window"
  class:floating={win.mode === 'floating'}
  class:active={isActive}
  class:drag-source={isDragSource}
  class:drop-target={isDropTarget}
  data-win-uid={win.uid}
  data-win-mode={win.mode}
  role="group"
  aria-label={win.title}
  style={windowStyle}
  onpointerdown={() => anemone.focusWindow(win.uid)}
>
  <!-- Drag area and small circular buttons above the window card -->
  <div class="window-topbar">
    <div
      class="window-drag-edge"
      class:floating-drag={win.mode === 'floating'}
      role="presentation"
      title={`${win.title} — ${win.mode === 'tiled' ? anemone.t('window.dragSwap') : anemone.t('window.dragMove')}`}
      onpointerdown={startWindowDrag}
    ></div>

    <div class="window-chrome">
      {#if manifest?.runtime === 'process'}
        <span
          class="proc-indicator"
          class:running={!!procStatus}
          title={procStatus
            ? manifest.port
              ? `${anemone.t('window.waitingPort')} ${manifest.port}`
              : 'Running'
            : anemone.t('window.processStopped')}
        ></span>
      {/if}

      <!-- Clear Pop-out (detach to float) / Snap-in (dock to grid) icon -->
      <button
        type="button"
        class="win-circle-btn"
        class:toggled={win.mode === 'floating'}
        title={win.mode === 'tiled' ? anemone.t('window.detach') : anemone.t('window.snap')}
        aria-label={win.mode === 'tiled' ? anemone.t('window.detach') : anemone.t('window.snap')}
        onclick={() => anemone.toggleWindowMode(win.uid, getBounds())}
      >
        {#if win.mode === 'tiled'}
          <!-- Pop-out arrow: detach into floating window -->
          <svg viewBox="0 0 14 14" width="11" height="11" aria-hidden="true">
            <path
              d="M6.2 2.5H2.8v8.7h8.7V7.8M8 2.5h3.5V6M11.2 2.8L6.5 7.5"
              fill="none"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
        {:else}
          <!-- Snap-in arrow: return into tiled grid -->
          <svg viewBox="0 0 14 14" width="11" height="11" aria-hidden="true">
            <path
              d="M6.2 2.5H2.8v8.7h8.7V7.8M11.5 2.5L6.8 7.2M6.8 4.2v3h3"
              fill="none"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
        {/if}
      </button>

      {#if manifest?.runtime === 'web' || hasWebPort}
        <button
          type="button"
          class="win-circle-btn"
          title={anemone.t('window.reload')}
          aria-label={anemone.t('window.reload')}
          onclick={() => anemone.reloadWindow(win.uid)}
        >
          <svg viewBox="0 0 14 14" width="11" height="11" aria-hidden="true">
            <path
              d="M11.2 7A4.2 4.2 0 1 1 9.8 3.9M11.2 2.2v2.4H8.8"
              fill="none"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
        </button>
      {/if}

      {#if isProcess && hasWebPort}
        <button
          type="button"
          class="win-circle-btn"
          class:toggled={win.showLogs}
          title={win.showLogs ? anemone.t('window.openWebView') : anemone.t('window.logs')}
          aria-label={win.showLogs ? anemone.t('window.openWebView') : anemone.t('window.logs')}
          onclick={() => anemone.toggleWindowLogs(win.uid)}
        >
          <svg viewBox="0 0 14 14" width="11" height="11" aria-hidden="true">
            <path
              d="M2.5 4h9M2.5 7h9M2.5 10h5.5"
              fill="none"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
            />
          </svg>
        </button>
      {/if}

      <button
        type="button"
        class="win-circle-btn"
        disabled={!canBackground}
        title={canBackground ? anemone.t('window.background') : anemone.t('window.backgroundDisabled')}
        aria-label={canBackground ? anemone.t('window.background') : anemone.t('window.backgroundDisabled')}
        onclick={() => anemone.sendToBackground(win.uid)}
      >
        <svg viewBox="0 0 14 14" width="11" height="11" aria-hidden="true">
          <path d="M3.2 8.5h7.6" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
        </svg>
      </button>

      <button
        type="button"
        class="win-circle-btn close-btn"
        title={anemone.t('window.close')}
        aria-label={anemone.t('window.close')}
        onclick={() => anemone.closeWindow(win.uid)}
      >
        <svg viewBox="0 0 14 14" width="11" height="11" aria-hidden="true">
          <path
            d="M3.6 3.6l6.8 6.8M10.4 3.6l-6.8 6.8"
            fill="none"
            stroke="currentColor"
            stroke-width="1.6"
            stroke-linecap="round"
          />
        </svg>
      </button>
    </div>
  </div>

  <!-- Actual app window frame with ultra-subtle rounded corners -->
  <div class="win-card">
    <div class="win-body">
      {#if manifest}
        {#if isProcess && win.showLogs}
          <div class="proc-console">
            <div class="proc-toolbar">
              <span class="proc-cmd">{manifest.command}</span>
              <div class="proc-controls">
                {#if procStatus}
                  <button
                    type="button"
                    class="toolbar-btn danger"
                    onclick={() => anemone.stopProcess(manifest.id)}
                  >
                    <ControlIcon name="stop" />
                    {anemone.t('window.stopProcess')}
                  </button>
                {:else}
                  <button
                    type="button"
                    class="toolbar-btn"
                    onclick={() => anemone.startProcess(manifest.id)}
                  >
                    <ControlIcon name="play" />
                    {anemone.t('window.startProcess')}
                  </button>
                {/if}
                {#if hasWebPort && procStatus}
                  <button
                    type="button"
                    class="toolbar-btn"
                    onclick={() => anemone.toggleWindowLogs(win.uid)}
                  >
                    <ControlIcon name="restore" />
                    {anemone.t('window.openWebView')}
                  </button>
                {/if}
              </div>
            </div>
            <div class="log-scroll">
              {#if logs.length === 0}
                <div class="log-line system">
                  {procStatus
                    ? `${anemone.t('window.waitingPort')} ${manifest.port ?? ''}`
                    : anemone.t('window.processStopped')}
                </div>
              {:else}
                {#each logs as entry, idx (idx)}
                  <div class="log-line {entry.stream}">{entry.line}</div>
                {/each}
              {/if}
            </div>
          </div>
        {:else if iframeSrc}
          <iframe
            bind:this={iframeEl}
            class="window-iframe"
            class:block-pointer={anemone.isInteracting}
            src={iframeSrc}
            title={win.title}
          ></iframe>
        {:else}
          <div class="proc-console">
            <div class="log-line system">{anemone.t('window.processStopped')}</div>
          </div>
        {/if}
      {/if}
    </div>
  </div>

  {#if win.mode === 'floating'}
    <div class="resize-handle n" role="separator" aria-orientation="horizontal" onpointerdown={(e) => startResize('n', e)}></div>
    <div class="resize-handle s" role="separator" aria-orientation="horizontal" onpointerdown={(e) => startResize('s', e)}></div>
    <div class="resize-handle e" role="separator" aria-orientation="vertical" onpointerdown={(e) => startResize('e', e)}></div>
    <div class="resize-handle w" role="separator" aria-orientation="vertical" onpointerdown={(e) => startResize('w', e)}></div>
    <div class="resize-handle ne" role="separator" onpointerdown={(e) => startResize('ne', e)}></div>
    <div class="resize-handle nw" role="separator" onpointerdown={(e) => startResize('nw', e)}></div>
    <div class="resize-handle se" role="separator" onpointerdown={(e) => startResize('se', e)}></div>
    <div class="resize-handle sw" role="separator" onpointerdown={(e) => startResize('sw', e)}></div>
  {/if}
</section>

<style>
  .anemone-window {
    position: absolute;
    display: flex;
    flex-direction: column;
    pointer-events: none;
    background: transparent;
    overflow: visible;
  }

  .anemone-window.drag-source {
    opacity: 0.6;
  }

  .window-topbar {
    height: var(--window-chrome-height);
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px 3px;
    gap: 6px;
    pointer-events: none;
  }

  .window-drag-edge {
    flex: 1;
    height: 100%;
    background: var(--window-drag-tint);
    pointer-events: auto;
    touch-action: none;
    cursor: grab;
  }

  .window-drag-edge.floating-drag {
    cursor: move;
  }

  .window-drag-edge:active,
  .drag-source .window-drag-edge {
    cursor: grabbing;
  }

  .window-chrome {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    pointer-events: auto;
  }

  .win-circle-btn {
    width: var(--window-control-size);
    height: var(--window-control-size);
    min-height: 0;
    flex: none;
    padding: 0;
    border-radius: var(--control-radius);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: var(--capsule-btn-bg);
    color: var(--text-primary);
    border: 1px solid var(--capsule-border);
    backdrop-filter: blur(8px);
    transition: background-color 120ms ease, border-color 120ms ease, color 120ms ease;
  }

  .win-circle-btn:hover:not(:disabled),
  .win-circle-btn:focus-visible {
    background: var(--capsule-btn-hover);
    border-color: var(--accent);
  }

  .win-circle-btn.toggled {
    background: var(--accent-muted);
    border-color: var(--accent);
    color: var(--accent);
  }

  .win-circle-btn.close-btn:hover:not(:disabled) {
    background: var(--danger);
    border-color: var(--danger);
    color: #ffffff;
  }

  .proc-indicator {
    width: 8px;
    height: 8px;
    border-radius: var(--control-radius);
    background: var(--status-idle);
    border: 1px solid var(--border-strong);
    margin-right: 2px;
    flex: none;
  }

  .proc-indicator.running {
    background: var(--success);
  }

  .win-card {
    flex: 1;
    min-height: 0;
    position: relative;
    pointer-events: auto;
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    border-radius: var(--window-radius);
    overflow: hidden;
  }

  .anemone-window.floating .win-card {
    border-color: var(--border-strong);
    box-shadow: var(--shadow-floating);
  }

  .anemone-window.active .win-card {
    border-color: var(--border-strong);
  }

  .anemone-window.drop-target .win-card {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .win-body {
    width: 100%;
    height: 100%;
    position: relative;
    background: var(--bg-canvas);
  }

  .window-iframe {
    width: 100%;
    height: 100%;
    border: 0;
    display: block;
    background: var(--bg-canvas);
  }

  .window-iframe.block-pointer {
    pointer-events: none;
  }

  .proc-console {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--term-bg);
    color: var(--term-fg);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .proc-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border-color);
    background: var(--bg-surface);
    gap: 8px;
  }

  .proc-cmd {
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .proc-controls {
    display: flex;
    gap: 6px;
  }

  .toolbar-btn {
    padding: 3px 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--window-radius);
    background: var(--bg-elevated);
    font-size: 11px;
  }

  .toolbar-btn:hover {
    border-color: var(--accent);
  }

  .toolbar-btn.danger:hover {
    border-color: var(--danger);
    color: var(--danger);
  }

  .log-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 8px 10px;
    user-select: text;
  }

  .log-line {
    white-space: pre-wrap;
    word-break: break-word;
    line-height: 1.4;
  }

  .log-line.stderr {
    color: #ef6b6b;
  }

  .log-line.system {
    color: var(--text-muted);
  }

  /* Floating resize edges & corners */
  .resize-handle {
    position: absolute;
    z-index: 4;
    pointer-events: auto;
  }
  .resize-handle.n { top: calc(var(--window-chrome-height) - 3px); left: 6px; right: 6px; height: 6px; cursor: ns-resize; }
  .resize-handle.s { bottom: -3px; left: 6px; right: 6px; height: 6px; cursor: ns-resize; }
  .resize-handle.e { right: -3px; top: calc(var(--window-chrome-height) + 6px); bottom: 6px; width: 6px; cursor: ew-resize; }
  .resize-handle.w { left: -3px; top: calc(var(--window-chrome-height) + 6px); bottom: 6px; width: 6px; cursor: ew-resize; }
  .resize-handle.ne { top: calc(var(--window-chrome-height) - 4px); right: -4px; width: 10px; height: 10px; cursor: nesw-resize; }
  .resize-handle.nw { top: calc(var(--window-chrome-height) - 4px); left: -4px; width: 10px; height: 10px; cursor: nwse-resize; }
  .resize-handle.se { bottom: -4px; right: -4px; width: 10px; height: 10px; cursor: nwse-resize; }
  .resize-handle.sw { bottom: -4px; left: -4px; width: 10px; height: 10px; cursor: nesw-resize; }
</style>
