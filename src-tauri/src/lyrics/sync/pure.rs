use serde::{Deserialize, Serialize};

pub const RATE: u32 = 16_000;
pub const HOP: usize = 320;
pub const FRAME_S: f64 = 0.02;
pub const SILENCE_FRAMES: usize = 4;
pub const MIN_WORD_S: f64 = 0.15;
pub const GOOD_MATCH: f64 = 0.45;
pub const WINDOW_MS: f64 = 4_000.0;

#[derive(Debug, Clone, PartialEq)]
pub struct SyncLine {
    pub text: String,
    pub start_ms: Option<f64>,
    pub end_ms: Option<f64>,
}

pub type TimedWord = (String, f64, f64, f64);

#[derive(Debug, Clone, PartialEq)]
pub struct Heard {
    pub key: String,
    pub start_ms: f64,
    pub end_ms: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub line: usize,
    pub text: String,
    pub key: String,
    pub start_ms: Option<f64>,
    pub end_ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutWord {
    #[serde(rename = "startMs")]
    pub start_ms: f64,
    #[serde(rename = "endMs")]
    pub end_ms: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutLine {
    #[serde(rename = "startMs")]
    pub start_ms: f64,
    #[serde(rename = "endMs")]
    pub end_ms: f64,
    pub text: String,
    pub words: Vec<OutWord>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EmitPayload {
    pub lines: Vec<OutLine>,
    pub verdict: String,
    pub ratio: f64,
}

pub fn norm(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|letter| if letter == '\u{2019}' { '\'' } else { letter })
        .filter(|letter| letter.is_alphanumeric() || *letter == '_' || *letter == '\'')
        .collect::<String>()
        .trim_matches('\'')
        .to_string()
}

fn flat(letter: char) -> Option<char> {
    match letter {
        'à'..='å' | 'ā' | 'ă' | 'ą' => Some('a'),
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => Some('e'),
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' => Some('i'),
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => Some('o'),
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => Some('u'),
        'ý' | 'ÿ' | 'ŷ' => Some('y'),
        'ñ' | 'ń' | 'ņ' | 'ň' | 'ŉ' => Some('n'),
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => Some('c'),
        'ď' => Some('d'),
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => Some('g'),
        'ĥ' => Some('h'),
        'ĵ' => Some('j'),
        'ķ' => Some('k'),
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' => Some('l'),
        'ŕ' | 'ŗ' | 'ř' => Some('r'),
        'ś' | 'ŝ' | 'ş' | 'š' => Some('s'),
        'ţ' | 'ŧ' => Some('t'),
        'ŵ' => Some('w'),
        'ź' | 'ż' | 'ž' => Some('z'),
        _ => None,
    }
}

pub fn clean(word: &str) -> String {
    word.chars()
        .flat_map(char::to_lowercase)
        .filter_map(|letter| {
            if letter == '\u{2019}' {
                Some('\'')
            } else if letter.is_ascii_alphabetic() || letter == '\'' {
                Some(letter)
            } else {
                flat(letter)
            }
        })
        .collect::<String>()
        .trim_matches('\'')
        .to_string()
}

fn longest_match(
    a: &[char],
    b: &[char],
    alo: usize,
    ahi: usize,
    blo: usize,
    bhi: usize,
) -> (usize, usize, usize) {
    let mut best = (alo, blo, 0usize);
    let mut previous = vec![0usize; bhi - blo];
    for (offset, left) in a[alo..ahi].iter().enumerate() {
        let i = alo + offset;
        let mut current = vec![0usize; bhi - blo];
        for (inner, right) in b[blo..bhi].iter().enumerate() {
            let j = blo + inner;
            if left == right {
                let size = if j > blo {
                    previous[j - blo - 1] + 1
                } else {
                    1
                };
                current[j - blo] = size;
                if size > best.2 {
                    best = (i + 1 - size, j + 1 - size, size);
                }
            }
        }
        previous = current;
    }
    best
}

fn matching_blocks(a: &[char], b: &[char]) -> Vec<(usize, usize, usize)> {
    let mut queue = vec![(0usize, a.len(), 0usize, b.len())];
    let mut blocks = Vec::new();
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, size) = longest_match(a, b, alo, ahi, blo, bhi);
        if size > 0 {
            blocks.push((i, j, size));
            if alo < i && blo < j {
                queue.push((alo, i, blo, j));
            }
            if i + size < ahi && j + size < bhi {
                queue.push((i + size, ahi, j + size, bhi));
            }
        }
    }
    blocks.sort();
    let mut merged: Vec<(usize, usize, usize)> = Vec::new();
    for block in blocks {
        if let Some(last) = merged.last_mut() {
            let (li, lj, ls): &mut (usize, usize, usize) = last;
            if *li + *ls == block.0 && *lj + *ls == block.1 {
                *ls += block.2;
                continue;
            }
        }
        merged.push(block);
    }
    merged.push((a.len(), b.len(), 0));
    merged
}

pub fn ratio(left: &str, right: &str) -> f64 {
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let matched: usize = matching_blocks(&a, &b).iter().map(|block| block.2).sum();
    2.0 * matched as f64 / (a.len() + b.len()) as f64
}

