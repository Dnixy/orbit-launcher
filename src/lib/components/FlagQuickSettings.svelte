<script lang="ts">
  import { Gauge, Scale, Sparkles, RotateCcw } from "@lucide/svelte";
  import { SETTINGS, PRESETS, currentChoice, applyChoice, applyPreset, currentPreset } from "../flagCatalog";
  import type { FastFlags, Platform } from "../types";

  /** Plain-language controls for the FastFlags Roblox still honours. */
  let { flags, onchange, platform = "windows" }: { flags: FastFlags; onchange: (next: FastFlags) => void; platform?: Platform } = $props();

  const icons = { performance: Gauge, balanced: Scale, quality: Sparkles };
  const groups = ["Performance", "Graphics", "Display"] as const;
  const active = $derived(currentPreset(flags));
  const touched = $derived(SETTINGS.some((s) => currentChoice(s, flags) !== s.choices[0]));

  function reset() {
    let out = { ...flags };
    for (const s of SETTINGS) out = applyChoice(out, s, s.choices[0]);
    onchange(out);
  }
</script>

<div class="flex flex-col gap-5">
  <div class="grid grid-cols-3 gap-2">
    {#each PRESETS as p (p.id)}
      {@const Icon = icons[p.id as keyof typeof icons]}
      <button
        type="button"
        class="flex items-start gap-3 rounded-lg border p-3 text-left transition-colors {active?.id === p.id ? 'border-accent bg-accent/10' : 'border-border bg-surface hover:bg-surface-hover'}"
        aria-pressed={active?.id === p.id}
        onclick={() => onchange(applyPreset(flags, p))}
      >
        <Icon class="mt-0.5 h-4 w-4 shrink-0 {active?.id === p.id ? 'text-accent' : 'text-muted'}" />
        <span>
          <span class="block text-[13px] font-semibold">{p.title}</span>
          <span class="block text-xs leading-4 text-muted">{p.description}</span>
        </span>
      </button>
    {/each}
  </div>

  {#each groups as group (group)}
    <section class="flex flex-col gap-1">
      <h3 class="mb-1 px-1 text-[13px] font-semibold">{group}</h3>
      {#each SETTINGS.filter((s) => s.group === group) as s (s.id)}
        {@const choice = currentChoice(s, flags)}
        {@const unavailable = s.only === "windows" && platform !== "windows"}
        <div class="flex items-center gap-4 rounded-lg border border-border bg-surface px-4 py-2.5 {unavailable ? 'opacity-60' : ''}">
          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-2 text-[13.5px] font-medium">
              {s.title}
              {#if s.only === "windows"}<span class="rounded bg-surface-2 px-1.5 text-[10px] font-medium text-muted">Windows</span>{/if}
            </div>
            <div class="text-xs leading-4 text-muted">{s.description}</div>
          </div>
          <select
            class="field w-44 shrink-0 cursor-pointer py-1"
            aria-label={s.title}
            disabled={unavailable}
            value={choice?.label ?? "__custom"}
            onchange={(e) => {
              const c = s.choices.find((x) => x.label === e.currentTarget.value);
              if (c) onchange(applyChoice(flags, s, c));
            }}
          >
            {#if !choice}<option value="__custom" disabled>Custom value</option>{/if}
            {#each s.choices as c (c.label)}<option value={c.label}>{c.label}</option>{/each}
          </select>
        </div>
      {/each}
    </section>
  {/each}

  {#if touched}
    <button type="button" class="btn btn-ghost self-start text-xs" onclick={reset}><RotateCcw class="h-3.5 w-3.5" /> Reset these to Roblox defaults</button>
  {/if}
</div>
