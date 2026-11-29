<script lang="ts">
  import { Plus, Trash2, Play, X, Layers, ChevronDown, Info } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import GameIcon from "../components/GameIcon.svelte";
  import FlagRows from "../components/FlagRows.svelte";
  import FlagQuickSettings from "../components/FlagQuickSettings.svelte";
  import Banner from "../components/Banner.svelte";
  import { api } from "../api";
  import { places, loadPlaces, joinUrl } from "../places.svelte";
  import { profileStore, loadProfiles, saveSoon, parseGameId } from "../profiles.svelte";
  import { play } from "../launch.svelte";
  import type { ModInfo, Platform, Profile } from "../types";

  let mods = $state<ModInfo[]>([]);
  let recent = $state<number[]>([]);
  let open = $state<string | null>(null);
  let gameInput = $state("");
  let inputError = $state<string | null>(null);
  let platform = $state<Platform>("windows");
  // Bumped when quick settings change a profile's flags, so the raw list re-reads them.
  let flagsVersion = $state(0);
  let showRaw = $state(false);

  $effect(() => {
    loadProfiles().then(() => {
      loadPlaces(profileStore.list.flatMap((p) => p.placeIds));
      if (!open && profileStore.list.length === 1) open = profileStore.list[0].id;
    });
    api.listMods().then((m) => (mods = m));
    api.status().then((st) => (platform = st.platform));
    // Most-played games, as quick picks when adding games to a profile.
    api.sessions().then((s) => {
      const time = new Map<number, number>();
      for (const x of s) time.set(x.placeId, (time.get(x.placeId) ?? 0) + (x.end - x.start));
      recent = [...time.entries()].sort((a, b) => b[1] - a[1]).map(([id]) => id).slice(0, 8);
      loadPlaces(recent);
    });
  });

  const name = (id: number) => places[id]?.name ?? `Place ${id}`;
  // A game can only be in one profile; the first one listing it wins.
  const owner = (id: number) => profileStore.list.find((p) => p.placeIds.includes(id));

  function create() {
    const p: Profile = { id: crypto.randomUUID(), name: `Profile ${profileStore.list.length + 1}`, placeIds: [], flags: {}, mods: null };
    profileStore.list.push(p);
    open = p.id;
    saveSoon();
  }

  function remove(p: Profile) {
    profileStore.list.splice(profileStore.list.indexOf(p), 1);
    saveSoon();
  }

  function addGame(p: Profile, id: number) {
    const other = owner(id);
    if (other && other !== p) other.placeIds = other.placeIds.filter((x) => x !== id);
    if (!p.placeIds.includes(id)) p.placeIds.push(id);
    loadPlaces([id]);
    saveSoon();
  }

  function addTyped(p: Profile) {
    const id = parseGameId(gameInput);
    if (!id) {
      inputError = "Paste a game link (roblox.com/games/…) or a place ID.";
      return;
    }
    inputError = null;
    gameInput = "";
    addGame(p, id);
  }

  function setModsMode(p: Profile, custom: boolean) {
    p.mods = custom ? mods.filter((m) => m.enabled).map((m) => m.name) : null;
    saveSoon();
  }

  function toggleMod(p: Profile, mod: string, on: boolean) {
    const set = new Set(p.mods ?? []);
    if (on) set.add(mod);
    else set.delete(mod);
    p.mods = [...set];
    saveSoon();
  }
</script>

