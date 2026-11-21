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
    let mut output = String::new();
    let mut rest = html;
    while let Some(start) = rest.find("data-lyrics-container=\"true\"") {
        let after = &rest[start..];
        let Some(open) = after.find('>') else {
            break;
        };
        let content = &after[open + 1..];
        let end = content.find("</div>").unwrap_or(content.len());
        let block = &content[..end];
        output.push_str(&strip_tags(block));
        output.push('\n');
        rest = &content[end..];
    }
    let cleaned = output
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.contains("["))
        .collect::<Vec<_>>()
        .join("\n");
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn strip_tags(block: &str) -> String {
    let mut output = String::new();
    let mut inside = false;
    for character in block.chars() {
        match character {
            '<' => inside = true,
            '>' => {
                inside = false;
                output.push('\n');
            }
            _ if !inside => output.push(character),
            _ => {}
        }
    }
    output
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}
