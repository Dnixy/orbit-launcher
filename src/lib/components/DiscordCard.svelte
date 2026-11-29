<script lang="ts">
  import { Gamepad2 } from "@lucide/svelte";
  import type { Presence } from "../types";

  /** Mirrors the activity card on a Discord profile. */
  let { presence, appName = "Roblox" }: { presence: Presence; appName?: string } = $props();

  let now = $state(Date.now());
  $effect(() => {
    const t = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(t);
  });

  const image = (key: string | null) => (!key ? null : key.startsWith("http") ? key : "/logo.svg");
  const clock = (ms: number) => {
    const s = Math.max(0, Math.floor(ms / 1000));
    const [h, m, sec] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60), s % 60];
    const pad = (n: number) => String(n).padStart(2, "0");
    return h ? `${h}:${pad(m)}:${pad(sec)}` : `${m}:${pad(sec)}`;
  };
  // Discord shows a countdown when there's an end time, else time played.
  const timer = $derived(
    presence.endsAt ? `${clock(presence.endsAt - now)} left` : presence.startedAt ? clock(now - presence.startedAt) : null,
  );
</script>

<!-- Discord's own palette so the preview looks like the real thing in any theme. -->
<div class="w-full max-w-[380px] rounded-xl bg-[#232428] p-4 text-[#dbdee1] shadow-lg ring-1 ring-black/30" aria-label="Discord activity preview">
  <div class="mb-3 text-xs font-semibold text-[#b5bac1]">Playing</div>
  <div class="flex items-center gap-4">
    {#if presence.largeImage}
    <div class="relative shrink-0">
      <img src={image(presence.largeImage)} alt={presence.largeText} title={presence.largeText} class="h-[84px] w-[84px] rounded-lg bg-[#1e1f22] object-cover" />
      {#if presence.smallImage}
        <img
          src={image(presence.smallImage)}
          alt={presence.smallText ?? ""}
          title={presence.smallText ?? ""}
          class="absolute -right-1.5 -bottom-1.5 h-7 w-7 rounded-full bg-[#1e1f22] ring-4 ring-[#232428]"
        />
      {/if}
    </div>
    {/if}
    <div class="min-w-0 flex-1 leading-[1.35]">
      <div class="truncate text-[15px] font-bold text-white">{appName}</div>
      <div class="truncate text-[13px]">{presence.details}</div>
      <div class="truncate text-[13px] text-[#b5bac1]">{presence.state}</div>
      {#if timer}
        <div class="mt-0.5 flex items-center gap-1.5 font-mono text-[13px] text-[#23a55a]">
          <Gamepad2 class="h-4 w-4" /> {timer}
        </div>
      {/if}
    </div>
  </div>
  {#if presence.buttons.length}
    <div class="mt-3 flex flex-col gap-2">
      {#each presence.buttons as b (b.label)}
        <a href={b.url} target="_blank" rel="noreferrer" class="rounded-md bg-[#4e5058] py-1.5 text-center text-[13px] font-medium text-white transition-colors hover:bg-[#6d6f78]">{b.label}</a>
      {/each}
    </div>
  {/if}
</div>
