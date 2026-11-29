<script lang="ts">
  import { Monitor, Moon, Sun, SwatchBook, Check, Pipette, Gamepad2 } from "@lucide/svelte";
  import Switch from "../components/Switch.svelte";
  import { nowPlaying } from "../nowPlaying.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SettingGroup from "../components/SettingGroup.svelte";
  import SettingRow from "../components/SettingRow.svelte";
  import Segmented from "../components/Segmented.svelte";
  import { store, updateSettings } from "../settings.svelte";
  import type { Theme } from "../types";

  const swatches = ["#6d8bff", "#8b5cf6", "#ec4899", "#ef4444", "#f97316", "#eab308", "#22c55e", "#14b8a6", "#0ea5e9", "#94a3b8"];
  const themes: { value: Theme; label: string; icon: typeof Monitor }[] = [
    { value: "system", label: "System", icon: Monitor },
    { value: "dark", label: "Dark", icon: Moon },
    { value: "light", label: "Light", icon: Sun },
  ];
</script>

<PageHeader title="Appearance" description="Make Orbit look the way you like." />

{#if store.settings}
  <div class="flex flex-col gap-6">
    <SettingGroup title="Theme">
      <SettingRow icon={Monitor} title="App theme" description="System follows your computer's light or dark mode.">
        <Segmented label="App theme" options={themes} value={store.settings.theme} onchange={(v) => updateSettings({ theme: v })} />
      </SettingRow>
    </SettingGroup>

    <SettingGroup title="While you play">
      <SettingRow
        icon={Gamepad2}
        title="Match the game you're playing"
        description="Takes the main colour from the game's thumbnail and shows the thumbnail behind Orbit until you leave."
      >
        <Switch label="Match the game you're playing" checked={store.settings.matchGameTheme} onchange={(v) => updateSettings({ matchGameTheme: v })} />
      </SettingRow>
    </SettingGroup>

    <SettingGroup title="Accent colour">
      {#if store.settings.matchGameTheme && nowPlaying.accent}
        <p class="px-1 text-xs text-muted">You're in a game, so its colour is showing. Your accent comes back when you leave.</p>
      {/if}
      <div class="rounded-lg border border-border bg-surface p-4">
        <div class="mb-3 flex items-center gap-4">
          <SwatchBook class="h-5 w-5 text-muted" strokeWidth={1.75} />
          <div class="flex-1">
            <div class="text-[13.5px] font-medium">Accent</div>
            <div class="text-xs text-muted">Used for buttons, switches and highlights.</div>
          </div>
        </div>
        <div class="flex flex-wrap items-center gap-2 pl-9" role="radiogroup" aria-label="Accent colour">
          {#each swatches as colour (colour)}
            {@const selected = store.settings.accent.toLowerCase() === colour}
            <button
              type="button"
              role="radio"
              aria-checked={selected}
              aria-label={colour}
              class="grid h-8 w-8 place-items-center rounded-full ring-offset-2 ring-offset-surface transition-transform hover:scale-110 {selected ? 'ring-2 ring-text' : ''}"
              style="background: {colour}"
              onclick={() => updateSettings({ accent: colour })}
            >
              {#if selected}<Check class="h-4 w-4 text-white mix-blend-difference" strokeWidth={3} />{/if}
            </button>
          {/each}
          <label class="relative grid h-8 w-8 cursor-pointer place-items-center rounded-full border border-dashed border-border-strong text-muted hover:text-text" title="Custom colour">
            <Pipette class="h-4 w-4" />
            <input
              type="color"
              class="absolute inset-0 cursor-pointer opacity-0"
              value={store.settings.accent}
              onchange={(e) => updateSettings({ accent: e.currentTarget.value })}
              aria-label="Custom accent colour"
            />
          </label>
        </div>
      </div>
    </SettingGroup>

    <SettingGroup title="Preview">
      <div class="flex items-center gap-3 rounded-lg border border-border bg-surface p-4">
        <button class="btn btn-primary">Primary</button>
        <button class="btn btn-secondary">Secondary</button>
        <span class="rounded-full bg-accent/15 px-2.5 py-0.5 text-xs font-medium text-accent">Badge</span>
        <span class="ml-auto h-1.5 w-32 overflow-hidden rounded-full bg-surface-2"><span class="block h-full w-2/3 rounded-full bg-accent"></span></span>
      </div>
    </SettingGroup>
  </div>
{/if}
