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

  const readState = () => {
    const metadata = navigator.mediaSession && navigator.mediaSession.metadata;
    const element = mediaElement();
    if (!metadata || !metadata.title) return null;
    const artwork =
      metadata.artwork && metadata.artwork.length ? metadata.artwork[metadata.artwork.length - 1].src : null;
    const duration = element && Number.isFinite(element.duration) ? Math.round(element.duration * 1000) : 0;
    const position =
      element && Number.isFinite(element.currentTime) ? Math.round(element.currentTime * 1000) : 0;
    const playing = element ? !element.paused : navigator.mediaSession.playbackState === "playing";
    return {
      track: {
        id: `${source}:${metadata.title}|${metadata.artist || ""}`,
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
    };
  };

  setInterval(() => {
    const state = readState();
    if (state) sendState(state);
  }, 1000);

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
      default:
        break;
    }
  });
})();
