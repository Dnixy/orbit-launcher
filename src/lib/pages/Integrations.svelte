<script lang="ts">
  import { MessageCircle, Link, History, MapPin, UserPlus } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SettingGroup from "../components/SettingGroup.svelte";
  import SettingRow from "../components/SettingRow.svelte";
  import Switch from "../components/Switch.svelte";
  import Banner from "../components/Banner.svelte";
  import DiscordCard from "../components/DiscordCard.svelte";
  import Segmented from "../components/Segmented.svelte";
  import { api, onDiscordStatus } from "../api";
  import type { DiscordStatus, Presence } from "../types";
  import { store, updateSettings } from "../settings.svelte";

  let discord = $state<DiscordStatus | null>(null);
  let previewMode = $state<"now" | "game">("now");

  $effect(() => {
    api.discordStatus().then((s) => (discord = s));
    const off = onDiscordStatus((s) => (discord = s));
    return () => void off.then((fn) => fn());
  });

  const sample = $derived<Presence>({
    inGame: true,
    details: "Your game's name",
    state: "by its creator",
    detailsUrl: null,
    largeImage: "orbit",
    largeText: "Game icon",
    smallImage: "orbit",
    smallText: "Launched with Orbit",
    startedAt: Date.now() - 84_000,
    endsAt: null,
    buttons: [{ label: "View game", url: "https://www.roblox.com" }, ...(store.settings?.discordAllowJoin ? [{ label: "Join server", url: "https://www.roblox.com" }] : [])],
  });
  const preview = $derived(previewMode === "game" || !discord?.presence ? sample : discord.presence);

  const connection = $derived.by(() => {
    if (!discord) return null;
    if (!discord.configured) return { tone: "warn", text: "Not set up: this build has no Discord application ID." };
    if (!discord.enabled) return { tone: "muted", text: "Off" };
    return discord.connected ? { tone: "ok", text: "Connected to Discord" } : { tone: "muted", text: "Waiting for Discord to open…" };
  });
  const dot = { ok: "bg-ok", warn: "bg-warn", muted: "bg-subtle" } as const;

  let note = $state<{ tone: "ok" | "danger"; text: string } | null>(null);

  async function register() {
    try {
      await api.registerHandler();
      note = { tone: "ok", text: "Done. Pressing Play on roblox.com now goes through Orbit." };
    } catch (e) {
      note = { tone: "danger", text: String(e) };
    }
  }
</script>

<PageHeader title="Integrations" description="Connect Orbit to Discord and the Roblox website." />

<div class="flex flex-col gap-6">
  {#if store.settings}
    <SettingGroup title="Discord">
      <SettingRow icon={MessageCircle} title="Show what you're playing" description="The game, its icon, who made it and how long you've played, on your Discord profile.">
        <Switch label="Discord Rich Presence" checked={store.settings.discordRpc} onchange={(v) => updateSettings({ discordRpc: v })} />
      </SettingRow>
      <SettingRow icon={UserPlus} title="Let people join your server" description="Adds a Join server button. Anyone who can see your profile can use it.">
        <Switch label="Let people join your server" checked={store.settings.discordAllowJoin} onchange={(v) => updateSettings({ discordAllowJoin: v })} />
      </SettingRow>

      {#if store.settings.discordRpc}
        <div class="flex items-start gap-6 rounded-lg border border-border bg-surface p-4">
          <div class="flex w-48 shrink-0 flex-col gap-3">
            <div>
              <div class="text-[13.5px] font-medium">Preview</div>
              <div class="text-xs text-muted">How your Discord profile looks.</div>
            </div>
            <Segmented
              label="Preview"
              bind:value={previewMode}
              options={[{ value: "now", label: "Right now" }, { value: "game", label: "In a game" }]}
            />
            {#if connection}
              <div class="flex items-center gap-2 text-xs text-muted">
                <span class="h-2 w-2 shrink-0 rounded-full {dot[connection.tone as keyof typeof dot]}"></span>
                {connection.text}
              </div>
            {/if}
          </div>
          <div class="flex flex-1 justify-end"><DiscordCard presence={preview} /></div>
        </div>
      {/if}
    </SettingGroup>
  {/if}

  <SettingGroup title="Roblox website">
    <SettingRow icon={Link} title="Launch games from the website through Orbit" description="Your FastFlags and mods apply when you press Play on roblox.com.">
      <button class="btn btn-secondary" onclick={register}>Set up</button>
    </SettingRow>
    {#if note}<Banner tone={note.tone}>{note.text}</Banner>{/if}
  </SettingGroup>

  <SettingGroup title="Activity">
    <SettingRow icon={History} title="Game history" description="Read from Roblox's log files on this computer. Always on; nothing is uploaded." />
    <SettingRow icon={MapPin} title="Server location" description="Show where the server you joined is. Coming soon." />
  </SettingGroup>
</div>
