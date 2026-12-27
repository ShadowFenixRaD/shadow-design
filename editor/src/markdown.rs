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
            let fence_start = i;
            let lang: String = lang_raw
                .trim()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            i += 1;
            let mut code_lines = Vec::new();
            let mut closed = false;
            while i < lines.len() {
                if lines[i].trim().starts_with("```") {
                    closed = true;
                    i += 1;
                    break;
                }
                code_lines.push(lines[i]);
                i += 1;
            }
            if closed {
                if lang.is_empty() {
                    html.push_str("<pre><code>");
                } else {
                    html.push_str("<pre><code class=\"language-");
                    html.push_str(&lang);
                    html.push_str("\">");
                }
                html.push_str(
                    &code_lines
                        .iter()
                        .map(|&l| html_escape(l))
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
                html.push_str("</code></pre>");
            } else {
                // Unclosed fence: render the fence line and all following lines as
                // plain paragraphs instead of emitting a broken code block.
                for line in &lines[fence_start..i] {
                    html.push_str(&format!("<p>{}</p>", html_escape(line)));
                }
            }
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

                // Collect all body rows first: body cells beyond the header
                // count must not be silently dropped (audit finding M1 from
                // #106), so rows are widened to the maximum column count.
                let mut body_rows: Vec<Vec<String>> = Vec::new();
                while i < lines.len() {
                    let row_trimmed = lines[i].trim();
                    if row_trimmed.is_empty() {
                        break;
                    }
                    let Some(cells) = parse_table_row(row_trimmed) else {
                        break;
                    };
                    body_rows.push(cells);
                    i += 1;
                }
                if !body_rows.is_empty() {
                    let col_count = headers
                        .len()
                        .max(body_rows.iter().map(Vec::len).max().unwrap_or(0));
                    html.push_str("<tbody>");
                    for cells in &body_rows {
                        html.push_str("<tr>");
                        for col_idx in 0..col_count {
                            let cell = cells.get(col_idx).map(String::as_str).unwrap_or("");
                            html.push_str("<td>");
                            html.push_str(&format_inline(cell));
                            html.push_str("</td>");
                        }
                        html.push_str("</tr>");
                    }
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

        if line.trim_start().starts_with('>') {
            let block_start = i;
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                i += 1;
            }
            let entries: Vec<(usize, &str)> = lines[block_start..i]
                .iter()
                .map(|&l| {
                    let t = l.trim_start();
                    // Depth counts `>` markers separated by optional single
                    // spaces: `>>x` and `> > x` are both nesting level 2.
                    // html_to_markdown emits the spaced form for nested
                    // blockquotes, so both spellings must parse (review E5).
                    let mut depth = 0;
                    let mut rest = t;
                    while let Some(after) = rest.strip_prefix('>') {
                        depth += 1;
                        rest = after.strip_prefix(' ').unwrap_or(after);
                    }
                    (depth, rest)
                })
                .collect();
            html.push_str(&render_blockquote(&entries));
            continue;
        }

        if let Some((_, _, _)) = parse_list_line(line) {
            let mut flat = Vec::new();
            while i < lines.len() {
                match parse_list_line(lines[i]) {
                    Some(item) => {
                        flat.push(item);
                        i += 1;
                    }
                    None => break,
                }
            }
            let tree = build_list_tree(flat);
            html.push_str(&render_list_level(&tree, &tree.roots));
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
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &trimmed[hashes..];
    if rest.starts_with('#') || rest.trim().is_empty() {
        return None;
    }
    Some((hashes, rest.trim()))
}

/// Renders a blockquote from `(depth, content)` entries where `depth` is the
/// remaining nesting level (one `>` marker per level). Depth 1 becomes inline
/// content joined with `<br>`; deeper runs are reduced by one level and
/// recursed into nested `<blockquote>` elements.
fn render_blockquote(entries: &[(usize, &str)]) -> String {
    let mut out = String::from("<blockquote>");
    let mut inline_parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < entries.len() {
        let (depth, content) = entries[i];
        if depth == 1 {
            inline_parts.push(format_inline(content));
            i += 1;
            continue;
        }
        if !inline_parts.is_empty() {
            out.push_str(&inline_parts.join("<br>"));
            inline_parts.clear();
        }
        let child_start = i;
        while i < entries.len() && entries[i].0 > 1 {
            i += 1;
        }
        let children: Vec<(usize, &str)> = entries[child_start..i]
            .iter()
            .map(|&(d, c)| (d - 1, c))
            .collect();
        out.push_str(&render_blockquote(&children));
    }
    if !inline_parts.is_empty() {
        out.push_str(&inline_parts.join("<br>"));
    }
    out.push_str("</blockquote>");
    out
}

/// A single list item with its nested children (indices into the node arena).
struct ListItemNode {
    ordered: bool,
    content: String,
    children: Vec<usize>,
}

/// Flat list items grouped into a renderable tree, preserving real indentation.
struct ListTree {
    nodes: Vec<ListItemNode>,
    roots: Vec<usize>,
}

/// Parses a list line with real indentation. Recognizes `- `, `* `, `+ ` and
/// ordered markers `N. ` / `N) `. Returns `(indent, ordered, content)`.
fn parse_list_line(line: &str) -> Option<(usize, bool, &str)> {
    let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
    {
        return Some((indent, false, rest));
    }
    let digit_len = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_len == 0 {
        return None;
    }
    let after = &trimmed[digit_len..];
    let rest = after
        .strip_prefix(". ")
        .or_else(|| after.strip_prefix(") "))?;
    Some((indent, true, rest))
}

/// Builds the list tree from flat `(indent, ordered, content)` items.
/// Deeper indentation nests under the previous item; shallower indentation
/// closes levels.
fn build_list_tree(flat: Vec<(usize, bool, &str)>) -> ListTree {
    let mut tree = ListTree {
        nodes: Vec::new(),
        roots: Vec::new(),
    };
    // Stack of (indent, node index) for the currently open path.
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for (indent, ordered, content) in flat {
        while stack.last().is_some_and(|(ind, _)| *ind >= indent) {
            stack.pop();
        }
        let idx = tree.nodes.len();
        tree.nodes.push(ListItemNode {
            ordered,
            content: content.to_string(),
            children: Vec::new(),
        });
        match stack.last() {
            Some(&(_, parent)) => tree.nodes[parent].children.push(idx),
            None => tree.roots.push(idx),
        }
        stack.push((indent, idx));
    }
    tree
}

/// Renders one nesting level. Consecutive items sharing the same marker kind
/// are grouped into a single `<ul>`/`<ol>`; a marker-kind change starts a new
/// list at the same level.
fn render_list_level(tree: &ListTree, idxs: &[usize]) -> String {
    let mut out = String::new();
    let mut run_start = 0;
    while run_start < idxs.len() {
        let ordered = tree.nodes[idxs[run_start]].ordered;
        let mut run_end = run_start + 1;
        while run_end < idxs.len() && tree.nodes[idxs[run_end]].ordered == ordered {
            run_end += 1;
        }
        let tag = if ordered { "ol" } else { "ul" };
        out.push_str(&format!("<{tag}>"));
        for &idx in &idxs[run_start..run_end] {
            let node = &tree.nodes[idx];
            out.push_str("<li>");
            out.push_str(&format_inline(&node.content));
            if !node.children.is_empty() {
                out.push_str(&render_list_level(tree, &node.children));
            }
            out.push_str("</li>");
        }
        out.push_str(&format!("</{tag}>"));
        run_start = run_end;
    }
    out
}

/// Splits a table row on unescaped `|` separators. `\|` inside a cell stays
/// part of the cell (decoded to a literal `|`).
fn parse_table_row(line: &str) -> Option<Vec<String>> {
    if !line.contains('|') {
        return None;
    }
    let inner = line.strip_prefix('|').unwrap_or(line);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            chars.next();
            current.push('|');
        } else if ch == '|' {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_string());
    Some(cells)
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

        // Backslash escapes: `\X` for Markdown-punctuation `X` renders the
        // character literally (these escapes are produced by `html_to_markdown`
        // so WYSIWYG text survives a round trip).
        if let Some(after_bs) = rest.strip_prefix('\\') {
            if let Some(escaped) = after_bs.chars().next().filter(|c| is_md_escapable(*c)) {
                push_html_escaped_char(&mut out, escaped);
                i += 1 + escaped.len_utf8();
                continue;
            }
        }

        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some(end) = after_tick.find('`') {
                out.push_str("<code>");
                out.push_str(&html_escape(&after_tick[..end]));
                out.push_str("</code>");
                i += 1 + end + 1;
                continue;
            }
        }

        // Inline `<br>`: emitted by `html_to_markdown` for line breaks inside
        // list items (#150); rendered back as a literal line break.
        if rest.starts_with("<br>") {
            out.push_str("<br>");
            i += 4;
            continue;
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

        // Emphasis with runs of `*` (#153): a run of 3+ opens bold+italic
        // together; a run of 2 opens bold. A closing run of 3+ stars first
        // closes an unclosed inner italic (odd star parity inside AND a
        // 3+ star closer) before closing the bold, so `***bold***` and
        // `**bold *italic***` parse. A bold closed by a plain `**` keeps
        // stray inner stars literal instead of falling through to the
        // single-star branch (review E1: `**a*b**` was broken); surplus
        // stars of a longer closer run are consumed as only two stars and
        // re-scan as literal text after `</strong>` (review E2:
        // `**bold***` keeps the third star outside the bold).
        let star_run = star_run_len(text, i);
        if star_run >= 2 && !text[i + star_run..].starts_with(char::is_whitespace) {
            let content = &text[i + star_run..];
            if let Some((pos, close_run)) = find_star_run(content, 2) {
                let inner = &content[..pos];
                let closes_inner_italic = unmatched_star_parity(inner) == 1 && close_run >= 3;
                let valid = if star_run >= 3 {
                    close_run >= 3
                } else {
                    close_run >= 2
                };
                if !inner.trim().is_empty() && valid {
                    if star_run >= 3 {
                        out.push_str("<em><strong>");
                    } else {
                        out.push_str("<strong>");
                    }
                    if closes_inner_italic {
                        // The first star of the closing run closes the inner
                        // italic; feed it to the recursive parse.
                        out.push_str(&format_inline(&format!("{inner}*")));
                    } else {
                        out.push_str(&format_inline(inner));
                    }
                    if star_run >= 3 {
                        out.push_str("</strong></em>");
                    } else {
                        out.push_str("</strong>");
                    }
                    // A bold closed without the inner-italic trick consumes
                    // only two stars of the closer; surplus stars stay as
                    // literal text via the rescan.
                    let consumed_close = if closes_inner_italic || star_run >= 3 {
                        close_run
                    } else {
                        2
                    };
                    i += star_run + pos + consumed_close;
                    continue;
                }
            }
        }

        if let Some(after_del) = rest.strip_prefix("~~") {
            if let Some(end) = find_closing_marker(after_del, "~~") {
                let inner = &after_del[..end];
                if !inner.trim().is_empty() {
                    out.push_str("<del>");
                    out.push_str(&format_inline(inner));
                    out.push_str("</del>");
                    i += 2 + end + 2;
                    continue;
                }
            }
        }

        if let Some(after_star) = rest.strip_prefix('*') {
            if let Some(end) = find_closing_single_star(after_star) {
                let inner = after_star[..end].trim();
                if !inner.is_empty() {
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

/// Parses `[label](url)` or `[label](<url with spaces>)`.
/// Documented URL behavior: angle brackets `<...>` allow spaces in the URL
/// (the closing `>` and `)` are both consumed, review E3); bare URLs are
/// truncated at the first whitespace character, but the full `(...)` span is
/// consumed so the remainder does not leak as visible text after the link
/// (review proposal P1).
fn parse_bracket_paren(s: &str) -> Option<(&str, &str, usize)> {
    debug_assert!(s.starts_with('['));
    let close_bracket = s[1..].find("](")?;
    let label = &s[1..1 + close_bracket];
    let url_start_raw = 1 + close_bracket + 2;
    // Leading whitespace between `](` and the URL is skipped (it is not part
    // of the URL, e.g. `[label](  https://example.com)`).
    let raw_slice = &s[url_start_raw..];
    let skipped = raw_slice.len() - raw_slice.trim_start().len();
    let url_start = url_start_raw + skipped;
    let url_slice = &raw_slice[skipped..];
    if let Some(after_lt) = url_slice.strip_prefix('<') {
        let end = after_lt.find('>')?;
        // The angle-bracket form must be closed by `)` as well; consume both
        // `>` and `)` (review E3: a stray `)` used to leak into the output).
        if !after_lt[end + 1..].starts_with(')') {
            return None;
        }
        return Some((label, &after_lt[..end], url_start + 1 + end + 2));
    }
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
            c if c.is_whitespace() => {
                // Truncate the URL at the whitespace, but consume the whole
                // `(...)` span so the remainder does not render as visible
                // junk after the link (review proposal P1).
                let mut inner_depth = 1usize;
                for (jdx, ch2) in url_slice[idx..].char_indices() {
                    match ch2 {
                        '(' => inner_depth += 1,
                        ')' => {
                            inner_depth -= 1;
                            if inner_depth == 0 {
                                return Some((label, &url_slice[..idx], url_start + idx + jdx + 1));
                            }
                        }
                        '\n' | '\r' => break,
                        _ => {}
                    }
                }
                return Some((label, &url_slice[..idx], url_start + idx));
            }
            _ => {}
        }
    }
    None
}

/// Length of the run of `*` characters at byte offset `start` of `text`.
fn star_run_len(text: &str, start: usize) -> usize {
    text[start..].bytes().take_while(|&b| b == b'*').count()
}

/// Finds the first run of at least `min_len` consecutive `*` characters
/// outside backtick spans in `s`; returns `(offset, run_length)`. An
/// unterminated code span hides any closer after it.
fn find_star_run(s: &str, min_len: usize) -> Option<(usize, usize)> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1].is_ascii() {
            // `\X` escapes (as emitted by `html_to_markdown`) hide the next
            // character from star-run detection (review E1).
            i += 2;
            continue;
        }
        if bytes[i] == b'`' {
            let end = s[i + 1..].find('`')?;
            i += end + 2;
            continue;
        }
        if bytes[i] == b'*' {
            let run = star_run_len(s, i);
            if run >= min_len {
                return Some((i, run));
            }
            i += run;
            continue;
        }
        i += 1;
    }
    None
}

