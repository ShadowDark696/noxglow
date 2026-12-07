pub mod betterlyrics;
pub mod genius;
pub mod glowverse;
pub mod kugou;
pub mod kuwo;
pub mod netease;
pub mod qq;
pub mod spicy;
pub mod timed;

use crate::contract::{LyricLine, Lyrics, Track};
use crate::state::AppState;

pub async fn fetch(state: &AppState, track: &Track) -> Option<Lyrics> {
    let client = &state.http;
    let order = state.settings().lyrics.providers;
    let wanted = |name: &str| order.iter().any(|item| item == name);
    if order.first().map(String::as_str) == Some("glowverse") {
        if let Some(own) = glowverse::fetch(client, track).await {
            return Some(own);
        }
    }
    let mut best: Option<Lyrics> = None;
    let (own, better, spicy, lrclib, netease, kugou, qq, kuwo, genius) = tokio::join!(
        async {
            if wanted("glowverse") && order.first().map(String::as_str) != Some("glowverse") {
                glowverse::fetch(client, track).await
            } else {
                None
            }
        },
        betterlyrics::fetch(client, track),
        spicy::fetch(client, track),
        crate::lyrics::lrclib::fetch(client, track),
        netease::fetch(client, track),
        kugou::fetch(client, track),
        qq::fetch(client, track),
        kuwo::fetch(client, track),
        genius::fetch(client, track),
    );
    let expects_asian = asian_share(&format!("{} {}", track.title, track.artist)) > 0.0;
    let found = [
        ("glowverse", own),
        ("betterlyrics", better),
        ("spicy", spicy),
        ("lrclib", lrclib),
        ("netease", netease),
        ("kugou", kugou),
        ("qq", qq),
        ("kuwo", kuwo),
        ("genius", genius),
    ];
    let (mut candidates, foreign): (Vec<_>, Vec<_>) =
        ordered(&order, found).into_iter().partition(|value| {
            expects_asian
                || value
                    .as_ref()
                    .is_none_or(|lyrics| lyrics_asian_share(lyrics) < 0.2)
        });
    candidates.extend(foreign);
    if let Some(value) = candidates
        .iter()
        .flatten()
        .find(|value| has_words(value) && fits_duration(value, track))
    {
        return Some(value.clone());
    }
    if let Some(value) = candidates
        .iter()
        .flatten()
        .find(|value| value.synced && fits_duration(value, track))
    {
        return Some(value.clone());
    }
    if let Some(value) = candidates.iter().flatten().find(|value| has_words(value)) {
        let mut doubtful = value.clone();
        doubtful.timing_doubtful = Some(true);
        return Some(doubtful);
    }
    if let Some(value) = candidates.iter().flatten().find(|value| value.synced) {
        let mut doubtful = value.clone();
        doubtful.timing_doubtful = Some(true);
        return Some(doubtful);
    }
    for candidate in candidates.into_iter().flatten() {
        if candidate.synced {
            return Some(candidate);
        }
        if best.is_none() && !candidate.lines.is_empty() {
            best = Some(candidate);
        }
    }
    best
}

pub async fn every(client: &reqwest::Client, track: &Track) -> Vec<Lyrics> {
    let (own, better, netease, kugou, qq, kuwo, genius) = tokio::join!(
        glowverse::fetch(client, track),
        betterlyrics::fetch(client, track),
        netease::fetch(client, track),
        kugou::fetch(client, track),
        qq::fetch(client, track),
        kuwo::fetch(client, track),
        genius::fetch(client, track),
    );
    [own, better, netease, kugou, qq, kuwo, genius]
        .into_iter()
        .flatten()
        .filter(|lyrics| !lyrics.lines.is_empty())
        .collect()
}

fn ordered(order: &[String], found: [(&str, Option<Lyrics>); 9]) -> Vec<Option<Lyrics>> {
    let mut found = found.map(|(name, value)| (name, Some(value)));
    order
        .iter()
        .filter_map(|name| {
            found
                .iter_mut()
                .find(|(key, _)| key == name)
                .and_then(|(_, value)| value.take())
        })
        .collect()
}

fn is_asian(ch: char) -> bool {
    matches!(
        ch,
        '\u{1100}'..='\u{11FF}'
            | '\u{3040}'..='\u{30FF}'
            | '\u{3130}'..='\u{318F}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{AC00}'..='\u{D7A3}'
    )
}

fn asian_share(text: &str) -> f64 {
    let letters = text.chars().filter(|ch| ch.is_alphabetic()).count();
    if letters == 0 {
        return 0.0;
    }
    text.chars().filter(|ch| is_asian(*ch)).count() as f64 / letters as f64
}

fn lyrics_asian_share(lyrics: &Lyrics) -> f64 {
    if lyrics.lines.is_empty() {
        return 0.0;
    }
    let asian = lyrics
        .lines
        .iter()
        .filter(|line| line.text.chars().any(is_asian))
        .count();
    asian as f64 / lyrics.lines.len() as f64
}

fn fits_duration(lyrics: &Lyrics, track: &Track) -> bool {
    if track.duration_ms == 0 || !lyrics.synced {
        return true;
    }
    let end = lyrics
        .lines
        .iter()
        .map(|line| line.end_ms)
        .max()
        .unwrap_or(0);
    close_duration(track, end)
}

fn has_words(lyrics: &Lyrics) -> bool {
    lyrics.synced
        && lyrics
            .lines
            .iter()
            .any(|line| line.words.as_ref().is_some_and(|words| words.len() > 1))
}

