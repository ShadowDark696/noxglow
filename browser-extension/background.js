importScripts("audio.js", "lib/core.js");

const BRIDGE_URL = "ws://127.0.0.1:47831";

let socket = null;
let attempts = 0;
let lastSeen = 0;

async function readToken() {
  const stored = await chrome.storage.local.get("noxglowToken");
  return String(stored.noxglowToken || "").trim();
}

function hostOf(url) {
  try {
    return new URL(url).hostname;
  } catch {
    return "";
  }
}

const PLAYER_HOSTS = chrome.runtime
  .getManifest()
  .content_scripts[0].matches.map((pattern) => pattern.replace("*://", "").replace("/*", ""));

function isYouTube(tabHost) {
  return tabHost === "youtube.com" || tabHost.endsWith(".youtube.com");
}

async function findPlayerTab(matches) {
  const tabs = await chrome.tabs.query({});
  return NoxglowCore.pickBestTab(tabs, (tab) => matches(hostOf(tab.url || "")));
}

function drivePlayer(action, value) {
  const player = document.querySelector("#movie_player");
  if (!player || typeof player.getPlayerState !== "function") return false;
  switch (action) {
    case "volume":
      player.setVolume(Math.round(Math.min(1, Math.max(0, value)) * 100));
      if (player.isMuted()) player.unMute();
      return true;
    case "play-pause":
      if (player.getPlayerState() === 1) {
        player.pauseVideo();
        return true;
      }
      player.playVideo();
      return "playing";
    case "pause":
      player.pauseVideo();
      return true;
    case "seek":
      player.seekTo(value / 1000, true);
      return true;
    default:
      return false;
  }
}

function likeInPage(liked) {
  const renderer = document.querySelector("ytmusic-player-bar ytmusic-like-button-renderer");
  if (!renderer) return "no renderer";
  const status = renderer.getAttribute("like-status") || "";
  if ((status === "LIKE") === liked) return `already ${status}`;
  const buttons = Array.from(renderer.querySelectorAll("button"));
  const button =
    renderer.querySelector("#button-shape-like button") ||
    buttons.find((candidate) => /^(like|me gusta)/i.test(candidate.getAttribute("aria-label") || "")) ||
    buttons.find((candidate) => !/dislike|no me gusta/i.test(candidate.getAttribute("aria-label") || ""));
  if (!button) return `no button (${buttons.length})`;
  button.click();
  return `clicked from ${status || "none"}`;
}

async function likeTab(tabId, liked) {
  try {
    const [injection] = await chrome.scripting.executeScript({
      target: { tabId },
      world: "MAIN",
      func: likeInPage,
      args: [liked],
    });
    ack("like", String(injection && injection.result));
  } catch (error) {
    ack("like", `failed: ${String((error && error.message) || error)}`);
  }
}

const DRIVEN = { volume: "volume", "play-pause": null, pause: null, seek: "positionMs" };

async function sendToPlayerTab(payload) {
  const target = await findPlayerTab((tabHost) => PLAYER_HOSTS.includes(tabHost));
  if (!target || !target.id) return;
  if (payload.action === "like" && hostOf(target.url || "") === "music.youtube.com") {
    likeTab(target.id, payload.liked !== false);
    return;
  }
  if (payload.action in DRIVEN && hostOf(target.url || "") === "music.youtube.com") {
    const field = DRIVEN[payload.action];
    try {
      const [injection] = await chrome.scripting.executeScript({
        target: { tabId: target.id },
        world: "MAIN",
        func: drivePlayer,
        args: [payload.action, field ? Number(payload[field]) : 0],
      });
      if (injection && injection.result === "playing") wakeIfStuck(target.id);
      if (injection && injection.result) return;
    } catch {}
  }
  chrome.tabs.sendMessage(target.id, payload).catch(() => {});
}