pub fn similar(left: &str, right: &str) -> bool {
    left == right || ratio(left, right) >= 0.6
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn line_span(line: &SyncLine, count: usize) -> (f64, f64) {
    let start = line.start_ms.unwrap_or(0.0);
    let end = match line.end_ms {
        Some(value) if value > start => value,
        _ => start + 320.0 * count as f64,
    };
    (start, end)
}

pub fn line_window(lines: &[SyncLine], index: usize) -> (f64, f64) {
    let line = &lines[index];
    let start = line.start_ms.unwrap_or(0.0) / 1000.0;
    let (_, raw_end) = line_span(line, word_count(&line.text));
    let mut end = raw_end / 1000.0;
    if index + 1 < lines.len() {
        end = end.max(lines[index + 1].start_ms.unwrap_or(0.0) / 1000.0);
    }
    ((start - 0.4).max(0.0), (end + 0.3).min(start + 12.0))
}

pub fn envelope(vocals: &[f32]) -> (Vec<f64>, f64) {
    let frames = vocals.len() / HOP;
    let mut power = vec![0.0f64; frames];
    for (frame, chunk) in vocals.chunks_exact(HOP).enumerate() {
        power[frame] = chunk
            .iter()
            .map(|sample| f64::from(*sample) * f64::from(*sample))
            .sum::<f64>()
            / HOP as f64;
    }
    let level: Vec<f64> = (0..frames)
        .map(|index| {
            let mut total = power[index];
            if index > 0 {
                total += power[index - 1];
            }
            if index + 1 < frames {
                total += power[index + 1];
            }
            (total / 3.0).sqrt()
        })
        .collect();
    let floor = 0.12 * percentile(&level, 0.95);
    (level, floor)
}

fn percentile(values: &[f64], part: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.total_cmp(right));
    let rank = part * (sorted.len() - 1) as f64;
    let low = rank.floor() as usize;
    let high = rank.ceil() as usize;
    if low == high {
        return sorted[low];
    }
    sorted[low] + (sorted[high] - sorted[low]) * (rank - low as f64)
}

pub fn onsets(level: &[f64], floor: f64) -> Vec<f64> {
    let mut found = Vec::new();
    if level.len() < 22 {
        return found;
    }
    for index in 6..level.len() - 15 {
        let rising = level[index] > floor && (0..5).all(|back| level[index - 5 + back] < floor);
        let around = &level[index.saturating_sub(8)..(index + 8).min(level.len())];
        let ahead = &level[index..index + 15];
        let valley = level[index] == around.iter().fold(f64::INFINITY, |a, b| a.min(*b))
            && level[index] < 0.45 * ahead.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b))
            && level[index + 3..index + 15]
                .iter()
                .fold(f64::INFINITY, |a, b| a.min(*b))
                > floor;
        if rising || valley {
            found.push(index as f64 * FRAME_S + if rising { 0.0 } else { 2.0 * FRAME_S });
        }
    }
    found
}

pub fn voiced_share(level: &[f64], floor: f64, low: f64, high: f64) -> f64 {
    let start = ((low / FRAME_S) as usize).min(level.len());
    let stop = ((high / FRAME_S) as usize).min(level.len());
    if stop <= start {
        return 0.0;
    }
    let voiced = level[start..stop]
        .iter()
        .filter(|value| **value > floor)
        .count();
    voiced as f64 / (stop - start) as f64
}

pub fn voiced_until(level: &[f64], floor: f64, moment: f64, limit: f64) -> f64 {
    let mut index = (moment / FRAME_S) as usize;
    let stop = ((limit / FRAME_S) as usize).min(level.len());
    let mut quiet = 0usize;
    let mut last = index;
    while index < stop && quiet <= SILENCE_FRAMES {
        if level[index] > floor {
            last = index;
            quiet = 0;
        } else {
            quiet += 1;
        }
        index += 1;
    }
    limit.min(moment.max((last + 1) as f64 * FRAME_S))
}

pub fn hold_notes(aligned: &mut [Vec<TimedWord>], starts: &[f64], level: &[f64], floor: f64) {
    for index in 0..aligned.len() {
        if aligned[index].is_empty() {
            continue;
        }
        let mut stops: Vec<f64> = Vec::new();
        for position in 0..aligned[index].len() - 1 {
            let finish = aligned[index][position].2;
            let following = aligned[index][position + 1].1;
            stops.push(voiced_until(level, floor, finish, following));
        }
        let mut following = None;
        for later in &aligned[index + 1..] {
            if !later.is_empty() {
                following = Some(later[0].1);
                break;
            }
        }
        if index + 1 < starts.len() {
            following = Some(match following {
                None => starts[index + 1],
                Some(value) => value.min(starts[index + 1]),
            });
        }
        let finish = aligned[index].last().map_or(0.0, |word| word.2);
        let limit = match following {
            None => finish + 4.0,
            Some(value) => (value - 0.05).min(finish + 4.0),
        };
        stops.push(voiced_until(level, floor, finish, finish.max(limit)));
        for (position, word) in aligned[index].iter_mut().enumerate() {
            word.2 = stops[position];
        }
    }
}

pub fn located(words: &[TimedWord], start: f64, level: &[f64], floor: f64) -> Option<(f64, f64)> {
    let heard: Vec<&TimedWord> = words.iter().filter(|word| word.3 > 0.0).collect();
    if heard.len() < (words.len() / 2).max(1) {
        return None;
    }
    let first = heard[0].1;
    if first - start > 2.0 && voiced_share(level, floor, start + 0.3, first - 0.3) >= 0.75 {
        return None;
    }
    let last_end = heard
        .iter()
        .fold(f64::NEG_INFINITY, |a, word| a.max(word.2));
    Some((first, last_end - first))
}

