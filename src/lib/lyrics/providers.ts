export const LYRIC_PROVIDERS = [
  "glowverse",
  "betterlyrics",
  "spicy",
  "lrclib",
  "netease",
  "kugou",
  "qq",
  "kuwo",
  "genius",
] as const;

const NAMES: Record<string, string> = {
  glowverse: "Noxglow Lyrics",
  betterlyrics: "BetterLyrics",
  spicy: "Spicy Lyrics",
  lrclib: "LRCLIB",
  netease: "NetEase",
  kugou: "KuGou",
  qq: "QQ Music",
  kuwo: "Kuwo",
  genius: "Genius",
  plain: "Texto plano",
};

export function providerName(id: string): string {
  return NAMES[id] ?? id;
}

export function originOf(source: string): { name: string; synced: boolean } {
  const [first = source, ...rest] = source.split(" + ");
  return { name: providerName(first.trim()), synced: rest.length > 0 };
}
