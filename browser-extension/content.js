(() => {
  try {
    performance.setResourceTimingBufferSize(5000);
  } catch {}
  const HOSTS = [
    ["music.youtube.com", "ytmusic"],
    ["www.youtube.com", "ytmusic"],
    ["soundcloud.com", "soundcloud"],
    ["open.spotify.com", "spotify-web"],
    ["music.amazon.", "amazon"],
  ];
  const source = (HOSTS.find(([host]) => location.host.includes(host)) || [null, "auto"])[1];

  const mediaElement = () => {
    const main = document.querySelector("video.html5-main-video");
    if (main && main.src) return main;
    const elements = Array.from(document.querySelectorAll("video, audio")).filter(
      (element) => (element.currentSrc || element.src) && !(source === "spotify-web" && element.loop),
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

  let playStartedAt = 0;
  let wasPlaying = false;

  const clockMs = (selector) => {
    const node = document.querySelector(selector);
    const text = node ? node.textContent.trim() : "";
    if (!/^-?\d+(:\d{1,2})+$/.test(text)) return null;
    const ms =
      text
        .replace("-", "")
        .split(":")
        .map(Number)
        .reduce((total, part) => total * 60 + part, 0) * 1000;
    return text.startsWith("-") ? -ms : ms;
  };

  const ENGINE_FRESH_MS = 1000;

  const spotifyEngineMs = () => {
    document.dispatchEvent(new CustomEvent("noxglow-clock"));
    const data = document.documentElement.dataset;
    if (data.noxglowClockMs === undefined) return null;
    const ms = Number(data.noxglowClockMs);
    const isFresh = Date.now() - Number(data.noxglowClockAt) < ENGINE_FRESH_MS;
    return isFresh && Number.isFinite(ms) && ms >= 0 ? ms : null;
  };

  const spotifyTiming = () => {
    const shownPosition = clockMs('[data-testid="playback-position"]');
    const shown = clockMs('[data-testid="playback-duration"]');
    if (shownPosition === null || shown === null) return null;
    const position = spotifyEngineMs() ?? shownPosition;
    const button = document.querySelector('[data-testid="control-button-playpause"]');
    const label = button ? (button.getAttribute("aria-label") || "").toLowerCase() : "";
    const session = navigator.mediaSession.playbackState;
    const playing =
      session === "playing" || session === "paused" ? session === "playing" : label.includes("paus");
    return { position, duration: shown < 0 ? position - shown : shown, playing };
  };

  const elementTiming = (element) => ({
    position: element && Number.isFinite(element.currentTime) ? Math.round(element.currentTime * 1000) : 0,
    duration: element && Number.isFinite(element.duration) ? Math.round(element.duration * 1000) : 0,
    playing: element
      ? !element.paused && (element.readyState >= 3 || element.currentTime > 0)
      : navigator.mediaSession.playbackState === "playing",
  });

  const AD_TITLE_MS = 3000;
  let adTitle = null;
  let adSeenAt = 0;

  const isAd = (title) => {
    if (source !== "ytmusic") return false;
    if (document.querySelector("#movie_player.ad-showing")) {
      adTitle = title;
      adSeenAt = Date.now();
      return true;
    }
    return title === adTitle && Date.now() - adSeenAt < AD_TITLE_MS;
  };

  const readState = () => {
    const metadata = navigator.mediaSession && navigator.mediaSession.metadata;
    if (!metadata || !metadata.title || isAd(metadata.title)) return null;
    const artwork =
      metadata.artwork && metadata.artwork.length ? metadata.artwork[metadata.artwork.length - 1].src : null;
    const timing = (source === "spotify-web" && spotifyTiming()) || elementTiming(mediaElement());
    const { position, duration, playing } = timing;
    if (source === "spotify-web" && playing && !wasPlaying) playStartedAt = Date.now();
    wasPlaying = playing;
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
      sentAt: Date.now(),
      startedAt: playStartedAt,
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

  let lastState = null;

  const holdForAd = () => {
    if (!lastState || !lastState.playing || !document.querySelector("#movie_player.ad-showing")) return;
    lastState = { ...lastState, playing: false, sentAt: Date.now() };
    sendState(lastState);
  };

  const pushState = () => {
    const state = readState();
    if (!state) holdForAd();
    if (!state || !isReady(state)) return;
    lastState = state;
    sentKey = songKey(state);
    sentDurationMs = state.track.durationMs;
    sendState(state);
  };

  setInterval(pushState, 500);

  document.addEventListener(
    "play",
    () => {
      if (source !== "spotify-web") playStartedAt = Date.now();
    },
    true,
  );

  ["play", "pause", "seeked", "ratechange", "loadedmetadata"].forEach((name) => {
    document.addEventListener(name, pushState, true);
  });

  const clickButton = (kind) => {
    const selector = {
      "play-pause": '#play-pause-button, [data-testid="control-button-playpause"]',
      next: '.next-button, [data-testid="control-button-skip-forward"]',
      previous: '.previous-button, [data-testid="control-button-skip-back"]',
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

  let playRun = 0;

  const ensurePlay = (tries, run) => {
    if (run !== playRun) return;
    const element = mediaElement();
    if (element && !element.paused) return;
    if (element && element.readyState >= 2) {
      element.play().catch(() => {});
    }
    if (tries > 0) setTimeout(() => ensurePlay(tries - 1, run), 700);
  };

  const isPlayingNow = () => {
    const state = readState();
    return Boolean(state && state.playing);
  };

  const playFirstResult = (tries) => {
    const row = document.querySelector('[data-testid="tracklist-row"]');
    const button = row && row.querySelector("button");
    if (button) {
      button.click();
      return;
    }
    if (tries > 0) setTimeout(() => playFirstResult(tries - 1), 500);
  };

  const BANDS = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
  const CURVES = {
    original: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    "bass-boost": [7, 6, 5, 3, 1, 0, 0, 0, 0, 0],
    treble: [0, 0, 0, 0, 0, 1, 3, 5, 6, 7],
    vocal: [-2, -2, -1, 1, 3, 4, 4, 3, 1, 0],
    acoustic: [3, 3, 2, 1, 1, 1, 2, 3, 3, 2],
    electronic: [5, 4, 1, 0, -2, 1, 1, 2, 4, 5],
    "hip-hop": [6, 5, 2, 3, -1, -1, 1, 0, 2, 3],
    pop: [-1, 0, 2, 4, 5, 4, 2, 0, -1, -1],
    rock: [5, 4, 3, 1, -1, -1, 1, 3, 4, 5],
    "late-night": [3, 2, 1, 0, -1, -2, -2, -3, -4, -5],
    "next-room": [2, 2, 1, 0, -3, -8, -14, -20, -24, -24],
  };
  const SHAPES = {
    nightcore: { rate: 1.25 },
    slowed: { rate: 0.85, reverb: 0.35 },
    "eight-d": { orbit: true, reverb: 0.15 },
    "next-room": { reverb: 0.3 },
    "wide-stereo": { wide: true },
    echo: { echo: 0.35 },
  };
  let wanted = null;
  let graph = null;

  const impulse = (context, seconds, decay) => {
    const length = Math.floor(context.sampleRate * seconds);
    const buffer = context.createBuffer(2, length, context.sampleRate);
    for (let channel = 0; channel < 2; channel++) {
      const data = buffer.getChannelData(channel);
      for (let i = 0; i < length; i++) data[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / length, decay);
    }
    return buffer;
  };

  const buildGraph = async (element) => {
    if (graph && graph.element === element) return graph;
    if (graph) return null;
    const context = new AudioContext();
    try {
      await context.resume();
    } catch {}
    if (context.state !== "running") {
      context.close().catch(() => {});
      return null;
    }
    const input = context.createMediaElementSource(element);
    const filters = BANDS.map((frequency, index) => {
      const filter = context.createBiquadFilter();
      filter.type = index === 0 ? "lowshelf" : index === BANDS.length - 1 ? "highshelf" : "peaking";
      filter.frequency.value = frequency;
      filter.Q.value = 1.1;
      return filter;
    });
    filters.reduce((previous, filter) => (previous.connect(filter), filter), input);
    const tail = filters[filters.length - 1];
    const panner = context.createStereoPanner();
    tail.connect(panner);
    const orbit = context.createOscillator();
    const orbitDepth = context.createGain();
    orbit.frequency.value = 0.12;
    orbitDepth.gain.value = 0;
    orbit.connect(orbitDepth).connect(panner.pan);
    orbit.start();
    const dry = context.createGain();
    panner.connect(dry).connect(context.destination);
    const reverb = context.createConvolver();
    reverb.buffer = impulse(context, 2.6, 2.8);
    const reverbGain = context.createGain();
    reverbGain.gain.value = 0;
    panner.connect(reverb).connect(reverbGain).connect(context.destination);
    const delay = context.createDelay(1);
    delay.delayTime.value = 0.32;
    const feedback = context.createGain();
    feedback.gain.value = 0.35;
    const echoGain = context.createGain();
    echoGain.gain.value = 0;
    panner.connect(delay);
    delay.connect(feedback).connect(delay);
    delay.connect(echoGain).connect(context.destination);
    const splitter = context.createChannelSplitter(2);
    const merger = context.createChannelMerger(2);
    const haas = context.createDelay(0.05);
    haas.delayTime.value = 0.016;
    const wideGain = context.createGain();
    wideGain.gain.value = 0;
    panner.connect(splitter);
    splitter.connect(merger, 0, 0);
    splitter.connect(haas, 1).connect(merger, 0, 1);
    merger.connect(wideGain).connect(context.destination);
    graph = { element, context, filters, orbitDepth, dry, reverbGain, echoGain, wideGain };
    return graph;
  };

  const applyEffects = async () => {
    const element = mediaElement();
    if (!wanted || !element || source === "spotify-web" || source === "amazon") return;
    const preset = wanted.preset || "original";
    const isOriginal = preset === "original";
    if (isOriginal && !graph) {
      element.playbackRate = 1;
      return;
    }
    const nodes = await buildGraph(element);
    const shape = SHAPES[preset] || {};
    const rate = shape.rate || 1;
    element.preservesPitch = rate === 1;
    element.playbackRate = rate;
    if (!nodes) return;
    const gains = preset === "custom" ? wanted.gains || [] : CURVES[preset] || CURVES.original;
    const now = nodes.context.currentTime;
    nodes.filters.forEach((filter, index) =>
      filter.gain.setTargetAtTime(Number(gains[index]) || 0, now, 0.05),
    );
    nodes.orbitDepth.gain.setTargetAtTime(shape.orbit ? 0.95 : 0, now, 0.1);
    nodes.reverbGain.gain.setTargetAtTime(shape.reverb || 0, now, 0.1);
    nodes.echoGain.gain.setTargetAtTime(shape.echo || 0, now, 0.1);
    nodes.wideGain.gain.setTargetAtTime(shape.wide ? 1 : 0, now, 0.1);
    nodes.dry.gain.setTargetAtTime(shape.wide ? 0 : 1, now, 0.1);
  };

  setInterval(() => {
    if (wanted && wanted.preset !== "original") applyEffects();
  }, 3000);

  const SLICE = 240000;

  const sendAudio = (payload) => chrome.runtime.sendMessage({ kind: "audio", payload }).catch(() => {});

  const toBase64 = (pcm, from, count) => {
    const end = Math.min(pcm.length, from + count);
    const bytes = new Uint8Array(pcm.buffer, from * 2, Math.max(0, end - from) * 2);
    let binary = "";
    for (let offset = 0; offset < bytes.length; offset += 32768) {
      binary += String.fromCharCode.apply(null, bytes.subarray(offset, offset + 32768));
    }
    return btoa(binary);
  };

  const listenToSong = (element, id) =>
    new Promise((resolve, reject) => {
      const capture = element.captureStream ? element.captureStream() : null;
      const tracks = capture ? capture.getAudioTracks() : [];
      if (!tracks.length) {
        reject(new Error("the player gives no audio to record"));
        return;
      }
      const recorder = new MediaRecorder(new MediaStream(tracks), { mimeType: "audio/webm;codecs=opus" });
      const parts = [];
      const startDuration = Number.isFinite(element.duration) ? element.duration : 0;
      let last = 0;
      let failure = null;
      recorder.ondataavailable = (event) => {
        if (event.data.size) parts.push(event.data);
      };
      recorder.onstop = () => (failure ? reject(failure) : resolve(new Blob(parts)));
      element.currentTime = 0;
      element.play().catch(() => {});
      recorder.start(1000);
      let done = false;
      const finish = () => {
        if (done) return;
        done = true;
        clearInterval(timer);
        recorder.stop();
      };
      element.addEventListener("ended", finish, { once: true });
      const timer = setInterval(() => {
        const duration = Number.isFinite(element.duration) ? element.duration : 0;
        const now = element.currentTime;
        const switched = startDuration && duration && Math.abs(duration - startDuration) > 2;
        if (switched && last >= startDuration - 4) {
          finish();
          return;
        }
        if (switched) failure = new Error("the song changed while listening");
        else if (Math.abs(now - last) > 4 && !element.paused)
          failure = new Error("the song was moved while listening");
        if (element.paused && recorder.state === "recording") recorder.pause();
        if (!element.paused && recorder.state === "paused") recorder.resume();
        last = now;
        sendAudio({ id, progress: duration ? now / duration : 0 });
        if (failure || element.ended || (duration && now >= duration - 0.4)) finish();
      }, 1000);
    });

  const recordSong = async (id) => {
    const element = mediaElement();
    try {
      if (!element) throw new Error("no player in the page");
      const blob = await listenToSong(element, id);
      const decoder = new OfflineAudioContext(1, 16000, 16000);
      const decoded = await decoder.decodeAudioData(await blob.arrayBuffer());
      const channel = decoded.getChannelData(0);
      const pcm = new Int16Array(channel.length);
      for (let index = 0; index < channel.length; index += 1) {
        pcm[index] = Math.max(-1, Math.min(1, channel[index])) * 32767;
      }
      const total = Math.max(1, Math.ceil(pcm.length / SLICE));
      for (let index = 0; index < total; index += 1) {
        sendAudio({ id, index, total, data: toBase64(pcm, index * SLICE, SLICE) });
      }
    } catch (error) {
      sendAudio({ id, error: String((error && error.message) || error).slice(0, 200) });
    }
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
        playRun += 1;
        ensurePlay(15, playRun);
        break;
      case "play":
        if (source === "spotify-web") {
          if (!isPlayingNow()) clickButton("play-pause");
        } else if (element && element.paused) element.play().catch(() => {});
        break;
      case "pause":
        playRun += 1;
        if (source === "spotify-web") {
          if (isPlayingNow()) clickButton("play-pause");
        } else if (element) element.pause();
        break;
      case "play-first-result":
        playFirstResult(40);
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
      case "record-audio":
        if (message.id) recordSong(message.id);
        break;
      case "effects":
        wanted = message.effects || null;
        applyEffects();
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

  chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
    if (!message || message.type !== "playlists") return;
    const lists = window.NoxglowWebPlaylists ? window.NoxglowWebPlaylists.fromDocument(document) : [];
    sendResponse({ lists });
    return true;
  });
})();
