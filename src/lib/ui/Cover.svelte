<script lang="ts">
  interface Props {
    url: string | null;
    title?: string;
    radius?: number;
    size?: number | string;
  }

  let { url, title = "", radius = 12, size = "100%" }: Props = $props();

  let failedUrl = $state<string | null>(null);
  const shown = $derived(url && url !== failedUrl ? url : null);
  const dimension = $derived(typeof size === "number" ? `${size}px` : size);
  const initial = $derived((Array.from(title.trim().replace(/^[^\p{L}\p{N}]+/u, ""))[0] ?? "").toUpperCase());
</script>

<div class="cover" style:width={dimension} style:height={dimension} style:border-radius="{radius}px">
  {#if shown}
    <img src={shown} alt="" draggable="false" onerror={() => (failedUrl = shown)} />
  {:else}
    <span>{initial}</span>
  {/if}
</div>

<style>
  .cover {
    display: grid;
    place-items: center;
    flex: none;
    overflow: hidden;
    aspect-ratio: 1;
    background: linear-gradient(135deg, var(--np-primary), var(--np-secondary));
    color: var(--np-light);
    font-weight: 700;
    font-size: 1.4em;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    user-select: none;
  }
</style>
