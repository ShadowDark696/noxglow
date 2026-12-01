use crate::contract::{LyricLine, LyricWord, Lyrics};

const MIN_WORD_MS: u64 = 60;

pub fn keep_lines(original: &Lyrics, aligned: Lyrics) -> Lyrics {
    let usable = original.synced
        && original.lines.len() == aligned.lines.len()
        && original
            .lines
            .iter()
            .zip(&aligned.lines)
            .all(|(left, right)| left.text.trim() == right.text.trim());
    if !usable {
        return aligned;
    }
    let lines = original
        .lines
        .iter()
        .zip(aligned.lines)
        .map(|(reference, line)| pin(reference, line))
        .collect();
    Lyrics {
        synced: true,
        lines,
        source: aligned.source,
        timing_doubtful: None,
    }
}

fn pin(reference: &LyricLine, line: LyricLine) -> LyricLine {
    let start = reference.start_ms;
    let end = reference.end_ms.max(start + MIN_WORD_MS);
    let last = line
        .words
        .iter()
        .chain(line.background.iter())
        .flatten()
        .map(|word| word.end_ms)
        .max()
        .unwrap_or(0);
    let from = (line.start_ms, line.end_ms.max(last).max(line.start_ms + 1));
    let words = line.words.map(|words| fit(words, from, (start, end)));
    let background = line.background.map(|words| fit(words, from, (start, end)));
    LyricLine {
        start_ms: start,
        end_ms: end,
        text: line.text,
        words,
        agent: line.agent,
        background,
    }
}

fn fit(words: Vec<LyricWord>, from: (u64, u64), to: (u64, u64)) -> Vec<LyricWord> {
    let map = |value: u64| {
        let ratio = (value.clamp(from.0, from.1) - from.0) as f64 / (from.1 - from.0) as f64;
        to.0 + (ratio * (to.1 - to.0) as f64) as u64
    };
    let mut floor = to.0;
    words
        .into_iter()
        .map(|word| {
            let start = map(word.start_ms)
                .max(floor)
                .min(to.1.saturating_sub(MIN_WORD_MS));
            let end = map(word.end_ms)
                .max(start + MIN_WORD_MS)
                .min(to.1.max(start + 1));
            floor = start;
            let syllables = word.syllables.map(|parts| {
                parts
                    .into_iter()
                    .map(|mut part| {
                        part.start_ms = map(part.start_ms).clamp(start, end);
                        part.end_ms = map(part.end_ms).clamp(part.start_ms, end);
                        part
                    })
                    .collect()
            });
            LyricWord {
                start_ms: start,
                end_ms: end,
                text: word.text,
                syllables,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(start_ms: u64, end_ms: u64) -> LyricWord {
        LyricWord {
            start_ms,
            end_ms,
            text: "la".into(),
            syllables: None,
        }
    }

    fn line(start_ms: u64, end_ms: u64, words: Option<Vec<LyricWord>>) -> LyricLine {
        LyricLine {
            start_ms,
            end_ms,
            text: "la la".into(),
            words,
            agent: None,
            background: None,
        }
    }

    #[test]
    fn keeps_reference_line_times_and_moves_words_inside() {
        let original = Lyrics {
            synced: true,
            lines: vec![line(37_000, 43_000, None)],
            source: "betterlyrics".into(),
            timing_doubtful: None,
        };
        let aligned = Lyrics {
            synced: true,
            lines: vec![line(
                44_000,
                47_000,
                Some(vec![word(44_000, 45_000), word(45_000, 47_000)]),
            )],
            source: "betterlyrics + liquify".into(),
            timing_doubtful: None,
        };
        let fixed = keep_lines(&original, aligned);
        let first = &fixed.lines[0];
        assert_eq!((first.start_ms, first.end_ms), (37_000, 43_000));
        let words = first.words.as_ref().unwrap();
        assert_eq!(words[0].start_ms, 37_000);
        assert_eq!(words[1].start_ms, 39_000);
        assert!(words[1].end_ms <= 43_000);
    }

    #[test]
    fn unsynced_reference_keeps_aligner_output() {
        let original = Lyrics {
            synced: false,
            lines: vec![line(0, 0, None)],
            source: "plain".into(),
            timing_doubtful: None,
        };
        let aligned = Lyrics {
            synced: true,
            lines: vec![line(5_000, 6_000, None)],
            source: "plain + liquify".into(),
            timing_doubtful: None,
        };
        assert_eq!(keep_lines(&original, aligned).lines[0].start_ms, 5_000);
    }
}
