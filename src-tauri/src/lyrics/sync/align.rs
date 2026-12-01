use super::engine::HeardWord;
use crate::contract::{LyricLine, LyricWord, Lyrics};

const MATCH_AT: f64 = 0.6;
const GAP: f64 = -0.45;
const MISS: f64 = -0.8;
const FALLBACK_MS: u64 = 320;
const MIN_COVER: f64 = 0.2;

struct Slot {
    line: usize,
    text: String,
    key: String,
    time: Option<(u64, u64)>,
}

fn normalize(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter_map(|letter| match letter {
            'á' | 'à' | 'â' | 'ä' | 'ã' => Some('a'),
            'é' | 'è' | 'ê' | 'ë' => Some('e'),
            'í' | 'ì' | 'î' | 'ï' => Some('i'),
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => Some('o'),
            'ú' | 'ù' | 'û' | 'ü' => Some('u'),
            'ñ' => Some('n'),
            'ç' => Some('c'),
            other if other.is_alphanumeric() => Some(other),
            _ => None,
        })
        .collect()
}

fn similarity(left: &str, right: &str) -> f64 {
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    if left == right {
        return 1.0;
    }
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, first) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, second) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if first == second {
                diagonal
            } else {
                1 + diagonal.min(above).min(row[j])
            };
            diagonal = above;
        }
    }
    1.0 - row[b.len()] as f64 / a.len().max(b.len()) as f64
}

fn pair(slots: &[Slot], heard: &[(String, u64, u64)]) -> Vec<Option<usize>> {
    let rows = slots.len();
    let cols = heard.len();
    let mut score = vec![vec![0.0f64; cols + 1]; rows + 1];
    let mut step = vec![vec![0u8; cols + 1]; rows + 1];
    for i in 1..=rows {
        score[i][0] = score[i - 1][0] + GAP;
        step[i][0] = 1;
    }
    for j in 1..=cols {
        score[0][j] = score[0][j - 1] + GAP * 0.5;
        step[0][j] = 2;
    }
    for i in 1..=rows {
        for j in 1..=cols {
            let close = similarity(&slots[i - 1].key, &heard[j - 1].0);
            let gain = if close >= MATCH_AT { 2.0 * close } else { MISS };
            let options = [
                (score[i - 1][j - 1] + gain, 3u8),
                (score[i - 1][j] + GAP, 1u8),
                (score[i][j - 1] + GAP * 0.5, 2u8),
            ];
            let best =
                options.iter().copied().fold(
                    options[0],
                    |kept, next| if next.0 > kept.0 { next } else { kept },
                );
            score[i][j] = best.0;
            step[i][j] = best.1;
        }
    }
    let mut matched = vec![None; rows];
    let (mut i, mut j) = (rows, cols);
    while i > 0 || j > 0 {
        match step[i][j] {
            3 => {
                if similarity(&slots[i - 1].key, &heard[j - 1].0) >= MATCH_AT {
                    matched[i - 1] = Some(j - 1);
                }
                i -= 1;
                j -= 1;
            }
            1 => i -= 1,
            _ => j -= 1,
        }
    }
    matched
}

fn fill_gaps(slots: &mut [Slot]) {
    let anchors: Vec<usize> = (0..slots.len())
        .filter(|&index| slots[index].time.is_some())
        .collect();
    let Some(&first) = anchors.first() else {
        return;
    };
    let mut cursor = slots[first].time.map_or(0, |time| time.0);
    for index in (0..first).rev() {
        let start = cursor.saturating_sub(FALLBACK_MS);
        slots[index].time = Some((start, cursor));
        cursor = start;
    }
    for window in anchors.windows(2) {
        let (from, to) = (window[0], window[1]);
        if to - from < 2 {
            continue;
        }
        let begin = slots[from].time.map_or(0, |time| time.1);
        let end = slots[to].time.map_or(begin, |time| time.0).max(begin);
        let weights: Vec<u64> = (from + 1..to)
            .map(|index| slots[index].key.chars().count().max(1) as u64)
            .collect();
        let total = weights.iter().sum::<u64>().max(1);
        let mut at = begin;
        for (offset, weight) in weights.iter().enumerate() {
            let length = (end - begin) * weight / total;
            slots[from + 1 + offset].time = Some((at, at + length.max(1)));
            at += length;
        }
    }
    let last = *anchors.last().unwrap_or(&first);
    let mut cursor = slots[last].time.map_or(0, |time| time.1);
    for slot in slots.iter_mut().skip(last + 1) {
        slot.time = Some((cursor, cursor + FALLBACK_MS));
        cursor += FALLBACK_MS;
    }
}

