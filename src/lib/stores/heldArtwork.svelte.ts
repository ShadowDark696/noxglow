export const HOLD_MS = 6000;

export const heldArtwork = $state<{ url: string | null }>({ url: null });

let release: ReturnType<typeof setTimeout> | null = null;

export function holdArtwork(url: string | null): void {
  if (url) {
    if (release) clearTimeout(release);
    release = null;
    heldArtwork.url = url;
    return;
  }
  if (release || !heldArtwork.url) return;
  release = setTimeout(() => {
    release = null;
    heldArtwork.url = null;
  }, HOLD_MS);
}
