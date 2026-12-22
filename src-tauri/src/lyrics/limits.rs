use crate::contract::{LyricWord, Lyrics};

pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_LINES: usize = 3000;
const MAX_LINE_CHARS: usize = 300;

fn shorten(text: &mut String) {
    let Some((end, _)) = text.char_indices().nth(MAX_LINE_CHARS) else {
        return;
    };
    let end = text[..end].rfind(char::is_whitespace).unwrap_or(end);
    text.truncate(end);
}

fn shorten_words(words: &mut Option<Vec<LyricWord>>) {
    let Some(items) = words.as_mut() else {
        return;
    };
    let mut used = 0;
    let fits = items
        .iter()
        .take_while(|word| {
            used += word.text.chars().count() + 1;
            used <= MAX_LINE_CHARS + 1
        })
        .count();
    if fits == items.len() {
        return;
    }
    items.truncate(fits);
    if items.is_empty() {
        *words = None;
    }
}

pub fn keep_sane(lyrics: &mut Lyrics) {
    lyrics.lines.truncate(MAX_LINES);
    for line in &mut lyrics.lines {
        shorten(&mut line.text);
        shorten_words(&mut line.words);
        shorten_words(&mut line.background);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::lrc;

    fn read(text: &str) -> Lyrics {
        let mut lyrics = lrc::parse(text);
        keep_sane(&mut lyrics);
        lyrics
    }

    #[test]
    fn one_endless_word_is_cut() {
        let lyrics = read(&format!("[00:01.00]{}", "ñ".repeat(500_000)));
        assert_eq!(lyrics.lines[0].text.chars().count(), MAX_LINE_CHARS);
    }

    #[test]
    fn an_endless_line_is_cut_between_words() {
        let lyrics = read(&format!("[00:01.00]{}", "hola mundo ".repeat(50_000)));
        let text = &lyrics.lines[0].text;
        assert!(text.chars().count() <= MAX_LINE_CHARS);
        assert!(text.ends_with("hola") || text.ends_with("mundo"));
    }

    #[test]
    fn timed_words_stop_with_the_line() {
        let lyrics = read(&format!("[00:01.00]{}", "<00:01.00>hola ".repeat(10_000)));
        let words = lyrics.lines[0].words.as_ref().expect("words");
        assert_eq!(words.len(), 60);
        let huge = read(&format!("[00:01.00]<00:01.00>{}", "a".repeat(9000)));
        assert!(huge.lines[0].words.is_none());
        assert_eq!(huge.lines[0].text.len(), MAX_LINE_CHARS);
    }

    #[test]
    fn too_many_lines_are_dropped() {
        let text: String = (0..30_000)
            .map(|index| format!("[{}:{:02}.00]linea\n", index / 60, index % 60))
            .collect();
        assert_eq!(read(&text).lines.len(), MAX_LINES);
    }

    #[test]
    fn normal_lyrics_are_left_alone() {
        let text = "[00:01.00]<00:01.00>Hola <00:01.50>mundo\n[00:03.00]Otra linea\n";
        let lyrics = read(text);
        assert_eq!(
            serde_json::to_string(&lyrics).expect("json"),
            serde_json::to_string(&lrc::parse(text)).expect("json")
        );
    }
}
