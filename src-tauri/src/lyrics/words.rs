use crate::contract::{LyricLine, LyricWord};

const MIN_WORD_MS: u64 = 80;
const FALLBACK_LINE_MS: u64 = 2_500;

fn is_vowel(ch: char) -> bool {
    matches!(
        ch.to_ascii_lowercase(),
        'a' | 'e'
            | 'i'
            | 'o'
            | 'u'
            | 'y'
            | 'á'
            | 'é'
            | 'í'
            | 'ó'
            | 'ú'
            | 'ü'
            | 'à'
            | 'è'
            | 'ì'
            | 'ò'
            | 'ù'
            | 'â'
            | 'ê'
            | 'î'
            | 'ô'
            | 'û'
            | 'ã'
            | 'õ'
            | 'ı'
            | 'ö'
    )
}

pub fn syllables(text: &str) -> usize {
    let mut groups = 0;
    let mut inside = false;
    for ch in text.chars().filter(|ch| ch.is_alphabetic()) {
        let vowel = is_vowel(ch);
        if vowel && !inside {
            groups += 1;
        }
        inside = vowel;
    }
    groups.max(1)
}

fn weights(text: &str) -> Vec<u64> {
    text.split_whitespace()
        .map(|word| syllables(word) as u64)
        .collect()
}

fn spread(start: u64, end: u64, weights: &[u64]) -> Vec<(u64, u64)> {
    let span = end
        .saturating_sub(start)
        .max(MIN_WORD_MS * weights.len() as u64);
    let mut cursor = start;
    let mut slots = Vec::with_capacity(weights.len());
    for (index, weight) in weights.iter().enumerate() {
        let remaining: u64 = weights[index..].iter().sum();
        let room = span.saturating_sub(cursor.saturating_sub(start));
        let share = if remaining == 0 {
            room
        } else {
            room * weight / remaining.max(1)
        };
        let length = share.max(MIN_WORD_MS);
        let word_end = cursor + length;
        slots.push((cursor, word_end));
        cursor = word_end;
    }
    slots
}

pub fn estimate_line(line: &LyricLine, next_start_ms: Option<u64>) -> Vec<LyricWord> {
    let words: Vec<&str> = line.text.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let end = if line.end_ms > line.start_ms {
        line.end_ms
    } else if let Some(next) = next_start_ms {
        if next > line.start_ms {
            next
        } else {
            line.start_ms + FALLBACK_LINE_MS
        }
    } else {
        line.start_ms + FALLBACK_LINE_MS
    };
    let weights = weights(&line.text);
    let slots = spread(line.start_ms, end, &weights);
    words
        .into_iter()
        .zip(slots)
        .map(|(text, (start_ms, end_ms))| LyricWord {
            start_ms,
            end_ms,
            text: text.to_string(),
            syllables: None,
        })
        .collect()
}

pub fn estimate(lines: &[LyricLine]) -> Vec<LyricLine> {
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if line.words.as_ref().is_some_and(|words| !words.is_empty()) {
                return line.clone();
            }
            let next = lines
                .get(index + 1)
                .map(|next| next.start_ms)
                .filter(|next| *next > line.start_ms);
            let mut filled = line.clone();
            filled.words = Some(estimate_line(line, next));
            filled
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, start: u64, end: u64) -> LyricLine {
        LyricLine {
            start_ms: start,
            end_ms: end,
            text: text.into(),
            words: None,
            agent: None,
            background: None,
        }
    }

    #[test]
    fn syllables_count_vowel_groups() {
        assert_eq!(syllables("hola"), 2);
        assert_eq!(syllables("beautiful"), 3);
        assert_eq!(syllables("gözlerinin"), 4);
    }

    #[test]
    fn english_words_get_timing() {
        let words = estimate_line(&line("I want your love", 1_000, 3_000), None);
        assert_eq!(words.len(), 4);
        assert_eq!(words[0].start_ms, 1_000);
        assert!(words.iter().all(|word| word.end_ms > word.start_ms));
        assert!(words
            .windows(2)
            .all(|pair| pair[0].end_ms <= pair[1].start_ms + 1));
    }

    #[test]
    fn spanish_words_cover_the_line() {
        let words = estimate_line(&line("la noche entera", 5_000, 8_000), None);
        assert_eq!(words.len(), 3);
        assert!(words[2].end_ms >= 8_000 || words[2].end_ms - words[0].start_ms >= 3_000);
    }

    #[test]
    fn turkish_words_keep_order() {
        let words = estimate_line(&line("sensiz kalamam artık", 0, 2_400), None);
        assert_eq!(words.len(), 3);
        assert_eq!(words[0].text, "sensiz");
        assert!(words[1].start_ms >= words[0].start_ms);
        assert!(words[2].end_ms >= words[1].end_ms);
    }

    #[test]
    fn missing_end_uses_next_line() {
        let words = estimate_line(&line("uno dos", 1_000, 0), Some(3_000));
        assert_eq!(words.last().map(|word| word.end_ms), Some(3_000));
    }

    #[test]
    fn empty_line_has_no_words() {
        assert!(estimate_line(&line("   ", 0, 1_000), None).is_empty());
    }

    #[test]
    fn existing_words_are_kept() {
        let mut timed = line("hola", 0, 1_000);
        timed.words = Some(vec![LyricWord {
            start_ms: 0,
            end_ms: 500,
            text: "hola".into(),
            syllables: None,
        }]);
        let result = estimate(&[timed.clone()]);
        assert_eq!(result[0].words, timed.words);
    }

    #[test]
    fn every_line_without_words_gets_them() {
        let result = estimate(&[
            line("primera linea", 0, 2_000),
            line("segunda linea", 2_000, 4_000),
        ]);
        assert!(result.iter().all(|line| line.words.is_some()));
    }
}
