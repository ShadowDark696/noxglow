import test from "node:test";
import assert from "node:assert/strict";
import "../lib/webplaylists.js";

const web = globalThis.NoxglowWebPlaylists;

const YT_LIBRARY = `
<div id="contents">
  <ytmusic-two-row-item-renderer>
    <a href="playlist?list=PLnight001" title="Night Drive">
      <yt-formatted-string>Night &amp; Day</yt-formatted-string>
    </a>
  </ytmusic-two-row-item-renderer>
  <ytmusic-two-row-item-renderer>
    <a href="playlist?list=PLwork002"><span>Deep Work</span></a>
  </ytmusic-two-row-item-renderer>
  <ytmusic-two-row-item-renderer>
    <a href="playlist?list=RDAMVMxyz">Radio mix</a>
  </ytmusic-two-row-item-renderer>
  <a href="playlist?list=PLnight001">Duplicated card</a>
  <a href="watch?v=aaaaaaaaaaa&list=PLnight001">First song</a>
  <a href="watch?v=bbbbbbbbbbb&list=PLnight001">Second song</a>
</div>`;

const YT_PLAYLIST_PAGE = `
<ytmusic-playlist-shelf-renderer>
  <a href="playlist?list=PLnight001">Night Mix</a>
  <a href="watch?v=ccccccccccc&list=PLnight001">
    <yt-formatted-string>Midnight City</yt-formatted-string>
  </a>
</ytmusic-playlist-shelf-renderer>`;

const SC_PAGE = `
<div class="playlists">
  <a href="/djsomeone/sets/night-sets">Night Sets</a>
  <a href="/djsomeone/sets/day-sets">Day Sets</a>
</div>`;

const SC_SET = `
<header><a href="/djsomeone/sets/night-sets">Night Sets</a></header>
<ul>
  <li><a href="/djsomeone/one-track">One Track</a></li>
  <li><a href="/djsomeone/another-track">Another Track</a></li>
  <li><a href="/you/library">Library</a></li>
</ul>`;

test("reads visible youtube music playlists", () => {
  const lists = web.parseYouTubeMusic(YT_LIBRARY);
  assert.deepEqual(
    lists.map((list) => list.id),
    ["PLnight001", "PLwork002"],
  );
  assert.equal(lists[0].title, "Night & Day");
  assert.equal(lists[0].source, "ytmusic");
});

test("radio and liked music ids are ignored", () => {
  const lists = web.parseYouTubeMusic(YT_LIBRARY);
  assert.ok(!lists.some((list) => list.id.startsWith("RD")));
  assert.ok(!lists.some((list) => list.id === "LM"));
});

test("songs of a playlist page are attached to their list", () => {
  const lists = web.parseYouTubeMusic(YT_PLAYLIST_PAGE);
  assert.equal(lists.length, 1);
  assert.equal(lists[0].tracks.length, 1);
  assert.equal(lists[0].tracks[0].videoId, "ccccccccccc");
  assert.equal(lists[0].tracks[0].title, "Midnight City");
});

test("reads visible soundcloud sets", () => {
  const lists = web.parseSoundCloud(SC_PAGE);
  assert.deepEqual(
    lists.map((list) => list.id),
    ["djsomeone/sets/night-sets", "djsomeone/sets/day-sets"],
  );
  assert.equal(lists[0].source, "soundcloud");
});

test("a single set page keeps its tracks and skips site links", () => {
  const lists = web.parseSoundCloud(SC_SET);
  assert.equal(lists.length, 1);
  assert.deepEqual(
    lists[0].tracks.map((track) => track.videoId),
    ["djsomeone/one-track", "djsomeone/another-track"],
  );
});

test("a page without lists gives an empty array", () => {
  assert.deepEqual(web.parseYouTubeMusic("<div>nothing here</div>"), []);
  assert.deepEqual(web.parseSoundCloud("<p>quiet</p>"), []);
});

test("entities and tags are cleaned", () => {
  assert.equal(web.plain("<b>Caf&#233;</b> &amp; <i>cream</i>"), "Café & cream");
  assert.equal(web.plain("Don&#x27;t stop"), "Don't stop");
});

test("fromDocument picks the parser by host", () => {
  const url = (hostname) => ({ location: { hostname } });
  const doc = (hostname, html) => ({ location: { hostname }, documentElement: { outerHTML: html } });
  assert.equal(web.fromDocument(doc("music.youtube.com", YT_LIBRARY)).length, 2);
  assert.equal(web.fromDocument(doc("soundcloud.com", SC_PAGE)).length, 2);
  assert.equal(web.fromDocument(doc("open.spotify.com", YT_LIBRARY)).length, 0);
  assert.equal(web.fromDocument(url("music.youtube.com")).length, 0);
});
