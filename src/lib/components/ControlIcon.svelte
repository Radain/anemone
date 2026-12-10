<script lang="ts" module>
  const paths = {
    'apps': 'M9 4H4v5h5z M20 4h-5v5h5z M9 15H4v5h5z M20 15h-5v5h5z',
    'left': 'm14 5-7 7 7 7',
    'right': 'm10 5 7 7-7 7',
    'import': 'M3 11V5h6l2 2h10v13H3v-4 M7 13h8m-3-3 3 3-3 3',
    'add': 'M12 5v14 M5 12h14',
    'app-add': 'M20 13v-9H4v16h9 M4 8h16 M18 14v8 M14 18h8',
    'scan': 'M4 8a8 8 0 0 1 13-2l3 3m0-5v5h-5 M20 16a8 8 0 0 1-13 2l-3-3m0 5v-5h5',
    'terminal': 'M3 5h18v14H3z M7 9l3 3-3 3 M13 15h4',
    'settings': 'M9 4h6l1 3 3 1 2 4-2 4-3 1-1 3H9l-1-3-3-1-2-4 2-4 3-1z M15 12a3 3 0 1 0-6 0 3 3 0 0 0 6 0z',
    'open': 'M5 12h13m-5-5 5 5-5 5',
    'review': 'M12 3 3 8v8l9 5 9-5V8z M12 8v5 M12 16h.01',
    'filter-clear': 'M4 5h16l-6 7v5l-4 2v-7z M18 15l4 4 M22 15l-4 4',
    'more': 'M5 12h.01 M12 12h.01 M19 12h.01',
    'close': 'm6 6 12 12 M18 6 6 18',
    'window-maximize': 'M5 5h14v14H5z',
    'window-restore': 'M8 8V5h11v11h-3 M5 8h11v11H5z',
    'restore': 'M20 12v8H4V8h7 M11 13l9-9 M14 4h6v6',
    'check': 'm5 12 4 4L19 6',
    'minus': 'M5 12h14',
    'folder': 'M3 6h6l2 2h10v11H3z',
    'save': 'M4 4h13l3 3v13H4z M8 4v6h8V4 M8 20v-6h8v6',
    'play': 'M8 4l12 8-12 8z',
    'stop': 'M6 6h12v12H6z',
    'hide': 'M4 6h16v12H4z M8 14h8',
    'dock-bottom': 'M3 4h18v16H3z M3 15h18',
    'dock-right': 'M3 4h18v16H3z M15 4v16',
    'download': 'M12 4v11m0 0-4-4m4 4 4-4 M4 19h16',
    'git-branch': 'M6 4v12 M18 6a3 3 0 1 1-6 0 3 3 0 0 1 6 0z M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0z M18 9a9 9 0 0 1-9 9',
    'trash': 'M4 7h16 M9 7V4h6v3 M6 7l1 13h10l1-13 M10 11v5 M14 11v5',
  } as const;
</script>

<script lang="ts">
  let { name }: { name: keyof typeof paths } = $props();
</script>

<svg class="control-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor"
  stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={paths[name]} />
</svg>
