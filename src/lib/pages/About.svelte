<script lang="ts">
  import { ShieldCheck, Scale, Heart } from "@lucide/svelte";
  import SettingGroup from "../components/SettingGroup.svelte";
  import SettingRow from "../components/SettingRow.svelte";
  import { api } from "../api";

  let version = $state("");
  $effect(() => {
    api.status().then((s) => (version = s.launcherVersion));
  });
</script>

<div class="mb-8 flex items-center gap-5">
  <img src="/logo.svg" alt="" class="h-20 w-20" />
  <div>
    <h1 class="font-display text-[28px] leading-tight font-semibold tracking-tight">Orbit</h1>
    <p class="text-[13px] text-muted">A Roblox launcher for Windows and macOS · version {version}</p>
  </div>
</div>

<div class="flex flex-col gap-6">
  <SettingGroup title="Privacy">
    <SettingRow icon={ShieldCheck} title="Your data stays on your computer" description="Orbit only talks to Roblox: to check for client updates and to look up game names and icons." />
  </SettingGroup>
  <SettingGroup title="Credits">
    <SettingRow icon={Heart} title="Inspired by Bloxstrap, Fishstrap and AppleBlox" description="Community launchers that showed what Roblox launching could be." />
    <SettingRow icon={Heart} title="FastFlag notes" description="Quick settings follow Roblox's official FastFlag allowlist, with descriptions informed by community testing in Dantezz025/Roblox-Fast-Flags (MIT)." />
    <SettingRow icon={Scale} title="Not affiliated with Roblox" description="Orbit is an independent project. Roblox is a trademark of Roblox Corporation." />
  </SettingGroup>
</div>
