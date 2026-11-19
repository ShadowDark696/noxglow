use crate::contract::{LyricLine, LyricWord, Lyrics};

const DEFAULT_LINE_MS: u64 = 6000;

pub fn parse(text: &str) -> Lyrics {
    let mut lines: Vec<LyricLine> = Vec::new();
    for raw in text.lines() {
        let (stamps, content) = split_stamps(raw);
        if stamps.is_empty() {
            continue;
        }
        let (plain, words) = split_words(content.trim());
        if plain.trim().is_empty() {
            continue;
        }
        for start in stamps {
            lines.push(LyricLine {
                start_ms: start,
                end_ms: 0,
                text: plain.clone(),
                words: words.clone(),
            });
        }
    }
    lines.sort_by_key(|line| line.start_ms);
    lines.dedup_by_key(|line| line.start_ms);
    finish_lines(&mut lines);
    Lyrics {
        synced: !lines.is_empty(),
        lines,
        source: "lrclib".into(),
    }
}

fn split_stamps(raw: &str) -> (Vec<u64>, &str) {
    let mut stamps = Vec::new();
    let mut remainder = raw.trim_start();
    while let Some(rest) = remainder.strip_prefix('[') {
        let Some(close) = rest.find(']') else {
            break;
        };
        let Some(value) = parse_time(&rest[..close]) else {
            break;
        };
        stamps.push(value);
        remainder = rest[close + 1..].trim_start();
    }
    (stamps, remainder)
}

fn parse_time(value: &str) -> Option<u64> {
    let (minutes, rest) = value.trim().split_once(':')?;
    let minutes: u64 = minutes.trim().parse().ok()?;
    let seconds_text = rest.replace(',', ".");
    let seconds: f64 = seconds_text.trim().parse().ok()?;
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    Some(minutes * 60_000 + (seconds * 1000.0).round() as u64)
}

fn split_words(content: &str) -> (String, Option<Vec<LyricWord>>) {
    if !content.contains('<') {
        return (content.to_string(), None);
    }
    let mut words = Vec::new();
    let mut plain = String::new();
    let mut cursor = 0usize;
    let mut pending: Option<(u64, String)> = None;
    while let Some(open_offset) = content[cursor..].find('<') {
        let open = cursor + open_offset;
        let Some(close_offset) = content[open..].find('>') else {
            break;
        };
        let close = open + close_offset;
        let Some(start) = parse_time(&content[open + 1..close]) else {
            cursor = close + 1;
            continue;
        };
        if let Some((word_start, text)) = pending.take() {
            push_word(&mut words, &mut plain, word_start, text);
        }
        pending = Some((start, String::new()));
        cursor = close + 1;
        let next_open = content[cursor..]
            .find('<')
            .map(|offset| cursor + offset)
            .unwrap_or(content.len());
        if let Some((word_start, _)) = pending.as_mut() {
            let text = &content[cursor..next_open];
            if !text.is_empty() {
                let entry = (*word_start, text.to_string());
                pending = Some(entry);
            }
        }
        cursor = next_open;
    }
    if let Some((word_start, text)) = pending.take() {
        push_word(&mut words, &mut plain, word_start, text);
    }
    if words.is_empty() {
        return (content.to_string(), None);
    }
    (plain.trim().to_string(), Some(words))
}

fn push_word(words: &mut Vec<LyricWord>, plain: &mut String, start: u64, text: String) {
    if text.trim().is_empty() {
        return;
    }
    if !plain.is_empty() {
        plain.push(' ');
    }
    plain.push_str(text.trim());
    words.push(LyricWord {
        start_ms: start,
        end_ms: start,
        text: text.trim().to_string(),
    });
}