pub fn from_lrc(text: &str, source: &str) -> Option<Lyrics> {
    let mut lyrics = crate::lyrics::lrc::parse(text);
    if lyrics.lines.is_empty() {
        return None;
    }
    lyrics.source = source.to_string();
    Some(lyrics)
}

pub fn from_plain(text: &str, source: &str) -> Option<Lyrics> {
    let lines: Vec<LyricLine> = text
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| LyricLine {
            start_ms: 0,
            end_ms: 0,
            text: line.to_string(),
            words: None,
            agent: None,
            background: None,
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(Lyrics {
        synced: false,
        lines,
        source: source.to_string(),
        timing_doubtful: None,
    })
}

pub fn query(track: &Track) -> String {
    format!(
        "{} {}",
        clean_title(&track.title),
        main_artist(&track.artist)
    )
    .trim()
    .to_string()
}

pub fn clean_title(title: &str) -> String {
    let mut text = title.to_string();
    for (open, close) in [('(', ')'), ('[', ']')] {
        while let (Some(start), Some(end)) = (text.find(open), text.find(close)) {
            if end <= start {
                break;
            }
            let inner = text[start + 1..end].to_ascii_lowercase();
            let noise = [
                "from", "feat", "ft.", "with", "remaster", "official", "video", "audio", "lyric",
                "live", "version", "edit", "prod",
            ]
            .iter()
            .any(|word| inner.contains(word));
            if !noise {
                break;
            }
            text.replace_range(start..=end, " ");
        }
    }
    if let Some(index) = text.find(" - ") {
        let tail = text[index..].to_ascii_lowercase();
        if ["remaster", "live", "version", "edit", "mix"]
            .iter()
            .any(|word| tail.contains(word))
        {
            text.truncate(index);
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn main_artist(artist: &str) -> String {
    let lower = artist.to_lowercase();
    let mut end = artist.len();
    for separator in [" y ", " & ", ", ", " feat", " ft.", " x ", " and ", " con "] {
        if let Some(index) = lower.find(separator) {
            end = end.min(index);
        }
    }
    artist[..end].trim().to_string()
}

fn squash(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn channel_owner(artist: &str) -> String {
    let mut name = squash(artist);
    for suffix in ["vevo", "topic", "official", "oficial"] {
        if let Some(rest) = name.strip_suffix(suffix) {
            name = rest.to_string();
        }
    }
    name
}

fn split_song(title: &str, artist: &str) -> Option<(String, String)> {
    let (left, right) = [" - ", " \u{2013} ", " \u{2014} "]
        .iter()
        .find_map(|separator| title.split_once(separator))?;
    let owner = channel_owner(artist);
    let lead = squash(left);
    let same = !owner.is_empty()
        && !lead.is_empty()
        && (lead.starts_with(&owner) || owner.starts_with(&lead));
    let song = right.trim();
    (same && !song.is_empty()).then(|| (left.trim().to_string(), song.to_string()))
}

pub fn as_song(track: &Track) -> Track {
    let mut song = track.clone();
    if let Some((artist, title)) = split_song(&track.title, &track.artist) {
        song.artist = artist;
        song.title = title;
    }
    song
}

pub fn same_song(wanted: &str, found: &str) -> bool {
    let normalize = |text: &str| {
        clean_title(text)
            .to_lowercase()
            .chars()
            .filter(|value| value.is_alphanumeric())
            .collect::<String>()
    };
    let wanted = normalize(wanted);
    let found = normalize(found);
    !wanted.is_empty() && (found.contains(&wanted) || wanted.contains(&found)) && !found.is_empty()
}

pub fn close_duration(track: &Track, found_ms: u64) -> bool {
    track.duration_ms == 0 || found_ms == 0 || track.duration_ms.abs_diff(found_ms) <= 6_000
}

pub fn seconds(track: &Track) -> u64 {
    track.duration_ms / 1000
}

#[cfg(test)]
mod tests {
    use super::{clean_title, main_artist, same_song};

    #[test]
    fn cleans_youtube_music_names() {
        assert_eq!(
            clean_title("Blood In Your Eyes (from GTAVI: The Album)"),
            "Blood In Your Eyes"
        );
        assert_eq!(
            clean_title("Song (feat. Someone) [Remastered 2016]"),
            "Song"
        );
        assert_eq!(clean_title("Un Beso Y Una Flor"), "Un Beso Y Una Flor");
        assert_eq!(main_artist("Tove Lo y Grand Theft Auto VI"), "Tove Lo");
        assert_eq!(main_artist("Nino Bravo"), "Nino Bravo");
        assert!(same_song(
            "Blood In Your Eyes (from GTAVI)",
            "Blood in Your Eyes"
        ));
        assert!(!same_song("Blood In Your Eyes", "Bad Boy New Place"));
    }

    #[test]
    fn channel_uploads_split_the_artist_out_of_the_title() {
        use super::split_song;

        assert_eq!(
            split_song(
                "Mariah Carey - All I Want for Christmas Is You (Make My Wish Come True Edition)",
                "MariahCareyVEVO"
            ),
            Some((
                "Mariah Carey".to_string(),
                "All I Want for Christmas Is You (Make My Wish Come True Edition)".to_string()
            ))
        );
        assert_eq!(
            split_song("Daft Punk - Get Lucky", "Daft Punk - Topic"),
            Some(("Daft Punk".to_string(), "Get Lucky".to_string()))
        );
        assert_eq!(split_song("Get Lucky - Radio Edit", "Daft Punk"), None);
        assert_eq!(
            split_song("All I Want for Christmas Is You", "Mariah Carey"),
            None
        );
    }
}
