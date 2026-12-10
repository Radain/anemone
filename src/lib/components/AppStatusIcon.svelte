<script lang="ts">
  import type { AppState } from '../types';

  let { state }: { state: AppState } = $props();
</script>

<svg class="app-status {state}" viewBox="0 0 16 16" aria-hidden="true">
  {#if state === 'background'}
    <circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="1.5" />
    <circle cx="8" cy="8" r="3" fill="currentColor" />
  {:else if state === 'active'}
    <circle cx="8" cy="8" r="5.5" fill="currentColor" />
  {:else}
    <circle cx="8" cy="8" r="5.25" fill="none" stroke="currentColor" stroke-width="1.5" />
  {/if}
</svg>
