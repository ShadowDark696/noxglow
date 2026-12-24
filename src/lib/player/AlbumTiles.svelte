<script lang="ts">
  import { playAlbum, playTrack } from "@/lib/ipc/client";
  import { library } from "@/lib/stores/library.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import { shelfOf, type ShelfItem } from "./shelf";

  interface Props {
    columns?: number;
    tileSize?: number;
    layout?: "grid" | "column";
  }

  let { columns = 3, tileSize = 110, layout = "grid" }: Props = $props();

  const items = $derived(shelfOf(library.albums, library.upNext, nowPlaying.track));

  function play(item: ShelfItem): void {
    if (item.album) playAlbum(item.album.id, "auto");
    else if (item.track) playTrack(item.track);
  }
</script>

<div class="tiles" class:column={layout === "column"} style:--columns={columns} style:--tile="{tileSize}px">
  {#each items as item (item.id)}
    <button onclick={() => play(item)} aria-label={item.title}>
      <Cover url={item.artworkUrl} title={item.title} radius={14} />
      <span>{item.title}</span>
    </button>
  {/each}
</div>

<style>
  .tiles {
    display: grid;
    grid-template-columns: repeat(var(--columns), var(--tile));
    gap: var(--space-3);
    max-height: min(calc(62vh - var(--tiles-above, 0px)), var(--tiles-room, 62vh));
    margin-bottom: -20px;
    padding-bottom: 20px;
    overflow-y: auto;
    scrollbar-width: none;
    mask-image: linear-gradient(#000 calc(100% - 20px), transparent);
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
