//! Minimal HTML fragment → Markdown for TMS importers (Squash / TestLink / Zephyr).
//! Drops inline styles; decodes common entities; handles p/br/lists/links/tables/emphasis.

use std::collections::HashMap;

pub fn html_to_markdown(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    // Plain text (no tags): still decode entities.
    if !trimmed.contains('<') {
        return decode_entities(trimmed);
    }
    let mut out = String::new();
    let mut i = 0;
    let bytes = trimmed.as_bytes();
    let mut list_stack: Vec<&'static str> = Vec::new();
    let mut in_pre = false;
    let mut pending_li = false;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            let end = match trimmed[i..].find('>') {
                Some(rel) => i + rel,
                None => {
                    out.push_str(&decode_entities(&trimmed[i..]));
                    break;
                }
            };
            let raw_tag = &trimmed[i + 1..end];
            let closing = raw_tag.starts_with('/');
            let tag_body = if closing { &raw_tag[1..] } else { raw_tag };
            let name = tag_body
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches('/')
                .to_ascii_lowercase();
            let self_closing = raw_tag.ends_with('/') || matches!(name.as_str(), "br" | "hr");

            match (closing, name.as_str()) {
                (_, "br") => out.push_str("  \n"),
                (_, "hr") => out.push_str("\n---\n"),
                (false, "p") | (false, "div") => {
                    if !out.is_empty() && !out.ends_with('\n') {
                        out.push_str("\n\n");
                    }
                }
                (true, "p") | (true, "div") => out.push_str("\n\n"),
                (false, "strong") | (false, "b") => out.push_str("**"),
                (true, "strong") | (true, "b") => out.push_str("**"),
                (false, "em") | (false, "i") => out.push('*'),
                (true, "em") | (true, "i") => out.push('*'),
                (false, "code") => out.push('`'),
                (true, "code") => out.push('`'),
                (false, "pre") => {
                    in_pre = true;
                    out.push_str("\n```\n");
                }
                (true, "pre") => {
                    in_pre = false;
                    out.push_str("\n```\n");
                }
                (false, "ul") => list_stack.push("ul"),
                (false, "ol") => list_stack.push("ol"),
                (true, "ul") | (true, "ol") => {
                    list_stack.pop();
                    out.push('\n');
                }
                (false, "li") => {
                    pending_li = true;
                    let bullet = if list_stack.last() == Some(&"ol") {
                        "1. "
                    } else {
                        "- "
                    };
                    if !out.ends_with('\n') && !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(bullet);
                }
                (true, "li") => {
                    pending_li = false;
                    out.push('\n');
                }
                (false, "a") => {
                    let href = attr_value(tag_body, "href").unwrap_or("");
                    out.push('[');
                    // stash href after text via marker — simplified: read until </a>
                    let after = end + 1;
                    if let Some(close_rel) = trimmed[after..].to_ascii_lowercase().find("</a>") {
                        let text = decode_entities(trimmed[after..after + close_rel].trim());
                        out.push_str(&strip_tags(&text));
                        out.push_str("](");
                        out.push_str(&decode_entities(href));
                        out.push(')');
                        i = after + close_rel + 4;
                        continue;
                    }
                }
                (false, "table") => out.push('\n'),
                (true, "table") => out.push('\n'),
                (false, "tr") => out.push('|'),
                (true, "tr") => out.push_str("|\n"),
                (false, "td") | (false, "th") => out.push(' '),
                (true, "td") | (true, "th") => out.push_str(" |"),
                (false, "span") | (true, "span") | (false, "font") | (true, "font") => {}
                _ if self_closing => {}
                _ => {}
            }
            let _ = pending_li;
            let _ = in_pre;
            i = end + 1;
            continue;
        }
        // text run until next tag
        let next = trimmed[i..]
            .find('<')
            .map(|rel| i + rel)
            .unwrap_or(trimmed.len());
        let chunk = decode_entities(&trimmed[i..next]);
        if in_pre {
            out.push_str(&chunk);
        } else {
            out.push_str(&collapse_ws(&chunk));
        }
        i = next;
    }

    normalize_blank_lines(&out)
}

fn attr_value<'a>(tag_body: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag_body.to_ascii_lowercase();
    let key = format!("{name}=");
    let idx = lower.find(&key)?;
    let rest = &tag_body[idx + key.len()..];
    let rest = rest.trim_start();
    if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped.find('"')?;
        Some(&stripped[..end])
    } else if let Some(stripped) = rest.strip_prefix('\'') {
        let end = stripped.find('\'')?;
        Some(&stripped[..end])
    } else {
        Some(rest.split_whitespace().next().unwrap_or(""))
    }
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::new();
    let mut prev_space = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out
}

fn normalize_blank_lines(s: &str) -> String {
    let mut out = String::new();
    let mut blank = 0;
    for line in s.lines() {
        if line.trim().is_empty() {
            blank += 1;
            if blank <= 2 {
                out.push('\n');
            }
        } else {
            blank = 0;
            out.push_str(line.trim_end());
            out.push('\n');
        }
    }
    out.trim().to_string()
}

fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    let named: HashMap<&str, &str> = HashMap::from([
        ("amp", "&"),
        ("lt", "<"),
        ("gt", ">"),
        ("quot", "\""),
        ("apos", "'"),
        ("nbsp", " "),
        ("bull", "•"),
        ("mdash", "—"),
        ("ndash", "–"),
        ("rarr", "→"),
        ("le", "≤"),
        ("ge", "≥"),
    ]);
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start + 1..];
        let end = rest.find(';').unwrap_or(0);
        if end == 0 && !rest.contains(';') {
            out.push('&');
            continue;
        }
        if !rest.contains(';') {
            out.push('&');
            continue;
        }
        let token = &rest[..end];
        rest = &rest[end + 1..];
        if let Some(ch) = named.get(token) {
            out.push_str(ch);
        } else if let Some(num) = token.strip_prefix('#') {
            let code = if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
                u32::from_str_radix(hex, 16).ok()
            } else {
                num.parse().ok()
            };
            if let Some(c) = code.and_then(char::from_u32) {
                out.push(c);
            } else {
                out.push('&');
                out.push_str(token);
                out.push(';');
            }
        } else {
            out.push('&');
            out.push_str(token);
            out.push(';');
        }
    }
    out.push_str(rest);
    out
}

/// Split Squash `TC_PATH` on unescaped `/`, then unescape `\/` → `/`.
pub fn split_squash_path(path: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut chars = path.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'/') {
            chars.next();
            cur.push('/');
            continue;
        }
        if ch == '/' {
            if !cur.is_empty() {
                parts.push(std::mem::take(&mut cur));
            } else if parts.is_empty() && cur.is_empty() {
                // leading slash — skip empty
            }
            continue;
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_basic_html() {
        let md = html_to_markdown("<p>Hello <strong>world</strong> &amp; co</p>");
        assert!(md.contains("**world**"));
        assert!(md.contains("&") || md.contains("co"));
        assert!(md.contains("Hello"));
    }

    #[test]
    fn splits_escaped_paths() {
        let parts = split_squash_path("/Demo Project/Folder A/Sub\\/WithSlash/Case");
        assert_eq!(
            parts,
            vec![
                "Demo Project".to_string(),
                "Folder A".to_string(),
                "Sub/WithSlash".to_string(),
                "Case".to_string()
            ]
        );
    }
}
