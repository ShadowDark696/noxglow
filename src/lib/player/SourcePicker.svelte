<script lang="ts">
  import type { SourceId } from "@shared/contract";
  import { setSource } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  interface SourceEntry {
    id: SourceId;
    label: string;
    tint?: string;
    color?: string;
    brand?: string;
    paths?: string[];
    isFilled?: boolean;
  }

  const sources: SourceEntry[] = [
    {
      id: "auto",
      label: "",
      tint: "linear-gradient(145deg, #9aa0ff, #ff8fd0)",
      paths: ["M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"],
      isFilled: true,
    },
    {
      id: "apple",
      label: "Apple Music",
      color: "#fa243c",
      brand:
        "M23.994 6.124a9.23 9.23 0 00-.24-2.19c-.317-1.31-1.062-2.31-2.18-3.043a5.022 5.022 0 00-1.877-.726 10.496 10.496 0 00-1.564-.15c-.04-.003-.083-.01-.124-.013H5.986c-.152.01-.303.017-.455.026-.747.043-1.49.123-2.193.4-1.336.53-2.3 1.452-2.865 2.78-.192.448-.292.925-.363 1.408-.056.392-.088.785-.1 1.18 0 .032-.007.062-.01.093v12.223c.01.14.017.283.027.424.05.815.154 1.624.497 2.373.65 1.42 1.738 2.353 3.234 2.801.42.127.856.187 1.293.228.555.053 1.11.06 1.667.06h11.03a12.5 12.5 0 001.57-.1c.822-.106 1.596-.35 2.295-.81a5.046 5.046 0 001.88-2.207c.186-.42.293-.87.37-1.324.113-.675.138-1.358.137-2.04-.002-3.8 0-7.595-.003-11.393zm-6.423 3.99v5.712c0 .417-.058.827-.244 1.206-.29.59-.76.962-1.388 1.14-.35.1-.706.157-1.07.173-.95.045-1.773-.6-1.943-1.536a1.88 1.88 0 011.038-2.022c.323-.16.67-.25 1.018-.324.378-.082.758-.153 1.134-.24.274-.063.457-.23.51-.516a.904.904 0 00.02-.193c0-1.815 0-3.63-.002-5.443a.725.725 0 00-.026-.185c-.04-.15-.15-.243-.304-.234-.16.01-.318.035-.475.066-.76.15-1.52.303-2.28.456l-2.325.47-1.374.278c-.016.003-.032.01-.048.013-.277.077-.377.203-.39.49-.002.042 0 .086 0 .13-.002 2.602 0 5.204-.003 7.805 0 .42-.047.836-.215 1.227-.278.64-.77 1.04-1.434 1.233-.35.1-.71.16-1.075.172-.96.036-1.755-.6-1.92-1.544-.14-.812.23-1.685 1.154-2.075.357-.15.73-.232 1.108-.31.287-.06.575-.116.86-.177.383-.083.583-.323.6-.714v-.15c0-2.96 0-5.922.002-8.882 0-.123.013-.25.042-.37.07-.285.273-.448.546-.518.255-.066.515-.112.774-.165.733-.15 1.466-.296 2.2-.444l2.27-.46c.67-.134 1.34-.27 2.01-.403.22-.043.442-.088.663-.106.31-.025.523.17.554.482.008.073.012.148.012.223.002 1.91.002 3.822 0 5.732z",
    },
    {
      id: "spotify",
      label: "Spotify",
      color: "#1ed760",
      brand:
        "M12 0C5.4 0 0 5.4 0 12s5.4 12 12 12 12-5.4 12-12S18.66 0 12 0zm5.521 17.34c-.24.359-.66.48-1.021.24-2.82-1.74-6.36-2.101-10.561-1.141-.418.122-.779-.179-.899-.539-.12-.421.18-.78.54-.9 4.56-1.021 8.52-.6 11.64 1.32.42.18.479.659.301 1.02zm1.44-3.3c-.301.42-.841.6-1.262.3-3.239-1.98-8.159-2.58-11.939-1.38-.479.12-1.02-.12-1.14-.6-.12-.48.12-1.021.6-1.141C9.6 9.9 15 10.561 18.72 12.84c.361.181.54.78.241 1.2zm.12-3.36C15.24 8.4 8.82 8.16 5.16 9.301c-.6.179-1.2-.181-1.38-.721-.18-.601.18-1.2.72-1.381 4.26-1.26 11.28-1.02 15.721 1.621.539.3.719 1.02.419 1.56-.299.421-1.02.599-1.559.3z",
    },
    {
      id: "ytmusic",
      label: "YouTube Music",
      color: "#ff2d2d",
      brand:
        "M12 0C5.376 0 0 5.376 0 12s5.376 12 12 12 12-5.376 12-12S18.624 0 12 0zm0 19.104c-3.924 0-7.104-3.18-7.104-7.104S8.076 4.896 12 4.896s7.104 3.18 7.104 7.104-3.18 7.104-7.104 7.104zm0-13.332c-3.432 0-6.228 2.796-6.228 6.228S8.568 18.228 12 18.228s6.228-2.796 6.228-6.228S15.432 5.772 12 5.772zM9.684 15.54V8.46L15.816 12l-6.132 3.54z",
    },
    {
      id: "soundcloud",
      label: "SoundCloud",
      color: "#ff6a00",
      brand:
        "M23.999 14.165c-.052 1.796-1.612 3.169-3.4 3.169h-8.18a.68.68 0 0 1-.675-.683V7.862a.747.747 0 0 1 .452-.724s.75-.513 2.333-.513a5.364 5.364 0 0 1 2.763.755 5.433 5.433 0 0 1 2.57 3.54c.282-.08.574-.121.868-.12.884 0 1.73.358 2.347.992s.948 1.49.922 2.373ZM10.721 8.421c.247 2.98.427 5.697 0 8.672a.264.264 0 0 1-.53 0c-.395-2.946-.22-5.718 0-8.672a.264.264 0 0 1 .53 0ZM9.072 9.448c.285 2.659.37 4.986-.006 7.655a.277.277 0 0 1-.55 0c-.331-2.63-.256-5.02 0-7.655a.277.277 0 0 1 .556 0Zm-1.663-.257c.27 2.726.39 5.171 0 7.904a.266.266 0 0 1-.532 0c-.38-2.69-.257-5.21 0-7.904a.266.266 0 0 1 .532 0Zm-1.647.77a26.108 26.108 0 0 1-.008 7.147.272.272 0 0 1-.542 0 27.955 27.955 0 0 1 0-7.147.275.275 0 0 1 .55 0Zm-1.67 1.769c.421 1.865.228 3.5-.029 5.388a.257.257 0 0 1-.514 0c-.21-1.858-.398-3.549 0-5.389a.272.272 0 0 1 .543 0Zm-1.655-.273c.388 1.897.26 3.508-.01 5.412-.026.28-.514.283-.54 0-.244-1.878-.347-3.54-.01-5.412a.283.283 0 0 1 .56 0Zm-1.668.911c.4 1.268.257 2.292-.026 3.572a.257.257 0 0 1-.514 0c-.241-1.262-.354-2.312-.023-3.572a.283.283 0 0 1 .563 0Z",
    },
    {
      id: "amazon",
      label: "Amazon Music",
      color: "#25d1da",
      paths: ["M4.5 15.5c4.5 3.2 10.500 3.200 15 0", "M16.500 14.800l3.200.700-.900-3.100"],
    },
    {
      id: "local",
      label: "Local files",
      tint: "linear-gradient(145deg, #b8bcc8, #6c7284)",
      paths: [
        "M4 7.5A1.5 1.5 0 015.5 6H10l2 2h6.5A1.5 1.5 0 0120 9.5v8a1.5 1.5 0 01-1.5 1.5h-13A1.5 1.5 0 014 17.5z",
      ],
    },
  ];

  const current = $derived(settingsState.current?.source ?? "auto");

  function choose(id: SourceId): void {
    setSource(id);
    closePanel();
  }
