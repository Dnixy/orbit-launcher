<script lang="ts">
  import type { Snippet } from "svelte";
  let { title, description, actions }: { title: string; description?: string; actions?: Snippet } = $props();
</script>

<header class="mb-6 flex items-end justify-between gap-6">
  <div>
    <h1 class="font-display text-[28px] leading-tight font-semibold tracking-tight">{title}</h1>
    {#if description}<p class="mt-1 max-w-xl text-[13px] text-muted">{description}</p>{/if}
  </div>
  {#if actions}<div class="flex shrink-0 gap-2">{@render actions()}</div>{/if}
</header>
