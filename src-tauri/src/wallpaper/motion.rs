use reqwest::Url;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

const BROWSER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/138.0.0.0 Safari/537.36";
const STOREFRONT: &str = "us";
const TARGET: (u64, u64) = (1920, 1080);
const FIT_SLACK: f64 = 1.15;
const PIECE_TIMEOUT: Duration = Duration::from_secs(120);
const CACHE_LIMIT: u64 = 500 * 1024 * 1024;

#[derive(Clone)]
struct Variant {
    url: Url,
    width: u64,
    height: u64,
    bandwidth: u64,
    is_hevc: bool,
}

struct Piece {
    url: Url,
    range: Option<(u64, u64)>,
}

async fn sections(client: &reqwest::Client, path: &str) -> Option<Vec<Value>> {
    let page = client
        .get(format!("https://music.apple.com/{STOREFRONT}/{path}"))
        .header("User-Agent", BROWSER_AGENT)
        .header("Accept-Language", "en-US,en;q=0.9")
        .send()
        .await
        .ok()?
        .text()
        .await
        .ok()?;
    let marker = page.find("id=\"serialized-server-data\"")?;
    let start = page[marker..].find('>')? + marker + 1;
    let end = page[start..].find("</script>")? + start;
    let data: Value = serde_json::from_str(&page[start..end]).ok()?;
    data.pointer("/data/0/data/sections")?.as_array().cloned()
}

fn motion_video(artwork: &Value, keys: &[&str]) -> Option<String> {
    let dictionary = artwork.get("dictionary")?;
    keys.iter().find_map(|key| {
        dictionary
            .get(key)?
            .get("video")?
            .as_str()
            .map(str::to_string)
    })
}

pub async fn album(client: &reqwest::Client, album_id: &str) -> Option<String> {
    let sections = sections(client, &format!("album/{album_id}")).await?;
    let header = sections.iter().find(|section| {
        section
            .get("id")
            .and_then(Value::as_str)
            .is_some_and(|id| id.starts_with("album-detail-header-section"))
    })?;
    motion_video(
        header.pointer("/items/0/videoArtwork")?,
        &["motionDetailSquare"],
    )
}

pub async fn artist(client: &reqwest::Client, artist_id: &str) -> Option<String> {
    let sections = sections(client, &format!("artist/{artist_id}")).await?;
    let header = sections.iter().find(|section| {
        section.get("itemKind").and_then(Value::as_str) == Some("artistDetailHeader")
    })?;
    motion_video(
        header.pointer("/items/0/wideVideoArtwork")?,
        &["motionArtistFullscreen16x9", "motionArtistWide16x9"],
    )
}

fn attributes(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut key = String::new();
    let mut value = String::new();
    let mut is_value = false;
    let mut is_quoted = false;
    for character in text.chars() {
        match character {
            '"' => is_quoted = !is_quoted,
            '=' if !is_value && !is_quoted => is_value = true,
            ',' if !is_quoted => {
                map.insert(std::mem::take(&mut key), std::mem::take(&mut value));
                is_value = false;
            }
            _ if is_value => value.push(character),
            _ => key.push(character),
        }
    }
    if !key.is_empty() {
        map.insert(key, value);
    }
    map
}

fn variants(master: &str, base: &Url) -> Vec<Variant> {
    let lines: Vec<&str> = master.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let rest = line.strip_prefix("#EXT-X-STREAM-INF:")?;
            let uri = lines.get(index + 1)?.trim();
            if uri.is_empty() || uri.starts_with('#') {
                return None;
            }
            let attributes = attributes(rest);
            if attributes.get("VIDEO-RANGE").map_or("SDR", String::as_str) != "SDR" {
                return None;
            }
            let (width, height) = attributes.get("RESOLUTION")?.split_once('x')?;
            Some(Variant {
                url: base.join(uri).ok()?,
                width: width.parse().ok()?,
                height: height.parse().ok()?,
                bandwidth: attributes
                    .get("AVERAGE-BANDWIDTH")
                    .or_else(|| attributes.get("BANDWIDTH"))
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(u64::MAX),
                is_hevc: attributes
                    .get("CODECS")
                    .is_some_and(|codecs| codecs.starts_with("hvc1")),
            })
        })
        .collect()
}

fn choose(variants: Vec<Variant>) -> Option<Variant> {
    let has_avc = variants.iter().any(|variant| !variant.is_hevc);
    let usable: Vec<Variant> = variants
        .into_iter()
        .filter(|variant| !has_avc || !variant.is_hevc)
        .collect();
    let fits = |variant: &Variant| {
        let width = TARGET.0 as f64 / variant.width.max(1) as f64;
        let height = TARGET.1 as f64 / variant.height.max(1) as f64;
        width.max(height) <= FIT_SLACK
    };
    if let Some(best) = usable
        .iter()
        .filter(|variant| fits(variant))
        .min_by_key(|variant| (variant.bandwidth, variant.width * variant.height))
    {
        return Some(best.clone());
    }
    usable.into_iter().max_by_key(|variant| {
        (
            variant.width * variant.height,
            std::cmp::Reverse(variant.bandwidth),
        )
    })
}

