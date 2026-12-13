use super::logic::sanitize_url;

/// Converts Markdown into clean, semantic HTML without utility CSS classes.
#[must_use]
pub fn markdown_to_html(md: &str) -> String {
    let lines: Vec<&str> = md.lines().collect();
    let mut html = String::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if let Some(lang_raw) = trimmed.strip_prefix("```") {
            let lang: String = lang_raw
                .trim()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(html_escape(lines[i]));
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            if lang.is_empty() {
                html.push_str("<pre><code>");
            } else {
                html.push_str("<pre><code class=\"language-");
                html.push_str(&lang);
                html.push_str("\">");
            }
            html.push_str(&code_lines.join("\n"));
            html.push_str("</code></pre>");
            continue;
        }

        if let Some(headers) = parse_table_row(trimmed) {
            if i + 1 < lines.len() && is_table_separator(lines[i + 1].trim(), headers.len()) {
                html.push_str("<table><thead><tr>");
                for cell in &headers {
                    html.push_str("<th>");
                    html.push_str(&format_inline(cell));
                    html.push_str("</th>");
                }
                html.push_str("</tr></thead>");
                i += 2;

                let mut has_body = false;
                while i < lines.len() {
                    let row_trimmed = lines[i].trim();
                    if row_trimmed.is_empty() {
                        break;
                    }
                    let Some(cells) = parse_table_row(row_trimmed) else {
                        break;
                    };
                    if !has_body {
                        html.push_str("<tbody>");
                        has_body = true;
                    }
                    html.push_str("<tr>");
                    for col_idx in 0..headers.len() {
                        let cell = cells.get(col_idx).copied().unwrap_or("");
                        html.push_str("<td>");
                        html.push_str(&format_inline(cell));
                        html.push_str("</td>");
                    }
                    html.push_str("</tr>");
                    i += 1;
                }
                if has_body {
                    html.push_str("</tbody>");
                }
                html.push_str("</table>");
                continue;
            }
        }

        if is_horizontal_rule(trimmed) {
            html.push_str("<hr>");
            i += 1;
            continue;
        }

        if let Some((level, content)) = parse_heading_line(trimmed) {
            html.push_str(&format!("<h{level}>{}</h{level}>", format_inline(content)));
            i += 1;
            continue;
        }

        if let Some(bq) = parse_blockquote_line(trimmed) {
            let mut quote_lines = vec![format_inline(bq)];
            i += 1;
            while i < lines.len() {
                if let Some(next_bq) = parse_blockquote_line(lines[i].trim()) {
                    quote_lines.push(format_inline(next_bq));
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str("<blockquote>");
            html.push_str(&quote_lines.join("<br>"));
            html.push_str("</blockquote>");
            continue;
        }

        if let Some(first_li) = parse_ul_line(trimmed) {
            html.push_str("<ul>");
            html.push_str(&format!("<li>{}</li>", format_inline(first_li)));
            i += 1;
            while i < lines.len() {
                let next_trimmed = lines[i].trim();
                if is_horizontal_rule(next_trimmed) {
                    break;
                }
                if let Some(li) = parse_ul_line(next_trimmed) {
                    html.push_str(&format!("<li>{}</li>", format_inline(li)));
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str("</ul>");
            continue;
        }

        if let Some(first_li) = parse_ol_line(trimmed) {
            html.push_str("<ol>");
            html.push_str(&format!("<li>{}</li>", format_inline(first_li)));
            i += 1;
            while i < lines.len() {
                if let Some(li) = parse_ol_line(lines[i].trim()) {
                    html.push_str(&format!("<li>{}</li>", format_inline(li)));
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str("</ol>");
            continue;
        }

        if trimmed.is_empty() {
            html.push_str("<p></p>");
        } else {
            html.push_str(&format!("<p>{}</p>", format_inline(trimmed)));
        }
        i += 1;
    }

    html
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() < 3 {
        return false;
    }
    let first = compact.chars().next().unwrap_or_default();
    matches!(first, '-' | '*' | '_') && compact.chars().all(|c| c == first)
}

fn parse_heading_line(trimmed: &str) -> Option<(usize, &str)> {
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) {
        if let Some(content) = trimmed[hashes..].strip_prefix(' ') {
            return Some((hashes, content));
        }
    }
    None
}

fn parse_blockquote_line(trimmed: &str) -> Option<&str> {
    if trimmed == ">" {
        Some("")
    } else {
        trimmed.strip_prefix("> ")
    }
}

fn parse_ul_line(trimmed: &str) -> Option<&str> {
    trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* "))
}

fn parse_ol_line(trimmed: &str) -> Option<&str> {
    let digit_len = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_len == 0 {
        return None;
    }
    trimmed[digit_len..].strip_prefix(". ")
}

fn parse_table_row(line: &str) -> Option<Vec<&str>> {
    if !line.contains('|') {
        return None;
    }
    let inner = line.strip_prefix('|').unwrap_or(line);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
    if cells.is_empty() {
        None
    } else {
        Some(cells)
    }
}

fn is_table_separator(line: &str, expected_cols: usize) -> bool {
    let Some(cells) = parse_table_row(line) else {
        return false;
    };
    if cells.len() != expected_cols {
        return false;
    }
    cells
        .iter()
        .all(|cell| cell.contains('-') && cell.chars().all(|c| c == '-' || c == ':'))
}

fn format_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0;

    while i < text.len() {
        let rest = &text[i..];

        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some(end) = after_tick.find('`') {
                out.push_str("<code>");
                out.push_str(&html_escape(&after_tick[..end]));
                out.push_str("</code>");
                i += 1 + end + 1;
                continue;
            }
        }

        if let Some(after_u) = rest.strip_prefix("<u>") {
            if let Some(end) = after_u.find("</u>") {
                out.push_str("<u>");
                out.push_str(&format_inline(&after_u[..end]));
                out.push_str("</u>");
                i += 3 + end + 4;
                continue;
            }
        }
        if let Some(after_mark) = rest.strip_prefix("<mark>") {
            if let Some(end) = after_mark.find("</mark>") {
                out.push_str("<mark>");
                out.push_str(&format_inline(&after_mark[..end]));
                out.push_str("</mark>");
                i += 6 + end + 7;
                continue;
            }
        }

        if rest.starts_with("![") {
            if let Some((alt, url, consumed)) = parse_bracket_paren(&rest[1..]) {
                let safe = sanitize_url(url);
                if safe.is_empty() {
                    out.push_str(&html_escape(alt));
                } else {
                    out.push_str("<img src=\"");
                    out.push_str(&html_escape(&safe));
                    out.push_str("\" alt=\"");
                    out.push_str(&html_escape(alt));
                    out.push_str("\">");
                }
                i += 1 + consumed;
                continue;
            }
        }

        if rest.starts_with('[') {
            if let Some((label, url, consumed)) = parse_bracket_paren(rest) {
                let safe = sanitize_url(url);
                if safe.is_empty() {
                    out.push_str(&format_inline(label));
                } else {
                    out.push_str("<a href=\"");
                    out.push_str(&html_escape(&safe));
                    out.push_str("\">");
                    out.push_str(&format_inline(label));
                    out.push_str("</a>");
                }
                i += consumed;
                continue;
            }
        }

        if let Some(after_bold) = rest.strip_prefix("**") {
            if let Some(end) = find_closing_marker(after_bold, "**") {
                out.push_str("<strong>");
                out.push_str(&format_inline(&after_bold[..end]));
                out.push_str("</strong>");
                i += 2 + end + 2;
                continue;
            }
        }

        if let Some(after_del) = rest.strip_prefix("~~") {
            if let Some(end) = find_closing_marker(after_del, "~~") {
                out.push_str("<del>");
                out.push_str(&format_inline(&after_del[..end]));
                out.push_str("</del>");
                i += 2 + end + 2;
                continue;
            }
        }

        if let Some(after_star) = rest.strip_prefix('*') {
            if let Some(end) = find_closing_single_star(after_star) {
                let inner = &after_star[..end];
                if !inner.is_empty() && !inner.starts_with(' ') && !inner.ends_with(' ') {
                    out.push_str("<em>");
                    out.push_str(&format_inline(inner));
                    out.push_str("</em>");
                    i += 1 + end + 1;
                    continue;
                }
            }
        }

        let ch = rest.chars().next().unwrap_or_default();
        push_html_escaped_char(&mut out, ch);
        i += ch.len_utf8();
    }

    out
}

fn parse_bracket_paren(s: &str) -> Option<(&str, &str, usize)> {
    debug_assert!(s.starts_with('['));
    let close_bracket = s[1..].find("](")?;
    let label = &s[1..1 + close_bracket];
    let url_start = 1 + close_bracket + 2;
    let url_slice = &s[url_start..];
    let mut depth = 1usize;
    for (idx, ch) in url_slice.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some((label, &url_slice[..idx], url_start + idx + 1));
                }
            }
            '\n' | '\r' => return None,
            _ => {}
        }
    }
    None
}

