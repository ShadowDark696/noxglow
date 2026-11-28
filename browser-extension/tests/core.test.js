import test from "node:test";
import assert from "node:assert/strict";
import "../lib/core.js";

const core = globalThis.NoxglowCore;

const HOSTS = ["music.youtube.com", "soundcloud.com"];

test("picks the audible tab over a silent one", () => {
  const tabs = [
    { id: 1, url: "https://music.youtube.com/watch?v=a", audible: false, lastAccessed: 90 },
    { id: 2, url: "https://soundcloud.com/artist/track", audible: true, lastAccessed: 10 },
  ];
  assert.equal(core.pickPlayerTab(tabs, HOSTS).id, 2);
});

test("prefers the active tab when nobody is audible", () => {
  const tabs = [
    { id: 1, url: "https://music.youtube.com/watch?v=a", active: false, lastAccessed: 99 },
    { id: 2, url: "https://music.youtube.com/watch?v=b", active: true, lastAccessed: 5 },
  ];
  assert.equal(core.pickPlayerTab(tabs, HOSTS).id, 2);
});

test("ignores unknown hosts and tabs without id", () => {
  const tabs = [
    { id: 0, url: "https://music.youtube.com/watch?v=a", audible: true },
    { id: 3, url: "https://example.com/watch", audible: true },
    { id: 4, url: "not a url", audible: true },
  ];
  assert.equal(core.pickPlayerTab(tabs, HOSTS), null);
});

test("returns null with no tabs", () => {
  assert.equal(core.pickPlayerTab([], HOSTS), null);
  assert.equal(core.pickPlayerTab(undefined, HOSTS), null);
});

test("heartbeat goes stale after the timeout", () => {
  const now = 100000;
  assert.equal(core.isStale(now - 10000, now, core.HEARTBEAT_TIMEOUT_MS), false);
  assert.equal(core.isStale(now - 46000, now, core.HEARTBEAT_TIMEOUT_MS), true);
  assert.equal(core.isStale(0, now, core.HEARTBEAT_TIMEOUT_MS), false);
});

test("closing the owner tab pauses playback", () => {
  assert.equal(core.shouldPauseOnClose(7, 7), true);
  assert.equal(core.shouldPauseOnClose(7, 8), false);
  assert.equal(core.shouldPauseOnClose(null, 8), false);
});

test("the most recent playing tab becomes the owner", () => {
  const states = new Map([
    [1, { playing: true, at: 10 }],
    [2, { playing: true, at: 30 }],
    [3, { playing: false, at: 40 }],
  ]);
  assert.equal(core.nextOwnerTab(states, 2), 1);
  assert.equal(core.nextOwnerTab(states, 9), 2);
  assert.equal(core.nextOwnerTab(new Map(), 1), null);
});

test("heartbeat constants stay at fifteen and forty five seconds", () => {
  assert.equal(core.HEARTBEAT_MS, 15000);
  assert.equal(core.HEARTBEAT_TIMEOUT_MS, 45000);
});
