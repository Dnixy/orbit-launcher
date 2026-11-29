<script lang="ts">
  import type { Snippet } from "svelte";
  let { title, children }: { title?: string; children: Snippet } = $props();
</script>

<section class="flex flex-col gap-1">
  {#if title}<h2 class="mb-1 px-1 text-[13px] font-semibold text-text">{title}</h2>{/if}
  {@render children()}
</section>
