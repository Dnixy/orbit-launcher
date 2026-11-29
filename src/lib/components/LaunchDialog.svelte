<script lang="ts">
  import { X, Check } from "@lucide/svelte";
  import type { LaunchStep } from "../types";
  import { installer, describe, percent } from "../install.svelte";

  let { open = $bindable(false), step, error, updated = false, profile = null }: {
    open?: boolean;
    step: LaunchStep | null;
    error: string | null;
    /** Show the "Updating Roblox" step (only when an update ran). */
    updated?: boolean;
    /** Per-game profile in use. */
    profile?: string | null;
  } = $props();

  const steps = $derived<{ id: LaunchStep; label: string }[]>([
    ...(updated ? [{ id: "updating" as const, label: "Updating Roblox" }] : []),
    { id: "flags", label: "Applying FastFlags" },
    { id: "mods", label: "Applying mods" },
    { id: "starting", label: "Starting Roblox" },
  ]);
  const order = $derived<LaunchStep[]>([...steps.map((s) => s.id), "done"]);
  const index = $derived(step ? order.indexOf(step) : -1);
  const title = $derived(error ? "Couldn't start Roblox" : step === "done" ? "Roblox is starting" : "Getting ready…");
</script>

{#if open}
  <div class="fixed inset-0 z-50 grid place-items-center bg-black/45 backdrop-blur-[2px] animate-fade-in">
    <div
      class="w-[380px] rounded-xl border border-border-strong bg-surface p-6 shadow-2xl shadow-black/40 animate-pop-in"
      role="dialog"
      aria-modal="true"
      aria-labelledby="launch-title"
    >
      <div class="mb-5 flex items-center gap-3">
        <img src="/logo.svg" alt="" class="h-10 w-10" />
        <div class="flex-1">
          <h2 id="launch-title" class="font-display text-base font-semibold">{title}</h2>
          <p class="text-xs text-muted">{error ?? (step === "done" ? "The game window will open shortly." : "This only takes a moment.")}</p>
        </div>
        <button class="btn btn-ghost btn-icon" aria-label="Close" onclick={() => (open = false)}><X class="h-4 w-4" /></button>
      </div>

      {#if profile}
        <p class="mb-4 -mt-2 inline-flex items-center gap-1.5 rounded-full bg-accent/12 px-2.5 py-1 text-xs font-medium text-accent">Profile: {profile}</p>
      {/if}
      <ol class="mb-5 flex flex-col gap-2.5">
        {#each steps as s, i (s.id)}
          {@const done = index > i}
          {@const active = index === i && !error}
          <li class="flex items-center gap-3 text-[13px] {done || active ? 'text-text' : 'text-subtle'}">
            <span
              class="grid h-5 w-5 place-items-center rounded-full border text-[10px] transition-colors
                {done ? 'border-accent bg-accent text-accent-fg' : active ? 'border-accent text-accent' : 'border-border-strong'}"
            >
              {#if done}<Check class="h-3 w-3" strokeWidth={3} />{:else}{i + 1}{/if}
            </span>
            <span class="flex-1">{s.label}</span>
            {#if s.id === "updating" && active && installer.progress}
              <span class="text-xs text-muted tabular-nums">{describe(installer.progress)}</span>
            {/if}
          </li>
        {/each}
      </ol>

      <div class="h-1 overflow-hidden rounded-full bg-surface-2">
        <div
          class="h-full rounded-full transition-all duration-300 {error ? 'bg-danger' : 'bg-accent'}"
          style="width: {error ? 100 : Math.max(8, ((index + (step === 'updating' ? percent(installer.progress) / 100 : 1)) / order.length) * 100)}%"
        ></div>
      </div>
    </div>
  </div>
{/if}
