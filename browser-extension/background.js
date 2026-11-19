const BRIDGE_URL = "ws://127.0.0.1:47831";

let socket = null;
let attempts = 0;

async function readToken() {
  const stored = await chrome.storage.local.get("noxglowToken");
  return String(stored.noxglowToken || "").trim();
}

async function connect() {
  if (socket && (socket.readyState === 0 || socket.readyState === 1)) return;
  const token = await readToken();
  if (!token) {
    setTimeout(connect, 5000);
    return;
  }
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
connect();
setInterval(() => {
  if (!socket || socket.readyState > 1) connect();
}, 15000);
