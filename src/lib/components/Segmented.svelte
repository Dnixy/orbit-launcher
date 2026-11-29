<script lang="ts" generics="T extends string">
  import type { LucideIcon } from "@lucide/svelte";

  let { value = $bindable(), options, onchange, label }: {
    value: T;
    options: { value: T; label: string; icon?: LucideIcon }[];
    onchange?: (value: T) => void;
    label: string;
  } = $props();
</script>

<div class="inline-flex rounded-md border border-border bg-bg p-0.5" role="radiogroup" aria-label={label}>
  {#each options as opt (opt.value)}
    <button
      type="button"
      role="radio"
      aria-checked={value === opt.value}
      class="inline-flex items-center gap-1.5 rounded-[5px] px-3 py-1 text-xs font-medium transition-colors
        {value === opt.value ? 'bg-surface-2 text-text shadow-sm' : 'text-muted hover:text-text'}"
      onclick={() => {
        value = opt.value;
        onchange?.(opt.value);
      }}
    >
      {#if opt.icon}<opt.icon class="h-3.5 w-3.5" />{/if}
      {opt.label}
    </button>
  {/each}
</div>
