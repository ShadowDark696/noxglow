<script lang="ts">
  import type { Snippet } from "svelte";
  import { glass } from "./glassAction";
  import type { GlassVariant } from "./glassSurface";

  interface Props {
    radius?: number;
    variant?: GlassVariant;
    class?: string;
    children?: Snippet;
  }

  let { radius = 20, variant = "panel", class: className = "", children }: Props = $props();
</script>

<div class="glass-host {className}" use:glass={{ radius, variant }}>
  {@render children?.()}
</div>

<style>
  .glass-host {
    position: relative;
    color: var(--np-light);
  }
</style>
