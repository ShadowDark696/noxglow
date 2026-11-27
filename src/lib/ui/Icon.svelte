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
    | "chevron"
    | "target"
    | "collapse"
    | "expand"
    | "eye"
    | "refresh"
    | "spark"
    | "image"
    | "glass"
    | "gauge"
    | "plug"
    | "remote"
    | "grid"
    | "player";
</script>

<script lang="ts">
  interface Props {
    name: IconName;
    size?: number;
    filled?: boolean;
  }

  const paths: Record<IconName, string[]> = {
    play: ["M7 4.5v15l12-7.5z"],
    pause: ["M6.5 4.5h3.5v15H6.5z", "M14 4.5h3.5v15H14z"],
    next: ["M2.5 6.2v11.6L11.5 12z", "M12.5 6.2v11.6L21.5 12z"],
    previous: ["M21.5 6.2v11.6L12.5 12z", "M11.5 6.2v11.6L2.5 12z"],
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
    lyrics: [
      "M12 4.5c4.700 0 8.500 2.900 8.500 6.700s-3.800 6.700-8.500 6.700c-.9 0-1.700-.1-2.500-.3L5.500 19.500l.9-3.300C4.600 15 3.500 13.200 3.500 11.200 3.500 7.400 7.300 4.500 12 4.500z",
      "M9 10v2.200",
      "M15 10v2.200",
    ],
    queue: ["M4 6h12", "M4 11h12", "M4 16h7", "M16 14l5 3-5 3z"],
    equalizer: ["M6 4v16", "M12 4v16", "M18 4v16", "M4 15h4", "M10 8h4", "M16 13h4"],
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
    target: ["M12 14a2 2 0 100-4 2 2 0 000 4z", "M12 19a7 7 0 100-14 7 7 0 000 14z"],
    collapse: ["M14 10l6-6", "M14 5v5h5", "M10 14l-6 6", "M10 19v-5H5"],
    expand: ["M20 4l-6 6", "M15 4h5v5", "M4 20l6-6", "M9 20H4v-5"],
    eye: [
      "M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12z",
      "M12 15a3 3 0 100-6 3 3 0 000 6z",
    ],
    refresh: ["M19.500 12a7.500 7.500 0 11-2.200-5.300", "M19.500 4v4.500H15"],
    spark: [
      "M12 3v4",
      "M12 17v4",
      "M3 12h4",
      "M17 12h4",
      "M5.6 5.6l2.8 2.8",
      "M15.6 15.6l2.8 2.8",
      "M5.6 18.4l2.8-2.8",
      "M15.6 8.4l2.8-2.8",
    ],
    image: ["M4 5h16v14H4z", "M4 16l5-5 4 4 3-3 4 4", "M15.5 9.5h.01"],
    glass: [
      "M12 3.5c4.7 0 8.5 3.8 8.5 8.5s-3.8 8.5-8.5 8.5S3.5 16.7 3.5 12 7.3 3.5 12 3.5z",
      "M8 9.5c.8-1.5 2.2-2.5 4-2.5",
    ],
    gauge: ["M4.5 17a8.5 8.5 0 1115 0", "M12 13l4-4", "M12 13h.01"],
    plug: ["M9 3v5", "M15 3v5", "M6.5 8h11v3a5.5 5.5 0 01-11 0z", "M12 16.5V21"],
    remote: ["M8 3h8v18H8z", "M12 7h.01", "M10.5 11h3", "M10.5 14h3", "M10.5 17h3"],
    grid: ["M4 4h7v7H4z", "M13 4h7v7h-7z", "M4 13h7v7H4z", "M13 13h7v7h-7z"],
    player: ["M3.5 7.5h17v9h-17z", "M7 10.5v3", "M10 12l3-1.5v3z"],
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
