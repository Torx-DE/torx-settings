//! Config read/write for the settings app. The compositor's config is
//! JSONC with comments, so the app does surgical line edits instead of
//! re-serializing, which keeps comments intact.

use std::path::PathBuf;

/// The editable subset of the config the settings app touches.
#[derive(Debug, Clone)]
pub struct Settings {
    pub accent: String,
    pub window_radius: u32,
    pub frost: u32,
    pub transparent_windows: bool,
    pub terminal: String,
}

/// Where the user config lives.
fn config_path() -> PathBuf {
    std::env::var("TORX_CONFIG")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_CONFIG_HOME")
                .ok()
                .map(|c| PathBuf::from(c).join("torx/config.jsonc"))
        })
        .unwrap_or_else(|| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
            PathBuf::from(home).join(".config/torx/config.jsonc")
        })
}

/// Read the current values (torx-config parses the same file the
/// compositor reads, so defaults + validation come for free).
pub fn load() -> Settings {
    let cfg = torx_config::load().config;
    Settings {
        accent: cfg.effects.accent,
        window_radius: cfg.effects.window_radius,
        frost: cfg.effects.frost,
        transparent_windows: cfg.effects.transparent_windows,
        terminal: cfg.terminal,
    }
}

/// Persist the settings into the user config, preserving comments and
/// unknown keys: upsert `"key": value` lines inside the matching object
/// (top level for terminal, effects{} for the rest). Creates the file
/// from the built-in default when absent.
pub fn save(s: &Settings) {
    let path = config_path();
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => {
            // Start from the shipped default so the file has every key
            // and helpful comments.
            let mut t = torx_config::defaults::DEFAULT_JSONC.to_string();
            upsert(&mut t, "effects", "accent", &format!("\"{}\"", s.accent));
            upsert(&mut t, "effects", "window_radius", &s.window_radius.to_string());
            upsert(&mut t, "effects", "frost", &s.frost.to_string());
            upsert(&mut t, "effects", "transparent_windows", &s.transparent_windows.to_string());
            upsert_top(&mut t, "terminal", &format!("\"{}\"", s.terminal));
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&path, t);
            return;
        }
    };
    let mut text = text;
    upsert(&mut text, "effects", "accent", &format!("\"{}\"", s.accent));
    upsert(&mut text, "effects", "window_radius", &s.window_radius.to_string());
    upsert(&mut text, "effects", "frost", &s.frost.to_string());
    upsert(&mut text, "effects", "transparent_windows", &s.transparent_windows.to_string());
    upsert_top(&mut text, "terminal", &format!("\"{}\"", s.terminal));
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, text);
}

/// Ask the compositor to reload (no-op when it is not running; the file
/// is still saved for the next session).
pub fn reload_compositor() {
    let _ = std::process::Command::new("torxctl").arg("reload").spawn();
}

/// Replace or insert `"key": value` inside the named top-level object.
/// Handles the object written inline ("effects": { ... } on one line) or
/// across lines, preserving any other keys inside it.
fn upsert(text: &mut String, object: &str, key: &str, value: &str) {
    let lines: Vec<&str> = text.lines().collect();
    // Find the object's opening line.
    let mut obj_start = None;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with(&format!("\"{object}\"")) && t.contains('{') {
            obj_start = Some(i);
            break;
        }
    }
    let Some(start) = obj_start else { return };

    let line = lines[start];
    let opens_inline = {
        // "effects": { ... }, the braces open and (maybe) close on this line
        let after = line.split_once('{').map(|(_, rest)| rest).unwrap_or("");
        !after.trim().is_empty() || line.trim_end().ends_with('}')
    };

    if opens_inline {
        // Rewrite as a multi-line object with the upserted key set applied.
        // Parse existing inline pairs to preserve them.
        let inner = line
            .split_once('{')
            .and_then(|(_, r)| r.rsplit_once('}'))
            .map(|(mid, _)| mid)
            .unwrap_or("");
        let mut pairs: Vec<(String, String)> = Vec::new();
        for part in split_top_commas(inner) {
            let p = part.trim();
            if p.is_empty() {
                continue;
            }
            if let Some((k, v)) = p.split_once(':') {
                // strip a trailing comma from hand-written inline values
                let v = v.trim().trim_end_matches(',').trim();
                pairs.push((k.trim().trim_matches('"').to_string(), v.to_string()));
            }
        }
        // upsert the key
        if let Some(slot) = pairs.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value.to_string();
        } else {
            pairs.push((key.to_string(), value.to_string()));
        }
        let body: String = pairs
            .iter()
            .map(|(k, v)| format!("    \"{k}\": {v}"))
            .collect::<Vec<_>>()
            .join(",\n")
            // JSONC tolerates trailing commas, but stay strict-friendly.
            .trim_end_matches(',')
            .to_string();
        // Closing: does the object end with "}," or "}"?
        let close_comma = line.trim_end().ends_with("},");
        let close = if close_comma { "  }," } else { "  }" };
        let indent = line.len().saturating_sub(line.trim_start().len());
        let pad = " ".repeat(indent);
        let new_block = format!("{pad}\"{object}\": {{\n{body}\n{close}");
        replace_line(text, start, &new_block);
        return;
    }

    // Multi-line object: find its closing brace line.
    let mut end = start;
    for (i, l) in lines.iter().enumerate().skip(start + 1) {
        let t = l.trim();
        if t == "}," || t == "}" {
            end = i;
            break;
        }
    }
    // Replace an existing key line in [start..=end], else insert before end.
    let pattern = format!("\"{key}\"");
    for i in start..=end {
        if lines[i].trim_start().starts_with(&pattern) {
            let indent = lines[i]
                .len()
                .saturating_sub(lines[i].trim_start().len());
            let pad = " ".repeat(indent);
            let comma = if i < end { "," } else { "" };
            let new_line = format!("{pad}\"{key}\": {value}{comma}");
            replace_line(text, i, &new_line);
            return;
        }
    }
    let pad = "    ";
    let new_line = format!("{pad}\"{key}\": {value},");
    insert_line(text, end, &new_line);
}

