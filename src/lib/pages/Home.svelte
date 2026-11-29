<script lang="ts">
  import { Play, Flag, Puzzle, MessageCircle, FolderOpen, ExternalLink, RotateCw, LoaderCircle, Download } from "@lucide/svelte";
  import type { Page } from "../components/Sidebar.svelte";
  import GameIcon from "../components/GameIcon.svelte";
  import { api } from "../api";
  import { store } from "../settings.svelte";
  import { launch, play } from "../launch.svelte";
  import { places, loadPlaces, joinUrl } from "../places.svelte";
  import { installer, installRoblox, describe, percent } from "../install.svelte";
  import type { ActivityEvent, Status, VersionInfo } from "../types";

  let { onnavigate }: { onnavigate: (p: Page) => void } = $props();

  let status = $state<Status | null>(null);
  let latest = $state<VersionInfo | null>(null);
  let flagCount = $state(0);
  let modCount = $state(0);
  let recent = $state<ActivityEvent[]>([]);

  // Re-read the install after Orbit installs or updates Roblox.
  $effect(() => {
    void installer.generation;
    api.status().then((s) => (status = s));
    api.latestVersion().then((v) => (latest = v)).catch(() => {});
  });

  $effect(() => {
    api.getFastFlags().then((f) => (flagCount = Object.keys(f).length));
    api.listMods().then((m) => (modCount = m.filter((x) => x.enabled).length));
    api.activityHistory().then((h) => {
      // Latest join per place, newest first.
      const seen = new Set<number>();
      recent = [...h].reverse().filter((e) => e.kind === "joining" && e.placeId && !seen.has(e.placeId) && seen.add(e.placeId)).slice(0, 4);
      loadPlaces(recent.map((e) => e.placeId));
    });
  });

  const installState = $derived.by(() => {
    if (!status) return { label: "Checking Roblox…", tone: "muted" };
    if (!status.install) return { label: "Roblox isn't installed", tone: "danger" };
    const hash = status.install.versionHash;
    if (hash && latest) return hash === latest.clientVersionUpload ? { label: "Up to date", tone: "ok" } : { label: "Update available", tone: "warn" };
    return { label: "Installed", tone: "ok" };
  });
  const heading = $derived(
    installer.running ? "Installing Roblox" : status && !status.install ? "Let's get you set up" : "Ready to play",
  );
  const canUpdate = $derived(installState.label === "Update available");
  const source = $derived(status?.install ? (status.install.managed ? "Installed by Orbit" : "Official Roblox install") : null);
  const dot = { muted: "bg-subtle", danger: "bg-danger", ok: "bg-ok", warn: "bg-warn" } as const;

  const ago = (ms: number) => {
    const m = Math.round((Date.now() - ms) / 60000);
    if (m < 1) return "just now";
    if (m < 60) return `${m} min ago`;
    const h = Math.round(m / 60);
    return h < 24 ? `${h} h ago` : `${Math.round(h / 24)} d ago`;
  };
</script>

<!-- Hero -->
<section
  class="relative mb-6 overflow-hidden rounded-2xl border border-border p-7"
  style="background:
    radial-gradient(120% 140% at 100% 0%, color-mix(in oklab, var(--color-accent) 38%, transparent) 0%, transparent 55%),
    radial-gradient(80% 120% at 0% 100%, color-mix(in oklab, var(--color-accent) 14%, transparent) 0%, transparent 60%),
    var(--color-surface);"
