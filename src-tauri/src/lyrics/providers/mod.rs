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
    use super::*;
    use crate::contract::{LyricLine, Lyrics, SourceId, Track};

    fn track(title: &str, artist: &str, duration_ms: u64) -> Track {
        Track {
            id: "x".into(),
            source: SourceId::Ytmusic,
            title: title.into(),
            artist: artist.into(),
            album: String::new(),
            artwork_url: None,
            duration_ms,
            explicit: false,
        }
    }

    fn line(start_ms: u64, end_ms: u64, text: &str) -> LyricLine {
        LyricLine {
            start_ms,
            end_ms,
            text: text.into(),
            words: None,
            agent: None,
            background: None,
        }
    }

    fn synced(lines: Vec<LyricLine>) -> Lyrics {
        Lyrics {
            synced: true,
            lines,
            source: "test".into(),
            timing_doubtful: None,
        }
    }

    #[test]
    fn plain_text_becomes_unsynced_lines() {
        let lyrics = from_plain("one\n\n  two  \n", "genius").expect("plain");
        assert!(!lyrics.synced);
        assert_eq!(lyrics.source, "genius");
        assert_eq!(lyrics.lines.len(), 2);
        assert_eq!(lyrics.lines[1].text, "two");
    }

    #[test]
    fn blank_plain_text_is_nothing() {
        assert!(from_plain("   \n\n", "genius").is_none());
    }

    #[test]
    fn lrc_text_keeps_its_times() {
        let lyrics = from_lrc("[00:01.00]one\n[00:02.50]two\n", "lrclib").expect("lrc");
        assert!(lyrics.synced);
        assert_eq!(lyrics.source, "lrclib");
        assert_eq!(lyrics.lines[0].start_ms, 1000);
        assert_eq!(lyrics.lines[1].start_ms, 2500);
    }

    #[test]
    fn lrc_without_times_is_nothing() {
        assert!(from_lrc("just words\n", "lrclib").is_none());
    }

    #[test]
    fn the_query_joins_the_clean_title_and_the_main_artist() {
        assert_eq!(
            query(&track("Song (Remastered 2011)", "Band feat. Someone", 0)),
            "Song Band"
        );
        assert_eq!(query(&track("Song", "", 0)), "Song");
    }

    #[test]
    fn clean_title_keeps_brackets_that_say_something() {
        assert_eq!(clean_title("Song (Reprise)"), "Song (Reprise)");
        assert_eq!(clean_title("Song [Part Two]"), "Song [Part Two]");
    }

    #[test]
    fn clean_title_drops_live_and_remaster_tails() {
        assert_eq!(clean_title("Song - Live"), "Song");
        assert_eq!(clean_title("Song - 2011 Remaster"), "Song");
        assert_eq!(clean_title("Song - Radio Edit"), "Song");
        assert_eq!(
            clean_title("Song - Something Else"),
            "Song - Something Else"
        );
    }

    #[test]
    fn clean_title_squeezes_spaces() {
        assert_eq!(clean_title("  Song   (feat. X)  "), "Song");
    }

    #[test]
    fn main_artist_stops_at_every_usual_separator() {
        for artist in [
            "Tove Lo y Otro",
            "Tove Lo & Otro",
            "Tove Lo, Otro",
            "Tove Lo feat. Otro",
            "Tove Lo ft. Otro",
            "Tove Lo x Otro",
            "Tove Lo and Otro",
            "Tove Lo con Otro",
        ] {
            assert_eq!(main_artist(artist), "Tove Lo");
        }
        assert_eq!(main_artist("Tove Lo"), "Tove Lo");
        assert_eq!(main_artist(""), "");
    }

    #[test]
    fn same_song_ignores_punctuation_and_case() {
        assert!(same_song("Don't Stop Me Now!", "dont stop me now"));
        assert!(same_song(
            "Blood In Your Eyes (from GTAVI)",
            "Blood in Your Eyes"
        ));
        assert!(!same_song("Hello", "Goodbye"));
        assert!(!same_song("", "anything"));
        assert!(!same_song("anything", ""));
        assert!(!same_song("!!!", "???"));
    }

    #[test]
    fn durations_within_six_seconds_are_close() {
        let song = track("Song", "Band", 200_000);
        assert!(close_duration(&song, 200_000));
        assert!(close_duration(&song, 206_000));
        assert!(!close_duration(&song, 207_000));
        assert!(close_duration(&track("Song", "Band", 0), 300_000));
        assert!(close_duration(&song, 0));
    }

    #[test]
    fn a_channel_upload_becomes_a_song() {
        let channel = track(
            "Mariah Carey - All I Want for Christmas",
            "MariahCareyVEVO",
            0,
        );
        let song = as_song(&channel);
        assert_eq!(song.artist, "Mariah Carey");
        assert_eq!(song.title, "All I Want for Christmas");
        assert_eq!(song.id, channel.id);
    }

    #[test]
    fn a_normal_track_is_not_touched() {
        let normal = track("All I Want for Christmas", "Mariah Carey", 0);
        let song = as_song(&normal);
        assert_eq!(song.artist, "Mariah Carey");
        assert_eq!(song.title, "All I Want for Christmas");
    }

    #[test]
    fn seconds_floor_the_duration() {
        assert_eq!(seconds(&track("S", "A", 1999)), 1);
        assert_eq!(seconds(&track("S", "A", 0)), 0);
    }

    #[test]
    fn a_timeline_fits_only_if_its_end_matches_the_song() {
        let song = track("Song", "Band", 200_000);
        assert!(fits_duration(&synced(vec![line(0, 200_000, "a")]), &song));
        assert!(!fits_duration(&synced(vec![line(0, 300_000, "a")]), &song));
        let mut unsynced = synced(vec![line(0, 300_000, "a")]);
        unsynced.synced = false;
        assert!(fits_duration(&unsynced, &song));
        assert!(fits_duration(&synced(Vec::new()), &song));
    }

    #[test]
    fn word_timing_needs_more_than_one_word() {
        let mut one = synced(vec![line(0, 100, "hello")]);
        one.lines[0].words = Some(vec![crate::contract::LyricWord {
            start_ms: 0,
            end_ms: 100,
            text: "hello".into(),
            syllables: None,
        }]);
        assert!(!has_words(&one));
        let mut two = one.clone();
        if let Some(words) = two.lines[0].words.as_mut() {
            words.push(crate::contract::LyricWord {
                start_ms: 100,
                end_ms: 200,
                text: "world".into(),
                syllables: None,
            });
        }
        assert!(has_words(&two));
        two.synced = false;
        assert!(!has_words(&two));
        assert!(!has_words(&synced(vec![line(0, 1, "plain")])));
    }

    #[test]
    fn asian_letters_are_counted_against_all_letters() {
        assert_eq!(asian_share("\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}"), 1.0);
        assert_eq!(asian_share("hello"), 0.0);
        assert_eq!(asian_share("1234"), 0.0);
        assert_eq!(asian_share(""), 0.0);
    }

    #[test]
    fn the_share_of_lines_with_asian_text_is_measured() {
        let mixed = synced(vec![line(0, 1, "\u{3053}\u{3093}"), line(1, 2, "hello")]);
        assert!((lyrics_asian_share(&mixed) - 0.5).abs() < 0.001);
        assert_eq!(lyrics_asian_share(&synced(Vec::new())), 0.0);
        assert_eq!(lyrics_asian_share(&synced(vec![line(0, 1, "hello")])), 0.0);
    }

    #[test]
    fn the_provider_order_is_respected() {
        let first = synced(vec![line(0, 1, "a")]);
        let second = synced(vec![line(0, 1, "b")]);
        let found = [
            ("a", Some(first.clone())),
            ("b", Some(second.clone())),
            ("c", None),
            ("d", None),
            ("e", None),
            ("f", None),
            ("g", None),
            ("h", None),
            ("i", None),
        ];
        let picked = ordered(&["b".into(), "a".into()], found);
        assert_eq!(picked.len(), 2);
        assert_eq!(
            picked[0].as_ref().map(|l| l.lines[0].text.as_str()),
            Some("b")
        );
        assert_eq!(
            picked[1].as_ref().map(|l| l.lines[0].text.as_str()),
            Some("a")
        );
    }

    #[test]
    fn providers_outside_the_order_are_dropped() {
        let found = [
            ("a", Some(synced(vec![line(0, 1, "a")]))),
            ("b", None),
            ("c", None),
            ("d", None),
            ("e", None),
            ("f", None),
            ("g", None),
            ("h", None),
            ("i", None),
        ];
        assert!(ordered(&["zzz".into()], found).is_empty());
    }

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
