<script lang="ts">
  import Sidebar, { type Page } from "./lib/components/Sidebar.svelte";
  import LaunchDialog from "./lib/components/LaunchDialog.svelte";
  import Home from "./lib/pages/Home.svelte";
  import Integrations from "./lib/pages/Integrations.svelte";
  import Mods from "./lib/pages/Mods.svelte";
  import FastFlags from "./lib/pages/FastFlags.svelte";
  import Appearance from "./lib/pages/Appearance.svelte";
  import Behaviour from "./lib/pages/Behaviour.svelte";
  import Activity from "./lib/pages/Activity.svelte";
  import About from "./lib/pages/About.svelte";
  import Stats from "./lib/pages/Stats.svelte";
  import Profiles from "./lib/pages/Profiles.svelte";
  import { inTauri } from "./lib/api";
  import { loadSettings } from "./lib/settings.svelte";
  import { launch, listenForLaunches } from "./lib/launch.svelte";
  import { listenForInstalls } from "./lib/install.svelte";
  import { listenForGame, currentBackdrop, nowPlaying } from "./lib/nowPlaying.svelte";
  import { store } from "./lib/settings.svelte";
  import { loadProfiles } from "./lib/profiles.svelte";
  import { fade } from "svelte/transition";

  let page = $state<Page>("home");

  $effect(() => {
    loadSettings();
    loadProfiles();
    const offLaunch = listenForLaunches();
    const offInstall = listenForInstalls();
    const offGame = listenForGame();
    return () => {
      offLaunch();
      offInstall();
      offGame();
    };
  });

  const pages = { stats: Stats, profiles: Profiles, integrations: Integrations, mods: Mods, flags: FastFlags, appearance: Appearance, behaviour: Behaviour, activity: Activity, about: About };
  // In-game theme: the game's thumbnail, blurred, behind every page.
  const backdrop = $derived(store.settings?.matchGameTheme && nowPlaying.game ? currentBackdrop() : null);

  const Current = $derived(page === "home" ? null : pages[page]);
</script>

<div class="flex h-full">
  <Sidebar bind:page />
  <main class="relative flex-1 overflow-y-auto">
    {#key backdrop}
      {#if backdrop}
        <div class="pointer-events-none fixed inset-0 left-56 overflow-hidden" aria-hidden="true" transition:fade={{ duration: 700 }}>
          <img src={backdrop} alt="" class="h-full w-full scale-125 object-cover opacity-35 blur-3xl saturate-150" />
          <div class="absolute inset-0 bg-gradient-to-b from-bg/30 via-bg/70 to-bg"></div>
        </div>
      {/if}
    {/key}
    <div class="relative mx-auto max-w-[820px] px-10 pt-8 pb-12">
      {#if !inTauri}
        <p class="mb-4 rounded-md border border-warn/30 bg-warn/10 px-3 py-1.5 text-xs text-warn">
          Browser preview with mock data. Run <code>npm run tauri dev</code> for the real app.
        </p>
      {/if}
      {#key page}
        <div class="animate-fade-in">
          {#if Current}<Current />{:else}<Home onnavigate={(p: Page) => (page = p)} />{/if}
        </div>
      {/key}
    </div>
  </main>
</div>

<LaunchDialog bind:open={launch.open} step={launch.step} error={launch.error} updated={launch.updated} profile={launch.profile} />
