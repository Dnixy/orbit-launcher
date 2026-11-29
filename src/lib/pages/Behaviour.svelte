<script lang="ts">
  import { Flag, Puzzle, LogOut, RefreshCw, Download } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SettingGroup from "../components/SettingGroup.svelte";
  import SettingRow from "../components/SettingRow.svelte";
  import Switch from "../components/Switch.svelte";
  import { store, updateSettings } from "../settings.svelte";
  import { installer, installRoblox, describe, percent } from "../install.svelte";
</script>

<PageHeader title="Behaviour" description="What Orbit does each time you launch Roblox." />

{#if store.settings}
  <div class="flex flex-col gap-6">
    <SettingGroup title="Roblox">
      <SettingRow icon={RefreshCw} title="Keep Roblox up to date" description="Check for a new version before every launch and install it first.">
        <Switch label="Keep Roblox up to date" checked={store.settings.autoUpdate} onchange={(v) => updateSettings({ autoUpdate: v })} />
      </SettingRow>
      <SettingRow
        icon={Download}
        title="Reinstall Roblox"
        description={installer.running ? `${describe(installer.progress)} (${Math.round(percent(installer.progress))}%)` : installer.error ?? "Download a fresh copy of the latest version. Fixes most launch problems."}
      >
        <button class="btn btn-secondary" disabled={installer.running} onclick={installRoblox}>{installer.running ? "Installing…" : "Reinstall"}</button>
      </SettingRow>
    </SettingGroup>

    <SettingGroup title="Before launching">
      <SettingRow icon={Flag} title="Apply FastFlags" description="Write your flags into Roblox. Turning this off clears them.">
        <Switch label="Apply FastFlags" checked={store.settings.fastFlagsEnabled} onchange={(v) => updateSettings({ fastFlagsEnabled: v })} />
      </SettingRow>
      <SettingRow icon={Puzzle} title="Apply mods" description="Copy your enabled mods into Roblox. Re-applied after every Roblox update.">
        <Switch label="Apply mods" checked={store.settings.modsEnabled} onchange={(v) => updateSettings({ modsEnabled: v })} />
      </SettingRow>
    </SettingGroup>

    <SettingGroup title="After launching">
      <SettingRow icon={LogOut} title="Close Orbit" description="Quit once Roblox has started. Game history stops recording while Orbit is closed.">
        <Switch label="Close Orbit after launching" checked={store.settings.closeOnLaunch} onchange={(v) => updateSettings({ closeOnLaunch: v })} />
      </SettingRow>
    </SettingGroup>
  </div>
{/if}
