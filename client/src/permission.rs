use serde_json::Value;

fn visible(text: &str) -> String {
    text.chars().flat_map(|c| match c {
        '\n' | '\t' => vec![c],
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' => c.escape_unicode().collect(),
        c if c.is_control() => c.escape_unicode().collect(),
        c => vec![c],
    }).collect()
}

fn shown(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

fn known(tool: &str, arguments: &Value) -> Option<(String, String)> {
    let text = |value: &Value, keys: &[&str]| keys.iter().find_map(|key| value[*key].as_str()).map(str::to_owned);
    let marked = |mark: &str, text: String| text.lines().map(|line| format!("{mark} {line}")).collect::<Vec<_>>().join("\n");
    let path = || text(arguments, &["path", "file_path"]).filter(|path| !path.trim().is_empty());
    Some(match (tool, arguments["server"].as_str(), arguments["tool"].as_str()) {
        ("bash" | "powershell", ..) => ("this command".into(), text(arguments, &["command"]).filter(|command| !command.trim().is_empty())?),
        ("write", ..) => (format!("writing {}", path()?), text(arguments, &["content"])?),
        ("edit", ..) => {
            let edits = arguments["edits"].as_array().cloned().unwrap_or_else(|| vec![arguments.clone()]);
            (format!("a change in {}", path()?), edits.iter().map(|edit| Some(format!("{}\n{}", marked("-", text(edit, &["oldText", "old_string"])?),
                marked("+", text(edit, &["newText", "new_string"])?)))).collect::<Option<Vec<_>>>()?.join("\n\n"))
        }
        ("mcp_call", Some(server), Some(tool)) => (format!("{tool} of {server}"), shown(&arguments["arguments"])),
        _ => return None,
    })
}

pub(crate) fn words(tool: &str, arguments: &Value) -> (String, String) {
    let (what, input) = known(tool, arguments).unwrap_or_else(|| (tool.to_owned(), shown(arguments)));
    (visible(&what), visible(&input))
}