fn byte_range(text: &str) -> (u64, Option<u64>) {
    let (length, offset) = text
        .split_once('@')
        .map_or((text, None), |(length, offset)| (length, Some(offset)));
    (
        length.trim().parse().unwrap_or(0),
        offset.and_then(|offset| offset.trim().parse().ok()),
    )
}

fn add(
    pieces: &mut Vec<Piece>,
    ends: &mut HashMap<String, u64>,
    url: Url,
    range: Option<(u64, Option<u64>)>,
) {
    let span = range.map(|(length, offset)| {
        let start = offset
            .or_else(|| ends.get(url.as_str()).copied())
            .unwrap_or(0);
        (start, start + length)
    });
    match span {
        Some((_, end)) => ends.insert(url.to_string(), end),
        None => ends.remove(url.as_str()),
    };
    if let (Some(last), Some((start, end))) = (pieces.last_mut(), span) {
        if last.url == url {
            if let Some((_, last_end)) = last.range.as_mut() {
                if *last_end == start {
                    *last_end = end;
                    return;
                }
            }
        }
    }
    pieces.push(Piece { url, range: span });
}

fn pieces(playlist: &str, base: &Url) -> Option<Vec<Piece>> {
    let mut pieces = Vec::new();
    let mut ends = HashMap::new();
    let mut pending = None;
    let mut has_map = false;
    for line in playlist.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("#EXT-X-KEY:") {
            if attributes(rest).get("METHOD").map(String::as_str) != Some("NONE") {
                return None;
            }
        } else if let Some(rest) = line.strip_prefix("#EXT-X-MAP:") {
            let attributes = attributes(rest);
            let url = base.join(attributes.get("URI")?).ok()?;
            has_map = true;
            add(
                &mut pieces,
                &mut ends,
                url,
                attributes.get("BYTERANGE").map(|range| byte_range(range)),
            );
        } else if let Some(rest) = line.strip_prefix("#EXT-X-BYTERANGE:") {
            pending = Some(byte_range(rest));
        } else if !line.is_empty() && !line.starts_with('#') {
            add(
                &mut pieces,
                &mut ends,
                base.join(line).ok()?,
                pending.take(),
            );
        }
    }
    (has_map && !pieces.is_empty()).then_some(pieces)
}

async fn text(client: &reqwest::Client, url: &Url) -> Option<String> {
    client
        .get(url.clone())
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()
}

async fn piece_bytes(client: &reqwest::Client, piece: &Piece) -> Option<Vec<u8>> {
    let mut request = client.get(piece.url.clone()).timeout(PIECE_TIMEOUT);
    if let Some((start, end)) = piece.range {
        request = request.header(
            reqwest::header::RANGE,
            format!("bytes={start}-{}", end.saturating_sub(1)),
        );
    }
    let response = request.send().await.ok()?.error_for_status().ok()?;
    response.bytes().await.ok().map(|bytes| bytes.to_vec())
}

fn prune(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    let mut files: Vec<(PathBuf, u64, std::time::SystemTime)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            Some((entry.path(), metadata.len(), metadata.modified().ok()?))
        })
        .collect();
    files.sort_by_key(|(_, _, modified)| *modified);
    let mut total: u64 = files.iter().map(|(_, size, _)| size).sum();
    for (path, size, _) in files {
        if total <= CACHE_LIMIT {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(size);
        }
    }
}

pub async fn download(client: &reqwest::Client, master: &str, folder: &Path) -> Option<PathBuf> {
    let name = format!("{}.mp4", crate::art::cache::cache_key(master));
    let target = folder.join(&name);
    if target.exists() {
        return Some(target);
    }
    let master_url = Url::parse(master).ok()?;
    let variant = choose(variants(&text(client, &master_url).await?, &master_url))?;
    let playlist = text(client, &variant.url).await?;
    let mut bytes = Vec::new();
    for piece in pieces(&playlist, &variant.url)? {
        bytes.extend(piece_bytes(client, &piece).await?);
    }
    std::fs::create_dir_all(folder).ok()?;
    let partial = folder.join(format!("{name}.part"));
    std::fs::write(&partial, &bytes).ok()?;
    std::fs::rename(&partial, &target).ok()?;
    tracing::info!(
        width = variant.width,
        height = variant.height,
        size = bytes.len(),
        "motion artwork saved"
    );
    prune(folder);
    Some(target)
}

