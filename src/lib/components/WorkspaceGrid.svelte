<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { anemone } from '../stores/anemone.svelte';
  import AppWindow from './AppWindow.svelte';
  import AppStatusIcon from './AppStatusIcon.svelte';
  import ControlIcon from './ControlIcon.svelte';

  let canvasEl: HTMLElement | null = $state(null);
  let tiledRegionEl: HTMLElement | null = $state(null);
  let resizeObserver: ResizeObserver | null = null;

  // Floating windows can use the full canvas.
  function getBounds(): { width: number; height: number } {
    if (!canvasEl) return { width: 1000, height: 700 };
    return { width: canvasEl.clientWidth, height: canvasEl.clientHeight };
  }

  function clampFloatingWindows(): void {
    if (!canvasEl) return;
    const bounds = getBounds();
    if (bounds.width <= 0 || bounds.height <= 0) return;
    for (const win of anemone.floatingWindows) {
      const width = Math.min(win.rect.width, bounds.width);
      const height = Math.min(win.rect.height, bounds.height);
      const x = Math.max(0, Math.min(bounds.width - width, win.rect.x));
      const y = Math.max(0, Math.min(bounds.height - height, win.rect.y));
      if (
        x !== win.rect.x ||
        y !== win.rect.y ||
        width !== win.rect.width ||
        height !== win.rect.height
      ) {
        anemone.updateFloatingRect(win.uid, { x, y, width, height });
      }
    }
  }

  onMount(() => {
    if (!canvasEl) return;
    resizeObserver = new ResizeObserver(() => {
      clampFloatingWindows();
    });
    resizeObserver.observe(canvasEl);
  });

  onDestroy(() => {
    resizeObserver?.disconnect();
  });

  const tiledList = $derived(anemone.tiledWindows);
  const gridDims = $derived(anemone.getGridDimensions());
  const windowGap = $derived(Math.max(0, Math.min(24, Number(anemone.config.windowGap ?? 6))));

  const colOffsets = $derived.by(() => {
    const arr = [0];
    let acc = 0;
    for (const r of anemone.colRatios) {
      acc += r;
      arr.push(acc);
    }
    return arr;
  });

  const rowOffsets = $derived.by(() => {
    const arr = [0];
    let acc = 0;
    for (const r of anemone.rowRatios) {
      acc += r;
      arr.push(acc);
    }
    return arr;
  });

  // Keep the configured gap at the edges of the tiled region and between its windows.
  function tileRectCss(left: number, top: number, width: number, height: number, gap: number): string {
    const half = gap / 2;
    const inL = left > 0.01 ? half : 0;
    const inR = left + width < 99.99 ? half : 0;
    const inT = top > 0.01 ? half : 0;
    const inB = top + height < 99.99 ? half : 0;
    const safeW = '(100% - var(--safe-left) - var(--safe-right))';
    const safeH = '(100% - var(--safe-top) - var(--safe-bottom))';
    return (
      `left: calc(var(--safe-left) + ${(left / 100).toFixed(6)} * ${safeW} + ${inL}px); ` +
      `top: calc(var(--safe-top) + ${(top / 100).toFixed(6)} * ${safeH} + ${inT}px); ` +
      `width: calc(${(width / 100).toFixed(6)} * ${safeW} - ${inL + inR}px); ` +
      `height: calc(${(height / 100).toFixed(6)} * ${safeH} - ${inT + inB}px);`
    );
  }

  const tiledStylesMap = $derived.by(() => {
    const map = new Map<string, string>();
    const count = tiledList.length;
    if (count === 0) return map;

    const { cols, rows } = gridDims;
    const gap = windowGap;
    const cRatios =
      anemone.colRatios.length === cols
        ? anemone.colRatios
        : Array.from({ length: cols }, () => 100 / cols);
    const rRatios =
      anemone.rowRatios.length === rows
        ? anemone.rowRatios
        : Array.from({ length: rows }, () => 100 / rows);

    const cOff = [0];
    for (let i = 0; i < cRatios.length; i++) cOff.push(cOff[i] + cRatios[i]);
    const rOff = [0];
    for (let i = 0; i < rRatios.length; i++) rOff.push(rOff[i] + rRatios[i]);

    // Clean Master-Stack layout when exactly 3 tiled windows are open
    if (count === 3 && cols === 2 && rows === 2) {
      map.set(tiledList[0].uid, tileRectCss(0, 0, cRatios[0], 100, gap));
      map.set(tiledList[1].uid, tileRectCss(cOff[1], 0, cRatios[1], rRatios[0], gap));
      map.set(tiledList[2].uid, tileRectCss(cOff[1], rOff[1], cRatios[1], rRatios[1], gap));
      return map;
    }

    for (let idx = 0; idx < count; idx++) {
      const col = idx % cols;
      const row = Math.floor(idx / cols);
      const isLast = idx === count - 1;
      const remainingCols = isLast ? cols - col : 1;

      const left = cOff[col];
      const top = rOff[row];
      const width = cOff[col + remainingCols] - cOff[col];
      const height = rRatios[row];

      map.set(tiledList[idx].uid, tileRectCss(left, top, width, height, gap));
    }

    return map;
  });

  function startSplitDrag(axis: 'col' | 'row', index: number, e: PointerEvent) {
    e.preventDefault();
    const region = tiledRegionEl ?? canvasEl;
    if (!region) return;

    const startPos = axis === 'col' ? e.clientX : e.clientY;
    const totalSize = axis === 'col' ? region.clientWidth : region.clientHeight;
    if (totalSize <= 0) return;

    const ratios = axis === 'col' ? [...anemone.colRatios] : [...anemone.rowRatios];
    const startA = ratios[index];
    const startB = ratios[index + 1];
    const combined = startA + startB;
    const minPct = 15;

    anemone.isInteracting = true;

    const onMove = (ev: PointerEvent) => {
      const deltaPx = (axis === 'col' ? ev.clientX : ev.clientY) - startPos;
      const deltaPct = (deltaPx / totalSize) * 100;
      const nextA = Math.max(minPct, Math.min(combined - minPct, startA + deltaPct));
      const nextB = combined - nextA;
      const updated = [...ratios];
      updated[index] = nextA;
      updated[index + 1] = nextB;
      if (axis === 'col') {
        anemone.colRatios = updated;
      } else {
        anemone.rowRatios = updated;
      }
    };

    const onUp = () => {
      anemone.isInteracting = false;
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }

  const hasForeground = $derived(
    anemone.tiledWindows.length > 0 || anemone.floatingWindows.length > 0
  );
</script>

<main
  class="workspace-canvas"
  class:built-in={!anemone.activeCustomTheme}
  tabindex="-1"
  bind:this={canvasEl}
>
  {#if !hasForeground}
    <div class="empty-state">
      <section class="launcher" aria-labelledby="launcher-title">
        <h1 id="launcher-title">
          {anemone.t(anemone.apps.length ? 'canvas.launchTitle' : 'canvas.emptyTitle')}
        </h1>
        {#if anemone.apps.length}
          <ul class="launcher-apps" aria-labelledby="launcher-title">
            {#each anemone.apps as app (app.manifest.id)}
              {@const state = anemone.getAppState(app.manifest.id)}
              {@const status = anemone.t(state === 'background' ? 'bar.background' : 'bar.appClosed')}
              <li>
                <button
                  type="button"
                  class="launcher-app"
                  title={`${app.manifest.name} · ${status}`}
                  aria-label={`${app.manifest.name} · ${status}`}
                  onclick={() => {
                    void anemone.openApp(app);
                    canvasEl?.focus({ preventScroll: true });
                  }}
                >
                  <AppStatusIcon {state} />
                  <span class="launcher-app-name">{app.manifest.name}</span>
                  {#if state === 'background'}
                    <span class="launcher-app-status">{anemone.t('bar.background')}</span>
                  {/if}
                  <span class="launcher-arrow"><ControlIcon name="open" /></span>
                </button>
              </li>
            {/each}
          </ul>
        {:else}
          <p>{anemone.t('canvas.emptyHint')}</p>
        {/if}
        <div class="launcher-actions">
          <button
            type="button"
            class:primary={!anemone.apps.length}
            onclick={() => (anemone.createAppOpen = true)}
          >
            <ControlIcon name="app-add" />
            {anemone.t('create.title')}
          </button>
          <button type="button" onclick={() => anemone.importFolder()}>
            <ControlIcon name="import" />
            {anemone.t('canvas.importFolder')}
          </button>
          <button type="button" onclick={() => (anemone.githubImportOpen = true)}>
            <ControlIcon name="download" />
            {anemone.t('canvas.importGithub')}
          </button>
          <button
            type="button"
            class="launcher-terminal"
            aria-pressed={anemone.terminalOpen}
            title={`${anemone.t('bar.terminal')} (Ctrl+\`)`}
            onclick={() => anemone.toggleTerminalDock()}
          >
            <ControlIcon name="terminal" />
            {anemone.t('bar.terminal')}
            <kbd aria-hidden="true">Ctrl+`</kbd>
          </button>
        </div>
      </section>
    </div>
  {/if}

  <div class="window-layer">
    {#each anemone.windows as win (win.uid)}
      <AppWindow
        {win}
        tiledStyle={tiledStylesMap.get(win.uid) ?? ''}
        {getBounds}
      />
    {/each}
  </div>

  <!-- Splitters align with the tiled region. -->
  <div class="tiled-splitters" bind:this={tiledRegionEl}>
    {#if tiledList.length > 1 && gridDims.cols > 1}
      {#each Array(gridDims.cols - 1) as _, idx (idx)}
        <div
          class="grid-splitter vertical"
          style="left: calc({colOffsets[idx + 1]}% - 3px);"
          role="separator"
          aria-orientation="vertical"
          onpointerdown={(e) => startSplitDrag('col', idx, e)}
          ondblclick={() => anemone.resetGridRatios()}
        ></div>
      {/each}
    {/if}

    {#if tiledList.length > 2 && gridDims.rows > 1}
      {#each Array(gridDims.rows - 1) as _, idx (idx)}
        {@const leftStart = tiledList.length === 3 ? colOffsets[1] : 0}
        <div
          class="grid-splitter horizontal"
          style="top: calc({rowOffsets[idx + 1]}% - 3px); left: {leftStart}%; right: 0;"
          role="separator"
          aria-orientation="horizontal"
          onpointerdown={(e) => startSplitDrag('row', idx, e)}
          ondblclick={() => anemone.resetGridRatios()}
        ></div>
      {/each}
    {/if}
  </div>
</main>

<style>
  .workspace-canvas {
    --safe-left: var(--window-gap);
    --safe-top: var(--window-gap);
    --safe-right: var(--window-gap);
    --safe-bottom: var(--window-gap);

    flex: 1;
    min-width: 0;
    min-height: 0;
    position: relative;
    overflow: hidden;
    background-color: var(--bg-canvas);
    background-image: var(--theme-canvas-image);
    background-size: var(--theme-bg-size);
    background-repeat: var(--theme-bg-repeat);
    background-position: var(--theme-bg-position);
    image-rendering: var(--theme-image-rendering);
  }

  .workspace-canvas.built-in {
    background-image: var(--launcher-art, var(--workspace-wallpaper));
  }

  .empty-state {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    padding: var(--space-sm);
  }

  .window-layer {
    position: absolute;
    inset: 0;
    z-index: 2;
    pointer-events: none;
  }

  .tiled-splitters {
    position: absolute;
    inset: var(--safe-top) var(--safe-right) var(--safe-bottom) var(--safe-left);
    z-index: 5;
    pointer-events: none;
  }

  .launcher {
    flex: none;
    width: min(100%, var(--launcher-width));
    max-height: 100%;
    margin: auto;
    overflow: auto;
    padding: clamp(var(--space-sm), 4%, var(--space-lg));
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    border-radius: var(--launcher-radius);
    box-shadow: var(--shadow-floating);
  }

  .built-in .launcher {
    background: var(--launcher-panel, var(--launcher-surface));
    border-color: var(--launcher-border);
    box-shadow: var(--launcher-shadow);
    backdrop-filter: blur(var(--launcher-blur));
  }

  .launcher h1 {
    margin: 0 0 var(--space-md);
    font-size: var(--font-size-heading);
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .launcher p {
    margin: 0 0 var(--space-md);
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .launcher-apps {
    max-height: var(--launcher-list-height);
    overflow-y: auto;
    margin: 0 0 var(--space-md);
    padding: 0;
    list-style: none;
    border: 1px solid var(--border-color);
    border-radius: var(--launcher-list-radius);
    background: var(--control-bg);
    overflow-x: hidden;
  }

  .launcher-apps li + li {
    border-block-start: 1px solid var(--border-color);
  }

  .launcher-app {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    width: 100%;
    min-height: var(--launcher-target-height);
    padding: var(--space-sm);
    text-align: start;
    font-size: var(--font-size-md);
  }

  .launcher-app-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .launcher-app-status,
  .launcher-terminal kbd {
    font-size: var(--font-size-xs);
    color: var(--text-secondary);
  }

  .launcher-arrow {
    color: var(--accent);
    font-size: var(--font-size-md);
  }

  .launcher-actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-sm);
  }

  .launcher-actions button {
    display: inline-flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-sm);
    min-height: var(--launcher-target-height);
    padding: var(--space-sm);
    border: 1px solid var(--border-color);
    border-radius: var(--window-radius);
    background: var(--control-bg);
  }

  .launcher-actions button.primary,
  .launcher-actions button[aria-pressed='true'] {
    border-color: var(--accent);
    background: var(--accent-muted);
  }

  .launcher-actions button.primary {
    font-weight: 600;
  }

  .launcher button:hover {
    border-color: var(--accent);
    background: var(--control-hover);
  }

  .launcher button:focus-visible {
    outline: var(--focus-ring);
    outline-offset: var(--focus-ring-inset);
  }

  .grid-splitter {
    position: absolute;
    pointer-events: auto;
    background: transparent;
    transition: background-color 120ms ease;
  }

  .grid-splitter:hover {
    background: var(--accent);
  }

  .grid-splitter.vertical {
    top: 0;
    bottom: 0;
    width: 6px;
    cursor: col-resize;
  }

  .grid-splitter.horizontal {
    height: 6px;
    cursor: row-resize;
  }
</style>
