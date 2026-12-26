use super::logic::sanitize_url;
use super::markdown::html_unescape;

#[derive(Debug, Clone)]
enum HtmlNode {
    Text(String),
    Element {
        tag: String,
        attrs: Vec<(String, String)>,
        children: Vec<HtmlNode>,
    },
}

impl HtmlNode {
    fn attr(&self, name: &str) -> Option<&str> {
        match self {
            Self::Element { attrs, .. } => attrs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str()),
            Self::Text(_) => None,
        }
    }
}

fn is_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "br" | "hr" | "img" | "input" | "meta" | "link" | "wbr" | "col"
    )
}

fn parse_html_attrs(raw: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let name = raw[name_start..i].to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                value = html_unescape(&raw[val_start..i]);
                if i < bytes.len() {
                    i += 1;
                }
            } else {
                let val_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                value = html_unescape(&raw[val_start..i]);
            }
        }
        if !name.is_empty() {
            attrs.push((name, value));
        }
    }
    attrs
}

type OpenHtmlTag = (String, Vec<(String, String)>, Vec<HtmlNode>);

fn parse_html_fragment(html: &str) -> Vec<HtmlNode> {
    let normalized = html.replace("\r\n", "\n");
    let mut stack: Vec<OpenHtmlTag> = vec![(String::new(), Vec::new(), Vec::new())];
    let mut i = 0;

    while i < normalized.len() {
        let rest = &normalized[i..];
        if rest.starts_with("<!--") {
            // An unclosed `<!--` swallows the rest of the input as comment
            // content; `i` must always advance to avoid an infinite loop.
            match rest.find("-->") {
                Some(end) => i += end + 3,
                None => i = normalized.len(),
            }
            continue;
        }

        if rest.starts_with('<') {
            if let Some(gt) = find_tag_close(rest) {
                let tag_body = rest[1..gt].trim();
                i += gt + 1;
                if let Some(close_name) = tag_body.strip_prefix('/') {
                    let close_name = close_name.trim().to_ascii_lowercase();
                    if let Some(pos) = stack.iter().rposition(|(t, _, _)| *t == close_name) {
                        if pos > 0 {
                            while stack.len() > pos {
                                let (t, a, ch) = stack.pop().unwrap();
                                let node = HtmlNode::Element {
                                    tag: t,
                                    attrs: a,
                                    children: ch,
                                };
                                stack.last_mut().unwrap().2.push(node);
                            }
                        }
                    }
                } else if !tag_body.is_empty() && !tag_body.starts_with('!') {
                    let self_closing = tag_body.ends_with('/');
                    let inner = tag_body.strip_suffix('/').unwrap_or(tag_body).trim();
                    let (name_part, attr_part) = match inner.find(char::is_whitespace) {
                        Some(idx) => (&inner[..idx], &inner[idx..]),
                        None => (inner, ""),
                    };
                    let tag = name_part.to_ascii_lowercase();
                    let attrs = parse_html_attrs(attr_part);
                    if self_closing || is_void_tag(&tag) {
                        stack.last_mut().unwrap().2.push(HtmlNode::Element {
                            tag,
                            attrs,
                            children: Vec::new(),
                        });
                    } else {
                        stack.push((tag, attrs, Vec::new()));
                    }
                }
                continue;
            }
        }

        let next_lt = rest[1..].find('<').map_or(rest.len(), |idx| idx + 1);
        let text = html_unescape(&rest[..next_lt]);
        stack.last_mut().unwrap().2.push(HtmlNode::Text(text));
        i += next_lt;
    }

    while stack.len() > 1 {
        let (t, a, ch) = stack.pop().unwrap();
        let node = HtmlNode::Element {
            tag: t,
            attrs: a,
            children: ch,
        };
        stack.last_mut().unwrap().2.push(node);
    }

    stack.pop().map(|(_, _, ch)| ch).unwrap_or_default()
}

fn find_tag_close(s: &str) -> Option<usize> {
    let mut quote: Option<u8> = None;
    for (idx, b) in s.bytes().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(idx),
            None => {}
        }
    }
    None
}

/// Converts HTML edited in the DOM back into clean Markdown.
#[must_use]
pub fn html_to_markdown(html: &str) -> String {
    let nodes = parse_html_fragment(html);
    let mut blocks = Vec::new();
    nodes_to_blocks(&nodes, &mut blocks);

    if blocks.iter().all(String::is_empty) {
        return String::new();
    }

    blocks.join("\n").trim_matches('\n').to_string()
}