pub fn cache_size() -> u64 {
    let Some(folder) = super::proxy::file_dir() else {
        return 0;
    };
    std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| entry.metadata().ok())
                .map(|metadata| metadata.len())
                .sum()
        })
        .unwrap_or(0)
}

pub fn cache_clear() {
    let Some(folder) = super::proxy::file_dir() else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let _ = std::fs::remove_file(entry.path());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Url {
        Url::parse("https://v/master.m3u8").expect("base")
    }

    fn variant(width: u64, height: u64, bandwidth: u64, is_hevc: bool) -> Variant {
        Variant {
            url: Url::parse("https://v/stream.m3u8").expect("url"),
            width,
            height,
            bandwidth,
            is_hevc,
        }
    }

    #[test]
    fn attributes_split_on_commas_but_not_inside_quotes() {
        let map = attributes("BANDWIDTH=1000,CODECS=\"hvc1.1,mp4\",RESOLUTION=1920x1080");
        assert_eq!(map.get("BANDWIDTH").map(String::as_str), Some("1000"));
        assert_eq!(map.get("CODECS").map(String::as_str), Some("hvc1.1,mp4"));
        assert_eq!(map.get("RESOLUTION").map(String::as_str), Some("1920x1080"));
    }

    #[test]
    fn hdr_and_broken_lines_never_become_variants() {
        let master = "#EXTM3U\n\
            #EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360,CODECS=\"avc1.4d401e\"\n\
            low.m3u8\n\
            #EXT-X-STREAM-INF:BANDWIDTH=5000000,RESOLUTION=1920x1080,VIDEO-RANGE=PQ,CODECS=\"hvc1.1.6\"\n\
            hdr.m3u8\n\
            #EXT-X-STREAM-INF:BANDWIDTH=900000\n\
            broken.m3u8\n\
            #EXT-X-STREAM-INF:BANDWIDTH=2400000,RESOLUTION=1280x720,CODECS=\"hvc1.1.6\"\n\
            mid.m3u8\n";
        let found = variants(master, &base());
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].url.as_str(), "https://v/low.m3u8");
        assert_eq!((found[0].width, found[0].height), (640, 360));
        assert!(!found[0].is_hevc);
        assert!(found[1].is_hevc);
        assert_eq!(found[1].bandwidth, 2_400_000);
    }

    #[test]
    fn the_chosen_variant_is_the_biggest_one_that_fits_the_screen() {
        let chosen = choose(vec![
            variant(640, 360, 800_000, false),
            variant(1280, 720, 2_400_000, false),
            variant(1920, 1080, 5_000_000, false),
        ])
        .expect("variant");
        assert_eq!((chosen.width, chosen.height), (1920, 1080));
    }

    #[test]
    fn when_nothing_fits_the_largest_picture_wins() {
        let chosen = choose(vec![
            variant(640, 360, 800_000, false),
            variant(1280, 720, 2_400_000, false),
        ])
        .expect("variant");
        assert_eq!((chosen.width, chosen.height), (1280, 720));
    }

    #[test]
    fn hardware_hevc_only_wins_when_there_is_nothing_else() {
        let chosen = choose(vec![
            variant(1920, 1080, 1_000_000, true),
            variant(1920, 1080, 5_000_000, false),
        ])
        .expect("variant");
        assert!(!chosen.is_hevc);
        let only = choose(vec![variant(1920, 1080, 1_000_000, true)]).expect("variant");
        assert!(only.is_hevc);
    }

    #[test]
    fn byte_ranges_take_an_optional_offset() {
        assert_eq!(byte_range("1024@512"), (1024, Some(512)));
        assert_eq!(byte_range(" 1024 "), (1024, None));
        assert_eq!(byte_range("basura"), (0, None));
    }

    #[test]
    fn contiguous_pieces_of_the_same_file_are_joined() {
        let playlist = "#EXTM3U\n\
            #EXT-X-MAP:URI=\"init.mp4\",BYTERANGE=\"100@0\"\n\
            #EXT-X-BYTERANGE:100@100\n\
            a.m4s\n\
            #EXT-X-BYTERANGE:100@200\n\
            a.m4s\n";
        let found = pieces(playlist, &base()).expect("pieces");
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].url.as_str(), "https://v/init.mp4");
        assert_eq!(found[0].range, Some((0, 100)));
        assert_eq!(found[1].range, Some((100, 300)));
    }

    #[test]
    fn encrypted_or_mapless_playlists_are_refused() {
        let encrypted =
            "#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"k\"\n#EXT-X-MAP:URI=\"init.mp4\"\na.m4s\n";
        assert!(pieces(encrypted, &base()).is_none());
        assert!(pieces("#EXTM3U\n#EXT-X-KEY:METHOD=NONE\na.m4s\n", &base()).is_none());
        assert!(pieces("", &base()).is_none());
    }
}
