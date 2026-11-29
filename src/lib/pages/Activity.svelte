<script lang="ts">
  import { Play, LogOut, Server } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import GameIcon from "../components/GameIcon.svelte";
  import { api, onActivity } from "../api";
  import { play } from "../launch.svelte";
  import { places, loadPlaces, joinUrl } from "../places.svelte";
  import type { ActivityEvent } from "../types";

  let events = $state<ActivityEvent[]>([]);

  $effect(() => {
    api.activityHistory().then((h) => {
      events = [...h].reverse();
      loadPlaces(events.map((e) => e.placeId));
    });
    const off = onActivity((e) => {
      events.unshift(e);
      loadPlaces([e.placeId]);
    });
    return () => void off.then((fn) => fn());
  });

  // Group by calendar day.
  const groups = $derived.by(() => {
    const out: { day: string; items: ActivityEvent[] }[] = [];
    for (const e of events) {
      const day = new Date(e.at).toLocaleDateString(undefined, { weekday: "long", month: "short", day: "numeric" });
      if (out.at(-1)?.day !== day) out.push({ day, items: [] });
      out.at(-1)!.items.push(e);
    }
    return out;
  });

  // How long each join lasted: until the next join (teleport/new game) or leave.
  // `events` is newest first, so the following event is the previous index.
  const duration = (i: number, list: ActivityEvent[]) => {
    const end = i > 0 ? list[i - 1].at : null;
    if (end == null) return null; // still playing or no end seen
    const m = Math.round((end - list[i].at) / 60000);
    return m < 1 ? "under a minute" : m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${m % 60} min`;
  };

  const time = (ms: number) => new Date(ms).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
</script>

<PageHeader title="Activity" description="Games you've joined while Orbit was running. Read from Roblox's logs on this computer." />

{#if events.length === 0}
  <div class="rounded-xl border border-dashed border-border-strong px-6 py-12 text-center text-[13px] text-muted">
    Join a game and it will show up here.
  </div>
{:else}
  <div class="flex flex-col gap-6">
    {#each groups as group (group.day)}
      <section>
        <h2 class="mb-2 px-1 text-[13px] font-semibold">{group.day}</h2>
        <div class="flex flex-col gap-1">
          {#each group.items as e, i (`${e.at}-${i}`)}
            {#if e.kind === "joining" && e.placeId}
              {@const place = places[e.placeId]}
              <div class="flex items-center gap-4 rounded-lg border border-border bg-surface px-4 py-3">
                <GameIcon url={place?.iconUrl} size={40} />
                <div class="min-w-0 flex-1">
                  <div class="truncate text-[13.5px] font-medium">{place?.name ?? `Place ${e.placeId}`}</div>
                  <div class="flex items-center gap-1.5 text-xs text-muted">
                    {time(e.at)}
                    {#if duration(events.indexOf(e), events)}<span class="text-subtle">·</span><span>played {duration(events.indexOf(e), events)}</span>{/if}
                    {#if e.serverIp}<span class="text-subtle">·</span><Server class="h-3 w-3" /><span class="font-mono">{e.serverIp}</span>{/if}
                  </div>
                </div>
                <button class="btn btn-secondary" onclick={() => play(joinUrl(e.placeId!, e.jobId))} title="Rejoin this server if it's still running">
                  <Play class="h-4 w-4" /> Rejoin
                </button>
              </div>
            {:else if e.kind === "left"}
              <div class="flex items-center gap-2 px-4 py-1.5 text-xs text-subtle">
                <LogOut class="h-3.5 w-3.5" /> Left the game · {time(e.at)}
              </div>
            {/if}
          {/each}
        </div>
      </section>
    {/each}
  </div>
{/if}