pub fn place_words(
    lines: &[SyncLine],
    aligned: &mut [Vec<TimedWord>],
    level: &[f64],
    floor: f64,
) -> Vec<f64> {
    let marks = onsets(level, floor);
    let mut starts: Vec<f64> = lines
        .iter()
        .map(|line| line.start_ms.unwrap_or(0.0) / 1000.0)
        .collect();
    for index in 0..aligned.len() {
        let found = if aligned[index].is_empty() {
            None
        } else {
            located(&aligned[index], starts[index], level, floor)
        };
        let Some((first, span)) = found else {
            aligned[index] = Vec::new();
            continue;
        };
        let earlier: Vec<f64> = marks
            .iter()
            .copied()
            .filter(|mark| first - 0.6 <= *mark && *mark <= first)
            .collect();
        let onset = earlier
            .into_iter()
            .fold(f64::NEG_INFINITY, f64::max)
            .max(first);
        if span / (aligned[index].len() as f64) < MIN_WORD_S {
            aligned[index] = Vec::new();
            if onset - starts[index] > 1.0 {
                starts[index] = onset;
            }
            continue;
        }
        if let Some(word) = aligned[index].first_mut() {
            word.1 = word.1.min(onset);
        }
    }
    starts
}

pub fn line_end(starts: &[f64], lines: &[SyncLine], index: usize) -> f64 {
    if index + 1 < starts.len() {
        starts[index + 1] * 1000.0 - 50.0
    } else {
        line_span(&lines[index], word_count(&lines[index].text)).1
    }
}

pub fn aligned_result(
    lines: &[SyncLine],
    aligned: &[Vec<TimedWord>],
    minimum: f64,
    starts: Option<&[f64]>,
) -> (Vec<OutLine>, f64, bool) {
    let mut output = Vec::new();
    let mut scores = Vec::new();
    let mut instant = 0usize;
    for (index, (line, words)) in lines.iter().zip(aligned).enumerate() {
        let mut timed = Vec::new();
        for word in words {
            if word.2 - word.1 < 0.05 {
                instant += 1;
            }
            scores.push(word.3);
            timed.push(OutWord {
                start_ms: word.1 * 1000.0,
                end_ms: word.2 * 1000.0,
                text: word.0.clone(),
            });
        }
        if timed.is_empty() && starts.is_none() {
            continue;
        }
        let mut start = timed.first().map_or(0.0, |word| word.start_ms);
        if let Some(values) = starts {
            start = if timed.is_empty() {
                values[index] * 1000.0
            } else {
                start.min(values[index] * 1000.0)
            };
        }
        let end = match timed.last() {
            Some(word) => word.end_ms,
            None => starts.map_or(0.0, |values| line_end(values, lines, index)),
        };
        output.push(OutLine {
            start_ms: start,
            end_ms: end,
            text: line.text.clone(),
            words: timed,
        });
    }
    let total = scores.len().max(1);
    let score = scores.iter().sum::<f64>() / total as f64;
    let good =
        score >= minimum && instant as f64 / total as f64 <= 0.2 && output.len() == lines.len();
    (output, score, good)
}

pub fn ctc_finish(
    vocals: &[f32],
    lines: &[SyncLine],
    aligned: &mut [Vec<TimedWord>],
) -> (Vec<OutLine>, f64, bool) {
    let (level, floor) = envelope(vocals);
    let (_, score, good) = aligned_result(lines, aligned, 0.5, None);
    let starts = place_words(lines, aligned, &level, floor);
    hold_notes(aligned, &starts, &level, floor);
    let (output, _, _) = aligned_result(lines, aligned, 0.0, Some(&starts));
    (output, score, good)
}

pub fn whisper_finish(
    vocals: &[f32],
    lines: &[SyncLine],
    aligned: &mut [Vec<TimedWord>],
) -> (Vec<OutLine>, f64, bool) {
    let (level, floor) = envelope(vocals);
    let (_, score, good) = aligned_result(lines, aligned, 0.35, None);
    hold_notes(aligned, &[], &level, floor);
    let (output, _, _) = aligned_result(lines, aligned, 0.0, None);
    (output, score, good)
}

pub fn tokens(lines: &[SyncLine]) -> Vec<Token> {
    let mut flat = Vec::new();
    for (line_index, line) in lines.iter().enumerate() {
        for word in line.text.split_whitespace() {
            flat.push(Token {
                line: line_index,
                text: word.to_string(),
                key: norm(word),
                start_ms: None,
                end_ms: None,
            });
        }
    }
    flat
}

pub fn candidates(
    line: &SyncLine,
    count: usize,
    heard: &[Heard],
    cursor: usize,
    synced: bool,
) -> Vec<usize> {
    if synced {
        let (start, end) = line_span(line, count);
        let low = start - WINDOW_MS;
        let high = end + WINDOW_MS;
        return (cursor..heard.len())
            .filter(|index| low <= heard[*index].start_ms && heard[*index].start_ms <= high)
            .collect();
    }
    (cursor..(cursor + count * 3 + 12).min(heard.len())).collect()
}

fn longest_words(
    a: &[String],
    b: &[String],
    alo: usize,
    ahi: usize,
    blo: usize,
    bhi: usize,
) -> (usize, usize, usize) {
    let mut best = (alo, blo, 0usize);
    let mut previous = vec![0usize; bhi - blo];
    for (offset, left) in a[alo..ahi].iter().enumerate() {
        let i = alo + offset;
        let mut current = vec![0usize; bhi - blo];
        for (inner, right) in b[blo..bhi].iter().enumerate() {
            let j = blo + inner;
            if left == right {
                let size = if j > blo {
                    previous[j - blo - 1] + 1
                } else {
                    1
                };
                current[j - blo] = size;
                if size > best.2 {
                    best = (i + 1 - size, j + 1 - size, size);
                }
            }
        }
        previous = current;
    }
    best
}