fn finish_lines(lines: &mut [LyricLine]) {
    let total = lines.len();
    for index in 0..total {
        let start = lines[index].start_ms;
        let end = lines
            .get(index + 1)
            .map(|next| next.start_ms)
            .unwrap_or(start + DEFAULT_LINE_MS)
            .max(start + 300);
        let line = &mut lines[index];
        line.end_ms = end;
        if let Some(words) = line.words.as_mut() {
            let count = words.len();
            for word_index in 0..count {
                let word_start = words[word_index].start_ms.max(start);
                let word_end = words
                    .get(word_index + 1)
                    .map(|next| next.start_ms)
                    .unwrap_or(end)
                    .clamp(word_start + 60, end);
                words[word_index].start_ms = word_start;
                words[word_index].end_ms = word_end;
            }
        } else if end.saturating_sub(start) >= 500 {
            line.words = estimate_words(&line.text, start, end);
        }
    }
}

fn estimate_words(text: &str, start: u64, end: u64) -> Option<Vec<LyricWord>> {
    let tokens: Vec<&str> = text
        .split_whitespace()
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.len() < 2 {
        return None;
    }
    let weights: Vec<f64> = tokens.iter().map(|token| vocal_weight(token)).collect();
    let total_weight: f64 = weights.iter().sum();
    if total_weight <= 0.0 {
        return None;
    }
    let window = end.saturating_sub(start);
    let minimum = 120u64.min(window / tokens.len() as u64);
    let mut cursor = start;
    let mut words = Vec::with_capacity(tokens.len());
    for (index, token) in tokens.iter().enumerate() {
        let is_last = index + 1 == tokens.len();
        let share = window as f64 * weights[index] / total_weight;
        let duration = if is_last {
            end.saturating_sub(cursor).max(minimum.min(window))
        } else {
            (share as u64).max(minimum)
        };
        let word_end = (cursor + duration).min(end);
        words.push(LyricWord {
            start_ms: cursor,
            end_ms: word_end.max(cursor + 60),
            text: token.to_string(),
        });
        cursor = word_end;
    }
    Some(words)
}

fn vocal_weight(token: &str) -> f64 {
    let letters = token
        .chars()
        .filter(|value| value.is_alphanumeric())
        .count();
    if letters == 0 {
        return 0.08;
    }
    let vowels = token
        .chars()
        .filter(|value| matches!(value.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u'))
        .count();
    (letters as f64 + vowels as f64 * 0.35).max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synced_lines() {
        let lyrics = parse("[00:12.34]First line\n[00:15.50]Second line\n");
        assert!(lyrics.synced);
        assert_eq!(lyrics.lines.len(), 2);
        assert_eq!(lyrics.lines[0].start_ms, 12_340);
        assert_eq!(lyrics.lines[1].text, "Second line");
        assert_eq!(lyrics.lines[0].end_ms, 15_500);
    }

    #[test]
    fn keeps_metadata_out() {
        let lyrics = parse("[ar:Noxglow]\n[00:01.00]Real line");
        assert_eq!(lyrics.lines.len(), 1);
        assert_eq!(lyrics.lines[0].text, "Real line");
    }

    #[test]
    fn parses_word_timing() {
        let lyrics = parse("[00:10.00]<00:10.00>Night <00:10.40>glow");
        assert_eq!(lyrics.lines.len(), 1);
        let words = lyrics.lines[0].words.as_ref().unwrap();
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].text, "Night");
        assert_eq!(words[1].start_ms, 10_400);
        assert!(words[0].end_ms <= words[1].start_ms);
    }

    #[test]
    fn plain_text_is_unsynced() {
        let lyrics = parse("just a line without stamps");
        assert!(!lyrics.synced);
        assert!(lyrics.lines.is_empty());
    }

    #[test]
    fn multiple_stamps_on_one_line() {
        let lyrics = parse("[00:01.00][00:05.00]Chorus");
        assert_eq!(lyrics.lines.len(), 2);
        assert_eq!(lyrics.lines[1].start_ms, 5_000);
    }

    #[test]
    fn estimates_words_for_line_synced() {
        let lyrics = parse("[00:10.00]hold the night inside your glow\n[00:20.00]done");
        let words = lyrics.lines[0].words.as_ref().unwrap();
        assert_eq!(words.len(), 6);
        assert_eq!(words[0].start_ms, 10_000);
        assert!(words[5].end_ms <= 20_000);
        assert!(words
            .windows(2)
            .all(|pair| pair[0].end_ms <= pair[1].start_ms));
    }
}
