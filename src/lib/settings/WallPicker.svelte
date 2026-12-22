<script lang="ts">
  import { SYSTEM_WALL, homeWalls } from "@/lib/gl/homeWalls";
  import { t } from "@/lib/i18n/index.svelte";

  interface Props {
    value: string;
    label: string;
    onchange: (value: string) => void;
  }

  let { value, label, onchange }: Props = $props();
</script>

<div class="walls" role="radiogroup" aria-label={label}>
  {#each homeWalls as wall (wall.id)}
    <button
      type="button"
      role="radio"
      class="wall"
      class:on={value === wall.id}
      aria-checked={value === wall.id}
      onclick={() => onchange(wall.id)}
    >
      <img src={wall.preview} alt="" />
      <span>{wall.label}</span>
    </button>
  {/each}
  <button
    type="button"
    role="radio"
    class="wall mine"
    class:on={value === SYSTEM_WALL}
    aria-checked={value === SYSTEM_WALL}
    onclick={() => onchange(SYSTEM_WALL)}
  >
    <span>{t("ownWall")}</span>
  </button>
</div>

<style>
  .walls {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: 8px;
  }

  .wall {
    position: relative;
    display: grid;
    aspect-ratio: 16 / 10;
    padding: 0;
    overflow: hidden;
    border: 2px solid transparent;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.08);
    color: inherit;
    font: inherit;
    font-size: 12px;
    place-items: center;
    cursor: pointer;
    transition: border-color 220ms var(--ease-out);
  }

  .wall:hover {
    border-color: rgba(255, 255, 255, 0.35);
  }

  .wall.on {
    border-color: #fff;
  }

  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .wall span {
    position: relative;
    align-self: end;
    justify-self: stretch;
    padding: 12px 8px 5px;
    background: linear-gradient(transparent, rgba(0, 0, 0, 0.7));
    font-size: 11px;
    text-align: left;
  }

  .mine span {
    align-self: center;
    padding: 0 8px;
    background: none;
    font-size: 12px;
    text-align: center;
  }
</style>
