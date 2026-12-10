<script lang="ts">
  import { tick } from 'svelte';
  import { anemone } from '../stores/anemone.svelte';
  import ControlIcon from './ControlIcon.svelte';
  import ThemeGlyph from './ThemeGlyph.svelte';

  let trigger: HTMLButtonElement;
  let picker: HTMLElement;

  const activeTheme = $derived(anemone.activeCustomTheme
    ? `custom:${anemone.activeCustomTheme.id}`
    : `builtin:${anemone.effectiveBaseTheme}`);
  const choices = $derived([
    { id: 'builtin:dark', name: anemone.t('settings.themeDark'), base: 'dark' as const },
    { id: 'builtin:light', name: anemone.t('settings.themeLight'), base: 'light' as const },
    ...anemone.themes.map((theme) => ({
      id: `custom:${theme.id}`, name: theme.name, base: theme.base,
    })),
  ]);

  async function onToggle(event: ToggleEvent) {
    if (event.newState !== 'open') return;
    await tick();
    picker?.querySelector<HTMLButtonElement>('[aria-pressed="true"]')?.focus();
  }

  function positionPicker() {
    const bounds = trigger.getBoundingClientRect();
    picker.style.setProperty('--popover-x', `${bounds.left}px`);
    picker.style.setProperty('--popover-y', `${bounds.bottom}px`);
  }

  function selectTheme(id: string) {
    if (id !== activeTheme) anemone.selectThemeChoice(id);
    picker.hidePopover();
    trigger.focus({ preventScroll: true });
  }
</script>

<svelte:window onresize={positionPicker} />

<button
  type="button"
  class="theme-trigger floating-control"
  bind:this={trigger}
  popovertarget="anemone-theme-picker"
  title={anemone.t('bar.chooseTheme')}
  aria-label={`${anemone.t('bar.chooseTheme')}: ${choices.find((theme) => theme.id === activeTheme)?.name ?? ''}`}
>
  {#key anemone.effectiveBaseTheme}
    <span class="theme-emblem"><ThemeGlyph theme={anemone.effectiveBaseTheme} /></span>
  {/key}
</button>

<section
  id="anemone-theme-picker"
  class="theme-picker floating-popover"
  popover="auto"
  aria-labelledby="anemone-theme-title"
  bind:this={picker}
  onbeforetoggle={positionPicker}
  ontoggle={onToggle}
>
  <h2 id="anemone-theme-title">{anemone.t('settings.theme')}</h2>
  {#each choices as choice (choice.id)}
    <button type="button" class="theme-choice" aria-pressed={choice.id === activeTheme}
      onclick={() => selectTheme(choice.id)}>
      <ThemeGlyph theme={choice.base} />
      <span>{choice.name}</span>
      {#if choice.id === activeTheme}<ControlIcon name="check" />{/if}
    </button>
  {/each}
</section>

<style>
  .theme-trigger {
    display: grid;
    place-items: center;
  }

  .theme-emblem {
    display: grid;
    place-items: center;
    animation: theme-appear var(--theme-motion) ease-out both;
  }

  .theme-trigger :global(.theme-glyph) {
    width: var(--theme-icon-size);
    height: var(--theme-icon-size);
  }

  .theme-picker {
    left: clamp(var(--space-sm), calc(var(--popover-x) + var(--space-sm)),
      calc(100vw - var(--theme-picker-width) - var(--space-sm)));
    width: min(var(--theme-picker-width), calc(100vw - var(--space-md)));
  }

  .theme-picker:popover-open {
    animation: theme-picker-appear var(--theme-motion) ease-out both;
  }

  h2 {
    margin: var(--space-xs) var(--space-sm) var(--space-sm);
    font-size: var(--font-size-sm);
    color: var(--text-secondary);
  }

  .theme-choice {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-sm);
    width: 100%;
    min-height: var(--launcher-target-height);
    padding: var(--space-xs) var(--space-sm);
    text-align: start;
    overflow-wrap: anywhere;
  }

  .theme-choice[aria-pressed='true'] {
    color: var(--text-primary);
    background: var(--accent-muted);
  }

  .theme-choice :global(.theme-glyph) {
    width: var(--theme-icon-size);
    height: var(--theme-icon-size);
  }

  @keyframes theme-appear {
    from { opacity: 0; transform: translateY(28%) rotate(-24deg) scale(0.7); }
    to { opacity: 1; transform: translateY(0) rotate(0) scale(1); }
  }

  @keyframes theme-picker-appear {
    from { opacity: 0; transform: translateY(-4px); }
    to { opacity: 1; transform: translateY(0); }
  }

  @media (prefers-reduced-motion: reduce) {
    .theme-emblem,
    .theme-picker:popover-open {
      animation: none;
    }
  }
</style>
