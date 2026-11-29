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
  import { inTauri } from "./lib/api";
  import { loadSettings } from "./lib/settings.svelte";
  import { launch, listenForLaunches } from "./lib/launch.svelte";
  import { listenForInstalls } from "./lib/install.svelte";

  let page = $state<Page>("home");

  $effect(() => {
    loadSettings();
    const offLaunch = listenForLaunches();
    const offInstall = listenForInstalls();
    return () => {
      offLaunch();
      offInstall();
    };
  });

  const pages = { integrations: Integrations, mods: Mods, flags: FastFlags, appearance: Appearance, behaviour: Behaviour, activity: Activity, about: About };
  const Current = $derived(page === "home" ? null : pages[page]);
</script>

<div class="flex h-full">
  <Sidebar bind:page />
  <main class="flex-1 overflow-y-auto">
    <div class="mx-auto max-w-[820px] px-10 pt-8 pb-12">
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

<LaunchDialog bind:open={launch.open} step={launch.step} error={launch.error} updated={launch.updated} />
