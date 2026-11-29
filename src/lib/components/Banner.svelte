<script lang="ts">
  import type { Snippet } from "svelte";
  import { Info, TriangleAlert, CircleCheck, CircleAlert } from "@lucide/svelte";

  let { tone = "info", children }: { tone?: "info" | "warn" | "ok" | "danger"; children: Snippet } = $props();

  const styles = {
    info: { icon: Info, cls: "border-accent/30 bg-accent/10 text-text", iconCls: "text-accent" },
    warn: { icon: TriangleAlert, cls: "border-warn/30 bg-warn/10 text-text", iconCls: "text-warn" },
    ok: { icon: CircleCheck, cls: "border-ok/30 bg-ok/10 text-text", iconCls: "text-ok" },
    danger: { icon: CircleAlert, cls: "border-danger/30 bg-danger/10 text-text", iconCls: "text-danger" },
  };
  const s = $derived(styles[tone]);
</script>

<div class="flex items-start gap-3 rounded-lg border px-4 py-3 text-[13px] {s.cls}" role={tone === "danger" ? "alert" : "status"}>
  <s.icon class="mt-0.5 h-4 w-4 shrink-0 {s.iconCls}" />
  <div class="min-w-0 flex-1">{@render children()}</div>
</div>
