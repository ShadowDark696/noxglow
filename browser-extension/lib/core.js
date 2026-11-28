(function (root, factory) {
  if (typeof module === "object" && module.exports) {
    module.exports = factory();
  } else {
    root.NoxglowCore = factory();
  }
})(typeof globalThis !== "undefined" ? globalThis : this, function () {
  const HEARTBEAT_MS = 15000;
  const HEARTBEAT_TIMEOUT_MS = 45000;

  function hostOf(url) {
    try {
      return new URL(url).hostname;
    } catch {
      return "";
    }
  }

  function isPlayerTab(tab, hosts) {
    return Boolean(tab && tab.id && hosts.includes(hostOf(tab.url || "")));
  }

  function pickBestTab(tabs, accept) {
    const players = (tabs || []).filter((tab) => Boolean(tab && tab.id) && accept(tab));
    players.sort(
      (left, right) =>
        Number(Boolean(right.audible)) - Number(Boolean(left.audible)) ||
        Number(Boolean(right.active)) - Number(Boolean(left.active)) ||
        (right.lastAccessed || 0) - (left.lastAccessed || 0),
    );
    return players[0] || null;
  }

  function pickPlayerTab(tabs, hosts) {
    return pickBestTab(tabs, (tab) => isPlayerTab(tab, hosts));
  }

  function isStale(lastSeen, now, timeout) {
    if (!lastSeen) return false;
    return now - lastSeen > timeout;
  }

  function shouldPauseOnClose(ownerTab, closedTabId) {
    return ownerTab !== null && ownerTab !== undefined && ownerTab === closedTabId;
  }

  function nextOwnerTab(tabStates, closedTabId) {
    let best = null;
    let bestAt = -1;
    tabStates.forEach((state, id) => {
      if (id === closedTabId || !state || !state.playing) return;
      if ((state.at || 0) > bestAt) {
        bestAt = state.at || 0;
        best = id;
      }
    });
    return best;
  }

  return {
    HEARTBEAT_MS,
    HEARTBEAT_TIMEOUT_MS,
    hostOf,
    isPlayerTab,
    pickBestTab,
    pickPlayerTab,
    isStale,
    shouldPauseOnClose,
    nextOwnerTab,
  };
});
