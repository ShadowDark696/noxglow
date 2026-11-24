<script lang="ts">
  interface Props {
    active: boolean;
  }

  let { active }: Props = $props();

  const PARTICLES = 9;

  let wave = $state(0);
  let previous: boolean | null = null;

  $effect(() => {
    if (active && previous === false) wave += 1;
    previous = active;
  });
</script>

{#key wave}
  {#if wave > 0}
    <span class="burst" aria-hidden="true">
      <span class="ring"></span>
      {#each Array.from({ length: PARTICLES }, (_, index) => index) as index (index)}
        <span class="spark" style:--a="{(index / PARTICLES) * 360}deg" style:--d={index % 2 ? 1 : 0.7}></span>
      {/each}
    </span>
  {/if}
{/key}

<style>
  @keyframes spark-fly {
    0% {
      opacity: 1;
      transform: rotate(var(--a)) translateY(0) scale(1);
    }
    100% {
      opacity: 0;
      transform: rotate(var(--a)) translateY(calc(-22 * var(--d) * var(--u, 1px))) scale(0.2);
    }
  }

  @keyframes ring-out {
    from {
      opacity: 0.9;
      transform: scale(0.3);
    }
    to {
      opacity: 0;
      transform: scale(1.6);
    }
  }

  .burst {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    pointer-events: none;
  }

  .ring {
    grid-area: 1 / 1;
    width: calc(26 * var(--u, 1px));
    height: calc(26 * var(--u, 1px));
    border: 2px solid var(--tint);
    border-radius: 50%;
    animation: ring-out 520ms var(--ease-out) forwards;
  }

  .spark {
    grid-area: 1 / 1;
    width: calc(4 * var(--u, 1px));
    height: calc(4 * var(--u, 1px));
    border-radius: 50%;
    background: var(--tint);
    box-shadow: 0 0 6px var(--tint-glow);
    animation: spark-fly 620ms cubic-bezier(0.2, 0.8, 0.3, 1) forwards;
  }
</style>
