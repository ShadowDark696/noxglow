async function grabTrackAudio(request) {
  const RATE = 16000;
  const store = "__noxglowPcm";

  function slice(from, count) {
    const pcm = window[store];
    if (!pcm) return { error: "audio not prepared" };
    const end = Math.min(pcm.length, from + count);
    const bytes = new Uint8Array(pcm.buffer, from * 2, Math.max(0, end - from) * 2);
    let binary = "";
    for (let offset = 0; offset < bytes.length; offset += 32768) {
      binary += String.fromCharCode.apply(null, bytes.subarray(offset, offset + 32768));
    }
    return { data: btoa(binary) };
  }

  function seenUrls(pattern) {
    return performance
      .getEntriesByType("resource")
      .map((entry) => entry.name)
      .filter((name) => pattern.test(name));
  }

  async function youtubeBytes() {
    const media = document.querySelector("video");
    const seconds = media && Number.isFinite(media.duration) ? media.duration : 0;
    const candidates = seenUrls(/googlevideo\.com\/videoplayback.*mime=audio/).map((name) => new URL(name));
    const matching = candidates.filter((url) => {
      const duration = Number(url.searchParams.get("dur") || 0);
      return !seconds || Math.abs(duration - seconds) < 3;
    });
    const url = matching.pop();
    if (!url) {
      const all = performance.getEntriesByType("resource");
      const video = all.map((entry) => entry.name).filter((name) => name.includes("googlevideo.com"));
      const keys = video.length
        ? Array.from(new URL(video[video.length - 1]).searchParams.keys()).join(",")
        : "";
      return {
        error: `no audio stream found (resources ${all.length}, googlevideo ${video.length}, audio ${candidates.length}, keys ${keys})`,
      };
    }
    const total = Number(url.searchParams.get("clen") || 0);
    ["range", "rn", "rbuf", "ump", "srfvp"].forEach((key) => url.searchParams.delete(key));
    url.searchParams.set("range", `0-${total > 0 ? total - 1 : 199999999}`);
    const response = await fetch(url.toString(), { credentials: "include" });
    if (!response.ok) return { error: `audio stream status ${response.status}` };
    return { bytes: await response.arrayBuffer() };
  }

  async function soundcloudBytes() {
    const media = seenUrls(/api-v2\.soundcloud\.com\/media\/.*\/stream\/(hls|progressive)/).pop();
    if (!media) return { error: "no soundcloud stream found" };
    const located = await (await fetch(media)).json();
    if (!located || !located.url) return { error: "soundcloud stream has no url" };
    if (media.includes("/progressive")) return { bytes: await (await fetch(located.url)).arrayBuffer() };
    const playlist = await (await fetch(located.url)).text();
    if (/#EXT-X-KEY:METHOD=(?!NONE)/.test(playlist)) return { error: "soundcloud stream is encrypted" };
    const urls = [];
    const header = playlist.match(/#EXT-X-MAP:URI="([^"]+)"/);
    if (header) urls.push(new URL(header[1], located.url).href);
    playlist
      .split("\n")
      .map((line) => line.trim())
      .filter((line) => line && !line.startsWith("#"))
      .forEach((line) => urls.push(new URL(line, located.url).href));
    const parts = [];
    for (let index = 0; index < urls.length; index += 6) {
      const batch = await Promise.all(
        urls
          .slice(index, index + 6)
          .map(async (part) => new Uint8Array(await (await fetch(part)).arrayBuffer())),
      );
      parts.push(...batch);
    }
    const joined = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
    let cursor = 0;
    for (const part of parts) {
      joined.set(part, cursor);
      cursor += part.length;
    }
    return { bytes: joined.buffer };
  }

  async function prepare() {
    const fetched = location.host.includes("soundcloud") ? await soundcloudBytes() : await youtubeBytes();
    if (fetched.error) return fetched;
    const decoder = new OfflineAudioContext(1, RATE, RATE);
    const decoded = await decoder.decodeAudioData(fetched.bytes);
    const channels = Array.from({ length: decoded.numberOfChannels }, (_, index) =>
      decoded.getChannelData(index),
    );
    const pcm = new Int16Array(decoded.length);
    for (let index = 0; index < decoded.length; index += 1) {
      let sum = 0;
      for (const channel of channels) sum += channel[index];
      pcm[index] = Math.max(-1, Math.min(1, sum / channels.length)) * 32767;
    }
    window[store] = pcm;
    return { samples: pcm.length };
  }

  try {
    if (request.step === "slice") return slice(request.from, request.count);
    if (request.step === "clear") {
      window[store] = null;
      return { done: true };
    }
    return await prepare();
  } catch (error) {
    return { error: String((error && error.message) || error).slice(0, 200) };
  }
}
