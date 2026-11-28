(function (root, factory) {
  if (typeof module === "object" && module.exports) {
    module.exports = factory();
  } else {
    root.NoxglowWebPlaylists = factory();
  }
})(typeof globalThis !== "undefined" ? globalThis : this, function () {
  const LIMIT = 50;
  const ENTITIES = {
    amp: "&",
    lt: "<",
    gt: ">",
    quot: '"',
    apos: "'",
    nbsp: " ",
    "#39": "'",
  };

  function decode(text) {
    return text.replace(/&(#\d+|#x[0-9a-f]+|[a-z]+);/gi, (match, name) => {
      if (name[0] === "#") {
        const code = name[1].toLowerCase() === "x" ? parseInt(name.slice(2), 16) : Number(name.slice(1));
        return Number.isFinite(code) && code > 0 ? String.fromCodePoint(code) : match;
      }
      const value = ENTITIES[name.toLowerCase()];
      return value === undefined ? match : value;
    });
  }

  function plain(html) {
    return decode(String(html || "").replace(/<[^>]*>/g, " "))
      .replace(/\s+/g, " ")
      .trim();
  }

  function anchors(html) {
    const found = [];
    const pattern = /<a\b([^>]*)>([\s\S]*?)<\/a>/gi;
    let match = pattern.exec(html);
    while (match) {
      const attributes = match[1] || "";
      const href = (attributes.match(/\bhref\s*=\s*"([^"]*)"/i) || [])[1] || "";
      const title = (attributes.match(/\btitle\s*=\s*"([^"]*)"/i) || [])[1] || "";
      const label = plain(match[2]) || decode(title).trim();
      if (href) found.push({ href: decode(href), label });
      match = pattern.exec(html);
    }
    return found;
  }

  function query(href, name) {
    const index = href.indexOf("?");
    if (index < 0) return "";
    return (
      href
        .slice(index + 1)
        .split("&")
        .map((part) => part.split("="))
        .find((pair) => pair[0] === name)?.[1] || ""
    );
  }

  function collect(entries, source, tracks) {
    const seen = new Set();
    const lists = [];
    for (const entry of entries) {
      if (!entry.id || !entry.title || seen.has(entry.id)) continue;
      seen.add(entry.id);
      lists.push({
        id: entry.id,
        title: entry.title,
        source,
        artworkUrl: null,
        tracks: tracks.filter((track) => track.playlist === entry.id).map(({ playlist, ...track }) => track),
      });
      if (lists.length >= LIMIT) break;
    }
    return lists;
  }

  function parseYouTubeMusic(html) {
    const links = anchors(html);
    const lists = [];
    for (const link of links) {
      const isPlaylist = /^(?:https?:\/\/music\.youtube\.com)?\/?playlist\b/i.test(link.href);
      if (!isPlaylist) continue;
      const id = query(link.href, "list");
      if (!id || id.startsWith("RD") || id === "LM") continue;
      lists.push({ id, title: link.label });
    }
    const tracks = [];
    for (const link of links) {
      if (!/^(?:https?:\/\/music\.youtube\.com)?\/?watch\b/i.test(link.href)) continue;
      const videoId = query(link.href, "v");
      const list = query(link.href, "list");
      if (!videoId || !list || !link.label) continue;
      tracks.push({
        playlist: list,
        videoId,
        title: link.label,
        artist: "",
        album: "",
        artworkUrl: null,
        durationMs: 0,
      });
    }
    return collect(lists, "ytmusic", tracks);
  }

  const RESERVED = new Set([
    "you",
    "library",
    "stream",
    "upload",
    "search",
    "discover",
    "charts",
    "likes",
    "following",
    "settings",
    "pages",
    "sets",
    "terms-of-use",
    "imprint",
  ]);

  function parseSoundCloud(html) {
    const links = anchors(html);
    const lists = [];
    for (const link of links) {
      const match = link.href.match(
        /(?:https?:\/\/(?:www\.|m\.)?soundcloud\.com)?\/([^/?#]+)\/sets\/([^/?#]+)/i,
      );
      if (!match) continue;
      lists.push({ id: `${match[1]}/sets/${match[2]}`, title: link.label });
    }
    const tracks = [];
    for (const link of links) {
      const match = link.href.match(
        /(?:https?:\/\/(?:www\.|m\.)?soundcloud\.com)?\/([^/?#]+)\/([^/?#]+)\/?$/i,
      );
      if (!match || RESERVED.has(match[1].toLowerCase()) || RESERVED.has(match[2].toLowerCase())) continue;
      const id = `${match[1]}/${match[2]}`;
      if (!link.label) continue;
      tracks.push({
        playlist: id,
        videoId: id,
        title: link.label,
        artist: match[1],
        album: "",
        artworkUrl: null,
        durationMs: 0,
      });
    }
    if (lists.length === 1) {
      for (const track of tracks) track.playlist = lists[0].id;
    }
    return collect(lists, "soundcloud", tracks);
  }

  function fromDocument(doc) {
    const host = (doc.location && doc.location.hostname) || "";
    const html = doc.documentElement ? doc.documentElement.outerHTML : "";
    if (host.includes("soundcloud")) return parseSoundCloud(html);
    if (host.includes("youtube")) return parseYouTubeMusic(html);
    return [];
  }

  return {
    LIMIT,
    decode,
    plain,
    anchors,
    query,
    parseYouTubeMusic,
    parseSoundCloud,
    fromDocument,
  };
});
