const BRIDGE_URL = "ws://127.0.0.1:47831";

let socket = null;
let attempts = 0;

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
  const players = tabs.filter((tab) => matches(hostOf(tab.url || "")));
  players.sort(
    (left, right) =>
      Number(Boolean(right.audible)) - Number(Boolean(left.audible)) ||
      (right.lastAccessed || 0) - (left.lastAccessed || 0),
  );
  return players[0];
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
      if (player.getPlayerState() === 1) player.pauseVideo();
      else player.playVideo();
      return true;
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

const DRIVEN = { volume: "volume", "play-pause": null, pause: null, seek: "positionMs" };

async function sendToPlayerTab(payload) {
  const target = await findPlayerTab((tabHost) => PLAYER_HOSTS.includes(tabHost));
  if (!target || !target.id) return;
  if (payload.action in DRIVEN && hostOf(target.url || "") === "music.youtube.com") {
    const field = DRIVEN[payload.action];
    try {
      const [injection] = await chrome.scripting.executeScript({
        target: { tabId: target.id },
        world: "MAIN",
        func: drivePlayer,
        args: [payload.action, field ? Number(payload[field]) : 0],
      });
      if (injection && injection.result) return;
    } catch {}
  }
  chrome.tabs.sendMessage(target.id, payload).catch(() => {});
}

function keepPlaying() {
  let tries = 0;
  const tick = () => {
    const player = document.querySelector("#movie_player");
    const state = player && typeof player.getPlayerState === "function" ? player.getPlayerState() : -2;
    if (state === 1) return;
    if (state !== 3 && player && typeof player.playVideo === "function") player.playVideo();
    tries += 1;
    if (tries < 20) setTimeout(tick, 500);
  };
  tick();
  return true;
}

async function startPlayback(tabId) {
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

async function openInPlayerTab(url) {
  try {
    ack("open", await openUrl(url));
  } catch (error) {
    ack("open", `failed: ${String((error && error.message) || error)}`);
    const fallback = await chrome.tabs.create({ url }).catch(() => null);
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

async function connect() {
  if (socket && (socket.readyState === 0 || socket.readyState === 1)) return;
  const token = await readToken();
  socket = new WebSocket(BRIDGE_URL);
  socket.addEventListener("open", () => {
    attempts = 0;
    socket.send(JSON.stringify({ type: "hello", token }));
    chrome.action.setBadgeText({ text: "" });
  });
  socket.addEventListener("message", (event) => {
    let payload;
    try {
      payload = JSON.parse(event.data);
    } catch {
      return;
    }
    if (!payload || payload.type !== "command") return;
    if (payload.action === "open" && payload.url) {
      openInPlayerTab(payload.url);
      return;
    }
    sendToPlayerTab(payload);
  });
  socket.addEventListener("close", () => {
    chrome.action.setBadgeText({ text: "off" });
    chrome.action.setBadgeBackgroundColor({ color: "#5b3fa8" });
    attempts += 1;
    setTimeout(connect, Math.min(15000, 1000 * attempts));
  });
  socket.addEventListener("error", () => {
    try {
      socket.close();
    } catch {}
  });
}

chrome.runtime.onMessage.addListener((message) => {
  if (!message || message.kind !== "state") return;
  if (!socket || socket.readyState !== 1) {
    connect();
    return;
  }
  socket.send(JSON.stringify({ type: "state", ...message.payload }));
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
    socket.send(JSON.stringify({ type: "ping" }));
    return;
  }
  if (!socket || socket.readyState > 1) connect();
}, 20000);