/// Split `a, b, "c, d"` on top-level commas (quote/brace aware).
fn split_top_commas(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut cur = String::new();
    for ch in s.chars() {
        match ch {
            '"' => {
                in_str = !in_str;
                cur.push(ch);
            }
            '{' | '[' if !in_str => {
                depth += 1;
                cur.push(ch);
            }
            '}' | ']' if !in_str => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if !in_str && depth == 0 => {
                out.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

/// Replace or insert a top-level `"key": value` line. Matches the key at
/// ANY indentation (a hand-written config may indent top-level keys), and
/// rewrites the FIRST match, dropping any later duplicates.
fn upsert_top(text: &mut String, key: &str, value: &str) {
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    let pattern = format!("\"{key}\"");
    let mut first: Option<usize> = None;
    let mut dupes: Vec<usize> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if l.trim_start().starts_with(&pattern) {
            if first.is_none() {
                first = Some(i);
            } else {
                dupes.push(i);
            }
        }
    }
    // Remove duplicates (bottom-up so indices stay valid).
    for &i in dupes.iter().rev() {
        let (s, e) = line_bounds(text, i);
        text.replace_range(s..e + 1, "");
    }
    if let Some(i) = first {
        let comma = if lines[i].trim_end().ends_with(',') { "," } else { "" };
        let indent = lines[i].len().saturating_sub(lines[i].trim_start().len());
        let pad = " ".repeat(indent);
        let new_line = format!("{pad}\"{key}\": {value}{comma}");
        replace_line(text, i, &new_line);
        return;
    }
    // Insert before the final closing brace.
    let count = text.lines().count();
    let last = count.saturating_sub(1);
    insert_line(text, last, &format!("  \"{key}\": {value}"));
}

fn line_bounds(text: &str, idx: usize) -> (usize, usize) {
    let mut start = 0;
    for (i, l) in text.lines().enumerate() {
        let end = start + l.len();
        if i == idx {
            return (start, end);
        }
        start = end + 1;
    }
    (text.len(), text.len())
}

fn replace_line(text: &mut String, idx: usize, new_line: &str) {
    let (s, e) = line_bounds(text, idx);
    text.replace_range(s..e, new_line);
}

fn insert_line(text: &mut String, idx: usize, new_line: &str) {
    let (s, _) = line_bounds(text, idx);
    text.insert_str(s, &format!("{new_line}\n"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_replaces_existing_key() {
        let mut t = String::from(
            "{\n  \"terminal\": \"foot\",\n  \"effects\": {\n    \"accent\": \"#111111\",\n    \"frost\": 1\n  }\n}\n",
        );
        upsert(&mut t, "effects", "accent", "\"#7aa2f7\"");
        assert!(t.contains("\"accent\": \"#7aa2f7\""));
        assert!(!t.contains("#111111"));
        // untouched keys survive
        assert!(t.contains("\"frost\": 1"));
        assert!(t.contains("\"terminal\": \"foot\""));
    }

    #[test]
    fn upsert_inserts_missing_key() {
        let mut t = String::from("{\n  \"effects\": {\n    \"frost\": 2\n  }\n}\n");
        upsert(&mut t, "effects", "window_radius", "16");
        assert!(t.contains("\"window_radius\": 16"));
        assert!(t.contains("\"frost\": 2"));
    }

    #[test]
    fn upsert_inline_object() {
        let mut t = String::from(
            "{\n  \"effects\": { \"frost\": 2, \"accent\": \"#7aa2f7\" }\n}\n",
        );
        upsert(&mut t, "effects", "accent", "\"#bb9af7\"");
        // valid structure and the new value present exactly once
        assert_eq!(t.matches("#bb9af7").count(), 1);
        assert!(!t.contains("#7aa2f7"));
        assert!(t.contains("\"frost\": 2"));
        // no duplicated keys: exactly one frost
        assert_eq!(t.matches("\"frost\"").count(), 1);
    }

    #[test]
    fn upsert_top_level() {
        let mut t = String::from("{\n  \"schema\": 1\n}\n");
        upsert_top(&mut t, "terminal", "\"screw\"");
        assert!(t.contains("\"terminal\": \"screw\""));
    }
}
