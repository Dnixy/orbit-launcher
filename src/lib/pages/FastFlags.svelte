<script lang="ts">
  import { Plus, Trash2, Copy, ClipboardPaste, Search, Save, Ban, ExternalLink } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Banner from "../components/Banner.svelte";
  import Segmented from "../components/Segmented.svelte";
  import FlagQuickSettings from "../components/FlagQuickSettings.svelte";
  import { isAllowed, ALLOWLIST, ALLOWLIST_URL } from "../flagCatalog";
  import type { Platform } from "../types";
  import { api } from "../api";
  import { store } from "../settings.svelte";
  import type { FastFlags, FlagValue } from "../types";

  type Row = { id: number; key: string; value: string };
  let nextId = 0;

  let rows = $state<Row[]>([]);
  let saved = $state("");
  let filter = $state("");
  let message = $state<{ tone: "ok" | "danger" | "info"; text: string } | null>(null);
  let importing = $state(false);
  let importText = $state("");
  let tab = $state<"quick" | "advanced">("quick");
  let platform = $state<Platform>("windows");

  $effect(() => {
    api.status().then((st) => (platform = st.platform));
  });

  const ignored = $derived(rows.filter((r) => r.key.trim() && !isAllowed(r.key)));

  /** Replace the list from a flags object, keeping rows (and their order) that didn't change. */
  function setFlags(next: FastFlags) {
    const kept = rows.filter((r) => r.key.trim() in next).map((r) => ({ ...r, value: String(next[r.key.trim()]) }));
    const keys = new Set(kept.map((r) => r.key.trim()));
    rows = [...kept, ...Object.entries(next).filter(([k]) => !keys.has(k)).map(([key, v]) => ({ id: nextId++, key, value: String(v) }))];
  }

  function removeIgnored() {
    const n = ignored.length;
    rows = rows.filter((r) => !r.key.trim() || isAllowed(r.key));
    message = { tone: "info", text: `Removed ${n} flag${n === 1 ? "" : "s"} Roblox ignores. Save to apply.` };
  }

  const serialise = (r: Row[]) => JSON.stringify(r.map(({ key, value }) => [key, value]));
  const dirty = $derived(serialise(rows) !== saved);
  const visible = $derived(filter ? rows.filter((r) => r.key.toLowerCase().includes(filter.toLowerCase())) : rows);

  $effect(() => {
    api.getFastFlags().then((flags) => {
      rows = Object.entries(flags).map(([key, value]) => ({ id: nextId++, key, value: String(value) }));
      saved = serialise(rows);
    });
  });

  /** Store values with their natural JSON type: true/false, numbers, else strings. */
  function parse(value: string): FlagValue {
    const v = value.trim();
    if (v === "true" || v === "false") return v === "true";
    if (v !== "" && !Number.isNaN(Number(v))) return Number(v);
    return v;
  }

  function toFlags(): FastFlags {
    const out: FastFlags = {};
    for (const r of rows) if (r.key.trim()) out[r.key.trim()] = parse(r.value);
    return out;
  }

  function add() {
    filter = "";
    rows.push({ id: nextId++, key: "", value: "" });
    queueMicrotask(() => document.querySelector<HTMLInputElement>(`[data-row="${rows.at(-1)!.id}"]`)?.focus());
  }

  async function save() {
    try {
      await api.saveFastFlags(toFlags());
      saved = serialise(rows);
      message = { tone: "ok", text: "Saved. Your flags apply the next time Roblox starts." };
    } catch (e) {
      message = { tone: "danger", text: String(e) };
    }
  }

  function importJson() {
    try {
      const parsed = JSON.parse(importText) as FastFlags;
      for (const [key, value] of Object.entries(parsed)) {
        const existing = rows.find((r) => r.key === key);
        if (existing) existing.value = String(value);
        else rows.push({ id: nextId++, key, value: String(value) });
      }
      importText = "";
      importing = false;
      const total = Object.keys(parsed).length;
      const skipped = Object.keys(parsed).filter((k) => !isAllowed(k)).length;
      message = {
        tone: skipped ? "info" : "ok",
        text: skipped
          ? `Imported ${total} flags. ${skipped} of them aren't on Roblox's allowlist and will be ignored by the game.`
          : `Imported ${total} flags. Check them, then save.`,
      };
    } catch {
      message = { tone: "danger", text: "That isn't valid JSON." };
    }
  }

  async function copyJson() {
    await navigator.clipboard.writeText(JSON.stringify(toFlags(), null, 2));
    message = { tone: "ok", text: "Copied to the clipboard as JSON." };
  }
</script>

