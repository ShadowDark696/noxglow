function seeded(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let value = Math.imul(state ^ (state >>> 15), 1 | state);
    value = (value + Math.imul(value ^ (value >>> 7), 61 | value)) ^ value;
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
  };
}

function toDataUrl(svg: string): string {
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

interface CoverStyle {
  from: string;
  to: string;
  shape: "sun" | "stripes" | "figure" | "house" | "grid" | "moon";
  ink: string;
}

const coverStyles: CoverStyle[] = [
  { from: "#2a0d05", to: "#e8751a", shape: "figure", ink: "#1a0a05" },
  { from: "#f4f1ea", to: "#d9d4c7", shape: "house", ink: "#8a7f6a" },
  { from: "#3a0f2e", to: "#ff5c8a", shape: "sun", ink: "#ffd1b3" },
  { from: "#0b1d3a", to: "#2f8fff", shape: "moon", ink: "#cfe6ff" },
  { from: "#1a1a1a", to: "#6b6b6b", shape: "grid", ink: "#e6e6e6" },
  { from: "#143d2c", to: "#7dd6a0", shape: "stripes", ink: "#0a1f16" },
  { from: "#3b1b6b", to: "#c58bff", shape: "sun", ink: "#fff0ff" },
  { from: "#5a1111", to: "#ff6a3d", shape: "stripes", ink: "#2b0606" },
];

function shapeMarkup(style: CoverStyle, random: () => number): string {
  if (style.shape === "sun")
    return `<circle cx="256" cy="300" r="120" fill="${style.ink}" opacity=".9"/><rect y="300" width="512" height="212" fill="${style.from}" opacity=".6"/>`;
  if (style.shape === "moon")
    return `<circle cx="300" cy="200" r="110" fill="${style.ink}"/><circle cx="340" cy="170" r="100" fill="${style.from}"/>${Array.from({ length: 24 }, () => `<circle cx="${random() * 512}" cy="${random() * 300}" r="${1 + random() * 3}" fill="${style.ink}"/>`).join("")}`;
  if (style.shape === "figure")
    return `<circle cx="256" cy="190" r="62" fill="${style.ink}"/><path d="M110 512 Q256 230 402 512Z" fill="${style.ink}"/><circle cx="256" cy="190" r="170" fill="none" stroke="#ffb347" stroke-width="3" opacity=".5"/>`;
  if (style.shape === "house")
    return `<path d="M156 300 L256 210 L356 300 L356 380 L156 380Z" fill="${style.ink}"/><rect x="236" y="320" width="40" height="60" fill="#f4f1ea"/>`;
  if (style.shape === "grid")
    return Array.from(
      { length: 6 },
      (_, index) =>
        `<rect x="${60 + index * 70}" y="${120 + ((index * 53) % 160)}" width="48" height="${180 + random() * 120}" fill="${style.ink}"/>`,
    ).join("");
  return Array.from(
    { length: 9 },
    (_, index) =>
      `<rect x="0" y="${index * 60}" width="512" height="${20 + random() * 24}" fill="${style.ink}" opacity=".75"/>`,
  ).join("");
}

export function createCoverArt(index: number): string {
  const style = coverStyles[index % coverStyles.length] ?? coverStyles[0]!;
  const random = seeded(index * 97 + 13);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${style.from}"/><stop offset="1" stop-color="${style.to}"/></linearGradient></defs><rect width="512" height="512" fill="url(#g)"/>${shapeMarkup(style, random)}</svg>`;
  return toDataUrl(svg);
}

export function createNightCityWallpaper(): string {
  const random = seeded(7);
  const towers: string[] = [];
  let cursor = -40;
  while (cursor < 1960) {
    const width = 90 + random() * 150;
    const height = 380 + random() * 620;
    const shade = 12 + Math.floor(random() * 22);
    towers.push(
      `<rect x="${cursor}" y="${1080 - height}" width="${width}" height="${height}" fill="rgb(${shade},${shade + 6},${shade + 22})"/>`,
    );
    for (let y = 1080 - height + 20; y < 1060; y += 26) {
      for (let x = cursor + 10; x < cursor + width - 14; x += 22) {
        if (random() < 0.34) {
          const warm = random() < 0.7;
          towers.push(
            `<rect x="${x}" y="${y}" width="9" height="13" fill="${warm ? "#ffb25a" : "#bfe0ff"}" opacity="${0.35 + random() * 0.65}"/>`,
          );
        }
      }
    }
    cursor += width + 6;
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 1080" preserveAspectRatio="xMidYMid slice"><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#05070f"/><stop offset="1" stop-color="#16213a"/></linearGradient></defs><rect width="1920" height="1080" fill="url(#sky)"/>${towers.join("")}</svg>`;
  return toDataUrl(svg);
}
