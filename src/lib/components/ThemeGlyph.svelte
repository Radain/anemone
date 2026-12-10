<script lang="ts">
  import type { ThemeMode } from '../types';

  let { theme }: { theme: ThemeMode } = $props();
</script>

<svg class="theme-glyph" viewBox="0 0 32 32" aria-hidden="true">
  {#if theme === 'dark'}
    <path d="M22.4 23.3A10.5 10.5 0 0 1 9.5 6.5 10.7 10.7 0 1 0 22.4 23.3Z"
      fill="#d9e8ff" stroke="#8baae5" stroke-width="1.1" />
    <path d="M9.6 12a10.7 10.7 0 0 0 8 13.7 9.4 9.4 0 0 1-8-13.7Z" fill="#a2c6fc" />
    <path d="M22 4.5q.5 4 4.5 4.5-4 .5-4.5 4.5Q21.5 9.5 17.5 9 21.5 8.5 22 4.5Z"
      fill="#a5f2e7" />
    <path d="M27.5 13.5q.4 2.8 3.2 3.2-2.8.4-3.2 3.2-.4-2.8-3.2-3.2 2.8-.4 3.2-3.2Z"
      fill="#bba7f6" />
    <circle cx="15.8" cy="5.6" r="1.1" fill="#f3e8ff" />
  {:else}
    <path d="M16 2v3m0 14v2M4 12h3m18 0h3m-21-9 2.3 2.3m13.4 13.4 2 2m.3-17.7-2.3 2.3M7 21l2.2-2.2"
      fill="none" stroke="#bb6b21" stroke-width="1.5" stroke-linecap="round" />
    <circle cx="16" cy="12" r="6.8" fill="#ffc354" stroke="#a95725" stroke-width="1.2" />
    <path d="M9.8 13q6.2 2.4 12.4 0a6.3 6.3 0 0 1-12.4 0Z" fill="#ed8050" />
    <path d="M4.5 24c3.5-2.8 7.7-2.8 11.5 0s8 2.8 11.5 0M9 28c3-1.6 5-1.4 7 0s4 1.6 7 0"
      fill="none" stroke="#158a88" stroke-width="1.7" stroke-linecap="round" />
  {/if}
</svg>
