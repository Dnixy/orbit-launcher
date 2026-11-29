<script lang="ts">
  import { untrack } from "svelte";
  import { Plus, Trash2 } from "@lucide/svelte";
  import { isAllowed } from "../flagCatalog";
  import type { FastFlags, FlagValue } from "../types";

  /** Compact FastFlags editor. Calls `onchange` with the flags after every edit. */
  let { value, onchange }: { value: FastFlags; onchange: (flags: FastFlags) => void } = $props();

  let nextId = 0;
  // Seeded once from `value`; afterwards this component owns the rows.
  let rows = $state(untrack(() => Object.entries(value).map(([key, v]) => ({ id: nextId++, key, value: String(v) }))));

  function parse(v: string): FlagValue {
    const t = v.trim();
    if (t === "true" || t === "false") return t === "true";
    if (t !== "" && !Number.isNaN(Number(t))) return Number(t);
    return t;
  }

  function emit() {
    const out: FastFlags = {};
    for (const r of rows) if (r.key.trim()) out[r.key.trim()] = parse(r.value);
    onchange(out);
  }
</script>

<div class="flex flex-col gap-1">
  {#each rows as row (row.id)}
    <div class="grid grid-cols-[1fr_140px_32px] items-center gap-2">
      <div class="relative">
        <input class="field font-mono text-xs {row.key.trim() && !isAllowed(row.key) ? 'pr-20 text-muted line-through decoration-subtle' : ''}" placeholder="FFlagName" bind:value={row.key} oninput={emit} spellcheck="false" aria-label="Flag name" />
        {#if row.key.trim() && !isAllowed(row.key)}
          <span class="pointer-events-none absolute top-1/2 right-2 -translate-y-1/2 rounded bg-warn/15 px-1.5 py-0.5 text-[10px] font-medium text-warn" title="Not on Roblox's allowlist">Ignored</span>
        {/if}
      </div>
      <input class="field font-mono text-xs" placeholder="value" bind:value={row.value} oninput={emit} spellcheck="false" aria-label="Value of {row.key}" />
      <button class="btn btn-ghost btn-icon hover:text-danger" aria-label="Remove {row.key || 'flag'}" onclick={() => { rows.splice(rows.indexOf(row), 1); emit(); }}>
        <Trash2 class="h-4 w-4" />
      </button>
    </div>
  {/each}
  <button class="btn btn-ghost mt-1 self-start text-xs" onclick={() => rows.push({ id: nextId++, key: "", value: "" })}>
    <Plus class="h-3.5 w-3.5" /> Add flag
  </button>
</div>
