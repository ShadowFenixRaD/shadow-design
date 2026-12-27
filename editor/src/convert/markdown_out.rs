//! [`Doc`] → Markdown export: the hand-rolled serializer of issue #166.
//!
//! Design (report §B5, Lexical `MarkdownExport` pattern): **one writer per
//! node kind**, and **escaping centralized per node kind** in the `escape`
//! helpers below — no node writer ever embeds raw text into the output
//! without passing through them. That is what makes audit finding M2
//! (unescaped markdown-significant characters mutating content on re-parse)
//! structurally impossible: the emitter always escapes what the matching
//! [`markdown_to_doc`](crate::markdown_to_doc) parser decodes.
//!
//! # Stability guarantees
//!
//! - The output is a normalized form: `emit(parse(emit(doc))) == emit(doc)`
//!   (property-tested in `tests/markdown_roundtrip.rs`).
//! - No trailing-whitespace churn: lines never end with spaces (hard breaks
//!   use the backslash form, never the two-space form; empty blockquote/list
//!   markers are emitted bare). Code block content is the one exception — it
//!   is literal by definition.
//! - Blocks are joined with blank lines; the document ends with a single
//!   newline (or is empty).
//!
//! # Covered constructs and documented degradations
//!
//! Headings 1–6 (`#`..`######`), paragraphs, emphasis/strong/strikethrough,
//! inline code, links (angle-bracket destinations when needed), images, hard
//! breaks, fenced code blocks (fence length adapts to the content),
//! blockquotes (nested), bullet/ordered lists (start numbers, nesting) and
//! GFM pipe tables all round-trip. Degradations:
//!
//! - `Marks::UNDERLINE` / `Marks::HIGHLIGHT` have no CommonMark syntax and
//!   are emitted as inline HTML (`<u>` / `<mark>`); import degrades them to
//!   literal text (the HTML converters of #167 own the real handling).
//! - A table without header rows gains an empty header row (GFM requires
//!   one); cell-level `th` flags inside body rows and column alignments are
//!   not representable in pipe tables.
//! - Empty paragraphs and empty headings emit nothing (there is no empty
//!   paragraph in the markdown grammar).

use crate::doc::{Block, Cell, Doc, Inline, List, Marks};

/// Export a document tree as markdown.
///
/// Faithful inverse of [`markdown_to_doc`](crate::markdown_to_doc) for the
/// covered grammar; see the [module docs](self) for the exact degradation
/// list. The output is deterministic and free of trailing-whitespace churn
/// (code block content excepted).
#[must_use]
pub fn doc_to_markdown(doc: &Doc) -> String {
    let mut out = String::new();
    write_blocks(doc.blocks(), &mut out);
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

// ---------------------------------------------------------------------------
// Escaping (centralized — every text writer goes through these)
// ---------------------------------------------------------------------------

/// How a line break inside a text run is serialized.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NewlineStyle {
    /// Paragraph context: backslash hard break (`\` + newline).
    Backslash,
    /// Table cell context: `<br>` (a real newline would end the row).
    Br,
}

/// Escape markdown-significant characters of a text run.
///
/// The escape set is exactly the punctuation that could change the meaning
/// of the emitted line: CommonMark backslash escapes cover all of them, so
/// re-parsing decodes back to the original characters.
fn escape_text(text: &str, nl: NewlineStyle) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '`' => out.push_str("\\`"),
            '*' => out.push_str("\\*"),
            '_' => out.push_str("\\_"),
            '[' => out.push_str("\\["),
            ']' => out.push_str("\\]"),
            '<' => out.push_str("\\<"),
            '|' => out.push_str("\\|"),
            '~' => out.push_str("\\~"),
            '&' => out.push_str("\\&"),
            '\n' => match nl {
                NewlineStyle::Backslash => out.push_str("\\\n"),
                NewlineStyle::Br => out.push_str("<br>"),
            },
            _ => out.push(ch),
        }
    }
    out
}

/// Escape line-start markers on every line of an inline-content fragment.
///
/// Characters that are only special at the beginning of a line (`#`, `>`,
/// `-`, `+`, `*` as list/thematic-break/quote markers and `N.`/`N)` ordered
/// markers) are backslash-escaped there. Applied to inline content *before*
/// block writers add their own markers, so emitted `#`/`>`/`-` prefixes are
/// never touched.
fn escape_line_starts(content: &str) -> String {
    let mut out = String::with_capacity(content.len() + 4);
    for (i, line) in content.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&escape_line_start(line));
    }
    out
}

