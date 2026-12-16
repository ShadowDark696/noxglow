use crate::contract::{LyricLine, LyricSyllable, LyricWord, Lyrics};

pub fn parse_line_word(text: &str, source: &str, relative: bool) -> Option<Lyrics> {
    let mut lines = Vec::new();
    for raw in text.lines() {
        let Some(rest) = raw.trim().strip_prefix('[') else {
            continue;
        };
        let Some((head, body)) = rest.split_once(']') else {
            continue;
        };
        let Some((start, length)) = head.split_once(',') else {
            continue;
        };
        let (Ok(line_start), Ok(line_length)) =
            (start.trim().parse::<u64>(), length.trim().parse::<u64>())
        else {
            continue;
        };
        let words = merge(word_parts(body, if relative { line_start } else { 0 }));
        if words.is_empty() {
            continue;
        }
        lines.push(LyricLine {
            start_ms: line_start,
            end_ms: line_start + line_length,
            text: join(&words),
            words: Some(words),
            agent: None,
            background: None,
        });
    }
    finish(lines, source)
}

fn word_parts(body: &str, offset: u64) -> Vec<LyricWord> {
    let mut words = Vec::new();
    let mut rest = body;
    while let Some(open) = rest.find(['(', '<']) {
        let close_char = if rest[open..].starts_with('(') {
            ')'
        } else {
            '>'
        };
        let Some(close) = rest[open..].find(close_char) else {
            break;
        };
        let stamp = &rest[open + 1..open + close];
        let after = &rest[open + close + 1..];
        let next = after.find(['(', '<']).unwrap_or(after.len());
        let text = &after[..next];
        let numbers: Vec<u64> = stamp
            .split(',')
            .filter_map(|value| value.trim().parse().ok())
            .collect();
        if numbers.len() >= 2 && !text.trim().is_empty() {
            let start_ms = numbers[0] + offset;
            words.push(LyricWord {
                start_ms,
                end_ms: start_ms + numbers[1],
                text: text.to_string(),
                syllables: None,
            });
        }
        rest = &after[next..];
    }
    words
}

pub fn parse_ttml(ttml: &str, source: &str) -> Option<Lyrics> {
    let word_timed = ttml.contains("itunes:timing=\"Word\"");
    let mut lines = Vec::new();
    let mut rest = ttml;
    while let Some(open) = rest.find("<p ") {
        let after = &rest[open..];
        let (Some(tag_end), Some(close)) = (after.find('>'), after.find("</p>")) else {
            break;
        };
        let attrs = &after[..tag_end];
        let body = &after[tag_end + 1..close];
        rest = &after[close + 4..];
        let Some(start_ms) = attr_time(attrs, "begin") else {
            continue;
        };
        let (lead, backing) = split_background(body);
        let words = if word_timed {
            merge(spans(&lead))
        } else {
            Vec::new()
        };
        let background = if word_timed {
            let mut parts = spans(&backing);
            unwrap_parens(&mut parts);
            merge(parts)
        } else {
            Vec::new()
        };
        let text = if words.is_empty() {
            collapse(&decode(&strip_tags(&lead)))
        } else {
            join(&words)
        };
        if text.is_empty() {
            continue;
        }
        let end_ms = attr_time(attrs, "end")
            .or_else(|| words.last().map(|word| word.end_ms))
            .unwrap_or(start_ms);
        lines.push(LyricLine {
            start_ms,
            end_ms,
            text,
            words: (!words.is_empty()).then_some(words),
            agent: attr(attrs, "ttm:agent").map(str::to_string),
            background: (!background.is_empty()).then_some(background),
        });
    }
    finish(lines, source)
}

fn spans(body: &str) -> Vec<LyricWord> {
    let mut words = Vec::new();
    let mut rest = body;
    while let Some(open) = rest.find("<span") {
        let after = &rest[open..];
        let (Some(tag_end), Some(close)) = (after.find('>'), after.find("</span>")) else {
            break;
        };
        let attrs = &after[..tag_end];
        let inner = &after[tag_end + 1..close];
        rest = &after[close + 7..];
        if inner.contains('<') || inner.trim().is_empty() {
            continue;
        }
        let (Some(start_ms), Some(end_ms)) = (attr_time(attrs, "begin"), attr_time(attrs, "end"))
        else {
            continue;
        };
        let mut text = decode(inner).trim().to_string();
        if !rest.starts_with("<span") {
            text.push(' ');
        }
        words.push(LyricWord {
            start_ms,
            end_ms,
            text,
            syllables: None,
        });
    }
    words
}

fn unwrap_parens(parts: &mut Vec<LyricWord>) {
    if let Some(first) = parts.first_mut() {
        first.text = first.text.replacen('(', "", 1);
    }
    if let Some(last) = parts.last_mut() {
        if let Some(index) = last.text.rfind(')') {
            last.text.remove(index);
        }
    }
    parts.retain(|part| !part.text.trim().is_empty());
}

