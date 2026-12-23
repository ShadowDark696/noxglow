export const HOLD_MS = 6000;
export const RETRY_MS = 1500;
export const MAX_ATTEMPTS = 3;

export const heldArtwork = $state<{ url: string | null }>({ url: null });

let wanted: string | null = null;
let release: ReturnType<typeof setTimeout> | null = null;

function keep(url: string): void {
  if (release) clearTimeout(release);
  release = null;
  heldArtwork.url = url;
}

function letGoSoon(): void {
  if (release || !heldArtwork.url) return;
  release = setTimeout(() => {
    release = null;
    heldArtwork.url = null;
  }, HOLD_MS);
}

function load(url: string, attempt = 1): void {
  const image = new Image();
  image.onload = () => {
    if (wanted === url) keep(url);
  };
  image.onerror = () => {
    if (wanted !== url || attempt >= MAX_ATTEMPTS) return;
    setTimeout(() => {
      if (wanted === url) load(url, attempt + 1);
    }, RETRY_MS);
  };
  image.src = url;
}

export function holdArtwork(url: string | null): void {
  if (url === wanted) return;
  wanted = url;
  if (url && url === heldArtwork.url) {
    keep(url);
    return;
  }
  letGoSoon();
  if (url) load(url);
}
