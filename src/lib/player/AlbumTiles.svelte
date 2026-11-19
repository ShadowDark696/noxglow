<script lang="ts">
  import { playAlbum } from "@/lib/ipc/client";
  import { library } from "@/lib/stores/library.svelte";
  import Cover from "@/lib/ui/Cover.svelte";

  interface Props {
    columns?: number;
    tileSize?: number;
    layout?: "grid" | "column";
  }

  let { columns = 3, tileSize = 110, layout = "grid" }: Props = $props();
</script>

<div class="tiles" class:column={layout === "column"} style:--columns={columns} style:--tile="{tileSize}px">
  {#each library.albums as album (album.id)}
    <button onclick={() => playAlbum(album.id, "auto")} aria-label={album.title}>
      <Cover url={album.artworkUrl || null} title={album.title} radius={14} />
      <span>{album.title}</span>
    </button>
  {/each}
</div>

<style>
  .tiles {
    display: grid;
    grid-template-columns: repeat(var(--columns), var(--tile));
    gap: var(--space-3);
  }

  .column {
    grid-template-columns: var(--tile);
  }

  button {
    display: grid;
    gap: 4px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }

  span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