<PageHeader title="Profiles" description="Different FastFlags and mods for different games, applied automatically when you launch them.">
  {#snippet actions()}
    <button class="btn btn-primary" onclick={create}><Plus class="h-4 w-4" /> New profile</button>
  {/snippet}
</PageHeader>

<div class="flex flex-col gap-4">
  <Banner>
    Profiles apply when you launch a game from the Roblox website or from Orbit (Play, Rejoin). FastFlags only load when
    Roblox starts, so switching games inside Roblox keeps the profile you launched with.
  </Banner>

  {#if profileStore.loaded && profileStore.list.length === 0}
    <div class="flex flex-col items-center rounded-xl border border-dashed border-border-strong px-6 py-12 text-center">
      <Layers class="mb-3 h-10 w-10 text-subtle" strokeWidth={1.5} />
      <p class="text-[14px] font-medium">No profiles yet</p>
      <p class="mt-1 max-w-sm text-[13px] text-muted">For example: a "Competitive" profile with an uncapped frame rate for shooters, and your normal settings for everything else.</p>
      <button class="btn btn-secondary mt-4" onclick={create}><Plus class="h-4 w-4" /> New profile</button>
    </div>
  {/if}

  {#each profileStore.list as p (p.id)}
    {@const expanded = open === p.id}
    <section class="overflow-hidden rounded-xl border border-border bg-surface">
      <!-- Summary row -->
      <div class="flex items-center gap-3 px-4 py-3">
        <button class="flex min-w-0 flex-1 items-center gap-3 text-left" onclick={() => (open = expanded ? null : p.id)} aria-expanded={expanded}>
          <span class="grid h-9 w-9 shrink-0 place-items-center rounded-lg bg-accent/12 text-accent"><Layers class="h-[18px] w-[18px]" strokeWidth={1.75} /></span>
          <span class="min-w-0 flex-1">
            <span class="block truncate text-[14px] font-semibold">{p.name || "Untitled"}</span>
            <span class="block truncate text-xs text-muted">
              {p.placeIds.length ? p.placeIds.map(name).join(", ") : "No games yet"} · {Object.keys(p.flags).length} flag{Object.keys(p.flags).length === 1 ? "" : "s"} · {p.mods === null ? "global mods" : `${p.mods.length} mod${p.mods.length === 1 ? "" : "s"}`}
            </span>
          </span>
          <span class="flex -space-x-2">
            {#each p.placeIds.slice(0, 4) as id (id)}<span class="rounded-lg ring-2 ring-surface"><GameIcon url={places[id]?.iconUrl} size={28} /></span>{/each}
          </span>
          <ChevronDown class="h-4 w-4 shrink-0 text-subtle transition-transform {expanded ? 'rotate-180' : ''}" />
        </button>
      </div>

      {#if expanded}
        <div class="flex flex-col gap-6 border-t border-border px-4 pt-4 pb-5 animate-fade-in">
          <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted">Name</span>
            <input class="field max-w-xs" bind:value={p.name} oninput={saveSoon} />
          </label>

          <!-- Games -->
          <div>
            <div class="mb-2 text-xs font-medium text-muted">Games</div>
            <div class="flex flex-col gap-1">
              {#each p.placeIds as id (id)}
                <div class="flex items-center gap-3 rounded-lg bg-bg px-3 py-2">
                  <GameIcon url={places[id]?.iconUrl} size={32} />
                  <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{name(id)}</span>
                  <button class="btn btn-secondary py-1 text-xs" onclick={() => play(joinUrl(id))}><Play class="h-3.5 w-3.5" /> Play</button>
                  <button class="btn btn-ghost btn-icon" aria-label="Remove {name(id)}" onclick={() => { p.placeIds = p.placeIds.filter((x) => x !== id); saveSoon(); }}><X class="h-4 w-4" /></button>
                </div>
              {/each}
            </div>
            <div class="mt-2 flex gap-2">
              <input class="field" placeholder="Paste a game link or place ID" bind:value={gameInput} onkeydown={(e) => e.key === "Enter" && addTyped(p)} aria-label="Game link or place ID" />
              <button class="btn btn-secondary" onclick={() => addTyped(p)}>Add</button>
            </div>
            {#if inputError}<p class="mt-1 text-xs text-danger">{inputError}</p>{/if}
            {#if recent.some((id) => !p.placeIds.includes(id))}
              <div class="mt-2 flex flex-wrap items-center gap-1.5">
                <span class="text-xs text-subtle">You play:</span>
                {#each recent.filter((id) => !p.placeIds.includes(id)) as id (id)}
                  {@const other = owner(id)}
                  <button
                    class="inline-flex items-center gap-1.5 rounded-full border border-border bg-bg py-0.5 pr-2.5 pl-0.5 text-xs hover:border-border-strong"
                    title={other ? `Moves it from "${other.name}"` : "Add to this profile"}
                    onclick={() => addGame(p, id)}
                  >
                    <GameIcon url={places[id]?.iconUrl} size={20} /> {name(id)}{#if other}<span class="text-subtle">· in {other.name}</span>{/if}
                  </button>
                {/each}
              </div>
            {/if}
          </div>

          <!-- FastFlags -->
          <div>
            <div class="mb-1 text-xs font-medium text-muted">FastFlags</div>
            <p class="mb-3 text-xs text-subtle">Added on top of your FastFlags page; these win when both set the same flag.</p>
            <FlagQuickSettings flags={p.flags} {platform} onchange={(f) => { p.flags = f; flagsVersion++; saveSoon(); }} />
            <button class="btn btn-ghost mt-3 text-xs" onclick={() => (showRaw = !showRaw)} aria-expanded={showRaw}>
              <ChevronDown class="h-3.5 w-3.5 transition-transform {showRaw ? 'rotate-180' : ''}" /> {showRaw ? "Hide" : "Show"} raw flags ({Object.keys(p.flags).length})
            </button>
            {#if showRaw}
              {#key flagsVersion}
                <div class="mt-2"><FlagRows value={p.flags} onchange={(f) => { p.flags = f; saveSoon(); }} /></div>
              {/key}
            {/if}
          </div>

          <!-- Mods -->
          <div>
            <div class="mb-2 text-xs font-medium text-muted">Mods</div>
            <div class="mb-2 inline-flex rounded-md border border-border bg-bg p-0.5" role="radiogroup" aria-label="Mods for this profile">
              {#each [{ v: false, l: "Same as global" }, { v: true, l: "Choose for this profile" }] as o (o.l)}
                <button role="radio" aria-checked={(p.mods !== null) === o.v} class="rounded-[5px] px-3 py-1 text-xs font-medium {(p.mods !== null) === o.v ? 'bg-surface-2 text-text' : 'text-muted hover:text-text'}" onclick={() => setModsMode(p, o.v)}>{o.l}</button>
              {/each}
            </div>
            {#if p.mods !== null}
              {#if mods.length === 0}
                <p class="flex items-center gap-1.5 text-xs text-muted"><Info class="h-3.5 w-3.5" /> No mods installed yet. Add some on the Mods page.</p>
              {:else}
                <div class="flex flex-col gap-1">
                  {#each mods as m (m.name)}
                    <label class="flex cursor-pointer items-center gap-2.5 rounded-md px-2 py-1.5 text-[13px] hover:bg-surface-2">
                      <input type="checkbox" class="h-4 w-4 accent-[var(--color-accent)]" checked={p.mods.includes(m.name)} onchange={(e) => toggleMod(p, m.name, e.currentTarget.checked)} />
                      {m.name}
                    </label>
                  {/each}
                </div>
              {/if}
            {/if}
          </div>

          <div class="flex justify-end border-t border-border pt-4">
            <button class="btn btn-ghost text-xs hover:text-danger" onclick={() => remove(p)}><Trash2 class="h-4 w-4" /> Delete profile</button>
          </div>
        </div>
      {/if}
    </section>
  {/each}
</div>