fn blocks_words(a: &[String], b: &[String]) -> Vec<(usize, usize, usize)> {
    let mut queue = vec![(0usize, a.len(), 0usize, b.len())];
    let mut blocks = Vec::new();
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, size) = longest_words(a, b, alo, ahi, blo, bhi);
        if size > 0 {
            blocks.push((i, j, size));
            if alo < i && blo < j {
                queue.push((alo, i, blo, j));
            }
            if i + size < ahi && j + size < bhi {
                queue.push((i + size, ahi, j + size, bhi));
            }
        }
    }
    blocks.sort();
    let mut merged: Vec<(usize, usize, usize)> = Vec::new();
    for block in blocks {
        if let Some(last) = merged.last_mut() {
            let (li, lj, ls): &mut (usize, usize, usize) = last;
            if *li + *ls == block.0 && *lj + *ls == block.1 {
                *ls += block.2;
                continue;
            }
        }
        merged.push(block);
    }
    merged.push((a.len(), b.len(), 0));
    merged
}

fn opcodes(a: &[String], b: &[String]) -> Vec<(String, usize, usize, usize, usize)> {
    let mut codes = Vec::new();
    let mut i = 0usize;
    let mut j = 0usize;
    for (ai, bj, size) in blocks_words(a, b) {
        if i < ai && j < bj {
            codes.push(("replace".to_string(), i, ai, j, bj));
        } else if i < ai {
            codes.push(("delete".to_string(), i, ai, j, j));
        } else if j < bj {
            codes.push(("insert".to_string(), i, i, j, bj));
        }
        if size > 0 {
            codes.push(("equal".to_string(), ai, ai + size, bj, bj + size));
        }
        i = ai + size;
        j = bj + size;
    }
    codes
}

pub fn pair_words(words: &[Token], keys: &[String]) -> Vec<(usize, usize)> {
    let owned: Vec<String> = words.iter().map(|word| word.key.clone()).collect();
    let mut pairs = Vec::new();
    for (tag, a_start, a_end, b_start, _) in opcodes(&owned, keys) {
        if tag != "equal" && tag != "replace" {
            continue;
        }
        let span = (a_end - a_start).min(keys.len().saturating_sub(b_start));
        for offset in 0..span {
            let left = &owned[a_start + offset];
            let right = &keys[b_start + offset];
            if tag == "equal" || similar(left, right) {
                pairs.push((a_start + offset, b_start + offset));
            }
        }
    }
    pairs
}

pub fn match_words(lines: &[SyncLine], flat: &mut [Token], heard: &[Heard], synced: bool) -> f64 {
    let mut matched = 0usize;
    let mut cursor = 0usize;
    for (line_index, line) in lines.iter().enumerate() {
        let words: Vec<usize> = (0..flat.len())
            .filter(|index| flat[*index].line == line_index)
            .collect();
        let pool = if words.is_empty() {
            Vec::new()
        } else {
            candidates(line, words.len(), heard, cursor, synced)
        };
        if pool.is_empty() {
            continue;
        }
        let keys: Vec<String> = pool.iter().map(|index| heard[*index].key.clone()).collect();
        let owned: Vec<Token> = words.iter().map(|index| flat[*index].clone()).collect();
        let pairs = pair_words(&owned, &keys);
        for (word_index, pool_index) in &pairs {
            let heard_word = &heard[pool[*pool_index]];
            flat[words[*word_index]].start_ms = Some(heard_word.start_ms);
            flat[words[*word_index]].end_ms = Some(heard_word.end_ms);
        }
        matched += pairs.len();
        if let Some((_, last)) = pairs.last() {
            cursor = pool[*last] + 1;
        }
    }
    matched as f64 / flat.len().max(1) as f64
}

pub fn spread(lines: &[SyncLine], flat: &mut [Token]) {
    for (line_index, line) in lines.iter().enumerate() {
        let words: Vec<usize> = (0..flat.len())
            .filter(|index| flat[*index].line == line_index)
            .collect();
        if words.is_empty() || words.iter().any(|index| flat[*index].start_ms.is_some()) {
            continue;
        }
        let (start, end) = line_span(line, words.len());
        let step = (end - start) / words.len() as f64;
        for (position, index) in words.iter().enumerate() {
            let begin = start + step * position as f64;
            flat[*index].start_ms = Some(begin);
            flat[*index].end_ms = Some(begin + step * 0.9);
        }
    }
}

pub fn fill_gaps(flat: &mut [Token]) -> bool {
    let known: Vec<usize> = (0..flat.len())
        .filter(|index| flat[*index].start_ms.is_some())
        .collect();
    if known.is_empty() {
        return false;
    }
    for index in 0..flat.len() {
        if flat[index].start_ms.is_some() {
            continue;
        }
        let before = known
            .iter()
            .copied()
            .filter(|candidate| *candidate < index)
            .max();
        let after = known
            .iter()
            .copied()
            .filter(|candidate| *candidate > index)
            .min();
        let start = match (before, after) {
            (None, Some(anchor)) => {
                let steps = anchor - index;
                (flat[anchor].start_ms.unwrap_or(0.0) - steps as f64 * 320.0).max(0.0)
            }
            (Some(anchor), None) => {
                let steps = index - anchor;
                flat[anchor].end_ms.unwrap_or(0.0) + (steps as f64 - 1.0) * 320.0
            }
            (Some(before_index), Some(after_index)) => {
                let low = flat[before_index].end_ms.unwrap_or(0.0);
                let high = flat[after_index].start_ms.unwrap_or(0.0);
                let span = after_index - before_index;
                low + (high - low) * (index - before_index - 1) as f64
                    / (span.saturating_sub(1)).max(1) as f64
            }
            (None, None) => 0.0,
        };
        flat[index].start_ms = Some(start);
        flat[index].end_ms = Some(start + 280.0);
    }
    for index in 1..flat.len() {
        let previous = flat[index - 1].start_ms.unwrap_or(0.0);
        if let Some(start) = flat[index].start_ms {
            flat[index].start_ms = Some(start.max(previous));
        }
    }
    for index in 0..flat.len().saturating_sub(1) {
        let following = flat[index + 1].start_ms.unwrap_or(0.0);
        if flat[index].end_ms.unwrap_or(0.0) > following {
            let start = flat[index].start_ms.unwrap_or(0.0);
            flat[index].end_ms = Some((start + 60.0).max(following));
        }
    }
    true
}

