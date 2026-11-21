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

async function sendToPlayerTab(payload) {
  const target = await findPlayerTab((tabHost) => PLAYER_HOSTS.includes(tabHost));
  if (target && target.id) chrome.tabs.sendMessage(target.id, payload).catch(() => {});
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

async function openInPlayerTab(url) {
  const host = hostOf(url);
  const target = await findPlayerTab(
    (tabHost) => tabHost === host || (isYouTube(host) && isYouTube(tabHost)),
  );
  if (target && target.id && hostOf(target.url || "") === host && (await softNavigate(target.id, url))) {
    setTimeout(() => {
      chrome.tabs.sendMessage(target.id, { type: "command", action: "ensure-play" }).catch(() => {});
    }, 1200);
    return;
  }
  const tab =
    target && target.id
      ? await chrome.tabs.update(target.id, { url, active: false })
      : await chrome.tabs.create({ url });
  if (tab && tab.id) startWhenLoaded(tab.id);
}

function startWhenLoaded(tabId) {
  const onUpdated = (updatedId, info) => {
    if (updatedId !== tabId || info.status !== "complete") return;
    chrome.tabs.onUpdated.removeListener(onUpdated);
    chrome.tabs.sendMessage(tabId, { type: "command", action: "ensure-play" }).catch(() => {});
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

chrome.runtime.onInstalled.addListener(() => connect());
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
