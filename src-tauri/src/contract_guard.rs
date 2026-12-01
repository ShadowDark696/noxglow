use std::collections::BTreeSet;

fn read(relative: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn body<'a>(text: &'a str, marker: &str) -> &'a str {
    let from = text
        .find(marker)
        .unwrap_or_else(|| panic!("missing {marker}"));
    let open = text[from..]
        .find('{')
        .map(|offset| from + offset)
        .unwrap_or_else(|| panic!("missing braces for {marker}"));
    let mut depth = 0usize;
    for (offset, character) in text[open..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &text[open + 1..open + offset];
                }
            }
            _ => {}
        }
    }
    &text[open + 1..]
}

fn member_name(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let key = match trimmed.strip_prefix('"') {
        Some(rest) => rest.split('"').next()?.to_string(),
        None => trimmed.split(':').next()?.trim().to_string(),
    };
    let valid = !key.is_empty()
        && key.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '_'
                || character == '-'
        });
    valid.then_some(key)
}

fn top_level_members(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut depth = 0i32;
    for line in text.lines() {
        if depth == 0 {
            if let Some(name) = member_name(line) {
                names.insert(name);
            }
        }
        for character in line.chars() {
            match character {
                '{' => depth += 1,
                '}' => depth = (depth - 1).max(0),
                _ => {}
            }
        }
    }
    names
}

fn ts_commands(text: &str) -> BTreeSet<String> {
    top_level_members(body(text, "export interface CommandMap {"))
}

fn ts_events(text: &str) -> BTreeSet<String> {
    top_level_members(body(text, "export interface EventMap {"))
}

fn rust_handlers(text: &str) -> BTreeSet<String> {
    let marker = "tauri::generate_handler![";
    let from = text.find(marker).expect("handler list");
    let rest = &text[from..];
    let open = rest.find('[').expect("open bracket");
    let close = rest.find("])").unwrap_or(rest.len());
    rest[open + 1..close]
        .lines()
        .filter_map(|line| {
            let path = line.trim().trim_end_matches(',');
            if !path.contains("::") || path.contains('[') {
                return None;
            }
            path.rsplit("::").next().map(|name| name.to_string())
        })
        .collect()
}

fn rust_events(text: &str) -> BTreeSet<String> {
    let from = text.find("fn into_parts").expect("event names");
    let rest = &text[from..];
    let end = rest
        .find("Ok(serde_json::Value::Null)")
        .unwrap_or(rest.len());
    rest[..end]
        .lines()
        .filter_map(|line| {
            let arrow = line.find("=> (")?;
            let after = &line[arrow..];
            let open = after.find("(\"")?;
            let tail = &after[open + 2..];
            let close = tail.find('"')?;
            Some(tail[..close].to_string())
        })
        .collect()
}

#[test]
fn every_contract_command_is_registered() {
    let contract = ts_commands(&read("../shared/contract.ts"));
    let handlers = rust_handlers(&read("src/lib.rs"));
    let missing: Vec<&String> = contract.difference(&handlers).collect();
    assert!(
        missing.is_empty(),
        "commands without a handler: {missing:?}"
    );
}

#[test]
fn every_registered_command_is_in_the_contract() {
    let contract = ts_commands(&read("../shared/contract.ts"));
    let handlers = rust_handlers(&read("src/lib.rs"));
    let extra: Vec<&String> = handlers.difference(&contract).collect();
    assert!(extra.is_empty(), "handlers outside the contract: {extra:?}");
}

#[test]
fn both_sides_agree_on_event_names() {
    let frontend = ts_events(&read("../shared/contract.ts"));
    let backend = rust_events(&read("src/events.rs"));
    assert_eq!(frontend, backend, "event names drifted");
}

#[test]
fn the_parser_sees_a_non_empty_set() {
    assert!(ts_commands(&read("../shared/contract.ts")).len() > 50);
    assert!(rust_handlers(&read("src/lib.rs")).len() > 50);
    assert!(ts_events(&read("../shared/contract.ts")).len() > 8);
}