pub fn build(lines: &[SyncLine], flat: &[Token]) -> Vec<OutLine> {
    let mut result = Vec::new();
    for (line_index, line) in lines.iter().enumerate() {
        let words: Vec<&Token> = flat
            .iter()
            .filter(|token| token.line == line_index)
            .collect();
        if words.is_empty() {
            continue;
        }
        result.push(OutLine {
            start_ms: words.first().and_then(|word| word.start_ms).unwrap_or(0.0),
            end_ms: words.last().and_then(|word| word.end_ms).unwrap_or(0.0),
            text: line.text.clone(),
            words: words
                .iter()
                .map(|word| OutWord {
                    start_ms: word.start_ms.unwrap_or(0.0),
                    end_ms: word.end_ms.unwrap_or(0.0),
                    text: word.text.clone(),
                })
                .collect(),
        });
    }
    result
}

pub fn fallback_result(
    lines: &[SyncLine],
    heard: &[Heard],
    synced: bool,
) -> Option<(Vec<OutLine>, f64)> {
    let mut flat = tokens(lines);
    let ratio = match_words(lines, &mut flat, heard, synced);
    if synced {
        spread(lines, &mut flat);
    }
    if !fill_gaps(&mut flat) {
        return None;
    }
    Some((build(lines, &flat), ratio))
}

pub fn read_lines(text: &str) -> Result<(Vec<SyncLine>, bool), serde_json::Error> {
    let data: serde_json::Value = serde_json::from_str(text)?;
    let mut lines = Vec::new();
    for line in data
        .get("lines")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default()
    {
        let words = line
            .get("text")
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .trim();
        if words.is_empty() {
            continue;
        }
        lines.push(SyncLine {
            text: words.to_string(),
            start_ms: line.get("startMs").and_then(|value| value.as_f64()),
            end_ms: line.get("endMs").and_then(|value| value.as_f64()),
        });
    }
    let synced = data
        .get("synced")
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
        && lines.iter().all(|line| line.start_ms.is_some());
    Ok((lines, synced))
}

pub fn emit(lines: Vec<OutLine>, good: bool, ratio: f64) -> String {
    let payload = EmitPayload {
        lines,
        verdict: if good { "ok" } else { "dudosa" }.to_string(),
        ratio,
    };
    format!(
        "result:{}",
        serde_json::to_string(&payload).unwrap_or_default()
    )
}

pub fn forced_align_path(emission: &[Vec<f64>], targets: &[u32]) -> Vec<u32> {
    let frames = emission.len();
    let mut extended = vec![0u32];
    for token in targets {
        extended.push(*token);
        extended.push(0);
    }
    let states = extended.len();
    let mut previous = vec![f64::NEG_INFINITY; states];
    let mut back = vec![vec![0u8; states]; frames];
    previous[0] = emission[0][extended[0] as usize];
    if states > 1 {
        previous[1] = emission[0][extended[1] as usize];
    }
    for time in 1..frames {
        let mut current = vec![f64::NEG_INFINITY; states];
        for state in 0..states {
            let mut best = previous[state];
            let mut step = 0u8;
            if state > 0 && previous[state - 1] > best {
                best = previous[state - 1];
                step = 1;
            }
            let skip = state > 1 && extended[state] != 0 && extended[state] != extended[state - 2];
            if skip && previous[state - 2] > best {
                best = previous[state - 2];
                step = 2;
            }
            current[state] = emission[time][extended[state] as usize] + best;
            back[time][state] = step;
        }
        previous = current;
    }
    let mut end = states - 1;
    if states > 1 && previous[states - 2] > previous[states - 1] {
        end = states - 2;
    }
    let mut path = vec![0u32; frames];
    let mut state = end;
    for time in (0..frames).rev() {
        path[time] = extended[state];
        state = state.saturating_sub(back[time][state] as usize);
    }
    path
}

pub fn merge_spans(emission: &[Vec<f64>], path: &[u32]) -> Vec<(u32, usize, usize, f64)> {
    let mut spans = Vec::new();
    let mut index = 0usize;
    while index < path.len() {
        let token = path[index];
        let mut end = index + 1;
        while end < path.len() && path[end] == token {
            end += 1;
        }
        if token != 0 {
            let score = emission[index..end]
                .iter()
                .map(|frame| frame[token as usize])
                .sum::<f64>()
                / (end - index) as f64;
            spans.push((token, index, end, score));
        }
        index = end;
    }
    spans
}

pub fn ctc_align(emission: &[Vec<f64>], words: &[Vec<u32>], frame_s: f64) -> Vec<(f64, f64)> {
    let flat: Vec<u32> = words.iter().flatten().copied().collect();
    let path = forced_align_path(emission, &flat);
    let spans = merge_spans(emission, &path);
    let mut result = Vec::new();
    let mut cursor = 0usize;
    for word in words {
        let mut start = None;
        let mut end = None;
        for _ in word {
            if cursor < spans.len() {
                if start.is_none() {
                    start = Some(spans[cursor].1);
                }
                end = Some(spans[cursor].2);
                cursor += 1;
            }
        }
        result.push((
            start.map_or(0.0, |value| value as f64 * frame_s),
            end.map_or(0.0, |value| value as f64 * frame_s),
        ));
    }
    result
}