>
  <img src="/logo.svg" alt="" class="pointer-events-none absolute -top-10 -right-10 h-56 w-56 opacity-[0.07]" />
  <div class="relative flex items-end justify-between gap-6">
    <div>
      <p class="mb-1 text-xs font-medium tracking-wide text-muted uppercase">Orbit Launcher</p>
      <h1 class="font-display text-[34px] leading-tight font-semibold tracking-tight">{heading}</h1>
      {#if installer.running}
        <div class="mt-3 w-80" role="status" aria-live="polite">
          <div class="mb-1.5 flex justify-between text-[13px] text-muted">
            <span>{describe(installer.progress)}</span>
            <span class="tabular-nums">{Math.round(percent(installer.progress))}%</span>
          </div>
          <div class="h-1.5 overflow-hidden rounded-full bg-surface-2">
            <div class="h-full rounded-full bg-accent transition-[width] duration-200" style="width: {Math.max(3, percent(installer.progress))}%"></div>
          </div>
        </div>
      {:else}
        <div class="mt-3 flex items-center gap-2 text-[13px] text-muted">
          <span class="h-2 w-2 rounded-full {dot[installState.tone as keyof typeof dot]}"></span>
          {installState.label}
          {#if source}<span class="text-subtle">· {source}</span>{/if}
        </div>
        {#if installer.error}<p class="mt-2 max-w-md text-xs text-danger">{installer.error}</p>{/if}
      {/if}
    </div>
    <div class="flex items-center gap-2">
      {#if canUpdate && !installer.running}
        <button class="btn btn-secondary h-12 rounded-xl px-5" onclick={installRoblox}><Download class="h-4 w-4" /> Update</button>
      {/if}
      {#if status && !status.install}
        <button class="btn btn-primary h-12 rounded-xl px-7 text-[15px] font-semibold shadow-lg shadow-accent/25" disabled={installer.running} onclick={installRoblox}>
          {#if installer.running}<LoaderCircle class="h-5 w-5 animate-spin" />{:else}<Download class="h-5 w-5" />{/if}
          Install Roblox
        </button>
      {:else}
        <button
          class="btn btn-primary h-12 rounded-xl px-7 text-[15px] font-semibold shadow-lg shadow-accent/25"
          disabled={!status?.install || launch.busy || installer.running}
          onclick={() => play()}
        >
          {#if launch.busy}<LoaderCircle class="h-5 w-5 animate-spin" />{:else}<Play class="h-5 w-5" fill="currentColor" />{/if}
          Launch Roblox
        </button>
      {/if}
    </div>
  </div>
</section>

<!-- Quick status tiles -->
<div class="mb-8 grid grid-cols-3 gap-3">
  {#each [
    { icon: Flag, label: "FastFlags", value: store.settings?.fastFlagsEnabled === false ? "Off" : `${flagCount} set`, page: "flags" },
    { icon: Puzzle, label: "Mods", value: store.settings?.modsEnabled === false ? "Off" : `${modCount} enabled`, page: "mods" },
    { icon: MessageCircle, label: "Discord presence", value: store.settings?.discordRpc ? "On" : "Off", page: "integrations" },
  ] as tile (tile.label)}
    <button
      class="group flex items-center gap-3 rounded-xl border border-border bg-surface p-4 text-left transition-colors hover:bg-surface-hover"
      onclick={() => onnavigate(tile.page as Page)}
    >
      <span class="grid h-9 w-9 place-items-center rounded-lg bg-accent/12 text-accent"><tile.icon class="h-[18px] w-[18px]" strokeWidth={1.75} /></span>
      <span>
        <span class="block text-xs text-muted">{tile.label}</span>
        <span class="block text-[14px] font-semibold">{tile.value}</span>
      </span>
    </button>
  {/each}
</div>

<!-- Recent games -->
<section>
  <div class="mb-3 flex items-center justify-between">
    <h2 class="text-[13px] font-semibold">Jump back in</h2>
    <button class="btn btn-ghost py-1 text-xs" onclick={() => onnavigate("activity")}>See all</button>
  </div>
  {#if recent.length === 0}
    <div class="rounded-xl border border-dashed border-border-strong px-6 py-8 text-center text-[13px] text-muted">
      Games you play show up here so you can rejoin in one click.
    </div>
  {:else}
    <div class="grid grid-cols-2 gap-3">
      {#each recent as e (e.placeId)}
        {@const place = places[e.placeId!]}
        <div class="flex items-center gap-3 rounded-xl border border-border bg-surface p-3">
          <GameIcon url={place?.iconUrl} size={48} />
          <div class="min-w-0 flex-1">
            <div class="truncate text-[13.5px] font-medium">{place?.name ?? `Place ${e.placeId}`}</div>
            <div class="truncate text-xs text-muted">{place?.creator ? `${place.creator} · ` : ""}{ago(e.at)}</div>
          </div>
          <button class="btn btn-secondary btn-icon" title="Play again" aria-label="Play {place?.name ?? e.placeId} again" onclick={() => play(joinUrl(e.placeId!))}>
            <Play class="h-4 w-4" />
          </button>
        </div>
      {/each}
    </div>
  {/if}
</section>

<div class="mt-8 flex gap-2">
  <button class="btn btn-ghost text-xs" onclick={() => api.openModsFolder()}><FolderOpen class="h-4 w-4" /> Mods folder</button>
  <a class="btn btn-ghost text-xs" href="https://www.roblox.com/home" target="_blank" rel="noreferrer"><ExternalLink class="h-4 w-4" /> roblox.com</a>
  <button class="btn btn-ghost text-xs" onclick={() => location.reload()}><RotateCw class="h-4 w-4" /> Refresh</button>
</div>