fn split_background(body: &str) -> (String, String) {
    let mut out = String::new();
    let mut backing = String::new();
    let mut rest = body;
    while let Some(index) = rest.find("ttm:role=\"x-bg\"") {
        let Some(open) = rest[..index].rfind("<span") else {
            break;
        };
        out.push_str(&rest[..open]);
        let mut depth = 0usize;
        let mut cursor = open;
        let mut end = rest.len();
        loop {
            let next_open = rest[cursor..].find("<span").map(|i| i + cursor);
            let Some(next_close) = rest[cursor..].find("</span>").map(|i| i + cursor) else {
                break;
            };
            match next_open {
                Some(o) if o < next_close => {
                    depth += 1;
                    cursor = o + 5;
                }
                _ => {
                    depth = depth.saturating_sub(1);
                    cursor = next_close + 7;
                    if depth == 0 {
                        end = cursor;
                        break;
                    }
                }
            }
        }
        if let Some(tag_end) = rest[open..end].find('>') {
            let inner_start = open + tag_end + 1;
            let inner_end = end.saturating_sub(7).max(inner_start);
            if !backing.is_empty() {
                backing.push(' ');
            }
            backing.push_str(&rest[inner_start..inner_end]);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    (out, backing)
}

fn attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let start = attrs.find(&key)? + key.len();
    let end = attrs[start..].find('"')? + start;
    Some(&attrs[start..end])
}

fn attr_time(attrs: &str, name: &str) -> Option<u64> {
    let value = attr(attrs, name)?.trim().trim_end_matches('s');
    let mut total = 0f64;
    for part in value.split(':') {
        total = total * 60.0 + part.parse::<f64>().ok()?;
    }
    Some((total * 1000.0).round() as u64)
}

fn strip_tags(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for ch in text.chars() {
        match ch {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(ch),
            _ => {}
        }
    }
    out
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn join(words: &[LyricWord]) -> String {
    words
        .iter()
        .map(|word| word.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn merge(parts: Vec<LyricWord>) -> Vec<LyricWord> {
    let mut words: Vec<LyricWord> = Vec::new();
    let mut open = false;
    for part in parts {
        let starts_word = part.text.starts_with(char::is_whitespace);
        let ends_word = part.text.ends_with(char::is_whitespace);
        let text = part.text.trim();
        let syllable = LyricSyllable {
            start_ms: part.start_ms,
            end_ms: part.end_ms,
            text: text.to_string(),
        };
        match words.last_mut() {
            Some(last) if open && !starts_word => {
                last.text.push_str(text);
                last.end_ms = part.end_ms;
                last.syllables.get_or_insert_with(Vec::new).push(syllable);
            }
            _ => words.push(LyricWord {
                start_ms: part.start_ms,
                end_ms: part.end_ms,
                text: text.to_string(),
                syllables: Some(vec![syllable]),
            }),
        }
        open = !ends_word;
    }
    for word in &mut words {
        if word.syllables.as_ref().is_some_and(|parts| parts.len() < 2) {
            word.syllables = None;
        }
    }
    words
}

fn decode(text: &str) -> String {
    text.replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn finish(lines: Vec<LyricLine>, source: &str) -> Option<Lyrics> {
    if lines.is_empty() {
        return None;
    }
    Some(Lyrics {
        synced: true,
        lines,
        source: source.to_string(),
        timing_doubtful: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_netease_yrc() {
        let text = "[1000,2000](1000,500,0)Hel(1500,500,0)lo (2000,1000,0)world";
        let lyrics = parse_line_word(text, "netease", false).unwrap();
        let words = lyrics.lines[0].words.as_ref().unwrap();
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].end_ms, 2000);
        assert_eq!(lyrics.lines[0].text, "Hello world");
        assert_eq!(words[1].start_ms, 2000);
        let syllables = words[0].syllables.as_ref().unwrap();
        assert_eq!(syllables.len(), 2);
        assert_eq!(syllables[1].text, "lo");
        assert!(words[1].syllables.is_none());
    }

    #[test]
    fn lines_that_are_not_stamped_are_skipped() {
        let text = "garbage\n[not,a,stamp]x\n[1000,2000](1000,500,0)Hi\n";
        let lyrics = parse_line_word(text, "netease", false).expect("lines");
        assert_eq!(lyrics.lines.len(), 1);
        assert_eq!(lyrics.lines[0].text, "Hi");
    }

    #[test]
    fn relative_word_times_are_offsets_from_the_line() {
        let text = "[5000,2000](100,200,0)Hey";
        let absolute = parse_line_word(text, "netease", false).expect("absolute");
        let relative = parse_line_word(text, "netease", true).expect("relative");
        let first = |lyrics: &Lyrics| lyrics.lines[0].words.as_ref().unwrap()[0].start_ms;
        assert_eq!(first(&absolute), 100);
        assert_eq!(first(&relative), 5100);
    }

    #[test]
    fn angle_brackets_are_read_like_parentheses() {
        let text = "[0,3000]<0,1000>One <1000,1000>two";
        let lyrics = parse_line_word(text, "kugou", false).expect("lines");
        let words = lyrics.lines[0].words.as_ref().unwrap();
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].text, "One");
        assert_eq!(words[1].end_ms, 2000);
    }

    #[test]
    fn a_plain_ttml_line_has_no_word_timing() {
        let ttml = r#"<tt><p begin="1.0" end="3.5">Hello <b>world</b></p></tt>"#;
        let lyrics = parse_ttml(ttml, "betterlyrics").expect("lines");
        let line = &lyrics.lines[0];
        assert_eq!(line.text, "Hello world");
        assert!(line.words.is_none());
        assert_eq!(line.start_ms, 1000);
        assert_eq!(line.end_ms, 3500);
        assert!(line.background.is_none());
    }

    #[test]
    fn a_line_without_an_end_stops_at_its_last_word() {
        let ttml = r#"<tt itunes:timing="Word"><p begin="1.0"><span begin="1.0" end="2.0">Hello</span><span begin="2.0" end="4.5">world</span></p></tt>"#;
        let lyrics = parse_ttml(ttml, "betterlyrics").expect("lines");
        assert_eq!(lyrics.lines[0].end_ms, 4500);
    }

    #[test]
    fn times_accept_minutes_and_hours() {
        assert_eq!(attr_time("a begin=\"1.5\"", "begin"), Some(1500));
        assert_eq!(attr_time("a begin=\"1:30.0\"", "begin"), Some(90_000));
        assert_eq!(
            attr_time("a begin=\"1:00:01.250\"", "begin"),
            Some(3_601_250)
        );
        assert_eq!(attr_time("a begin=\"2.5s\"", "begin"), Some(2500));
        assert_eq!(attr_time("a begin=\"soon\"", "begin"), None);
        assert_eq!(attr_time("a end=\"1.0\"", "begin"), None);
    }

    #[test]
    fn attributes_are_read_between_quotes() {
        assert_eq!(
            attr(" ttm:agent=\"v2\" begin=\"1.0\"", "ttm:agent"),
            Some("v2")
        );
        assert_eq!(attr(" begin=\"1.0\"", "ttm:agent"), None);
        assert_eq!(attr(" begin=\"1.0", "begin"), None);
    }

    #[test]
    fn markup_is_stripped_and_entities_decoded() {
        assert_eq!(strip_tags("a<b>c</b>d"), "acd");
        assert_eq!(decode("&apos;hi&quot; &lt;3 &amp; &gt;"), "'hi\" <3 & >");
        assert_eq!(collapse("  a   b \n c "), "a b c");
    }

    #[test]
    fn background_vocals_are_pulled_out_of_the_line() {
        let ttml = r#"<tt itunes:timing="Word"><p begin="0.0" end="5.0"><span begin="0.0" end="1.0">Lead</span><span ttm:role="x-bg"><span begin="1.0" end="2.0">(ooh ooh)</span></span></p></tt>"#;
        let lyrics = parse_ttml(ttml, "betterlyrics").expect("lines");
        let line = &lyrics.lines[0];
        assert_eq!(line.text, "Lead");
        let background = line.background.as_ref().expect("background");
        assert_eq!(background.len(), 1);
        assert_eq!(background[0].text, "ooh ooh");
        assert_eq!(background[0].start_ms, 1000);
    }

    #[test]
    fn empty_input_is_nothing() {
        assert!(parse_ttml("", "betterlyrics").is_none());
        assert!(parse_line_word("", "netease", false).is_none());
        assert!(parse_ttml("<tt></tt>", "betterlyrics").is_none());
    }

    #[test]
    fn a_line_without_text_is_dropped() {
        let ttml = r#"<tt><p begin="1.0" end="2.0"></p></tt>"#;
        assert!(parse_ttml(ttml, "betterlyrics").is_none());
    }

    #[test]
    fn reads_word_ttml() {
        let ttml = r#"<tt itunes:timing="Word"><p begin="1.0" end="3.0" ttm:agent="v1"><span begin="1.0" end="1.5">Hel</span><span begin="1.5" end="2.0">lo</span> <span begin="2.0" end="3.0">world</span><span ttm:role="x-bg"><span begin="2.5" end="3.0">(ooh)</span></span></p></tt>"#;
        let lyrics = parse_ttml(ttml, "betterlyrics").unwrap();
        let line = &lyrics.lines[0];
        assert_eq!(line.text, "Hello world");
        assert_eq!(line.words.as_ref().unwrap().len(), 2);
        assert_eq!(line.agent.as_deref(), Some("v1"));
        assert_eq!(
            line.words.as_ref().unwrap()[0]
                .syllables
                .as_ref()
                .unwrap()
                .len(),
            2
        );
        let background = line.background.as_ref().unwrap();
        assert_eq!(background.len(), 1);
        assert_eq!(background[0].text, "ooh");
        assert_eq!(background[0].start_ms, 2500);
    }
}
