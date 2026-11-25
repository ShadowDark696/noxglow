(() => {
  const HOSTS = [
    ["music.youtube.com", "ytmusic"],
    ["soundcloud.com", "soundcloud"],
    ["open.spotify.com", "spotify-web"],
    ["music.amazon.", "amazon"],
  ];
  const source = (HOSTS.find(([host]) => location.host.includes(host)) || [null, "auto"])[1];

  const mediaElement = () => {
    const main = document.querySelector("video.html5-main-video");
    if (main && main.src) return main;
    const elements = Array.from(document.querySelectorAll("video, audio")).filter(
      (element) => element.currentSrc || element.src,
    );
    elements.sort(
      (left, right) =>
        Number(!right.paused) - Number(!left.paused) ||
        (Number.isFinite(right.duration) ? right.duration : 0) -
          (Number.isFinite(left.duration) ? left.duration : 0),
    );
    return elements[0] || null;
  };

  const sendState = (payload) => {
    try {
      chrome.runtime.sendMessage({ kind: "state", payload });
    } catch {}
  };

  const videoId = () => {
    if (source !== "ytmusic") return null;
    const id = new URL(location.href).searchParams.get("v");
    const playing = document.querySelector("ytmusic-player-bar .title");
    const title =
      navigator.mediaSession && navigator.mediaSession.metadata && navigator.mediaSession.metadata.title;
    if (playing && title && playing.textContent.trim() !== title.trim()) return null;
    return id && /^[\w-]{11}$/.test(id) ? id : null;
  };

  const readState = () => {
    const metadata = navigator.mediaSession && navigator.mediaSession.metadata;
    const element = mediaElement();
    if (!metadata || !metadata.title) return null;
    const artwork =
      metadata.artwork && metadata.artwork.length ? metadata.artwork[metadata.artwork.length - 1].src : null;
    const duration = element && Number.isFinite(element.duration) ? Math.round(element.duration * 1000) : 0;
    const position =
      element && Number.isFinite(element.currentTime) ? Math.round(element.currentTime * 1000) : 0;
    const playing = element
      ? !element.paused && (element.readyState >= 3 || element.currentTime > 0)
      : navigator.mediaSession.playbackState === "playing";
    return {
      track: {
        id: `${source}:${videoId() || `${metadata.title}|${metadata.artist || ""}`}`,
        source,
        title: metadata.title,
        artist: metadata.artist || "",
        album: metadata.album || "",
        artworkUrl: artwork,
        durationMs: duration,
        explicit: false,
      },
      playing,
      positionMs: position,
      repeat: readRepeat() || undefined,
      liked: readLiked(),
    };
  };

  const HOLD_MS = 3000;
  let sentKey = null;
  let sentDurationMs = 0;
  let heldKey = null;
  let heldSince = 0;

  const songKey = (state) => `${state.track.title}|${state.track.artist}`;

  const isReady = (state) => {
    const key = songKey(state);
    if (key === sentKey) return true;
    if (key !== heldKey) {
      heldKey = key;
      heldSince = Date.now();
    }
    const duration = state.track.durationMs;
    return (duration > 0 && duration !== sentDurationMs) || Date.now() - heldSince >= HOLD_MS;
  };

  const pushState = () => {
    const state = readState();
    if (!state || !isReady(state)) return;
    sentKey = songKey(state);
    sentDurationMs = state.track.durationMs;
    sendState(state);
  };

  setInterval(pushState, 500);

  ["play", "pause", "seeked", "ratechange", "loadedmetadata"].forEach((name) => {
    document.addEventListener(name, pushState, true);
  });

  const clickButton = (kind) => {
    const selector = {
      "play-pause": "#play-pause-button",
      next: ".next-button",
      previous: ".previous-button",
    }[kind];
    const direct = selector && document.querySelector(selector);
    if (direct) {
      direct.click();
      return true;
    }
    if (kind === "play-pause") return false;
    const labels = kind === "next" ? ["next", "siguiente", "skip"] : ["previous", "anterior", "atrás"];
    const buttons = Array.from(document.querySelectorAll("button, [role=button]"));
    const target = buttons.find((candidate) => {
      const label =
        `${candidate.getAttribute("aria-label") || ""} ${candidate.getAttribute("title") || ""}`.toLowerCase();
      return labels.some((token) => label.includes(token));
    });
    if (target) target.click();
    return Boolean(target);
  };

  const REPEAT_MODES = { NONE: "off", ALL: "all", ONE: "one" };

  const readRepeat = () => {
    const bar = document.querySelector("ytmusic-player-bar");
    const mode = bar && bar.getAttribute("repeat-mode");
    if (mode && REPEAT_MODES[mode]) return REPEAT_MODES[mode];
    const button = document.querySelector("ytmusic-player-bar .repeat");
    if (!button) return null;
    const label =
      `${button.getAttribute("aria-label") || ""} ${button.getAttribute("title") || ""}`.toLowerCase();
    if (/one|una|uno/.test(label)) return "one";
    if (/all|todo|todas/.test(label)) return "all";
    return "off";
  };

  const setRepeat = (mode) => {
    const button = document.querySelector("ytmusic-player-bar .repeat");
    if (!button) return;
    let clicks = 0;
    const step = () => {
      if (readRepeat() === mode || clicks >= 3) return;
      clicks += 1;
      button.click();
      setTimeout(step, 150);
    };
    step();
  };

  const likeRenderer = () => document.querySelector("ytmusic-player-bar ytmusic-like-button-renderer");

  const readLiked = () => {
    const renderer = likeRenderer();
    const status = renderer && renderer.getAttribute("like-status");
    return status ? status === "LIKE" : undefined;
  };

  const setLiked = (liked) => {
    const renderer = likeRenderer();
    if (!renderer || readLiked() === liked) return;
    const direct = renderer.querySelector(
      "#button-shape-like button, yt-button-shape#button-shape-like button, .like button, button.like, .like",
    );
    const labelled = Array.from(renderer.querySelectorAll("button")).find((candidate) => {
      const label = (candidate.getAttribute("aria-label") || "").toLowerCase();
      return /like|gusta/.test(label) && !/dislike|no me gusta/.test(label);
    });
    const button = direct || labelled;
    if (button) button.click();
  };

  const ensurePlay = (tries) => {
    const element = mediaElement();
    if (element && !element.paused) return;
    if (element && element.readyState >= 2) {
      element.play().catch(() => {});
    }
    if (tries > 0) setTimeout(() => ensurePlay(tries - 1), 700);
  };

  chrome.runtime.onMessage.addListener((message) => {
    if (!message || message.type !== "command") return;
    const element = mediaElement();
    switch (message.action) {
      case "play-pause":
        if (!clickButton("play-pause") && element) {
          if (element.paused) element.play().catch(() => {});
          else element.pause();
        }
        break;
      case "ensure-play":
        ensurePlay(15);
        break;
      case "pause":
        if (element) element.pause();
        break;
      case "next":
        clickButton("next");
        break;
      case "previous":
        clickButton("previous");
        break;
      case "seek":
        if (element && typeof message.positionMs === "number") {
          element.currentTime = message.positionMs / 1000;
        }
        break;
      case "repeat":
        setRepeat(message.mode);
        break;
      case "shuffle-on":
      case "shuffle-off": {
        const shuffle = document.querySelector("ytmusic-player-bar .shuffle");
        if (shuffle) shuffle.click();
        break;
      }
      case "like":
        setLiked(message.liked !== false);
        break;
      case "volume":
        if (element && typeof message.volume === "number") {
          element.volume = Math.min(1, Math.max(0, message.volume));
        }
        break;
      default:
        break;
    }
  });
})();