/// Escape a single line's leading marker (see [`escape_line_starts`]).
fn escape_line_start(line: &str) -> String {
    let after = line.chars().nth(1);
    let marker_breaks = |c: char| {
        matches!(c, '#' | '>' | '-' | '+' | '*') && matches!(after, None | Some(' '))
    };
    if let Some(first) = line.chars().next().filter(|&c| marker_breaks(c)) {
        return format!("\\{first}{}", &line[1..]);
    }
    // Ordered list marker: digit run followed by `.`/`)` and space-or-EOL.
    let digits = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 {
        if let Some(rest) = line[digits..].split_at_checked(1).map(|(_, r)| r) {
            let sep = line[digits..].chars().next().unwrap_or(' ');
            let breaks = rest.is_empty() || rest.starts_with(' ');
            if breaks && matches!(sep, '.' | ')') {
                return format!("{}\\{}{}", &line[..digits], sep, rest);
            }
        }
    }
    line.to_owned()
}

/// A markdown inline-code span whose content survives re-parsing verbatim.
///
/// The fence is one backtick longer than the longest backtick run inside the
/// content; when the content has edge spaces or backticks, CommonMark's
/// strip-one-space rule applies, so a padding space is added on each side.
fn code_span(content: &str) -> String {
    let mut max_run = 0usize;
    let mut run = 0usize;
    for ch in content.chars() {
        if ch == '`' {
            run += 1;
            max_run = max_run.max(run);
        } else {
            run = 0;
        }
    }
    let ticks = "`".repeat(max_run + 1);
    let padded = content.contains('`')
        || content.starts_with(' ')
        || content.ends_with(' ')
        || content.is_empty();
    if padded {
        format!("{ticks} {content} {ticks}")
    } else {
        format!("{ticks}{content}{ticks}")
    }
}

/// A link/image destination, angle-bracketed when the raw form would not
/// re-parse to the same URL (spaces, parentheses, angle brackets, empty).
fn format_dest(dest: &str) -> String {
    let needs_angle = dest.is_empty()
        || dest
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '(' | ')' | '<' | '>'));
    if needs_angle {
        let escaped = dest
            .replace('\\', "\\\\")
            .replace('<', "\\<")
            .replace('>', "\\>");
        format!("<{escaped}>")
    } else {
        dest.to_owned()
    }
}

// ---------------------------------------------------------------------------
// Block writers (one per node kind)
// ---------------------------------------------------------------------------

/// Write top-level blocks joined with blank lines.
fn write_blocks(blocks: &[Block], out: &mut String) {
    let mut first = true;
    for block in blocks {
        let mut piece = String::new();
        write_block(block, &mut piece);
        if piece.is_empty() {
            continue;
        }
        if !first {
            out.push_str("\n\n");
        }
        first = false;
        out.push_str(&piece);
    }
}

/// Write one block (no surrounding blank lines). Empty output means the
/// block emits nothing (empty paragraph/heading — see module docs).
fn write_block(block: &Block, out: &mut String) {
    match block {
        Block::Paragraph { inline } => {
            let s = inline_markdown(inline, NewlineStyle::Backslash);
            out.push_str(&s);
        }
        Block::Heading { level, inline } => {
            let s = inline_markdown(inline, NewlineStyle::Backslash);
            if s.is_empty() {
                return;
            }
            out.push_str(&"#".repeat(usize::from(*level)));
            out.push(' ');
            out.push_str(&s);
        }
        Block::Quote { blocks } => write_quote(blocks, out),
        Block::CodeBlock { lang, text } => write_code_block(lang.as_deref(), text, out),
        Block::List(list) => write_list(list, "", out),
        // A stray top-level list item (hand-built doc): degrade to a bullet.
        Block::ListItem(item) => write_item(item, "-", "", out),
        Block::Table(table) => write_table(table, out),
    }
}

/// Write a blockquote: `> ` on every line, recursion for nested blocks.
fn write_quote(blocks: &[Block], out: &mut String) {
    let mut inner = String::new();
    write_blocks(blocks, &mut inner);
    if inner.is_empty() {
        out.push('>');
        return;
    }
    let lines: Vec<&str> = inner.split('\n').collect();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if line.is_empty() {
            out.push('>');
        } else {
            out.push_str("> ");
            out.push_str(line);
        }
    }
}