function keepPlaying() {
  let tries = 0;
  let stalled = 0;
  const tick = () => {
    const player = document.querySelector("#movie_player");
    const state = player && typeof player.getPlayerState === "function" ? player.getPlayerState() : -2;
    if (state === 1) return;
    if (state === 3) stalled += 1;
    if (stalled >= 6 && typeof player.seekTo === "function") {
      player.seekTo(player.getCurrentTime(), true);
      stalled = 0;
    }
    if (state !== 3 && player && typeof player.playVideo === "function") player.playVideo();
    tries += 1;
    if (tries < 20) setTimeout(tick, 500);
  };
  tick();
  return true;
}

async function startPlayback(tabId) {
  wakeIfStuck(tabId);
  try {
    const [injection] = await chrome.scripting.executeScript({
      target: { tabId },
      world: "MAIN",
      func: keepPlaying,
    });
    if (injection && injection.result) return;
  } catch {}
  chrome.tabs.sendMessage(tabId, { type: "command", action: "ensure-play" }).catch(() => {});
}

function probePlayback() {
  const media = document.querySelector("video.html5-main-video") || document.querySelector("video, audio");
  return {
    playing: Boolean(media && !media.paused && media.readyState >= 3),
    hidden: document.visibilityState === "hidden",
  };
}

