const input = document.getElementById("token");
const status = document.getElementById("status");

chrome.storage.local.get("noxglowToken").then((stored) => {
  if (stored.noxglowToken) input.value = stored.noxglowToken;
});

document.getElementById("save").addEventListener("click", async () => {
  const token = input.value.trim();
  if (!token) {
    status.textContent = "Token required.";
    return;
  }
  await chrome.storage.local.set({ noxglowToken: token });
  status.textContent = "Saved. Open a music tab.";
  chrome.runtime.sendMessage({ kind: "reconnect" }).catch(() => {});
});