</script>

<div class="menu" use:glass={{ radius: 22, variant: "menu" }} role="menu">
  {#each sources as source (source.id)}
    <button role="menuitem" class:on={current === source.id} onclick={() => choose(source.id)}>
      {#if source.brand}
        <svg class="logo" viewBox="0 0 24 24" fill={source.color} aria-hidden="true">
          <path d={source.brand} />
        </svg>
      {:else}
        <span class="badge" style:background={source.tint ?? source.color}>
          <svg
            width="15"
            height="15"
            viewBox="0 0 24 24"
            fill={source.isFilled ? "currentColor" : "none"}
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            {#each source.paths ?? [] as path (path)}<path d={path} />{/each}
          </svg>
        </span>
      {/if}
      <span class="label">{source.label || t("automatic")}</span>
      {#if current === source.id}<Icon name="check" size={16} />{/if}
    </button>
  {/each}
</div>

<style>
  .menu {
    display: grid;
    gap: 2px;
    min-width: calc(250 * var(--u, 1px));
    padding: calc(8 * var(--u, 1px));
  }

  button {
    display: flex;
    align-items: center;
    gap: calc(12 * var(--u, 1px));
    padding: calc(7 * var(--u, 1px)) calc(12 * var(--u, 1px)) calc(7 * var(--u, 1px)) calc(8 * var(--u, 1px));
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--np-light);
    font: inherit;
    font-size: calc(14 * var(--u, 1px));
    cursor: pointer;
    text-align: left;
    transition: background var(--duration-fast) var(--ease-out);
  }

  button:hover,
  button.on {
    background: rgba(255, 255, 255, 0.12);
  }

  .badge {
    display: grid;
    place-items: center;
    flex: none;
    width: calc(28 * var(--u, 1px));
    height: calc(28 * var(--u, 1px));
    border-radius: 50%;
    color: #fff;
    box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.5);
  }

  .logo {
    flex: none;
    width: calc(28 * var(--u, 1px));
    height: calc(28 * var(--u, 1px));
  }

  .label {
    flex: 1;
  }
</style>