/// Write a fenced code block; the fence is longer than any backtick run in
/// the content so the content can never close it early.
fn write_code_block(lang: Option<&str>, text: &str, out: &mut String) {
    let mut max_run = 0usize;
    let mut run = 0usize;
    for ch in text.chars() {
        if ch == '`' {
            run += 1;
            max_run = max_run.max(run);
        } else {
            run = 0;
        }
    }
    let fence_len = (max_run + 1).max(3);
    let fence = "`".repeat(fence_len);
    out.push_str(&fence);
    if let Some(lang) = lang.map(str::trim).filter(|l| !l.is_empty()) {
        // An info string lives on the fence line; drop control characters
        // so it can never break the line structure.
        let lang: String = lang.chars().filter(|c| !c.is_control()).collect();
        out.push(' ');
        out.push_str(lang.trim());
    }
    out.push('\n');
    if !text.is_empty() {
        out.push_str(text);
        if !text.ends_with('\n') {
            out.push('\n');
        }
    }
    out.push_str(&fence);
}

/// Write a bullet/ordered list at the given indentation.
fn write_list(list: &List, indent: &str, out: &mut String) {
    let mut number = list.start();
    let mut first = true;
    for item in list.items() {
        if let Block::ListItem(item) = item {
            let marker = if list.is_ordered() {
                let m = format!("{}.", number);
                number = number.saturating_add(1);
                m
            } else {
                "-".to_owned()
            };
            let mut piece = String::new();
            write_item(item, &marker, indent, &mut piece);
            if piece.is_empty() {
                continue;
            }
            if !first {
                out.push('\n');
            }
            first = false;
            out.push_str(&piece);
        }
    }
}

/// Write one list item: marker on the first line, continuation and nested
/// blocks indented past the marker (marker width + 1 spaces).
fn write_item(item: &crate::doc::ListItem, marker: &str, indent: &str, out: &mut String) {
    let blocks = item.blocks();
    let child_indent = format!("{indent}{}", " ".repeat(marker.len() + 1));
    let mut lines: Vec<String> = Vec::new();
    for block in blocks {
        let mut piece = String::new();
        write_block(block, &mut piece);
        if piece.is_empty() {
            continue;
        }
        if lines.is_empty() {
            // First block rides on the marker line when possible.
            let mut piece_lines = piece.split('\n');
            let first_line = piece_lines.next().unwrap_or("");
            lines.push(format!("{indent}{marker} {first_line}").trim_end().to_owned());
            for cont in piece_lines {
                if cont.is_empty() {
                    lines.push(child_indent.clone());
                } else {
                    lines.push(format!("{child_indent}{cont}"));
                }
            }
        } else {
            for (i, l) in piece.split('\n').enumerate() {
                if i == 0 {
                    lines.push(String::new()); // blank line between blocks
                }
                if l.is_empty() {
                    lines.push(child_indent.clone());
                } else {
                    lines.push(format!("{child_indent}{l}"));
                }
            }
        }
    }
    if lines.is_empty() {
        // Empty item: bare marker (no trailing whitespace).
        out.push_str(&format!("{indent}{marker}"));
        return;
    }
    out.push_str(&lines.join("\n"));
}

/// Write a GFM pipe table; rows are padded to the grid width so no cell
/// content is lost on re-parse (audit M1 normalization).
fn write_table(table: &crate::doc::Table, out: &mut String) {
    let rows = table.rows();
    let cols = rows
        .iter()
        .map(|row| row.cells().len())
        .max()
        .unwrap_or(0)
        .max(1);
    let has_header = rows.iter().any(|row| row.is_header());

    let mut lines: Vec<String> = Vec::with_capacity(rows.len() + 2);
    if !has_header {
        // GFM requires a header row: emit an empty one (module docs).
        lines.push(format!("|{}|", "  |".repeat(cols)));
    }
    let separator = format!("{}|", " --- |".repeat(cols));
    if has_header {
        lines.push(separator.clone());
    }
    for row in rows {
        let mut cells_md: Vec<String> = Vec::with_capacity(cols);
        for cell in row.cells() {
            cells_md.push(cell_markdown(cell));
        }
        // Hand-built ragged rows: pad short rows so columns line up.
        while cells_md.len() < cols {
            cells_md.push(String::new());
        }
        lines.push(format!("| {} |", cells_md.join(" | ")));
    }
    if !has_header {
        lines.insert(1, separator);
    }
    out.push_str(&lines.join("\n"));
}