pub fn align(lyrics: &Lyrics, heard: &[HeardWord]) -> Option<Lyrics> {
    let mut slots: Vec<Slot> = lyrics
        .lines
        .iter()
        .enumerate()
        .flat_map(|(line, value)| {
            value.text.split_whitespace().map(move |word| Slot {
                line,
                text: word.to_string(),
                key: normalize(word),
                time: None,
            })
        })
        .filter(|slot| !slot.key.is_empty())
        .collect();
    let spoken: Vec<(String, u64, u64)> = heard
        .iter()
        .map(|word| (normalize(&word.text), word.start_ms, word.end_ms))
        .filter(|word| !word.0.is_empty())
        .collect();
    if slots.is_empty() || spoken.is_empty() {
        return None;
    }
    let matched = pair(&slots, &spoken);
    let found = matched.iter().filter(|value| value.is_some()).count();
    if (found as f64) < slots.len() as f64 * MIN_COVER {
        return None;
    }
    for (slot, hit) in slots.iter_mut().zip(matched) {
        slot.time = hit.map(|index| (spoken[index].1, spoken[index].2));
    }
    fill_gaps(&mut slots);
    Some(build(lyrics, &slots))
}

fn build(lyrics: &Lyrics, slots: &[Slot]) -> Lyrics {
    let mut lines: Vec<LyricLine> = Vec::new();
    let mut floor = 0u64;
    for (index, line) in lyrics.lines.iter().enumerate() {
        let mut words: Vec<LyricWord> = slots
            .iter()
            .filter(|slot| slot.line == index)
            .filter_map(|slot| {
                slot.time.map(|(start, end)| LyricWord {
                    start_ms: start,
                    end_ms: end,
                    text: slot.text.clone(),
                    syllables: None,
                })
            })
            .collect();
        for word in words.iter_mut() {
            word.start_ms = word.start_ms.max(floor);
            word.end_ms = word.end_ms.max(word.start_ms + 1);
            floor = word.start_ms;
        }
        let count = words.len();
        for position in 1..count {
            let next = words[position].start_ms;
            let previous = &mut words[position - 1];
            previous.end_ms = previous.end_ms.min(next).max(previous.start_ms + 1);
        }
        let start_ms = words.first().map_or(floor, |word| word.start_ms);
        let end_ms = words.last().map_or(start_ms, |word| word.end_ms);
        lines.push(LyricLine {
            start_ms,
            end_ms,
            text: line.text.clone(),
            words: (!words.is_empty()).then_some(words),
            agent: line.agent.clone(),
            background: None,
        });
    }
    Lyrics {
        synced: true,
        lines,
        source: format!("{} + voz", lyrics.source),
        timing_doubtful: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(items: &[(&str, u64)]) -> Vec<HeardWord> {
        items
            .iter()
            .map(|(text, start)| HeardWord {
                start_ms: *start,
                end_ms: start + 300,
                text: text.to_string(),
            })
            .collect()
    }

    fn line(text: &str) -> LyricLine {
        LyricLine {
            start_ms: 0,
            end_ms: 0,
            text: text.into(),
            words: None,
            agent: None,
            background: None,
        }
    }

    #[test]
    fn matches_words_and_fills_misses() {
        let lyrics = Lyrics {
            synced: false,
            lines: vec![line("Hola mi corazón"), line("baila conmigo")],
            source: "lrclib".into(),
            timing_doubtful: None,
        };
        let spoken = heard(&[
            ("hola", 1000),
            ("mi", 1400),
            ("corazon", 1800),
            ("baila", 4000),
            ("conmigo", 4600),
        ]);
        let result = align(&lyrics, &spoken).expect("aligned");
        assert!(result.synced);
        assert_eq!(result.lines[0].start_ms, 1000);
        assert_eq!(result.lines[1].start_ms, 4000);
        let words = result.lines[0].words.as_ref().expect("words");
        assert_eq!(words[2].start_ms, 1800);
    }

    #[test]
    fn interpolates_unheard_words() {
        let lyrics = Lyrics {
            synced: false,
            lines: vec![line("uno dos tres cuatro")],
            source: "x".into(),
            timing_doubtful: None,
        };
        let spoken = heard(&[("uno", 0), ("cuatro", 3000)]);
        let result = align(&lyrics, &spoken).expect("aligned");
        let words = result.lines[0].words.as_ref().expect("words");
        assert!(words[1].start_ms >= 300 && words[2].start_ms > words[1].start_ms);
        assert!(words[2].start_ms < 3000);
    }

    #[test]
    fn rejects_unrelated_audio() {
        let lyrics = Lyrics {
            synced: false,
            lines: vec![line("uno dos tres cuatro cinco seis")],
            source: "x".into(),
            timing_doubtful: None,
        };
        let spoken = heard(&[("purple", 0), ("monkey", 400)]);
        assert!(align(&lyrics, &spoken).is_none());
    }
}
