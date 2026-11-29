<script lang="ts">
  let { checked = $bindable(false), label, onchange }: {
    checked?: boolean;
    /** Accessible name when there is no visible label. */
    label?: string;
    onchange?: (value: boolean) => void;
  } = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class="group relative inline-flex h-5 w-10 shrink-0 items-center rounded-full border transition-colors duration-150
    focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent
    {checked ? 'border-accent bg-accent' : 'border-border-strong bg-transparent hover:bg-surface-2'}"
  onclick={() => {
    checked = !checked;
    onchange?.(checked);
  }}
>
  <span
    class="absolute left-[3px] h-3 w-3 rounded-full transition-all duration-150 ease-out group-active:w-4
      {checked ? 'translate-x-[20px] bg-accent-fg group-active:translate-x-[16px]' : 'bg-muted'}"
  ></span>
</button>