/// Markdown for one table cell: inline content with `<br>` line breaks.
fn cell_markdown(cell: &Cell) -> String {
    let mut parts: Vec<String> = Vec::new();
    for block in cell.blocks() {
        match block.inline_content() {
            Some(inline) => parts.push(inline_markdown(inline, NewlineStyle::Br)),
            None => {
                let mut s = String::new();
                write_block(block, &mut s);
                parts.push(s.replace('\n', "<br>"));
            }
        }
    }
    let joined = parts
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("<br>");
    joined.trim().to_owned()
}

// ---------------------------------------------------------------------------
// Inline writers
// ---------------------------------------------------------------------------

/// Render inline content to a single normalized fragment: escaped, with
/// line-start markers neutralized and edges trimmed.
fn inline_markdown(inlines: &[Inline], nl: NewlineStyle) -> String {
    let mut raw = String::new();
    write_inlines(inlines, &mut raw, nl);
    let escaped = escape_line_starts(&raw);
    escaped.trim().to_owned()
}

/// Write inline nodes in document order (no trimming — that is the caller's
/// job so block writers can decide per line).
fn write_inlines(inlines: &[Inline], out: &mut String, nl: NewlineStyle) {
    for inline in inlines {
        match inline {
            Inline::Text { text, marks } => write_text(text, *marks, out, nl),
            Inline::HardBreak => match nl {
                NewlineStyle::Backslash => out.push_str("\\\n"),
                NewlineStyle::Br => out.push_str("<br>"),
            },
            Inline::Link { href, content } => {
                out.push('[');
                write_inlines(content, out, nl);
                out.push(']');
                out.push('(');
                out.push_str(&format_dest(href));
                out.push(')');
            }
            Inline::Image { src, alt } => {
                out.push_str("![");
                // Alt is a plain string: escape brackets/backslashes and
                // never let a newline escape the bracket pair.
                let alt = escape_text(alt, NewlineStyle::Br);
                out.push_str(&alt);
                out.push(']');
                out.push('(');
                out.push_str(&format_dest(src));
                out.push(')');
            }
        }
    }
}

/// Write one text run with its marks (the single-writer entry for text).
///
/// Composition order: the text itself is either a code span (literal) or
/// escaped; markdown emphasis wrappers (strike/bold/italic) are applied
/// around it when the boundaries are delimiter-safe; HTML wrappers
/// (underline/highlight) always, since CommonMark has no syntax for them.
fn write_text(text: &str, marks: Marks, out: &mut String, nl: NewlineStyle) {
    if text.is_empty() {
        return;
    }
    let has_code = marks.contains(Marks::CODE);
    let core: String = if has_code {
        // Code spans are literal; a newline inside one would be normalized
        // to a space by the parser, so flatten it deterministically.
        code_span(&text.replace('\n', " "))
    } else {
        escape_text(text, nl)
    };

    // Markdown emphasis delimiters need delimiter-safe boundaries: content
    // with edge whitespace or that is whitespace-only does not parse as
    // emphasis, so marks are dropped there (documented degradation).
    let delimiter_safe = !core.trim().is_empty()
        && !core.starts_with(char::is_whitespace)
        && !core.ends_with(char::is_whitespace);

    let mut s = core;
    if delimiter_safe {
        if marks.contains(Marks::STRIKE) {
            s = format!("~~{s}~~");
        }
        if marks.contains(Marks::BOLD) {
            s = format!("**{s}**");
        }
        if marks.contains(Marks::ITALIC) {
            s = format!("*{s}*");
        }
    }
    if !has_code {
        // No CommonMark syntax: inline HTML keeps the marks visible in the
        // source and in WYSIWYG rendering; markdown import degrades them to
        // literal text (the html converters of #167 own the real handling).
        if marks.contains(Marks::UNDERLINE) {
            s = format!("<u>{s}</u>");
        }
        if marks.contains(Marks::HIGHLIGHT) {
            s = format!("<mark>{s}</mark>");
        }
    }
    out.push_str(&s);
}

#[cfg(test)]
mod tests {
    use super::{doc_to_markdown, escape_line_start, format_dest};
    use crate::doc::{Block, Doc, Inline, List, ListItem, Marks};

