export function hiResArtwork(url: string): string {
  return url
    .replace(/\/\d+x\d+(bb|cc)?(\.\w+)$/, "/3000x3000bb$2")
    .replace(/=w\d+-h\d+[^/]*$/, "=w2400-h2400-l90-rj")
    .replace(/\/(hq|mq|sd)default\.jpg/, "/maxresdefault.jpg");
}