fn find_closing_marker(s: &str, marker: &str) -> Option<usize> {
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some(end) = after_tick.find('`') {
                i += 1 + end + 1;
                continue;
            }
        }
        if rest.starts_with(marker) && i > 0 {
            return Some(i);
        }
        let ch = rest.chars().next()?;
        i += ch.len_utf8();
    }
    None
}

fn find_closing_single_star(s: &str) -> Option<usize> {
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some(end) = after_tick.find('`') {
                i += 1 + end + 1;
                continue;
            }
        }
        if rest.starts_with("**") {
            i += 2;
            continue;
        }
        if rest.starts_with('*') && i > 0 {
            return Some(i);
        }
        let ch = rest.chars().next()?;
        i += ch.len_utf8();
    }
    None
}

fn push_html_escaped_char(out: &mut String, ch: char) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        _ => out.push(ch),
    }
}

pub(super) fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        push_html_escaped_char(&mut out, ch);
    }
    out
}

pub(super) fn html_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(after_amp) = rest.strip_prefix('&') {
            if let Some(semi) = after_amp.find(';').filter(|&idx| idx <= 12) {
                let entity = &after_amp[..semi];
                let decoded = match entity {
                    "nbsp" => Some('\u{00A0}'),
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" | "#39" => Some('\''),
                    _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                        u32::from_str_radix(&entity[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    _ if entity.starts_with('#') => {
                        entity[1..].parse::<u32>().ok().and_then(char::from_u32)
                    }
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += 1 + semi + 1;
                    continue;
                }
            }
        }
        let ch = rest.chars().next().unwrap_or_default();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}
