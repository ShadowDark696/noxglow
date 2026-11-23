<script lang="ts">
  interface Props {
    url: string | null;
    title?: string;
    radius?: number;
    size?: number | string;
  }

  let { url, title = "", radius = 12, size = "100%" }: Props = $props();

  const RETRY_MS = 1500;

  let failedUrl = $state<string | null>(null);
  let attempt = $state(0);
  const shown = $derived(url && url !== failedUrl ? withAttempt(url, attempt) : null);

  function withAttempt(value: string, count: number): string {
    if (count === 0) return value;
    if (count === 1) return `${value}${value.includes("?") ? "&" : "?"}r=1`;
    return value.replace(/=w\d+-h\d+[^/?]*$/, "");
  }

  function onError(): void {
    const current = url;
    if (attempt >= 2) {
      failedUrl = current;
      return;
    }
    setTimeout(() => {
      if (url === current) attempt += 1;
    }, RETRY_MS);
  }

  $effect(() => {
    void url;
    attempt = 0;
  });
  const dimension = $derived(typeof size === "number" ? `${size}px` : size);
  const initial = $derived((Array.from(title.trim().replace(/^[^\p{L}\p{N}]+/u, ""))[0] ?? "").toUpperCase());
</script>

<div class="cover" style:width={dimension} style:height={dimension} style:border-radius="{radius}px">
  {#if shown}
    <img src={shown} alt="" draggable="false" referrerpolicy="no-referrer" onerror={onError} />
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
