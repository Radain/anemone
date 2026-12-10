<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { Terminal } from '@xterm/xterm';
  import { FitAddon } from '@xterm/addon-fit';
  import '@xterm/xterm/css/xterm.css';
  import { api } from '../api';
  import { anemone } from '../stores/anemone.svelte';
  import type { UnlistenFn } from '@tauri-apps/api/event';

  interface Props {
    sessionId: string;
    visible: boolean;
  }

  let { sessionId, visible }: Props = $props();
  let containerEl: HTMLDivElement | null = null;
  let term: Terminal | null = null;
  let fitAddon: FitAddon | null = null;
  let resizeObserver: ResizeObserver | null = null;
  let unlistenData: UnlistenFn | null = null;
  let unlistenExit: UnlistenFn | null = null;
  let spawned = false;

  function buildTermTheme(themeMode: string) {
    const isLight = themeMode === 'light';
    return isLight
      ? {
          background: '#fdfaf4',
          foreground: '#182a35',
          cursor: '#0f9aa8',
          selectionBackground: 'rgba(15, 154, 168, 0.22)',
          black: '#182a35',
          red: '#c84b38',
          green: '#1d8a5e',
          yellow: '#b57614',
          blue: '#0f7c9e',
          magenta: '#8f4f8e',
          cyan: '#0f9aa8',
          white: '#e5dac7',
        }
      : {
          background: '#07060c',
          foreground: '#e7e3f5',
          cursor: '#9b5de5',
          selectionBackground: 'rgba(155, 93, 229, 0.3)',
          black: '#12101c',
          red: '#ef6464',
          green: '#34d399',
          yellow: '#eab34b',
          blue: '#5b7cfa',
          magenta: '#b77dff',
          cyan: '#38bdf8',
          white: '#ece9f7',
        };
  }

  function fitAndResize() {
    if (!term || !fitAddon || !containerEl) return;
    if (containerEl.clientWidth < 40 || containerEl.clientHeight < 40) return;
    try {
      fitAddon.fit();
      if (spawned) {
        void api.ptyResize(sessionId, term.cols, term.rows);
      }
    } catch {
      // Ignore layout race during rapid resize
    }
  }

  $effect(() => {
    const theme = buildTermTheme(anemone.effectiveBaseTheme);
    if (term) {
      term.options.theme = theme;
    }
  });

  $effect(() => {
    if (visible && term) {
      requestAnimationFrame(() => {
        fitAndResize();
        term?.focus();
      });
    }
  });

  onMount(async () => {
    if (!containerEl) return;

    term = new Terminal({
      cursorBlink: true,
      fontFamily: '"Cascadia Code", Consolas, "Courier New", monospace',
      fontSize: 13,
      lineHeight: 1.25,
      theme: buildTermTheme(anemone.effectiveBaseTheme),
    });

    fitAddon = new FitAddon();
    term.loadAddon(fitAddon);
    term.open(containerEl);
    fitAddon.fit();

    term.onData((data) => {
      void api.ptyWrite(sessionId, data);
    });

    unlistenData = await api.onPtyData((evt) => {
      if (evt.sessionId === sessionId) {
        term?.write(evt.data);
      }
    });

    unlistenExit = await api.onPtyExit((evt) => {
      if (evt.sessionId === sessionId) {
        term?.writeln('\r\n\x1b[90m[Shell session exited]\x1b[0m');
      }
    });

    try {
      await api.ptySpawn(sessionId, term.cols || 80, term.rows || 24);
      spawned = true;
    } catch (err) {
      term.writeln(`\x1b[31mFailed to start terminal: ${String(err)}\x1b[0m`);
    }

    resizeObserver = new ResizeObserver(() => {
      fitAndResize();
    });
    resizeObserver.observe(containerEl);
    term.focus();
  });

  onDestroy(() => {
    resizeObserver?.disconnect();
    unlistenData?.();
    unlistenExit?.();
    term?.dispose();
  });
</script>

<div class="terminal-host" bind:this={containerEl}></div>

<style>
  .terminal-host {
    width: 100%;
    height: 100%;
    background: var(--term-bg);
    padding: 4px 6px;
    overflow: hidden;
  }

  .terminal-host :global(.xterm) {
    height: 100%;
  }

  .terminal-host :global(.xterm-viewport) {
    overflow-y: auto !important;
  }
</style>