    #[test]
    fn heading_paragraph_and_marks() {
        let doc = Doc::from_blocks(vec![
            Block::heading(2, vec![Inline::text("Title")]),
            Block::paragraph(vec![
                Inline::text("a "),
                Inline::marked("b", Marks::BOLD),
                Inline::text(" "),
                Inline::marked("c", Marks::BOLD.with_italic()),
                Inline::text(" "),
                Inline::marked("d", Marks::STRIKE),
                Inline::text(" "),
                Inline::marked("e", Marks::CODE),
            ]),
        ]);
        let md = doc_to_markdown(&doc);
        assert_eq!(md, "## Title\n\na **b** ***c*** ~~d~~ `e`\n", "got: {md:?}");
        // The normalized form re-parses to an equal document.
        assert_eq!(crate::markdown_to_doc(&md), doc);
    }

    #[test]
    fn adjacent_marked_runs_stay_stable() {
        // No separator between runs: adjacent delimiter runs must still
        // re-parse to the same marks (L5-class check on the emitter side).
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::marked("b", Marks::BOLD),
            Inline::marked("c", Marks::BOLD.with_italic()),
        ])]);
        let md = doc_to_markdown(&doc);
        let back = crate::markdown_to_doc(&md);
        let md2 = doc_to_markdown(&back);
        assert_eq!(md, md2, "emit must be idempotent, got {md:?} vs {md2:?}");
        assert_eq!(back, doc, "marks must survive the round trip");
    }

    #[test]
    fn escaping_is_structural() {
        // Audit M2 shape: text that looks like markdown stays text.
        let doc = Doc::from_blocks(vec![Block::text("*literal* # heading 1. item > quote")]);
        let md = doc_to_markdown(&doc);
        // Only line-start markers are escaped; mid-line characters are not
        // special and stay readable.
        assert_eq!(md, "\\*literal\\* # heading 1. item > quote\n");
        // And it re-parses to the same document.
        let back = crate::markdown_to_doc(&md);
        assert_eq!(back, doc);
    }

    #[test]
    fn no_trailing_whitespace_churn() {
        let doc = Doc::from_blocks(vec![
            Block::paragraph(vec![Inline::text("x  "), Inline::HardBreak, Inline::text("y")]),
            Block::quote(Vec::new()),
            Block::List(List::bullet(vec![ListItem { blocks: Vec::new() }])),
        ]);
        let md = doc_to_markdown(&doc);
        for line in md.lines() {
            assert_eq!(
                line.trim_end(),
                line,
                "trailing whitespace in line {line:?} of {md:?}"
            );
        }
    }

    #[test]
    fn code_block_fence_adapts_to_content() {
        let doc = Doc::from_blocks(vec![Block::code_block(Some("rust"), "has ``` inside")]);
        let md = doc_to_markdown(&doc);
        assert!(md.starts_with("```` "), "got: {md:?}");
        // First-pass normalization: the emitter guarantees a trailing
        // newline inside the fence, so re-parsing adds it; from there the
        // emitted form is a fixed point (idempotence, module docs).
        let back = crate::markdown_to_doc(&md);
        assert_eq!(doc_to_markdown(&back), md, "emit must be idempotent");
    }

    #[test]
    fn link_destinations_use_angle_brackets_when_needed() {
        assert_eq!(format_dest("https://x.dev/a"), "https://x.dev/a");
        assert_eq!(format_dest("a b"), "<a b>");
        assert_eq!(format_dest("a(b)c"), "<a(b)c>");
        assert_eq!(format_dest(""), "<>");
    }

    #[test]
    fn line_start_escaping_covers_markers() {
        assert_eq!(escape_line_start("# x"), "\\# x");
        assert_eq!(escape_line_start("- x"), "\\- x");
        assert_eq!(escape_line_start("> x"), "\\> x");
        assert_eq!(escape_line_start("12. x"), "12\\. x");
        assert_eq!(escape_line_start("3)"), "3\\)");
        // Not markers: untouched.
        assert_eq!(escape_line_start("**bold**"), "**bold**");
        assert_eq!(escape_line_start("1.5 liters"), "1.5 liters");
        assert_eq!(escape_line_start("#hash"), "#hash");
    }

    #[test]
    fn escape_text_round_trips_through_the_parser() {
        for raw in [
            "*star* _under_ `tick` [br] <ang> | pipe | ~tilde~ \\bslash\\ &amp; entity",
            "# hash > quote - dash + plus 1. num",
        ] {
            let doc = Doc::from_blocks(vec![Block::text(raw)]);
            let md = doc_to_markdown(&doc);
            let back = crate::markdown_to_doc(&md);
            assert_eq!(back, doc, "text {raw:?} emitted {md:?}");
        }
    }
}