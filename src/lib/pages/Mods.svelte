<script lang="ts">
  import { Puzzle, FolderOpen, RefreshCw, PackageOpen } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SettingGroup from "../components/SettingGroup.svelte";
  import SettingRow from "../components/SettingRow.svelte";
  import Switch from "../components/Switch.svelte";
  import Banner from "../components/Banner.svelte";
  import { api } from "../api";
  import { store } from "../settings.svelte";
  import type { ModInfo } from "../types";

  let mods = $state<ModInfo[] | null>(null);
  const refresh = () => api.listMods().then((m) => (mods = m));
  $effect(() => void refresh());
</script>

<PageHeader title="Mods" description="Swap Roblox's fonts, sounds, cursors and textures. Mods are re-applied every launch, so Roblox updates don't undo them.">
  {#snippet actions()}
    <button class="btn btn-ghost btn-icon" title="Refresh" aria-label="Refresh" onclick={refresh}><RefreshCw class="h-4 w-4" /></button>
    <button class="btn btn-primary" onclick={() => api.openModsFolder()}><FolderOpen class="h-4 w-4" /> Open mods folder</button>
  {/snippet}
</PageHeader>

<div class="flex flex-col gap-6">
  {#if store.settings?.modsEnabled === false}
    <Banner tone="warn">Mods are turned off in Behaviour, so none of these will be applied.</Banner>
  {/if}

  {#if mods && mods.length === 0}
    <div class="flex flex-col items-center rounded-xl border border-dashed border-border-strong px-6 py-12 text-center">
      <PackageOpen class="mb-3 h-10 w-10 text-subtle" strokeWidth={1.5} />
      <p class="text-[14px] font-medium">No mods yet</p>
      <p class="mt-1 max-w-sm text-[13px] text-muted">
        Make a folder inside the mods folder for each mod. Put files in it the way they're laid out in Roblox's
        <code>content</code> folder, for example <code>My Font/fonts/arial.ttf</code>.
      </p>
      <button class="btn btn-secondary mt-4" onclick={() => api.openModsFolder()}><FolderOpen class="h-4 w-4" /> Open mods folder</button>
    </div>
  {:else if mods}
    <SettingGroup title="Installed · {mods.filter((m) => m.enabled).length} of {mods.length} enabled">
      {#each mods as mod (mod.name)}
        <SettingRow icon={Puzzle} title={mod.name} description="{mod.fileCount} file{mod.fileCount === 1 ? '' : 's'}">
          <Switch
            label="Enable {mod.name}"
            bind:checked={mod.enabled}
            onchange={(v) => api.setModEnabled(mod.name, v)}
          />
        </SettingRow>
      {/each}
    </SettingGroup>
  {/if}
</div>
