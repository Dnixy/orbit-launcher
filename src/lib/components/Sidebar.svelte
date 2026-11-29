<script lang="ts" module>
  export type Page = "home" | "stats" | "profiles" | "integrations" | "mods" | "flags" | "appearance" | "behaviour" | "activity" | "about";
</script>

<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import { House, Plug, Puzzle, Flag, Palette, SlidersHorizontal, History, Info, ChartColumn, Layers } from "@lucide/svelte";
  import GameIcon from "./GameIcon.svelte";
  import { nowPlaying, currentPlace } from "../nowPlaying.svelte";

  let { page = $bindable<Page>("home") }: { page?: Page } = $props();

  type Item = { id: Page; label: string; icon: LucideIcon };
  const main: Item[] = [
    { id: "home", label: "Home", icon: House },
    { id: "stats", label: "Your Roblox", icon: ChartColumn },
    { id: "profiles", label: "Profiles", icon: Layers },
    { id: "integrations", label: "Integrations", icon: Plug },
    { id: "mods", label: "Mods", icon: Puzzle },
    { id: "flags", label: "FastFlags", icon: Flag },
    { id: "appearance", label: "Appearance", icon: Palette },
    { id: "behaviour", label: "Behaviour", icon: SlidersHorizontal },
    { id: "activity", label: "Activity", icon: History },
  ];
  const footer: Item[] = [{ id: "about", label: "About", icon: Info }];
</script>

{#snippet navItem(item: Item)}
  {@const active = page === item.id}
  <button
    type="button"
    class="relative flex h-9 w-full items-center gap-3 rounded-md px-3 text-left text-[13px] transition-colors
      focus-visible:outline-2 focus-visible:outline-accent
      {active ? 'bg-surface-2 font-medium text-text' : 'text-muted hover:bg-surface-2/60 hover:text-text'}"
    aria-current={active ? "page" : undefined}
    onclick={() => (page = item.id)}
  >
    <span
      class="absolute top-1/2 left-0 w-[3px] -translate-y-1/2 rounded-full bg-accent transition-all duration-200
        {active ? 'h-4 opacity-100' : 'h-0 opacity-0'}"
    ></span>
    <item.icon class="h-[18px] w-[18px] {active ? 'text-accent' : ''}" strokeWidth={1.75} />
    {item.label}
  </button>
{/snippet}

<nav class="flex w-56 shrink-0 flex-col border-r border-border bg-sidebar px-2 pt-4 pb-3" aria-label="Main">
  <div class="mb-5 flex items-center gap-2.5 px-3">
    <img src="/logo.svg" alt="" class="h-7 w-7" />
    <span class="font-display text-[15px] font-semibold tracking-tight">Orbit</span>
  </div>
  <div class="flex flex-col gap-0.5">
    {#each main as item (item.id)}{@render navItem(item)}{/each}
  </div>
  {#if nowPlaying.game}
    {@const place = currentPlace()}
    <button
      type="button"
      class="mt-auto mb-2 flex items-center gap-2.5 rounded-lg border border-accent/30 bg-accent/10 p-2 text-left transition-colors hover:bg-accent/15 animate-fade-in"
      onclick={() => (page = "home")}
      title="Now playing"
    >
      <GameIcon url={place?.iconUrl} size={32} />
      <span class="min-w-0 flex-1">
        <span class="flex items-center gap-1.5 text-[11px] font-medium text-accent">
          <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-accent"></span> Playing
        </span>
        <span class="block truncate text-xs font-medium">{place?.name ?? "Roblox"}</span>
      </span>
    </button>
  {/if}
  <div class="{nowPlaying.game ? '' : 'mt-auto'} flex flex-col gap-0.5 border-t border-border pt-2">
    {#each footer as item (item.id)}{@render navItem(item)}{/each}
  </div>
</nav>
