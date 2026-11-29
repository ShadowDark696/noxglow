<script lang="ts">
  import { GLYPH_GAP, glyphFor } from "./clockGlyphs";

  interface Props {
    text: string;
    stretch?: number;
    weight?: number;
  }

  let { text, stretch = 1, weight = 1 }: Props = $props();

  const layout = $derived.by(() => {
    let cursor = 0;
    const placed = Array.from(text).map((character) => {
      const glyph = glyphFor(character);
      const x = cursor;
      cursor += glyph.width + GLYPH_GAP;
      return { glyph, x };
    });
    return { placed, width: Math.max(1, cursor - GLYPH_GAP) };
  });
</script>

<svg
  class="digits"
  viewBox="-3 -3 {layout.width + 6} 106"
  preserveAspectRatio="none"
  style:aspect-ratio={(layout.width + 6) / 106 / stretch}
  aria-label={text}
  role="img"
>
  {#each layout.placed as item, index (index)}
    <g transform="translate({item.x} 0)">
      {#each item.glyph.paths as path (path)}
        <path class="rim" d={path} />
        <path class="ink" d={path} />
      {/each}
      {#each item.glyph.dots ?? [] as dot (dot.y)}
        <circle class="dot-rim" cx={dot.x} cy={dot.y} r={2.4 * weight + 0.6} />
        <circle class="dot" cx={dot.x} cy={dot.y} r={2.4 * weight} />
      {/each}
    </g>
  {/each}
</svg>

<style>
  .digits {
    display: block;
    height: 100%;
    overflow: visible;
  }

  path {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .rim {
    stroke: color-mix(in srgb, var(--clock-color, var(--np-accent)) var(--rim-mix, 45%), #fff);
    stroke-width: var(--rim-width, 4.1);
  }

  .ink {
    stroke: color-mix(in srgb, var(--clock-color, var(--np-accent)) var(--ink-mix, 85%), #000);
    stroke-width: var(--ink-width, 3);
  }

  .dot-rim {
    fill: color-mix(in srgb, var(--clock-color, var(--np-accent)) var(--rim-mix, 45%), #fff);
  }

  .dot {
    fill: color-mix(in srgb, var(--clock-color, var(--np-accent)) var(--ink-mix, 85%), #000);
  }
</style>