async function probe(tabId) {
  try {
    const [injection] = await chrome.scripting.executeScript({
      target: { tabId },
      world: "MAIN",
      func: probePlayback,
    });
    return (injection && injection.result) || null;
  } catch {
    return null;
  }
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const woken = new Set();

async function wakeIfStuck(tabId) {
  if (woken.has(tabId)) return;
  for (let check = 0; check < 3; check += 1) {
    await sleep(2000);
    const result = await probe(tabId);
    ack("wake", `check ${check} ${JSON.stringify(result)}`);
    if (!result || result.playing) return;
    if (!result.hidden) {
      chrome.scripting.executeScript({ target: { tabId }, world: "MAIN", func: keepPlaying }).catch(() => {});
    }
  }
  if (woken.has(tabId)) return;
  woken.add(tabId);
  await flashTab(tabId);
  ack("wake", `done ${JSON.stringify(await probe(tabId))}`);
}

async function waitPlaying(tabId, limitMs) {
  for (let waited = 0; waited < limitMs; waited += 250) {
    const result = await probe(tabId);
    if (result && result.playing) return;
    await sleep(250);
  }
}

async function flashTab(tabId) {
  const tab = await chrome.tabs.get(tabId).catch(() => null);
  if (!tab) return;
  const home = await chrome.windows.get(tab.windowId, { populate: true }).catch(() => null);
  if (!home) return;
  if (home.tabs.length < 2) {
    await chrome.windows.update(home.id, { state: "normal", focused: true }).catch(() => {});
    await chrome.tabs.update(tabId, { active: true }).catch(() => {});
    chrome.scripting.executeScript({ target: { tabId }, world: "MAIN", func: keepPlaying }).catch(() => {});
    await waitPlaying(tabId, 3000);
    if (home.state === "minimized")
      await chrome.windows.update(home.id, { state: "minimized" }).catch(() => {});
    return;
  }
  const placed = home.state === "normal" || home.state === "maximized";
  const popup = await chrome.windows
    .create({
      tabId,
      type: "popup",
      focused: true,
      width: 240,
      height: 140,
      ...(placed ? { left: home.left + home.width - 260, top: home.top + home.height - 160 } : {}),
    })
    .catch(() => null);
  ack("wake", popup ? `popup ${popup.id}` : "popup failed");
  if (!popup) return;
  chrome.scripting.executeScript({ target: { tabId }, world: "MAIN", func: keepPlaying }).catch(() => {});
  await waitPlaying(tabId, 3000);
  await chrome.tabs.move(tabId, { windowId: home.id, index: tab.index }).catch(() => {});
  if (tab.active) await chrome.tabs.update(tabId, { active: true }).catch(() => {});
}

function navigateInApp(url) {
  const videoId = new URL(url).searchParams.get("v");
  const app = document.querySelector("ytmusic-app");
  if (!videoId || !app) return false;
  app.dispatchEvent(
    new CustomEvent("yt-navigate", {
      bubbles: true,
      composed: true,
      detail: { endpoint: { watchEndpoint: { videoId } } },
    }),
  );
  return true;
}

async function softNavigate(tabId, url) {
  try {
    const [injection] = await chrome.scripting.executeScript({
      target: { tabId },
      world: "MAIN",
      func: navigateInApp,
      args: [url],
    });
    if (!injection || !injection.result) return false;
  } catch {
    return false;
  }
  const videoId = new URL(url).searchParams.get("v");
  for (let wait = 0; wait < 10; wait += 1) {
    await new Promise((resolve) => setTimeout(resolve, 300));
    const tab = await chrome.tabs.get(tabId).catch(() => null);
    if (tab && tab.url && new URL(tab.url).searchParams.get("v") === videoId) return true;
  }
  return false;
}

function ack(action, detail) {
  if (socket && socket.readyState === 1) socket.send(JSON.stringify({ type: "ack", action, detail }));
}

async function searchTab() {
  const stored = await chrome.storage.session.get("noxglowSearchTab");
  const id = Number(stored.noxglowSearchTab);
  if (!id) return null;
  return chrome.tabs.get(id).catch(() => null);
}

async function openInNewTab(url) {
  await sendToPlayerTab({ type: "command", action: "pause" });
  const reused = await searchTab();
  if (reused && reused.id) {
    if (hostOf(reused.url || "") === hostOf(url) && (await softNavigate(reused.id, url))) {
      setTimeout(() => startPlayback(reused.id), 800);
      return "search-tab-soft";
    }
    await chrome.tabs.update(reused.id, { url, active: false });
    startWhenLoaded(reused.id);
    return "search-tab";
  }
  const tab = await chrome.tabs.create({ url, active: false });
  if (tab && tab.id) {
    await chrome.storage.session.set({ noxglowSearchTab: tab.id });
    startWhenLoaded(tab.id);
  }
  return "new-tab";
}

async function openInPlayerTab(url, newTab) {
  try {
    ack("open", newTab ? await openInNewTab(url) : await openUrl(url));
  } catch (error) {
    ack("open", `failed: ${String((error && error.message) || error)}`);
    const host = hostOf(url);
    const existing = await findPlayerTab(
      (tabHost) => tabHost === host || (isYouTube(host) && isYouTube(tabHost)),
    );
    const fallback =
      existing && existing.id
        ? await chrome.tabs.update(existing.id, { url, active: false }).catch(() => null)
        : await chrome.tabs.create({ url }).catch(() => null);
    if (fallback && fallback.id) startWhenLoaded(fallback.id);
  }
}

async function openUrl(url) {
  const host = hostOf(url);
  const target = await findPlayerTab(
    (tabHost) => tabHost === host || (isYouTube(host) && isYouTube(tabHost)),
  );
  if (target && target.id && hostOf(target.url || "") === host && (await softNavigate(target.id, url))) {
    setTimeout(() => startPlayback(target.id), 800);
    return "soft";
  }
  const tab =
    target && target.id
      ? await chrome.tabs.update(target.id, { url, active: false })
      : await chrome.tabs.create({ url });
  if (tab && tab.id) startWhenLoaded(tab.id);
  return target && target.id ? "updated" : "created";
}

function startWhenLoaded(tabId) {
  const onUpdated = (updatedId, info) => {
    if (updatedId !== tabId || info.status !== "complete") return;
    chrome.tabs.onUpdated.removeListener(onUpdated);
    setTimeout(() => startPlayback(tabId), 800);
  };
  chrome.tabs.onUpdated.addListener(onUpdated);
  setTimeout(() => chrome.tabs.onUpdated.removeListener(onUpdated), 30000);
}

let connecting = false;
let reconnectTimer = null;
const RETRY_CAP_MS = 30000;

function setBadge(text, color) {
  try {
    chrome.action.setBadgeText({ text });
    if (color) chrome.action.setBadgeBackgroundColor({ color });
  } catch {}
}

function scheduleReconnect(delay) {
  if (reconnectTimer) return;
  reconnectTimer = setTimeout(() => {
    reconnectTimer = null;
    connect();
  }, delay);
}

function retryDelay() {
  return Math.min(RETRY_CAP_MS, 1000 * 2 ** Math.min(attempts, 5));
}

function dropSocket() {
  const current = socket;
  socket = null;
  if (current) {
    try {
      current.close();
    } catch {}
  }
}

async function connect() {
  if (connecting || (socket && (socket.readyState === 0 || socket.readyState === 1))) return;
  connecting = true;
  let token = "";
  try {
    token = await readToken();
  } catch {
    token = "";
  } finally {
    connecting = false;
  }
  if (!token) {
    setBadge("SET", "#5b3fa8");
    scheduleReconnect(RETRY_CAP_MS);
    return;
  }
  let opened;
  try {
    opened = new WebSocket(BRIDGE_URL);
  } catch {
    attempts += 1;
    scheduleReconnect(retryDelay());
    return;
  }
  socket = opened;
  opened.addEventListener("open", () => {
    attempts = 0;
    lastSeen = Date.now();
    opened.send(JSON.stringify({ type: "hello", token }));
    setBadge("");
  });
  opened.addEventListener("message", (event) => {
    lastSeen = Date.now();
    let payload;
    try {
      payload = JSON.parse(event.data);
    } catch {
      return;
    }
    if (!payload || payload.type !== "command") return;
    if (payload.action === "effects") {
      lastEffects = payload;
      broadcastToPlayers(payload);
      return;
    }
    if (payload.action === "capture-audio" && payload.id) {
      captureAudio(payload.id);
      return;
    }
    if (payload.action === "web-playlists") {
      sendWebPlaylists();
      return;
    }
    if (payload.action === "open" && payload.url) {
      openInPlayerTab(payload.url, payload.newTab === true);
      return;
    }
    sendToPlayerTab(payload);
  });
  opened.addEventListener("close", () => {
    if (socket === opened) socket = null;
    setBadge("off", "#5b3fa8");
    attempts += 1;
    scheduleReconnect(retryDelay());
  });
  opened.addEventListener("error", () => {
    try {
      opened.close();
    } catch {}
  });
}

const AUDIO_SLICE = 240000;

function reply(message) {
  if (socket && socket.readyState === 1) socket.send(JSON.stringify({ type: "audio", ...message }));
}

async function runInPage(tabId, request) {
  const [result] = await chrome.scripting.executeScript({
    target: { tabId },
    world: "MAIN",
    func: grabTrackAudio,
    args: [request],
  });
  return (result && result.result) || { error: "no answer from the page" };
}

async function captureAudio(id) {
  const tab = await findPlayerTab(
    (tabHost) => tabHost === "music.youtube.com" || tabHost === "soundcloud.com",
  );
  if (!tab || !tab.id) {
    reply({ id, error: "open the song in YouTube Music or SoundCloud" });
    return;
  }
  try {
    const prepared = await runInPage(tab.id, { step: "prepare" });
    if (prepared.error && hostOf(tab.url || "") === "music.youtube.com") {
      chrome.tabs.sendMessage(tab.id, { type: "command", action: "record-audio", id }).catch(() => {
        reply({ id, error: "reload the YouTube Music tab" });
      });
      return;
    }
    if (prepared.error) {
      reply({ id, error: prepared.error });
      return;
    }
    const total = Math.ceil(prepared.samples / AUDIO_SLICE);
    for (let index = 0; index < total; index += 1) {
      const part = await runInPage(tab.id, { step: "slice", from: index * AUDIO_SLICE, count: AUDIO_SLICE });
      if (part.error) {
        reply({ id, error: part.error });
        return;
      }
      reply({ id, index, total, data: part.data });
    }
  } catch (error) {
    reply({ id, error: String((error && error.message) || error).slice(0, 200) });
  } finally {
    runInPage(tab.id, { step: "clear" }).catch(() => {});
  }
}

let lastEffects = null;
const seededTabs = new Set();

chrome.tabs.onUpdated.addListener((tabId, change) => {
  if (change.status === "loading") seededTabs.delete(tabId);
});
chrome.tabs.onRemoved.addListener((tabId) => seededTabs.delete(tabId));

async function broadcastToPlayers(payload) {
  const tabs = await chrome.tabs.query({});
  for (const tab of tabs) {
    if (!tab.id || !PLAYER_HOSTS.includes(hostOf(tab.url || ""))) continue;
    chrome.tabs.sendMessage(tab.id, payload).catch(() => {});
  }
}

chrome.runtime.onMessage.addListener((message, sender) => {
  if (message && message.kind === "audio") {
    reply(message.payload);
    return;
  }
  if (message && message.kind === "reconnect") {
    attempts = 0;
    if (reconnectTimer) {
      clearTimeout(reconnectTimer);
      reconnectTimer = null;
    }
    dropSocket();
    connect();
    return;
  }
  if (!message || message.kind !== "state") return;
  const tabId = sender && sender.tab && sender.tab.id;
  if (lastEffects && tabId && !seededTabs.has(tabId)) {
    seededTabs.add(tabId);
    chrome.tabs.sendMessage(tabId, lastEffects).catch(() => {});
  }
  if (!socket || socket.readyState !== 1) {
    connect();
    return;
  }
  if (!ownsSession(tabId, message.payload)) return;
  if (tabId) lastSessions.set(tabId, message.payload);
  try {
    socket.send(JSON.stringify({ type: "state", ...message.payload }));
  } catch {}
});

const tabStates = new Map();
let ownerTab = null;
const OWNER_STALE_MS = 6000;

function ownsSession(tabId, payload) {
  if (!tabId) return true;
  const now = Date.now();
  const playing = Boolean(payload && payload.playing);
  const before = tabStates.get(tabId);
  const started = playing && before !== undefined && !before.playing;
  tabStates.set(tabId, { playing, at: now });
  if (started) ownerTab = tabId;
  if (ownerTab === tabId || ownerTab === null) {
    ownerTab = tabId;
    return true;
  }
  const owner = tabStates.get(ownerTab);
  const ownerIdle = !owner || !owner.playing || now - owner.at > OWNER_STALE_MS;
  if (playing && ownerIdle) {
    ownerTab = tabId;
    return true;
  }
  return false;
}

const lastSessions = new Map();

chrome.tabs.onRemoved.addListener((tabId) => {
  const last = lastSessions.get(tabId);
  if (NoxglowCore.shouldPauseOnClose(ownerTab, tabId) && last && socket && socket.readyState === 1) {
    try {
      socket.send(JSON.stringify({ type: "state", ...last, playing: false }));
    } catch {}
  }
  lastSessions.delete(tabId);
  tabStates.delete(tabId);
  if (ownerTab === tabId) ownerTab = NoxglowCore.nextOwnerTab(tabStates, tabId);
});

async function reinjectPlayers() {
  const tabs = await chrome.tabs.query({});
  for (const tab of tabs) {
    if (!tab.id || !PLAYER_HOSTS.includes(hostOf(tab.url || ""))) continue;
    chrome.scripting.executeScript({ target: { tabId: tab.id }, files: ["content.js"] }).catch(() => {});
  }
}

chrome.runtime.onInstalled.addListener(() => {
  connect();
  reinjectPlayers();
});
chrome.runtime.onStartup.addListener(() => connect());
chrome.alarms.create("noxglow-wake", { periodInMinutes: 0.5 });
chrome.alarms.onAlarm.addListener((alarm) => {
  if (alarm.name === "noxglow-wake") connect();
});
connect();
setInterval(() => {
  if (socket && socket.readyState === 1) {
    if (NoxglowCore.isStale(lastSeen, Date.now(), NoxglowCore.HEARTBEAT_TIMEOUT_MS)) {
      dropSocket();
      connect();
      return;
    }
    try {
      socket.send(JSON.stringify({ type: "ping" }));
    } catch {}
    return;
  }
  if (!socket) connect();
}, NoxglowCore.HEARTBEAT_MS);

async function sendWebPlaylists() {
  const send = (message) => {
    if (socket && socket.readyState === 1) socket.send(JSON.stringify({ type: "web-playlists", ...message }));
  };
  const tab = await findPlayerTab((tabHost) => tabHost === "music.youtube.com");
  if (!tab || !tab.id) {
    send({ error: "open music.youtube.com and sign in" });
    return;
  }
  try {
    const [result] = await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      world: "MAIN",
      func: readWebPlaylists,
      args: [8],
    });
    send((result && result.result) || { error: "no answer from the page" });
  } catch (error) {
    send({ error: String(error) });
  }
}