/// Escapes Markdown-significant characters in a plain text node so that
/// re-parsing the serialized markdown reproduces the original text
/// (WYSIWYG -> Markdown -> WYSIWYG round trips stay faithful).
///
/// Unconditionally escaped: `\`, backtick, `*`, `_`, `|`, `~`, `[`, `]`.
/// Line-start only: `#`, `>`, leading `-`/`+`, and ordered-list markers
/// `N. ` / `N) ` (the separator character is escaped there).
fn escape_md_text(text: &str) -> String {
    text.split('\n')
        .map(escape_md_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn escape_md_line(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;

    // Escape a leading ordered-list marker `N. ` / `N) ` by escaping its
    // separator, so `1. x` does not re-parse as a list item.
    if bytes.first().is_some_and(u8::is_ascii_digit) {
        let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
        if let Some(&sep) = bytes.get(digits) {
            let after_sep = bytes.get(digits + 1);
            if (sep == b'.' || sep == b')') && after_sep.is_none_or(|&b| b == b' ' || b == b'\t') {
                out.push_str(&line[..digits]);
                out.push('\\');
                out.push(sep as char);
                i = digits + 1;
            }
        }
    }

    for ch in line[i..].chars() {
        match ch {
            '\\' | '`' | '*' | '_' | '|' | '~' | '[' | ']' => {
                out.push('\\');
                out.push(ch);
            }
            // Characters that are only special at the start of a line.
            '-' | '+' | '#' | '>' if out.is_empty() => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn is_block_tag(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "div"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "ul"
            | "ol"
            | "pre"
            | "blockquote"
            | "table"
            | "hr"
    )
}

fn has_block_child(nodes: &[HtmlNode]) -> bool {
    nodes.iter().any(|node| match node {
        HtmlNode::Element { tag, children, .. } => is_block_tag(tag) || has_block_child(children),
        HtmlNode::Text(_) => false,
    })
}

fn nodes_to_blocks(nodes: &[HtmlNode], blocks: &mut Vec<String>) {
    let mut inline_buf = String::new();
    let flush_inline = |buf: &mut String, out: &mut Vec<String>| {
        let cleaned = buf.replace('\u{00A0}', " ");
        if !cleaned.trim().is_empty() {
            out.push(cleaned.trim_matches('\n').to_string());
        }
        buf.clear();
    };

    for node in nodes {
        match node {
            HtmlNode::Text(t) => {
                if t.trim().is_empty() && inline_buf.is_empty() {
                    continue;
                }
                let cleaned = t.replace(['\u{00A0}', '\n'], " ");
                inline_buf.push_str(&escape_md_text(&cleaned));
            }
            HtmlNode::Element {
                tag,
                attrs,
                children,
            } => {
                if !is_block_tag(tag) {
                    inline_buf.push_str(&element_to_inline(tag, attrs, children));
                    continue;
                }

                flush_inline(&mut inline_buf, blocks);

                match tag.as_str() {
                    "hr" => blocks.push("---".to_string()),
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        let lvl = tag[1..].parse::<usize>().unwrap_or(1).clamp(1, 6);
                        let hashes = "#".repeat(lvl);
                        let text = nodes_to_inline(children).trim().to_string();
                        blocks.push(format!("{hashes} {text}"));
                    }
                    "pre" => {
                        let code_node = children
                            .iter()
                            .find(|c| matches!(c, HtmlNode::Element { tag, .. } if tag == "code"));
                        let lang = code_node
                            .and_then(extract_code_lang)
                            .or_else(|| extract_code_lang(node))
                            .unwrap_or_default();
                        let raw_body = match code_node {
                            Some(HtmlNode::Element { children: cc, .. }) => nodes_to_plain_pre(cc),
                            _ => nodes_to_plain_pre(children),
                        };
                        let body = raw_body.strip_suffix('\n').unwrap_or(&raw_body);
                        blocks.push(format!("```{lang}\n{body}\n```"));
                    }
                    "blockquote" => {
                        let quote_text = if has_block_child(children) {
                            let mut inner = Vec::new();
                            nodes_to_blocks(children, &mut inner);
                            inner.join("\n")
                        } else {
                            nodes_to_inline(children)
                        };
                        let prefixed = quote_text
                            .trim_matches('\n')
                            .split('\n')
                            .map(|line| {
                                if line.is_empty() {
                                    ">".to_string()
                                } else {
                                    format!("> {line}")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                        blocks.push(prefixed);
                    }
                    "ul" => collect_list_items(children, false, 1, 0, blocks),
                    "ol" => {
                        let start = node
                            .attr("start")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(1);
                        collect_list_items(children, true, start, 0, blocks);
                    }
                    "table" => collect_table_rows(children, blocks),
                    "p" | "div" => {
                        if has_block_child(children) {
                            nodes_to_blocks(children, blocks);
                        } else {
                            let text = nodes_to_inline(children);
                            blocks.push(text.trim_matches('\n').to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    flush_inline(&mut inline_buf, blocks);
}

fn extract_code_lang(node: &HtmlNode) -> Option<String> {
    if let Some(lang) = node.attr("data-lang") {
        let clean: String = lang
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !clean.is_empty() {
            return Some(clean);
        }
    }
    if let Some(cls) = node.attr("class") {
        for part in cls.split_whitespace() {
            if let Some(lang) = part.strip_prefix("language-") {
                let clean: String = lang
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                if !clean.is_empty() {
                    return Some(clean);
                }
            }
        }
    }
    None
}

fn collect_list_items(
    nodes: &[HtmlNode],
    ordered: bool,
    start: usize,
    indent: usize,
    blocks: &mut Vec<String>,
) {
    let mut index = start;
    let pad = "  ".repeat(indent);

    for node in nodes {
        if let HtmlNode::Element { tag, children, .. } = node {
            if tag == "li" {
                let mut inline_parts = Vec::new();
                let mut nested_lists = Vec::new();
                for child in children {
                    match child {
                        HtmlNode::Element { tag: ctag, .. } if ctag == "ul" || ctag == "ol" => {
                            nested_lists.push(child);
                        }
                        _ => inline_parts.push(child.clone()),
                    }
                }
                // A `<br>` inside the item would serialize to a raw newline,
                // breaking the item into a continuation line that re-parses
                // outside the list (#150). Emit `<br>` so the item stays one
                // entry; `format_inline` decodes `<br>` back to a line break.
                let text = nodes_to_inline(&inline_parts).trim().replace('\n', "<br>");
                let marker = if ordered {
                    let m = format!("{index}. ");
                    index += 1;
                    m
                } else {
                    "- ".to_string()
                };
                blocks.push(format!("{pad}{marker}{text}"));

                for nested in nested_lists {
                    if let HtmlNode::Element {
                        tag: ntag,
                        children: nchildren,
                        ..
                    } = nested
                    {
                        let nstart = nested
                            .attr("start")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(1);
                        collect_list_items(nchildren, ntag == "ol", nstart, indent + 1, blocks);
                    }
                }
                continue;
            }
            // A nested list placed directly inside a list (without a wrapping
            // <li>) must not be dropped either (#151).
            if tag == "ul" || tag == "ol" {
                let nstart = node
                    .attr("start")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(1);
                collect_list_items(children, tag == "ol", nstart, indent + 1, blocks);
                continue;
            }
        }
        // Stray text or non-`li`/non-list content directly inside a ul/ol
        // (browsers and pasted HTML do not force-wrap it): emit it as an
        // implicit list item so the content survives serialization (#151).
        // Block structure inside the stray node is flattened; its text is
        // preserved.
        let text = nodes_to_inline(std::slice::from_ref(node))
            .trim()
            .replace('\n', "<br>");
        if text.is_empty() {
            continue;
        }
        let marker = if ordered {
            let m = format!("{index}. ");
            index += 1;
            m
        } else {
            "- ".to_string()
        };
        blocks.push(format!("{pad}{marker}{text}"));
    }
}

fn collect_table_rows(nodes: &[HtmlNode], blocks: &mut Vec<String>) {
    // Each row carries its source section. Only rows from <thead> become the
    // Markdown header; a header-less table keeps an empty placeholder header
    // instead of promoting its first body row (#157). The placeholder is
    // padded by `format_row` to one cell per column, so it always matches the
    // separator's column count and re-parses as a table with an empty
    // <thead>, which serializes back to the same Markdown (review E4).
    let mut rows: Vec<(bool, Vec<String>)> = Vec::new();
    collect_tr_recursive(nodes, false, &mut rows);
    if rows.is_empty() {
        return;
    }

    let col_count = rows.iter().map(|(_, r)| r.len()).max().unwrap_or(0);
    if col_count == 0 {
        return;
    }

    let format_row = |cells: &[String]| -> String {
        let padded: Vec<&str> = (0..col_count)
            .map(|i| cells.get(i).map_or("", String::as_str))
            .collect();
        format!("| {} |", padded.join(" | "))
    };

    let mut header: Option<Vec<String>> = None;
    let mut body: Vec<&Vec<String>> = Vec::new();
    for (in_thead, row) in &rows {
        if *in_thead && header.is_none() {
            header = Some(row.clone());
        } else {
            body.push(row);
        }
    }

    blocks.push(format_row(header.as_deref().unwrap_or(&[])));
    let sep: Vec<&str> = vec!["---"; col_count];
    blocks.push(format!("| {} |", sep.join(" | ")));
    for row in body {
        blocks.push(format_row(row));
    }
}

/// Flattens a nested table into one text line per row (cells joined with
/// spaces), used by the `table` case of `element_to_inline` (#152).
fn collect_nested_table_text(nodes: &[HtmlNode], rows: &mut Vec<String>) {
    for node in nodes {
        if let HtmlNode::Element { tag, children, .. } = node {
            match tag.as_str() {
                "tr" => {
                    let cells: Vec<String> = children
                        .iter()
                        .filter_map(|c| {
                            if let HtmlNode::Element {
                                tag: ct,
                                children: cc,
                                ..
                            } = c
                            {
                                if ct == "td" || ct == "th" {
                                    return Some(nodes_to_inline(cc).trim().to_string());
                                }
                            }
                            None
                        })
                        .collect();
                    if !cells.is_empty() {
                        rows.push(cells.join(" "));
                    }
                }
                "thead" | "tbody" | "tfoot" => collect_nested_table_text(children, rows),
                _ => {}
            }
        }
    }
}

fn span_attr(cell: &HtmlNode, name: &str) -> usize {
    cell.attr(name)
        .and_then(|v| v.parse::<usize>().ok())
        .map_or(1, |n| n.max(1))
}

/// Collects table rows as `(in_thead, cells)` pairs, expanding
/// `colspan`/`rowspan` with repeat semantics: a spanned cell's content is
/// repeated into every column/row it covers, so no spanning information is
/// silently dropped by the markdown conversion. Rows outside any section (and
/// `tbody`/`tfoot` rows) are body rows; only `thead` rows may become the
/// Markdown header (#157).
fn collect_tr_recursive(nodes: &[HtmlNode], in_thead: bool, rows: &mut Vec<(bool, Vec<String>)>) {
    // Fixed cells carried over from previous rows (rowspan), indexed by how
    // many rows ahead they apply (`pending[k]` = cells for the k-th next row).
    let mut pending: Vec<Vec<Option<String>>> = Vec::new();

    for node in nodes {
        if let HtmlNode::Element { tag, children, .. } = node {
            match tag.as_str() {
                "tr" => {
                    let mut row: Vec<Option<String>> = if pending.is_empty() {
                        Vec::new()
                    } else {
                        pending.remove(0)
                    };
                    let mut col = 0;
                    for cell in children {
                        if let HtmlNode::Element {
                            tag: ctag,
                            children: cchildren,
                            ..
                        } = cell
                        {
                            if ctag != "th" && ctag != "td" {
                                continue;
                            }
                            // `|` is already escaped inside `nodes_to_inline`
                            // (text-node escaping), so no extra pass here.
                            // Line breaks (from `<br>` or nested tables)
                            // become `<br>` so cell structure survives and
                            // round trips stay stable (#150/#152).
                            let content = nodes_to_inline(cchildren).trim().replace('\n', "<br>");
                            let colspan = span_attr(cell, "colspan");
                            let rowspan = span_attr(cell, "rowspan");
                            while matches!(row.get(col), Some(Some(_))) {
                                col += 1;
                            }
                            for c in col..col + colspan {
                                while row.len() <= c {
                                    row.push(None);
                                }
                                row[c] = Some(content.clone());
                            }
                            for ahead in 0..rowspan - 1 {
                                while pending.len() <= ahead {
                                    pending.push(Vec::new());
                                }
                                for c in col..col + colspan {
                                    while pending[ahead].len() <= c {
                                        pending[ahead].push(None);
                                    }
                                    pending[ahead][c] = Some(content.clone());
                                }
                            }
                            col += colspan;
                        }
                    }
                    if row.iter().any(Option::is_some) {
                        rows.push((
                            in_thead,
                            row.into_iter().map(|c| c.unwrap_or_default()).collect(),
                        ));
                    }
                }
                "thead" => collect_tr_recursive(children, true, rows),
                "tbody" | "tfoot" => collect_tr_recursive(children, false, rows),
                _ => {}
            }
        }
    }
}

fn nodes_to_inline(nodes: &[HtmlNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            HtmlNode::Text(t) => out.push_str(&escape_md_text(&t.replace(['\u{00A0}', '\n'], " "))),
            HtmlNode::Element {
                tag,
                attrs,
                children,
            } => out.push_str(&element_to_inline(tag, attrs, children)),
        }
    }
    out
}

fn wrap_non_empty(children: &[HtmlNode], prefix: &str, suffix: &str) -> String {
    let inner = nodes_to_inline(children);
    if inner.is_empty() {
        String::new()
    } else {
        format!("{prefix}{inner}{suffix}")
    }
}

fn element_to_inline(tag: &str, attrs: &[(String, String)], children: &[HtmlNode]) -> String {
    let attr = |key: &str| {
        attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    };
    match tag {
        "br" => "\n".to_string(),
        "strong" | "b" => wrap_non_empty(children, "**", "**"),
        "em" | "i" => wrap_non_empty(children, "*", "*"),
        "u" => wrap_non_empty(children, "<u>", "</u>"),
        "mark" => wrap_non_empty(children, "<mark>", "</mark>"),
        "del" | "s" | "strike" => wrap_non_empty(children, "~~", "~~"),
        "code" => {
            let raw = nodes_to_plain_text(children);
            if raw.contains('`') {
                format!("`` {raw} ``")
            } else {
                format!("`{raw}`")
            }
        }
        "a" => {
            let label = nodes_to_inline(children);
            let safe = attr("href").map(sanitize_url).unwrap_or_default();
            if safe.is_empty() {
                label
            } else {
                format!("[{label}]({safe})")
            }
        }
        "img" => {
            let alt = attr("alt").unwrap_or("");
            let safe = attr("src").map(sanitize_url).unwrap_or_default();
            if safe.is_empty() {
                alt.to_string()
            } else {
                format!("![{alt}]({safe})")
            }
        }
        "span" => {
            let inner = nodes_to_inline(children);
            if let Some(style) = attr("style") {
                if style.to_ascii_lowercase().contains("background-color") && !inner.is_empty() {
                    return format!("<mark>{inner}</mark>");
                }
            }
            inner
        }
        // Documented behavior (#152): Markdown table syntax cannot nest, so a
        // nested table inside a cell is flattened to inline text -- one line
        // per row (cells joined with spaces), rows joined with `<br>` so row
        // boundaries survive serialization. Text content is preserved; the
        // nested column/row structure is intentionally not representable.
        "table" => {
            let mut rows: Vec<String> = Vec::new();
            collect_nested_table_text(children, &mut rows);
            rows.join("<br>")
        }
        _ => nodes_to_inline(children),
    }
}

fn nodes_to_plain_text(nodes: &[HtmlNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            HtmlNode::Text(t) => out.push_str(&t.replace('\u{00A0}', " ")),
            HtmlNode::Element { tag, children, .. } => {
                if tag == "br" {
                    out.push('\n');
                } else {
                    out.push_str(&nodes_to_plain_text(children));
                }
            }
        }
    }
    out
}

fn nodes_to_plain_pre(nodes: &[HtmlNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            HtmlNode::Text(t) => out.push_str(&t.replace('\u{00A0}', " ")),
            HtmlNode::Element { tag, children, .. } => match tag.as_str() {
                "br" => out.push('\n'),
                "div" | "p" => {
                    if !out.is_empty() && !out.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str(&nodes_to_plain_pre(children));
                    if !out.ends_with('\n') {
                        out.push('\n');
                    }
                }
                _ => out.push_str(&nodes_to_plain_pre(children)),
            },
        }
    }
    out
}