/// Parity of the star-delimiter run lengths in `s` (outside code spans). A
/// non-zero value means `s` holds an unclosed single-`*` italic opener,
/// e.g. the `*italic` of `**bold *italic***`.
fn unmatched_star_parity(s: &str) -> usize {
    let mut parity = 0;
    let mut i = 0;
    let bytes = s.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1].is_ascii() {
            // Skip escaped characters so `\*` never counts as a delimiter
            // star (review E1).
            i += 2;
            continue;
        }
        if bytes[i] == b'`' {
            match s[i + 1..].find('`') {
                Some(end) => i += end + 2,
                None => break,
            }
            continue;
        }
        if bytes[i] == b'*' {
            let run = star_run_len(s, i);
            parity ^= run % 2;
            i += run;
            continue;
        }
        i += 1;
    }
    parity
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
        if rest.starts_with('\\') && rest[1..].bytes().next().is_some_and(|b| b.is_ascii()) {
            // `\X` escapes hide the next character from closer detection
            // (review E1); only skip when the escaped byte is ASCII so the
            // index always lands on a character boundary.
            i += 2;
            continue;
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

/// The Markdown-punctuation characters that `html_to_markdown` escapes with
/// a backslash; `format_inline` decodes them back to literal characters.
fn is_md_escapable(ch: char) -> bool {
    matches!(
        ch,
        '\\' | '`' | '*' | '_' | '|' | '~' | '[' | ']' | '#' | '>' | '-' | '+' | '.' | ')'
    )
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