pub fn token_id(letter: char) -> Option<u32> {
    match letter {
        '-' => Some(0),
        'a' => Some(1),
        'i' => Some(2),
        'e' => Some(3),
        'n' => Some(4),
        'o' => Some(5),
        'u' => Some(6),
        't' => Some(7),
        's' => Some(8),
        'r' => Some(9),
        'm' => Some(10),
        'k' => Some(11),
        'l' => Some(12),
        'd' => Some(13),
        'g' => Some(14),
        'h' => Some(15),
        'y' => Some(16),
        'b' => Some(17),
        'p' => Some(18),
        'w' => Some(19),
        'c' => Some(20),
        'v' => Some(21),
        'j' => Some(22),
        'z' => Some(23),
        'f' => Some(24),
        '\'' => Some(25),
        'q' => Some(26),
        'x' => Some(27),
        '*' => Some(28),
        _ => None,
    }
}

pub fn token_ids(word: &str) -> Vec<u32> {
    word.chars().filter_map(token_id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, start: Option<f64>, end: Option<f64>) -> SyncLine {
        SyncLine {
            text: text.to_string(),
            start_ms: start,
            end_ms: end,
        }
    }

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-6
    }

    fn vocals() -> Vec<f32> {
        let mut samples = vec![0f32; 16_000 * 6];
        for (index, sample) in samples.iter_mut().enumerate().skip(16_000) {
            let time = index as f32 / 16_000.0;
            *sample = 0.5 * (2.0 * std::f32::consts::PI * 220.0 * time).sin();
        }
        samples
    }

    #[test]
    fn norm_matches_golden() {
        let cases = [
            ("Hola,  MUNDO!", "holamundo"),
            ("don't stop", "don'tstop"),
            ("\u{2019}quoted\u{2019}", "quoted"),
            ("a_b c-d", "a_bcd"),
            ("'''", ""),
            ("¡Baila!", "baila"),
        ];
        for (input, expected) in cases {
            assert_eq!(norm(input), expected, "{input}");
        }
        assert_eq!(norm("corazón"), "corazón");
    }

    #[test]
    fn clean_matches_golden() {
        let cases = [
            ("Hola", "hola"),
            ("corazón", "corazon"),
            ("don't", "don't"),
            ("ÁRBOL", "arbol"),
            ("naïve", "naive"),
            ("¿Qué?", "que"),
        ];
        for (input, expected) in cases {
            assert_eq!(clean(input), expected, "{input}");
        }
    }

    #[test]
    fn similar_matches_golden() {
        assert!(similar("amor", "amor"));
        assert!(similar("amor", "amor!"));
        assert!(similar("casa", "caza"));
        assert!(!similar("sol", "mar"));
        assert!(!similar("", "x"));
        assert!((ratio("casa", "caza") - 0.75).abs() < 1e-12);
    }

    #[test]
    fn spans_and_windows_match_golden() {
        let lines = vec![
            line("hola mi amor", Some(1000.0), Some(3000.0)),
            line("baila conmigo", Some(5000.0), None),
            line("sol", Some(9000.0), Some(9500.0)),
        ];
        assert_eq!(line_span(&lines[0], 3), (1000.0, 3000.0));
        assert_eq!(line_span(&lines[1], 2), (5000.0, 5640.0));
        assert!(close(line_window(&lines, 0).0, 0.6) && close(line_window(&lines, 0).1, 5.3));
        assert!(close(line_window(&lines, 1).0, 4.6) && close(line_window(&lines, 1).1, 9.3));
        assert!(close(line_window(&lines, 2).0, 8.6) && close(line_window(&lines, 2).1, 9.8));
    }

    #[test]
    fn envelope_onsets_and_voicing_match_golden() {
        let (level, floor) = envelope(&vocals());
        assert_eq!(level.len(), 300);
        assert!((floor - 0.04263455478490781).abs() < 1e-6, "{floor}");
        let expected = [
            0.0, 0.205759, 0.289236, 0.352761, 0.355083, 0.355083, 0.355083, 0.355083,
        ];
        for (position, frame) in [0usize, 49, 50, 51, 100, 150, 200, 250].iter().enumerate() {
            assert!(
                (level[*frame] - expected[position]).abs() < 1e-4,
                "{} {}",
                frame,
                level[*frame]
            );
        }
        let marks = onsets(&level, floor);
        assert_eq!(marks.len(), 4);
        assert!(close(marks[0], 0.96) && close(marks[1], 0.98) && close(marks[3], 0.98));
        assert!((voiced_share(&level, floor, 0.0, 1.0) - 0.02).abs() < 1e-9);
        assert!((voiced_share(&level, floor, 1.0, 2.0) - 1.0).abs() < 1e-9);
        assert!(close(voiced_until(&level, floor, 0.5, 3.0), 0.52));
        assert!(close(voiced_until(&level, floor, 1.0, 5.0), 5.0));
        assert!(close(voiced_until(&level, floor, 2.0, 6.0), 6.0));
        assert!(close(voiced_until(&level, floor, 2.5, 3.0), 3.0));
    }

    #[test]
    fn hold_notes_matches_golden() {
        let (level, floor) = envelope(&vocals());
        let mut aligned: Vec<Vec<TimedWord>> = vec![
            vec![
                ("hola".to_string(), 1.0, 1.4, 1.0),
                ("mi".to_string(), 1.4, 1.7, 1.0),
                ("amor".to_string(), 1.7, 2.0, 1.0),
            ],
            vec![
                ("baila".to_string(), 2.5, 3.0, 0.0),
                ("conmigo".to_string(), 3.0, 4.0, 1.0),
            ],
            vec![("sol".to_string(), 5.0, 5.2, 1.0)],
        ];
        hold_notes(&mut aligned, &[1.0, 4.5, 5.0], &level, floor);
        assert!(close(aligned[0][2].2, 2.44));
        assert!(close(aligned[1][1].2, 4.94));
        assert!(close(aligned[2][0].2, 6.0));
    }

    #[test]
    fn locate_and_place_match_golden() {
        let (level, floor) = envelope(&vocals());
        let aligned: Vec<Vec<TimedWord>> = vec![
            vec![
                ("hola".to_string(), 0.9, 1.2, 1.0),
                ("mi".to_string(), 1.2, 1.5, 1.0),
                ("amor".to_string(), 1.5, 1.9, 1.0),
            ],
            vec![
                ("baila".to_string(), 2.6, 3.0, 1.0),
                ("conmigo".to_string(), 3.0, 4.5, 1.0),
            ],
            vec![
                ("sol".to_string(), 5.1, 5.4, 1.0),
                ("y".to_string(), 5.4, 5.5, 1.0),
                ("mar".to_string(), 5.5, 5.9, 1.0),
            ],
        ];
        let found = located(&aligned[0], 1.0, &level, floor).expect("found");
        assert!(close(found.0, 0.9) && close(found.1, 1.0));
        let lines = vec![
            line("hola mi amor", Some(1000.0), Some(3000.0)),
            line("baila conmigo", Some(2000.0), Some(4000.0)),
            line("sol y mar", Some(5000.0), Some(6000.0)),
        ];
        let mut placed = aligned.clone();
        let starts = place_words(&lines, &mut placed, &level, floor);
        assert_eq!(starts, vec![1.0, 2.0, 5.0]);
        assert_eq!(placed, aligned);
    }

    #[test]
    fn aligned_result_matches_golden() {
        let lines = vec![
            line("hola mi amor", Some(1000.0), Some(3000.0)),
            line("baila conmigo", Some(2000.0), Some(4000.0)),
            line("sol y mar", Some(5000.0), Some(6000.0)),
        ];
        let aligned: Vec<Vec<TimedWord>> = vec![
            vec![
                ("hola".to_string(), 0.9, 1.2, 1.0),
                ("mi".to_string(), 1.2, 1.5, 1.0),
                ("amor".to_string(), 1.5, 1.9, 1.0),
            ],
            vec![
                ("baila".to_string(), 2.6, 3.0, 1.0),
                ("conmigo".to_string(), 3.0, 4.5, 1.0),
            ],
            vec![
                ("sol".to_string(), 5.1, 5.4, 1.0),
                ("y".to_string(), 5.4, 5.5, 1.0),
                ("mar".to_string(), 5.5, 5.9, 1.0),
            ],
        ];
        let (output, score, good) = aligned_result(&lines, &aligned, 0.5, None);
        assert!(good && close(score, 1.0));
        assert_eq!(output[0].start_ms, 900.0);
        assert_eq!(output[1].end_ms, 4500.0);
        let (with_starts, _, _) = aligned_result(&lines, &aligned, 0.0, Some(&[1.0, 2.0, 5.0]));
        assert_eq!(with_starts[1].start_ms, 2000.0);
        assert_eq!(with_starts[2].start_ms, 5000.0);
        let empty: Vec<Vec<TimedWord>> = vec![Vec::new(), Vec::new(), Vec::new()];
        let (kept, _, _) = aligned_result(&lines, &empty, 0.0, Some(&[1.0, 2.0, 5.0]));
        assert_eq!(kept.len(), 3);
        assert_eq!(kept[0].start_ms, 1000.0);
        let (skipped, _, _) = aligned_result(&lines, &empty, 0.0, None);
        assert!(skipped.is_empty());
    }

    #[test]
    fn tokens_candidates_and_pairs_match_golden() {
        let lines = vec![
            line("hola mi amor", Some(1000.0), Some(3000.0)),
            line("baila conmigo", Some(2000.0), Some(4000.0)),
            line("sol y mar", Some(5000.0), Some(6000.0)),
        ];
        let flat = tokens(&lines);
        assert_eq!(flat.len(), 8);
        assert_eq!(flat[0].text, "hola");
        assert_eq!(flat[7].text, "mar");
        let heard = vec![
            Heard {
                key: "hola".to_string(),
                start_ms: 900.0,
                end_ms: 1200.0,
            },
            Heard {
                key: "amor".to_string(),
                start_ms: 1500.0,
                end_ms: 1900.0,
            },
            Heard {
                key: "baila".to_string(),
                start_ms: 2600.0,
                end_ms: 3000.0,
            },
            Heard {
                key: "conmigo".to_string(),
                start_ms: 3000.0,
                end_ms: 4500.0,
            },
            Heard {
                key: "sol".to_string(),
                start_ms: 5100.0,
                end_ms: 5400.0,
            },
            Heard {
                key: "mar".to_string(),
                start_ms: 5500.0,
                end_ms: 5900.0,
            },
        ];
        assert_eq!(
            candidates(&lines[2], 3, &heard, 0, true),
            vec![1, 2, 3, 4, 5]
        );
        let words: Vec<Token> = ["hola", "mi", "amor"]
            .iter()
            .enumerate()
            .map(|(index, key)| Token {
                line: index,
                text: key.to_string(),
                key: key.to_string(),
                start_ms: None,
                end_ms: None,
            })
            .collect();
        assert_eq!(
            pair_words(&words, &["hola".to_string(), "amor".to_string()]),
            vec![(0, 0), (2, 1)]
        );
    }

    #[test]
    fn match_spread_and_fill_match_golden() {
        let lines = vec![
            line("hola mi amor", Some(1000.0), Some(3000.0)),
            line("baila conmigo", Some(2000.0), Some(4000.0)),
            line("sol y mar", Some(5000.0), Some(6000.0)),
        ];
        let heard = vec![
            Heard {
                key: "hola".to_string(),
                start_ms: 900.0,
                end_ms: 1200.0,
            },
            Heard {
                key: "amor".to_string(),
                start_ms: 1500.0,
                end_ms: 1900.0,
            },
            Heard {
                key: "baila".to_string(),
                start_ms: 2600.0,
                end_ms: 3000.0,
            },
            Heard {
                key: "conmigo".to_string(),
                start_ms: 3000.0,
                end_ms: 4500.0,
            },
            Heard {
                key: "sol".to_string(),
                start_ms: 5100.0,
                end_ms: 5400.0,
            },
            Heard {
                key: "mar".to_string(),
                start_ms: 5500.0,
                end_ms: 5900.0,
            },
        ];
        let mut flat = tokens(&lines);
        let ratio = match_words(&lines, &mut flat, &heard, true);
        assert!((ratio - 0.75).abs() < 1e-12, "{ratio}");
        assert_eq!(flat[0].start_ms, Some(900.0));
        assert_eq!(flat[1].start_ms, None);
        let mut spread_flat = tokens(&lines);
        spread(&lines, &mut spread_flat);
        assert_eq!(spread_flat[0].start_ms, Some(1000.0));
        assert!((spread_flat[1].start_ms.unwrap() - 1666.6666666666665).abs() < 1e-9);
        let heard_few = vec![
            Heard {
                key: "hola".to_string(),
                start_ms: 1000.0,
                end_ms: 1400.0,
            },
            Heard {
                key: "baila".to_string(),
                start_ms: 5000.0,
                end_ms: 5400.0,
            },
        ];
        let mut gaps = tokens(&lines);
        let _ = match_words(&lines, &mut gaps, &heard_few, false);
        assert!(fill_gaps(&mut gaps));
        assert_eq!(gaps[1].start_ms, Some(1400.0));
        assert_eq!(gaps[2].start_ms, Some(3200.0));
        assert_eq!(gaps[7].start_ms, Some(6360.0));
        assert!(!fill_gaps(&mut tokens(&lines)));
    }

    #[test]
    fn build_and_fallback_match_golden() {
        let lines = vec![
            line("hola mi amor", Some(1000.0), Some(3000.0)),
            line("baila conmigo", Some(2000.0), Some(4000.0)),
            line("sol y mar", Some(5000.0), Some(6000.0)),
        ];
        let heard_few = vec![
            Heard {
                key: "hola".to_string(),
                start_ms: 1000.0,
                end_ms: 1400.0,
            },
            Heard {
                key: "baila".to_string(),
                start_ms: 5000.0,
                end_ms: 5400.0,
            },
        ];
        let (output, ratio) = fallback_result(&lines, &heard_few, false).expect("fallback");
        assert!((ratio - 0.25).abs() < 1e-12, "{ratio}");
        assert_eq!(output[0].start_ms, 1000.0);
        assert_eq!(output[0].end_ms, 3480.0);
        assert_eq!(output[1].words[1].text, "conmigo");
        assert!(fallback_result(&lines, &[], false).is_none());
    }

    #[test]
    fn forced_align_matches_torchaudio_golden() {
        let mut emission = vec![vec![-4.0f64; 4]; 10];
        let peaks = [0u32, 1, 1, 0, 2, 2, 0, 0, 1, 0];
        for (time, token) in peaks.iter().enumerate() {
            emission[time][*token as usize] = 0.0;
        }
        let path = forced_align_path(&emission, &[1, 2]);
        assert_eq!(path, vec![0, 1, 1, 0, 2, 2, 0, 0, 0, 0]);
        let spans = merge_spans(&emission, &path);
        assert_eq!(spans.len(), 2);
        assert_eq!((spans[0].0, spans[0].1, spans[0].2), (1, 1, 3));
        assert_eq!((spans[1].0, spans[1].1, spans[1].2), (2, 4, 6));
    }

    #[test]
    fn ctc_align_groups_spans_per_word() {
        let mut emission = vec![vec![-4.0f64; 29]; 12];
        let peaks = [0u32, 1, 1, 0, 2, 0, 0, 5, 5, 0, 0, 0];
        for (time, token) in peaks.iter().enumerate() {
            emission[time][*token as usize] = 0.0;
        }
        let aligned = ctc_align(&emission, &[vec![1, 2], vec![5]], 0.02);
        assert_eq!(aligned.len(), 2);
        assert!(close(aligned[0].0, 0.02) && close(aligned[0].1, 0.10));
        assert!(close(aligned[1].0, 0.14) && close(aligned[1].1, 0.18));
    }

    #[test]
    fn tokenizer_matches_torchaudio_dictionary() {
        assert_eq!(token_ids("hola"), vec![15, 5, 12, 1]);
        assert_eq!(token_ids("*"), vec![28]);
        assert!(token_id('0').is_none());
    }

    #[test]
    fn read_lines_and_emit_match_golden() {
        let payload = r#"{"synced":true,"lines":[{"text":"  hola  ","startMs":1000.0,"endMs":2000.0},{"text":"","startMs":1,"endMs":2},{"text":"sol","startMs":null,"endMs":null}]}"#;
        let (lines, synced) = read_lines(payload).expect("lines");
        assert!(!synced);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "hola");
        assert_eq!(lines[1].start_ms, None);
        let text = emit(
            vec![OutLine {
                start_ms: 900.0,
                end_ms: 1900.0,
                text: "hola".to_string(),
                words: vec![OutWord {
                    start_ms: 900.0,
                    end_ms: 1200.0,
                    text: "hola".to_string(),
                }],
            }],
            true,
            1.0,
        );
        assert!(text.starts_with("result:"));
        assert!(text.contains("\"verdict\":\"ok\""));
        assert!(text.contains("\"startMs\":900.0"));
        assert!(emit(Vec::new(), false, 0.0).contains("\"verdict\":\"dudosa\""));
    }
}
