<script lang="ts" module>
  export type IconName =
    | "play"
    | "pause"
    | "next"
    | "previous"
    | "shuffle"
    | "repeat"
    | "repeat-one"
    | "heart"
    | "more"
    | "lyrics"
    | "queue"
    | "equalizer"
    | "moon"
    | "volume"
    | "search"
    | "close"
    | "check"
    | "plus"
    | "settings"
    | "music"
    | "chevron";
</script>

<script lang="ts">
  interface Props {
    name: IconName;
    size?: number;
    filled?: boolean;
  }

  const paths: Record<IconName, string[]> = {
    play: ["M7 4.5v15l12-7.5z"],
    pause: ["M7 5h3.5v14H7z", "M13.5 5H17v14h-3.5z"],
    next: ["M6 5l9 7-9 7z", "M17 5h2.5v14H17z"],
    previous: ["M18 5l-9 7 9 7z", "M4.5 5H7v14H4.5z"],
    shuffle: [
      "M3 7h3.5c2 0 3 1 4 2.5l2 3c1 1.500 2 2.500 4 2.500H21",
      "M3 17h3.5c2 0 3-1 4-2.500",
      "M13 9.500c1-1.500 2-2.500 4-2.500H21",
      "M18.500 4.500L21 7l-2.500 2.500",
      "M18.500 12.500L21 15l-2.500 2.500",
    ],
    repeat: ["M4 11V9a3 3 0 013-3h13", "M17 3l3 3-3 3", "M20 13v2a3 3 0 01-3 3H4", "M7 21l-3-3 3-3"],
    "repeat-one": [
      "M4 11V9a3 3 0 013-3h13",
      "M17 3l3 3-3 3",
      "M20 13v2a3 3 0 01-3 3H4",
      "M7 21l-3-3 3-3",
      "M11 10l1.500-1v6",
    ],
    heart: ["M12 20s-7-4.400-7-10a4 4 0 017-2.600A4 4 0 0119 10c0 5.600-7 10-7 10z"],
    more: ["M5 12h.01", "M12 12h.01", "M19 12h.01"],
    lyrics: ["M5 5h14v10H9l-4 4z", "M8.500 9h7", "M8.500 12h4"],
    queue: ["M4 6h12", "M4 11h12", "M4 16h7", "M16 14l5 3-5 3z"],
    equalizer: ["M6 20V10", "M12 20V4", "M18 20v-7"],
    moon: ["M20 14.500A8 8 0 019.500 4 8 8 0 1020 14.500z"],
    volume: ["M4 9.500h3.500L12 6v12l-4.500-3.500H4z", "M15.500 9a4 4 0 010 6", "M18 6.500a8 8 0 010 11"],
    search: ["M10.500 17a6.500 6.500 0 100-13 6.500 6.500 0 000 13z", "M16 16l4.500 4.500"],
    close: ["M6 6l12 12", "M18 6L6 18"],
    check: ["M5 12.500l4.500 4.500L19 7.500"],
    plus: ["M12 5v14", "M5 12h14"],
    settings: [
      "M12 15a3 3 0 100-6 3 3 0 000 6z",
      "M19 12a7 7 0 00-.1-1.200l2-1.500-2-3.400-2.300.9a7 7 0 00-2-1.200L14 3h-4l-.6 2.600a7 7 0 00-2 1.200l-2.300-.9-2 3.400 2 1.500A7 7 0 005 12a7 7 0 00.1 1.200l-2 1.500 2 3.400 2.300-.9a7 7 0 002 1.200L10 21h4l.6-2.600a7 7 0 002-1.200l2.300.9 2-3.400-2-1.500A7 7 0 0019 12z",
    ],
    music: [
      "M9 18V6l10-2v12",
      "M9 18a2.500 2.500 0 11-5 0 2.500 2.500 0 015 0z",
      "M19 16a2.500 2.500 0 11-5 0 2.500 2.500 0 015 0z",
    ],
    chevron: ["M9 6l6 6-6 6"],
  };

  let { name, size = 20, filled = false }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill={filled ? "currentColor" : "none"}
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#each paths[name] as path (path)}
    <path d={path} />
  {/each}
</svg>
