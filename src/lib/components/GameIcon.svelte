<script lang="ts">
  import { Gamepad2 } from "@lucide/svelte";
  let { url, size = 40 }: { url?: string | null; size?: number } = $props();
  let failed = $state(false);
</script>

<div
  class="grid shrink-0 place-items-center overflow-hidden rounded-lg border border-border bg-gradient-to-br from-accent/30 to-accent/5"
  style="width: {size}px; height: {size}px"
>
  {#if url && !failed}
    <img src={url} alt="" class="h-full w-full object-cover" onerror={() => (failed = true)} />
  {:else}
    <Gamepad2 class="h-1/2 w-1/2 text-accent" strokeWidth={1.75} />
  {/if}
</div>