<PageHeader title="FastFlags" description="Engine settings written to Roblox before it starts. Changes apply on the next launch.">
  {#snippet actions()}
    <button class="btn btn-ghost" onclick={() => { importing = !importing; tab = "advanced"; }}><ClipboardPaste class="h-4 w-4" /> Import</button>
    <button class="btn btn-ghost" onclick={copyJson}><Copy class="h-4 w-4" /> Copy JSON</button>
    <button class="btn btn-primary" disabled={!dirty} onclick={save}><Save class="h-4 w-4" /> Save</button>
  {/snippet}
</PageHeader>

<div class="flex flex-col gap-4">
  <Banner>
    Roblox only reads the {ALLOWLIST.size} FastFlags on
    <a class="font-medium text-accent hover:underline" href={ALLOWLIST_URL} target="_blank" rel="noreferrer">its official allowlist <ExternalLink class="inline h-3 w-3" /></a>
    and ignores the rest, including FPS unlockers and most flags from online lists. Quick settings covers all of them.
  </Banner>
  {#if ignored.length}
    <Banner tone="warn">
      <div class="flex items-center justify-between gap-4">
        <span>{ignored.length} of your flags {ignored.length === 1 ? "isn't" : "aren't"} on the allowlist, so Roblox ignores {ignored.length === 1 ? "it" : "them"}.</span>
        <button class="btn btn-secondary shrink-0 py-1 text-xs" onclick={removeIgnored}><Ban class="h-3.5 w-3.5" /> Remove ignored</button>
      </div>
    </Banner>
  {/if}

  <div class="flex items-center justify-between">
    <Segmented label="FastFlags view" bind:value={tab} options={[{ value: "quick", label: "Quick settings" }, { value: "advanced", label: `Advanced (${rows.filter((r) => r.key.trim()).length})` }]} />
    {#if dirty}<span class="text-xs text-warn">Unsaved changes</span>{/if}
  </div>
  {#if store.settings?.fastFlagsEnabled === false}
    <Banner tone="warn">FastFlags are turned off in Behaviour, so these won't be applied.</Banner>
  {/if}
  {#if message}<Banner tone={message.tone}>{message.text}</Banner>{/if}

  {#if tab === "quick"}
    <FlagQuickSettings flags={toFlags()} onchange={setFlags} {platform} />
  {/if}

  {#if tab === "advanced" && importing}
    <div class="rounded-lg border border-border bg-surface p-4 animate-fade-in">
      <textarea class="field h-28 resize-none font-mono text-xs" placeholder={'{ "FlagName": 123 }'} bind:value={importText} aria-label="FastFlags JSON"></textarea>
      <div class="mt-3 flex justify-end gap-2">
        <button class="btn btn-ghost" onclick={() => (importing = false)}>Cancel</button>
        <button class="btn btn-secondary" disabled={!importText.trim()} onclick={importJson}>Merge into list</button>
      </div>
    </div>
  {/if}

  {#if tab === "advanced"}
  <div class="overflow-hidden rounded-lg border border-border bg-surface">
    <div class="flex items-center gap-3 border-b border-border px-3 py-2">
      <Search class="h-4 w-4 text-subtle" />
      <input class="flex-1 bg-transparent py-1 text-[13px] placeholder:text-subtle focus:outline-none" placeholder="Search {rows.length} flags" bind:value={filter} aria-label="Search flags" />
      <button class="btn btn-secondary py-1" onclick={add}><Plus class="h-4 w-4" /> Add flag</button>
    </div>

    {#if rows.length === 0}
      <p class="px-4 py-10 text-center text-[13px] text-muted">No flags yet. Add one, or import a JSON list.</p>
    {:else}
      <div class="grid grid-cols-[1fr_200px_36px] gap-x-2 px-3 pt-2 pb-1 text-[11px] font-medium tracking-wide text-subtle uppercase">
        <span class="px-1">Name</span><span class="px-1">Value</span><span></span>
      </div>
      <div class="flex flex-col gap-1 px-3 pb-3">
        {#each visible as row (row.id)}
          <div class="grid grid-cols-[1fr_200px_36px] items-center gap-2">
            <div class="relative">
              <input class="field font-mono text-xs {row.key.trim() && !isAllowed(row.key) ? 'pr-24 text-muted line-through decoration-subtle' : ''}" data-row={row.id} placeholder="FFlagName" bind:value={row.key} aria-label="Flag name" spellcheck="false" />
              {#if row.key.trim() && !isAllowed(row.key)}
                <span class="pointer-events-none absolute top-1/2 right-2 -translate-y-1/2 rounded bg-warn/15 px-1.5 py-0.5 text-[10px] font-medium text-warn" title="Not on Roblox's allowlist">Ignored</span>
              {/if}
            </div>
            <input class="field font-mono text-xs" placeholder="value" bind:value={row.value} aria-label="Value of {row.key}" spellcheck="false" />
            <button class="btn btn-ghost btn-icon hover:text-danger" aria-label="Remove {row.key || 'flag'}" onclick={() => rows.splice(rows.indexOf(row), 1)}>
              <Trash2 class="h-4 w-4" />
            </button>
          </div>
        {:else}
          <p class="py-6 text-center text-[13px] text-muted">No flags match “{filter}”.</p>
        {/each}
      </div>
    {/if}
  </div>
{/if}
</div>
