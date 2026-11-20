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

async function openInPlayerTab(url) {
  const host = hostOf(url);
  const isYouTube = (tabHost) => tabHost === "youtube.com" || tabHost.endsWith(".youtube.com");
  const tabs = await chrome.tabs.query({});
  const players = tabs.filter((tab) => {
    const tabHost = hostOf(tab.url || "");
    return tabHost === host || (isYouTube(host) && isYouTube(tabHost));
  });
  players.sort(
    (left, right) =>
      Number(Boolean(right.audible)) - Number(Boolean(left.audible)) ||
      (right.lastAccessed || 0) - (left.lastAccessed || 0),
  );
  const target = players[0];
  if (target && target.id) chrome.tabs.update(target.id, { url });
  else chrome.tabs.create({ url });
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
    chrome.tabs.query({ active: true, lastFocusedWindow: true }, (tabs) => {
      const tab = tabs[0];
      if (tab && tab.id) chrome.tabs.sendMessage(tab.id, payload).catch(() => {});
    });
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
