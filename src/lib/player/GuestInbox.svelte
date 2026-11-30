<script lang="ts">
  import type { GuestRequest } from "@shared/contract";
  import { onMount } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { guestRequests, guestResolve, listen } from "@/lib/ipc/client";
  import Cover from "@/lib/ui/Cover.svelte";

  const SHOWN = 3;

  let requests = $state<GuestRequest[]>([]);
  const shown = $derived(requests.slice(0, SHOWN));

  onMount(() => {
    guestRequests()
      .then((list) => (requests = list))
      .catch(() => undefined);
    const stopping = listen("guest-requests", (list) => (requests = list));
    return () => {
      stopping.then((stop) => stop());
    };
  });

  async function answer(id: string, accept: boolean): Promise<void> {
    requests = requests.filter((request) => request.id !== id);
    requests = await guestResolve(id, accept).catch(() => requests);
  }
</script>

{#if shown.length > 0}
  <div class="inbox">
    {#each shown as request (request.id)}
      <div
        class="card"
        use:glass={{ radius: 18, variant: "menu" }}
        in:fly={{ x: 40, duration: 260 }}
        out:fade={{ duration: 160 }}
      >
        <span class="art">
          <Cover url={request.track.artworkUrl} title={request.track.title} radius={10} />
        </span>
        <div class="meta">
          <small>{t("guestAsks", { name: request.from })}</small>
          <b>{request.track.title}</b>
          <span>{request.track.artist}</span>
        </div>
        <div class="actions">
          <button type="button" class="yes" onclick={() => answer(request.id, true)}>
            {t("guestAccept")}
          </button>
          <button type="button" onclick={() => answer(request.id, false)}>{t("guestReject")}</button>
        </div>
      </div>
    {/each}
    {#if requests.length > SHOWN}
      <p class="more">+{requests.length - SHOWN}</p>
    {/if}
  </div>
{/if}

<style>
  .inbox {
    position: fixed;
    top: calc(24 * var(--u, 1px));
    right: calc(24 * var(--u, 1px));
    z-index: 70;
    display: grid;
    gap: 10px;
    width: calc(320 * var(--u, 1px));
  }

  .card {
    display: grid;
    grid-template-columns: calc(48 * var(--u, 1px)) minmax(0, 1fr);
    gap: 8px 12px;
    align-items: center;
    padding: 10px;
    color: #fff;
  }

  .art {
    display: block;
    width: calc(48 * var(--u, 1px));
    aspect-ratio: 1;
  }

  .meta {
    display: grid;
    min-width: 0;
  }

  .meta small {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.6);
  }

  .meta b,
  .meta span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .meta span {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.7);
  }

  .actions {
    display: flex;
    grid-column: 1 / -1;
    gap: 8px;
  }

  button {
    flex: 1;
    height: 30px;
    border: 0;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.12);
    color: #fff;
    font: inherit;
    font-size: 12.5px;
    font-weight: 650;
    cursor: pointer;
  }

  button.yes {
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.95), rgba(232, 236, 244, 0.85));
    color: #111116;
  }

  .more {
    margin: 0;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.7);
    text-align: right;
  }
</style>
