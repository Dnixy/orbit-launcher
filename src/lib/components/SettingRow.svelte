<script lang="ts">
  import type { Snippet } from "svelte";
  import type { LucideIcon } from "@lucide/svelte";
  import { ChevronRight } from "@lucide/svelte";

  let { icon: Icon, title, description, children, onclick }: {
    icon?: LucideIcon;
    title: string;
    description?: string;
    /** The control on the right (switch, button, select…). */
    children?: Snippet;
    /** Makes the whole row a button with a chevron. */
    onclick?: () => void;
  } = $props();
</script>

{#snippet body()}
  {#if Icon}<Icon class="h-5 w-5 shrink-0 text-muted" strokeWidth={1.75} />{/if}
  <div class="min-w-0 flex-1">
    <div class="text-[13.5px] leading-5 font-medium">{title}</div>
    {#if description}<div class="text-xs leading-4 text-muted">{description}</div>{/if}
  </div>
  {@render children?.()}
  {#if onclick}<ChevronRight class="h-4 w-4 text-subtle" />{/if}
{/snippet}

{#if onclick}
  <button
    type="button"
    class="flex min-h-[64px] w-full items-center gap-4 rounded-lg border border-border bg-surface px-4 py-3 text-left transition-colors hover:bg-surface-hover focus-visible:outline-2 focus-visible:outline-accent"
    {onclick}
  >
    {@render body()}
  </button>
{:else}
  <div class="flex min-h-[64px] items-center gap-4 rounded-lg border border-border bg-surface px-4 py-3">
    {@render body()}
  </div>
{/if}
