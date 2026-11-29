<script lang="ts">
  import { Play, Flag, Puzzle, MessageCircle, FolderOpen, ExternalLink, RotateCw, LoaderCircle, Download, Users, Server, ThumbsUp, Eye, Timer } from "@lucide/svelte";
  import type { Page } from "../components/Sidebar.svelte";
  import GameIcon from "../components/GameIcon.svelte";
  import { api } from "../api";
  import { store } from "../settings.svelte";
  import { launch, play } from "../launch.svelte";
  import { places, loadPlaces, joinUrl } from "../places.svelte";
  import { installer, installRoblox, describe, percent } from "../install.svelte";
  import { nowPlaying, currentPlace, hasLive } from "../nowPlaying.svelte";
  import { profileFor } from "../profiles.svelte";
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

  // Ticking play timer for the "Now playing" hero.
  let now = $state(Date.now());
  $effect(() => {
    const t = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(t);
  });
  const playing = $derived(nowPlaying.game ? { game: nowPlaying.game, place: currentPlace() } : null);
  const elapsed = $derived.by(() => {
    if (!playing) return "";
    const s = Math.max(0, Math.floor((now - playing.game.startedAt) / 1000));
    const pad = (n: number) => String(n).padStart(2, "0");
    const [h, m] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60)];
    return h ? `${h}:${pad(m)}:${pad(s % 60)}` : `${m}:${pad(s % 60)}`;
  });

  const countdown = $derived.by(() => {
    const end = nowPlaying.live.timeEnd;
    if (end.kind !== "at") return null;
    const s = Math.max(0, Math.floor((end.ms - now) / 1000));
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  });

  // 6338286589 → "6.3B"
  const compact = (n: number) => new Intl.NumberFormat(undefined, { notation: "compact", maximumFractionDigits: 1 }).format(n);
  const rating = (up: number, down: number) => (up + down ? `${Math.round((up / (up + down)) * 100)}%` : "—");
  const statTiles = $derived.by(() => {
    const st = nowPlaying.stats;
    if (!st) return [];
    const server = nowPlaying.server;
    return [
      { icon: Users, label: "Playing now", value: st.playing.toLocaleString() },
      {
        icon: Server,
        label: "Your server",
        value: server ? `${server.playing}/${server.maxPlayers}` : `max ${st.maxPlayers}`,
        hint: server
          ? server.ping != null ? `${server.ping} ms ping` : undefined
          : nowPlaying.serverStatus === "not-found" ? "Too many servers to find yours"
          : nowPlaying.serverStatus === "unavailable" ? "Couldn't check right now"
          : "Looking…",
      },
      { icon: ThumbsUp, label: "Liked", value: rating(st.upVotes, st.downVotes), hint: `${compact(st.upVotes + st.downVotes)} votes` },
      { icon: Eye, label: "Visits", value: compact(st.visits), hint: `${compact(st.favorites)} favourites` },
    ];
  });

  const ago = (ms: number) => {
    const m = Math.round((Date.now() - ms) / 60000);
    if (m < 1) return "just now";
    if (m < 60) return `${m} min ago`;
    const h = Math.round(m / 60);
    return h < 24 ? `${h} h ago` : `${Math.round(h / 24)} d ago`;
  };
</script>

<!-- Hero -->
{#if playing}
  {@const thumb = playing.place?.thumbnailUrl ?? playing.place?.iconUrl}
  <section class="relative mb-6 h-[232px] overflow-hidden rounded-2xl border border-border bg-surface animate-fade-in">
    {#if thumb}<img src={thumb} alt="" class="absolute inset-0 h-full w-full object-cover" />{/if}
    <div class="absolute inset-0 bg-gradient-to-t from-black/90 via-black/45 to-black/5"></div>
    <div class="relative flex h-full items-end justify-between gap-6 p-7 text-white">
      <div class="flex min-w-0 items-end gap-4">
        <GameIcon url={playing.place?.iconUrl} size={68} />
        <div class="min-w-0">
          <p class="mb-1 flex items-center gap-2 text-xs font-medium tracking-wide text-white/75 uppercase">
            <span class="h-2 w-2 animate-pulse rounded-full bg-accent"></span> Now playing
          </p>
          <h1 class="truncate font-display text-[30px] leading-tight font-semibold tracking-tight">{playing.place?.name ?? `Place ${playing.game.placeId}`}</h1>
          <p class="mt-0.5 text-[13px] text-white/75">
            {#if playing.place?.creator}by {playing.place.creator} · {/if}<span class="font-mono tabular-nums">{elapsed}</span>
            {#if nowPlaying.stats?.genre}<span class="text-white/55"> · {nowPlaying.stats.genre}</span>{/if}
          </p>
          {#if hasLive()}
            <!-- Reported by the game itself (Bloxstrap message format). -->
            <div class="mt-2.5 inline-flex max-w-full items-center gap-2 rounded-full bg-white/15 px-3 py-1 text-[13px] backdrop-blur-md" title="Reported by the game">
              <span class="h-1.5 w-1.5 shrink-0 rounded-full bg-accent"></span>
              <span class="truncate font-medium">{nowPlaying.live.details ?? ""}</span>
              {#if nowPlaying.live.details && nowPlaying.live.state}<span class="text-white/50">·</span>{/if}
              <span class="truncate text-white/85">{nowPlaying.live.state ?? ""}</span>
              {#if countdown}<span class="flex shrink-0 items-center gap-1 font-mono text-white/85 tabular-nums"><Timer class="h-3.5 w-3.5" />{countdown}</span>{/if}
            </div>
          {/if}
        </div>
      </div>
      <a
        class="btn btn-primary h-10 shrink-0 rounded-lg px-5"
        href="https://www.roblox.com/games/{playing.game.placeId}"
        target="_blank"
        rel="noreferrer"
      >
        <ExternalLink class="h-4 w-4" /> Game page
      </a>
    </div>
  </section>
{:else}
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
{/if}

{#if playing && statTiles.length}
  <!-- Live game stats from Roblox, refreshed every minute -->
  <div class="mb-3 grid grid-cols-4 gap-3 animate-fade-in">
    {#each statTiles as t (t.label)}
      <div class="rounded-xl border border-border bg-surface p-3.5" title={t.hint}>
        <div class="mb-1 flex items-center gap-1.5 text-xs text-muted"><t.icon class="h-3.5 w-3.5" strokeWidth={1.75} /> {t.label}</div>
        <div class="text-[17px] font-semibold tabular-nums">{t.value}</div>
        {#if t.hint}<div class="truncate text-[11px] text-subtle">{t.hint}</div>{/if}
      </div>
    {/each}
  </div>
{/if}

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
            <div class="truncate text-xs text-muted">
              {#if profileFor(e.placeId!)}<span class="text-accent">{profileFor(e.placeId!)?.name}</span> · {/if}{place?.creator ? `${place.creator} · ` : ""}{ago(e.at)}
            </div>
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
