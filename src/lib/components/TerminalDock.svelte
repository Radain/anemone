<script lang="ts">
  import { anemone } from '../stores/anemone.svelte';
  import TerminalPane from './TerminalPane.svelte';
  import ControlIcon from './ControlIcon.svelte';

  let dockEl: HTMLElement | null = $state(null);

  const isRight = $derived(anemone.config.terminalDock === 'right');
  const isOpen = $derived(anemone.terminalOpen && anemone.terminalSessions.length > 0);

  const dockStyle = $derived.by(() => {
    if (!isOpen) return 'display: none;';
    if (isRight) {
      return `width: ${anemone.config.terminalWidth}px; height: 100%;`;
    }
    return `height: ${anemone.config.terminalHeight}px; width: 100%;`;
  });

  function startResize(e: PointerEvent) {
    if (!dockEl || !dockEl.parentElement) return;
    e.preventDefault();

    const parent = dockEl.parentElement;
    const parentSize = isRight ? parent.clientWidth : parent.clientHeight;
    const startPos = isRight ? e.clientX : e.clientY;
    const startSize = isRight ? anemone.config.terminalWidth : anemone.config.terminalHeight;
    const minSize = 120;
    const maxSize = Math.max(minSize, Math.round(parentSize * 0.75));

    anemone.isInteracting = true;
    let latestSize = startSize;

    const onMove = (ev: PointerEvent) => {
      const delta = startPos - (isRight ? ev.clientX : ev.clientY);
      latestSize = Math.round(Math.max(minSize, Math.min(maxSize, startSize + delta)));
      if (isRight) {
        anemone.config.terminalWidth = latestSize;
      } else {
        anemone.config.terminalHeight = latestSize;
      }
    };

    const onUp = () => {
      anemone.isInteracting = false;
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      if (isRight) {
        void anemone.updateConfig({ terminalWidth: latestSize });
      } else {
        void anemone.updateConfig({ terminalHeight: latestSize });
      }
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }
</script>

<section
  bind:this={dockEl}
  class="terminal-dock"
  class:right={isRight}
  class:bottom={!isRight}
  style={dockStyle}
  aria-label={anemone.t('bar.terminal')}
>
  <div
    class="dock-splitter"
    class:vertical={isRight}
    class:horizontal={!isRight}
    role="separator"
    aria-orientation={isRight ? 'vertical' : 'horizontal'}
    onpointerdown={startResize}
  ></div>

  <header class="dock-header">
    <div class="dock-tabs">
      {#each anemone.terminalSessions as session (session.id)}
        {@const active = anemone.activeTerminalId === session.id}
        <div class="dock-tab" class:active>
          <button
            type="button"
            class="tab-select"
            onclick={() => (anemone.activeTerminalId = session.id)}
          >
            <ControlIcon name="terminal" />
            <span>{session.title}</span>
          </button>
          <button
            type="button"
            class="tab-close"
            title={anemone.t('terminal.close')}
            aria-label={anemone.t('terminal.close')}
            onclick={() => anemone.closeTerminalSession(session.id)}
          >
            <ControlIcon name="close" />
          </button>
        </div>
      {/each}

      <button
        type="button"
        class="dock-btn"
        title={anemone.t('terminal.new')}
        aria-label={anemone.t('terminal.new')}
        onclick={() => anemone.newTerminalSession()}
      >
        <ControlIcon name="add" />
      </button>
    </div>

    <div class="dock-actions">
      <button
        type="button"
        class="dock-btn"
        title={isRight ? anemone.t('terminal.dockBottom') : anemone.t('terminal.dockRight')}
        aria-label={isRight ? anemone.t('terminal.dockBottom') : anemone.t('terminal.dockRight')}
        onclick={() => anemone.setTerminalDock(isRight ? 'bottom' : 'right')}
      >
        <ControlIcon name={isRight ? 'dock-bottom' : 'dock-right'} />
      </button>
      <button
        type="button"
        class="dock-btn"
        title={anemone.t('terminal.hide')}
        aria-label={anemone.t('terminal.hide')}
        onclick={() => (anemone.terminalOpen = false)}
      >
        <ControlIcon name="hide" />
      </button>
    </div>
  </header>

  <div class="dock-body">
    {#each anemone.terminalSessions as session (session.id)}
      {@const isActive = anemone.activeTerminalId === session.id}
      <div class="pane-slot" style={isActive ? '' : 'display: none;'}>
        <TerminalPane sessionId={session.id} visible={isOpen && isActive} />
      </div>
    {/each}
  </div>
</section>

<style>
  .terminal-dock {
    position: relative;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-surface);
    min-width: 0;
    min-height: 0;
    z-index: 15;
  }

  .terminal-dock.bottom {
    border-top: 1px solid var(--border-strong);
  }

  .terminal-dock.right {
    border-left: 1px solid var(--border-strong);
  }

  .dock-splitter {
    position: absolute;
    z-index: 5;
    background: transparent;
    transition: background-color 120ms ease;
  }

  .dock-splitter:hover {
    background: var(--accent);
  }

  .dock-splitter.horizontal {
    top: -3px;
    left: 0;
    right: 0;
    height: 5px;
    cursor: row-resize;
  }

  .dock-splitter.vertical {
    left: -3px;
    top: 0;
    bottom: 0;
    width: 5px;
    cursor: col-resize;
  }

  .dock-header {
    height: var(--dock-header-height);
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-header);
    border-bottom: 1px solid var(--border-color);
    padding: 0 6px 0 0;
    gap: 8px;
  }

  .dock-tabs {
    display: flex;
    align-items: center;
    height: 100%;
    overflow-x: auto;
    scrollbar-width: none;
    min-width: 0;
  }

  .dock-tabs::-webkit-scrollbar {
    display: none;
  }

  .dock-tab {
    display: inline-flex;
    align-items: center;
    height: 100%;
    border-right: 1px solid var(--border-color);
    background: var(--bg-header);
  }

  .dock-tab.active {
    background: var(--bg-surface);
    border-top: 2px solid var(--accent);
  }

  .tab-select {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 100%;
    padding: 0 8px;
    font-size: var(--font-size-xs);
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .dock-tab.active .tab-select {
    color: var(--text-primary);
    font-weight: 600;
  }

  .tab-close {
    width: var(--control-size);
    height: 100%;
    color: var(--text-muted);
    font-size: 13px;
    padding: 0;
  }

  .tab-close:hover {
    color: var(--text-primary);
    background: var(--control-hover);
  }

  .dock-actions {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .dock-btn {
    min-width: var(--control-size);
    height: var(--control-size);
    padding: 0 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .dock-btn:hover {
    background: var(--control-hover);
    color: var(--text-primary);
  }

  .dock-body {
    flex: 1;
    min-height: 0;
    min-width: 0;
    position: relative;
    background: var(--term-bg);
  }

  .pane-slot {
    width: 100%;
    height: 100%;
  }
</style>