async function readWebPlaylists(limit) {
  const config = window.ytcfg;
  if (!config || !config.get) return { error: "reload the YouTube Music tab" };
  const key = config.get("INNERTUBE_API_KEY");
  const context = config.get("INNERTUBE_CONTEXT");
  const sapisid = document.cookie
    .split("; ")
    .find((part) => part.startsWith("SAPISID=") || part.startsWith("__Secure-3PAPISID="));
  if (!sapisid) return { error: "sign in to YouTube Music" };
  const origin = "https://music.youtube.com";
  const stamp = Math.floor(Date.now() / 1000);
  const digest = await crypto.subtle.digest(
    "SHA-1",
    new TextEncoder().encode(`${stamp} ${sapisid.split("=")[1]} ${origin}`),
  );
  const hash = [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
  const browse = async (body) => {
    const response = await fetch(`${origin}/youtubei/v1/browse?key=${key}&prettyPrint=false`, {
      method: "POST",
      credentials: "include",
      headers: {
        "content-type": "application/json",
        authorization: `SAPISIDHASH ${stamp}_${hash}`,
        "x-origin": origin,
        "x-goog-authuser": String(config.get("SESSION_INDEX") || 0),
      },
      body: JSON.stringify({ context, ...body }),
    });
    return response.ok ? response.json() : null;
  };
  const walk = (node, name, found = []) => {
    if (!node || typeof node !== "object") return found;
    if (node[name]) found.push(node[name]);
    for (const value of Object.values(node)) walk(value, name, found);
    return found;
  };
  const text = (runs) => (runs && runs.runs ? runs.runs.map((run) => run.text).join("") : "");
  const best = (node) => {
    const thumbs = walk(node, "thumbnails")[0] || [];
    return thumbs.length ? thumbs[thumbs.length - 1].url : null;
  };
  const seconds = (value) =>
    (value || "").split(":").reduce((total, part) => total * 60 + Number(part || 0), 0) * 1000;
  const library = await browse({ browseId: "FEmusic_liked_playlists" });
  if (!library) return { error: "could not read your library" };
  const lists = walk(library, "musicTwoRowItemRenderer")
    .map((item) => ({
      id: (item.navigationEndpoint?.browseEndpoint?.browseId || "").replace(/^VL/, ""),
      title: text(item.title),
      artworkUrl: best(item.thumbnailRenderer),
    }))
    .filter((list) => list.id && list.title)
    .slice(0, limit);
  for (const list of lists) {
    const page = await browse({ browseId: `VL${list.id}` });
    list.tracks = walk(page, "musicResponsiveListItemRenderer")
      .map((row) => {
        const columns = (row.flexColumns || []).map(
          (column) => column.musicResponsiveListItemFlexColumnRenderer?.text,
        );
        const videoId = row.playlistItemData?.videoId || walk(row, "watchEndpoint")[0]?.videoId;
        const fixed = (row.fixedColumns || []).map((column) =>
          text(column.musicResponsiveListItemFixedColumnRenderer?.text),
        );
        return {
          videoId,
          title: text(columns[0]),
          artist: columns[1]?.runs?.[0]?.text || "",
          album: text(columns[2]),
          artworkUrl: best(row.thumbnail),
          durationMs: seconds(fixed[0]),
        };
      })
      .filter((track) => track.videoId && track.title);
  }
  return { lists };
}
