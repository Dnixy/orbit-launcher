<script lang="ts">
  import { Flame, Trophy, CalendarDays, SunMoon, Copy, Check, TrendingUp, TrendingDown } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Segmented from "../components/Segmented.svelte";
  import GameIcon from "../components/GameIcon.svelte";
  import { api } from "../api";
  import { places, loadPlaces } from "../places.svelte";
  import { computeStats, formatDuration, type Range } from "../playStats";
  import type { Session } from "../types";

  let sessions = $state<Session[] | null>(null);
  let range = $state<Range>("week");
  let copied = $state(false);

  $effect(() => {
    api.sessions().then((s) => {
      sessions = s;
      loadPlaces(s.map((x) => x.placeId));
    });
  });

  const stats = $derived(sessions ? computeStats(sessions, range) : null);
  const maxBar = $derived(stats ? Math.max(1, ...stats.chart.map((b) => b.ms)) : 1);
  const name = (id: number) => places[id]?.name ?? `Place ${id}`;
  const rangeWord = { week: "this week", month: "in the last 30 days", year: "this year", all: "in total" } as const;

  async function copySummary() {
    if (!stats) return;
    const top = stats.top.slice(0, 3).map((g, i) => `${i + 1}. ${name(g.placeId)} (${formatDuration(g.ms)})`).join("\n");
    const text = [
      `My Roblox ${range === "all" ? "so far" : rangeWord[range]}: ${formatDuration(stats.totalMs)} across ${stats.games} game${stats.games === 1 ? "" : "s"}`,
      top,
      stats.bestStreak > 1 ? `Best streak: ${stats.bestStreak} days` : "",
      "— tracked with Orbit",
    ].filter(Boolean).join("\n");
    await navigator.clipboard.writeText(text);
    copied = true;
    setTimeout(() => (copied = false), 1800);
  }
</script>

<PageHeader title="Your Roblox" description="Your play time and favourite games, from Orbit's saved history.">
  {#snippet actions()}
    <Segmented
      label="Time range"
      bind:value={range}
      options={[{ value: "week", label: "Week" }, { value: "month", label: "Month" }, { value: "year", label: "Year" }, { value: "all", label: "All time" }]}
    />
  {/snippet}
</PageHeader>

{#if !stats}
  <p class="text-sm text-muted">Loading…</p>
{:else if stats.totalMs === 0}
  <div class="rounded-xl border border-dashed border-border-strong px-6 py-12 text-center text-[13px] text-muted">
    Nothing played {rangeWord[range]} yet. Games you play show up here.
  </div>
{:else}
  <!-- Headline -->
  <section
    class="relative mb-4 overflow-hidden rounded-2xl border border-border p-7"
    style="background: radial-gradient(120% 160% at 0% 0%, color-mix(in oklab, var(--color-accent) 30%, transparent), transparent 60%), var(--color-surface);"
  >
    <div class="flex items-end justify-between gap-6">
      <div>
        <p class="text-xs font-medium tracking-wide text-muted uppercase">You played {rangeWord[range]}</p>
        <p class="font-display text-[44px] leading-none font-semibold tracking-tight tabular-nums">{formatDuration(stats.totalMs)}</p>
        <p class="mt-2 text-[13px] text-muted">
          across {stats.games} game{stats.games === 1 ? "" : "s"} · {stats.sessions} session{stats.sessions === 1 ? "" : "s"}
          {#if stats.vsPrevious !== null}
            <span class="ml-1 inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-xs font-medium {stats.vsPrevious >= 0 ? 'bg-ok/15 text-ok' : 'bg-surface-2 text-muted'}">
              {#if stats.vsPrevious >= 0}<TrendingUp class="h-3 w-3" />{:else}<TrendingDown class="h-3 w-3" />{/if}
              {Math.abs(Math.round(stats.vsPrevious * 100))}% vs previous
            </span>
          {/if}
        </p>
      </div>
      <button class="btn btn-secondary" onclick={copySummary}>
        {#if copied}<Check class="h-4 w-4" /> Copied{:else}<Copy class="h-4 w-4" /> Copy summary{/if}
      </button>
    </div>

    <!-- Bars -->
    <div class="mt-6 flex h-28 items-end gap-1" role="img" aria-label="Play time per {range === 'week' || range === 'month' ? 'day' : 'month'}">
      {#each stats.chart as b, i (i)}
        <div class="group flex h-full flex-1 flex-col items-center justify-end gap-1" title="{b.title}: {b.ms ? formatDuration(b.ms) : 'nothing'}">
          <div
            class="w-full rounded-t-[3px] transition-[height] duration-500 {b.ms ? 'bg-accent group-hover:brightness-125' : 'bg-surface-2'}"
            style="height: {b.ms ? Math.max(4, (b.ms / maxBar) * 100) : 2}%"
          ></div>
          <span class="h-3 text-[10px] leading-3 text-subtle">{b.label}</span>
        </div>
      {/each}
    </div>
  </section>

  <!-- Highlights -->
  <div class="mb-6 grid grid-cols-4 gap-3">
    {#each [
      { icon: Flame, label: "Day streak", value: `${stats.currentStreak}`, hint: `Best: ${stats.bestStreak} days` },
      { icon: Trophy, label: "Longest session", value: stats.longest ? formatDuration(stats.longest.end - stats.longest.start) : "—", hint: stats.longest ? name(stats.longest.placeId) : "" },
      { icon: CalendarDays, label: "Busiest day", value: stats.busiestWeekday ?? "—", hint: "Most time played" },
      { icon: SunMoon, label: "You play most", value: stats.favouriteTime ?? "—", hint: "By start time" },
    ] as t (t.label)}
      <div class="rounded-xl border border-border bg-surface p-3.5">
        <div class="mb-1 flex items-center gap-1.5 text-xs text-muted"><t.icon class="h-3.5 w-3.5" strokeWidth={1.75} /> {t.label}</div>
        <div class="truncate text-[17px] font-semibold">{t.value}</div>
        <div class="truncate text-[11px] text-subtle">{t.hint}</div>
      </div>
    {/each}
  </div>

  <!-- Top games -->
  <h2 class="mb-2 px-1 text-[13px] font-semibold">Top games</h2>
  <ol class="flex flex-col gap-1">
    {#each stats.top.slice(0, 8) as g, i (g.placeId)}
      <li class="relative flex items-center gap-4 overflow-hidden rounded-lg border border-border bg-surface px-4 py-3">
        <!-- Share of play time -->
        <div class="absolute inset-y-0 left-0 bg-accent/8" style="width: {(g.ms / stats.top[0].ms) * 100}%"></div>
        <span class="relative w-5 text-center text-sm font-semibold {i === 0 ? 'text-accent' : 'text-subtle'}">{i + 1}</span>
        <div class="relative"><GameIcon url={places[g.placeId]?.iconUrl} size={40} /></div>
        <div class="relative min-w-0 flex-1">
          <div class="truncate text-[13.5px] font-medium">{name(g.placeId)}</div>
          <div class="text-xs text-muted">{g.sessions} session{g.sessions === 1 ? "" : "s"} · last {new Date(g.last).toLocaleDateString(undefined, { day: "numeric", month: "short" })}</div>
        </div>
        <span class="relative text-[14px] font-semibold tabular-nums">{formatDuration(g.ms)}</span>
      </li>
    {/each}
  </ol>
{/if}
