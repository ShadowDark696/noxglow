(() => {
  if (window.__noxglowSpotifyClock) return;
  window.__noxglowSpotifyClock = true;

  const MISS_RETRY_MS = 2000;
  let cachedApi = null;
  let missAt = 0;

  const isApi = (value) =>
    value &&
    typeof value === "object" &&
    typeof value.togglePlay === "function" &&
    (typeof value.nextTrack === "function" || typeof value.pause === "function");

  const unwrap = (value) => {
    if (!value || typeof value !== "object") return null;
    if (isApi(value)) return value;
    if (isApi(value._harmony)) return value._harmony;
    if (isApi(value.playerAPI)) return value.playerAPI;
    if (isApi(value.PlayerAPI)) return value.PlayerAPI;
    return null;
  };

  const consider = (value) => {
    const hit = unwrap(value);
    if (hit) return hit;
    if (!value || typeof value !== "object") return null;
    const list = Array.isArray(value) ? value : Array.isArray(value.deps) ? value.deps : null;
    if (!list) return null;
    for (const item of list) {
      const found = unwrap(item) || (item && unwrap(item._harmony));
      if (found) return found;
    }
    return null;
  };

  const searchFiber = (element) => {
    const key = Object.keys(element).find((name) => name.startsWith("__reactFiber$"));
    let fiber = key ? element[key] : null;
    for (let depth = 0; depth < 50 && fiber; depth++) {
      let hit = consider(fiber.memoizedProps) || consider(fiber.memoizedState);
      if (hit) return hit;
      let hook = fiber.memoizedState;
      for (let index = 0; index < 60 && hook; index++) {
        hit = consider(hook.memoizedState) || consider(hook.baseState) || consider(hook.queue);
        if (hit) return hit;
        hook = hook.next;
      }
      const props = fiber.memoizedProps;
      if (props && typeof props === "object") {
        for (const name of Object.keys(props).slice(0, 40)) {
          hit = consider(props[name]);
          if (hit) return hit;
        }
      }
      fiber = fiber.return;
    }
    return null;
  };

  const findPlayerApi = () => {
    if (isApi(cachedApi)) return cachedApi;
    const now = Date.now();
    if (now - missAt < MISS_RETRY_MS) return null;
    missAt = now;
    const roots = [
      '[data-testid="control-button-playpause"]',
      '[data-testid="control-button-skip-forward"]',
      '[data-testid="player-controls"]',
      '[data-testid="now-playing-bar"]',
    ]
      .map((selector) => document.querySelector(selector))
      .filter(Boolean);
    for (const element of roots) {
      const api = searchFiber(element);
      if (api) {
        cachedApi = api;
        return api;
      }
    }
    return null;
  };

  const readPosition = (api) => {
    const controller = api._controller;
    const progress = controller && Number(controller._progressPosition);
    if (Number.isFinite(progress) && progress >= 0) return progress;
    if (typeof api.getProgress === "function") {
      const value = Number(api.getProgress());
      if (Number.isFinite(value) && value >= 0) return value;
    }
    if (typeof api.getCurrentState === "function") {
      const state = api.getCurrentState();
      const value = state && Number(state.position ?? state.positionMs ?? state.progress ?? state.progressMs);
      if (Number.isFinite(value) && value >= 0) return value;
    }
    return NaN;
  };

  document.addEventListener("noxglow-clock", () => {
    const root = document.documentElement.dataset;
    try {
      const api = findPlayerApi();
      const position = api ? readPosition(api) : NaN;
      if (!Number.isFinite(position)) {
        delete root.noxglowClockMs;
        return;
      }
      root.noxglowClockMs = String(Math.round(position));
      root.noxglowClockAt = String(Date.now());
    } catch {
      cachedApi = null;
      delete root.noxglowClockMs;
    }
  });
})();
