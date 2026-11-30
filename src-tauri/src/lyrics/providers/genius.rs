use crate::contract::{Lyrics, Track};
use serde_json::Value;

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let query = crate::lyrics::providers::query(track);
    let search: Value = client
        .get("https://genius.com/api/search")
        .header("Accept", "application/json")
        .query(&[("q", query.as_str())])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let url = search
        .get("response")?
        .get("hits")?
        .as_array()?
        .iter()
        .find(|hit| {
            let title = hit
                .get("result")
                .and_then(|result| result.get("title"))
                .and_then(|value| value.as_str())
                .unwrap_or_default();
            crate::lyrics::providers::same_song(&track.title, title)
        })?
        .get("result")?
        .get("url")?
        .as_str()?;
    let html = client.get(url).send().await.ok()?.text().await.ok()?;
    let lyrics = extract(&html)?;
    crate::lyrics::providers::from_plain(&lyrics, "genius")
}

fn extract(html: &str) -> Option<String> {
    const MARK: &str = "data-lyrics-container=\"true\"";
    let mut output = String::new();
    let mut rest = html;
    while let Some(start) = rest.find(MARK) {
        let after = &rest[start..];
        let Some(open) = after.find('>') else {
            break;
        };
        let (text, used) = container_text(&after[open + 1..]);
        output.push_str(&text);
        output.push('\n');
        rest = &after[open + 1 + used..];
    }
    let cleaned = output
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.contains('['))
        .collect::<Vec<_>>()
        .join("\n");
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn container_text(content: &str) -> (String, usize) {
    let mut output = String::new();
    let mut depth = 1usize;
    let mut skipping: Option<usize> = None;
    let mut index = 0;
    while index < content.len() {
        let rest = &content[index..];
        if !rest.starts_with('<') {
            let next = rest.find('<').unwrap_or(rest.len());
            if skipping.is_none() {
                output.push_str(&rest[..next]);
            }
            index += next;
            continue;
        }
        let close = rest.find('>').map_or(rest.len(), |end| end + 1);
        let tag = &rest[..close];
        index += close;
        match tag_name(tag).as_str() {
            "div" if tag.starts_with("</") => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                if skipping == Some(depth) {
                    skipping = None;
                } else if skipping.is_none() {
                    output.push('\n');
                }
            }
            "div" if !tag.ends_with("/>") => {
                if skipping.is_none() && tag.contains("data-exclude-from-selection=\"true\"") {
                    skipping = Some(depth);
                }
                depth += 1;
            }
            "br" if skipping.is_none() => output.push('\n'),
            _ => {}
        }
    }
    (decode(&output), index)
}

fn tag_name(tag: &str) -> String {
    tag.trim_start_matches('<')
        .trim_start_matches('/')
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn decode(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_the_contributors_header_and_keeps_inline_words_together() {
        let html = concat!(
            "<div data-lyrics-container=\"true\" class=\"x\">",
            "<div data-exclude-from-selection=\"true\"><button><span>44 Contributors</span></button>",
            "<div><ul><li><a>Portugu\u{ea}s</a></li></ul></div><div>Holiday Lyrics</div></div>",
            "[Intro]<br/>Holiday, <i>celebrate</i><br>If we took a holiday</div>",
            "<div data-lyrics-container=\"true\">It&#x27;s time for the good times</div>",
        );
        assert_eq!(
            extract(html).unwrap(),
            "Holiday, celebrate\nIf we took a holiday\nIt's time for the good times"
        );
    }

    #[test]
    fn page_without_lyrics_gives_nothing() {
        assert_eq!(extract("<html><body>no lyrics</body></html>"), None);
    }
}
