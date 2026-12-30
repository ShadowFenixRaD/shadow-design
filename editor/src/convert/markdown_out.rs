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
//! # Recursion bound
//!
//! The writer recurses over the doc tree. Every untrusted-input path
//! (`html_to_doc`, `markdown_to_doc`) caps nesting at `MAX_NESTING_DEPTH`
//! (issue #167 review E1), so docs produced from pasted/loaded content are
//! always shallow enough for the recursion; a hand-built `Doc` nested deeper
//! than that is trusted local construction, outside the hostile-input
//! contract.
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
//! blockquotes (nested), bullet/ordered lists (start numbers, nesting),
//! thematic breaks (always the canonical `---` form, issue #209) and GFM
//! pipe tables all round-trip. Degradations:
//!
//! - `Marks::UNDERLINE` / `Marks::HIGHLIGHT` have no CommonMark syntax and
//!   are emitted as inline HTML (`<u>` / `<mark>`), which the importer maps
//!   back onto the mark set. Marked runs whose delimiter form would violate
//!   CommonMark's flanking rules (e.g. `a**~~b~~**`) or merge with an
//!   adjacent delimiter run fall back to inline HTML tags
//!   (`<strong>`/`<em>`/`<del>`) so the round trip stays faithful.
//! - Adjacent lists of the same kind merge into one list on re-parse (the
//!   markdown grammar has no way to keep them apart); the emitter cannot
//!   prevent that merge. List items are therefore separated by a blank
//!   line (the model does not record tight/loose), so a multi-item list
//!   emits the same string as the merged form of adjacent one-item lists.
//!   Numbered lists whose emitted numbers would not line up after a merge
//!   stay unrepresentable.
//! - A table without header rows gains an empty header row (GFM requires
//!   one); cell-level `th` flags inside body rows and column alignments are
//!   not representable in pipe tables.
//! - Thematic breaks always emit the canonical `---` form; the imported
//!   delimiter character (`***`/`___`) is not recorded in the model.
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

/// A thematic break: a line of 3+ identical `-`/`*`/`_` characters
/// separated by spaces and nothing else. `- --` (a bullet item whose
/// content is `--`) is such a line, so the emitter must never let one
/// escape from a marker or a paragraph.
fn is_thematic_break(line: &str) -> bool {
    let Some(m) = line.chars().find(|c| !c.is_whitespace()) else {
        return false;
    };
    if !matches!(m, '-' | '*' | '_') {
        return false;
    }
    line.chars().filter(|c| *c == m).count() >= 3
        && line.chars().all(|c| c == m || c.is_whitespace())
}

/// Escape a single line's leading marker (see [`escape_line_starts`]).
fn escape_line_start(line: &str) -> String {
    // A bare thematic-break line would re-parse as a rule (no text), and a
    // lone `-`/`=` line underlines the previous line as a setext heading —
    // both would destroy content, so disable them by escaping the first
    // character. (pulldown-cmark accepts even one or two dashes as a
    // setext underline, so every all-dash/all-equals line is dangerous.)
    let uniform = |target: char| !line.is_empty() && line.chars().all(|c| c == target);
    if is_thematic_break(line) || uniform('-') || uniform('=') {
        return format!("\\{line}");
    }
    let after = line.chars().nth(1);
    // `>` opens a blockquote even without a trailing space; the other
    // line-start markers need a space (or end of line) to be markers.
    let marker_breaks = |c: char| match c {
        '>' => true,
        '#' | '-' | '+' | '*' => matches!(after, None | Some(' ')),
        _ => false,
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
        // Single pass instead of consecutive `str::replace` calls. Each
        // replacement introduces only backslashes and the escaped character
        // itself, neither of which is a target of a later pass in the old
        // chain (`\\`, `<`, `>` order), so per-char mapping is exactly
        // equivalent to the previous chained replaces.
        let escaped: String = dest
            .chars()
            .flat_map(|c| match c {
                '\\' => ['\\', '\\'],
                '<' => ['\\', '<'],
                '>' => ['\\', '>'],
                other => [other],
            })
            .collect();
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
        // Thematic break (issue #209): the canonical `---` line. Blocks are
        // joined with blank lines (write_blocks), so the line can never
        // merge into an adjacent paragraph as a setext underline.
        Block::HorizontalRule => out.push_str("---"),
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
                // Blank line between items: the model does not record
                // tight/loose lists (both parse to the same blocks), and
                // the loose form makes a multi-item list's emission equal
                // to the merged emission of adjacent one-item lists, which
                // keeps the round trip stable.
                out.push_str("\n\n");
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
            let mut first_line = piece_lines.next().unwrap_or("").to_owned();
            // Marker + content can form a thematic break (`-` + `--`);
            // escape the first content character so it re-parses as an
            // item, not a rule.
            if marker
                .chars()
                .next()
                .is_some_and(|c| matches!(c, '-' | '*' | '_'))
                && is_thematic_break(&format!("{marker} {first_line}"))
            {
                first_line = format!("\\{first_line}");
            }
            lines.push(
                format!("{indent}{marker} {first_line}")
                    .trim_end()
                    .to_owned(),
            );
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

    let separator = format!("| {} |", vec!["---"; cols].join(" | "));
    let row_line = |row: &crate::doc::Row, cols: usize| -> String {
        let mut cells_md: Vec<String> = Vec::with_capacity(cols);
        for cell in row.cells() {
            cells_md.push(cell_markdown(cell));
        }
        // Hand-built ragged rows: pad short rows so columns line up.
        while cells_md.len() < cols {
            cells_md.push(String::new());
        }
        format!("| {} |", cells_md.join(" | "))
    };

    let mut lines: Vec<String> = Vec::with_capacity(rows.len() + 2);
    for row in rows {
        lines.push(row_line(row, cols));
        if row.is_header() {
            // GFM order: header row, then the separator, then body rows.
            lines.push(separator.clone());
        }
    }
    if !has_header {
        // GFM requires a header row: emit an empty one (module docs), same
        // cell shape as body rows so pulldown-cmark re-parses it.
        lines.insert(0, format!("| {} |", vec![String::new(); cols].join(" | ")));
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
                // Block-level nested content (e.g. a nested table, issue
                // #167 audit L4) serializes to multi-line markdown whose
                // `|` characters would split the host cell on re-parse.
                // Escape the cell-breaking and re-parse-sensitive
                // characters (the inline path escapes them the same way),
                // so the cell stays intact, the content survives as
                // literal text and the form is a fixed point. The `<br>`
                // row separators are inserted *after* the `<` escaping so
                // they stay real breaks for the inline-cell path.
                // Single pass instead of consecutive `str::replace` calls.
                // The `<br>` substitution is last in both forms, so its
                // angle brackets stay real breaks (see comment above); the
                // backslashes introduced by the first two mappings are not
                // targets of any later mapping, so per-char mapping equals
                // the previous chained replaces exactly.
                let flat: String = s
                    .chars()
                    .flat_map(|c| match c {
                        '|' => ['\\', '|'],
                        '<' => ['\\', '<'],
                        '\n' => ['<', 'b', 'r'],
                        other => [other],
                    })
                    .collect();
                parts.push(flat);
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
///
/// Trailing hard breaks are dropped: their backslash form only parses as a
/// break when a newline follows, so a trailing one would re-parse as a
/// dangling literal backslash (stability would break on the second pass).
fn inline_markdown(inlines: &[Inline], nl: NewlineStyle) -> String {
    let end = inlines
        .iter()
        .rposition(|inline| !inline.is_hard_break())
        .map_or(0, |last| last + 1);
    let mut raw = String::new();
    write_inlines(&inlines[..end], &mut raw, nl);
    let escaped = escape_line_starts(&raw);
    escaped.trim().to_owned()
}

/// Write inline nodes in document order (no trimming — that is the caller's
/// job so block writers can decide per line).
fn write_inlines(inlines: &[Inline], out: &mut String, nl: NewlineStyle) {
    // Canonicalize before writing: adjacent text runs with identical marks
    // emit as one run, mirroring the importer's `coalesce`, so both sides
    // normalize the same way and the emitted form is a fixed point.
    let inlines = coalesce_runs(inlines);
    for (idx, inline) in inlines.iter().enumerate() {
        match inline {
            Inline::Text { text, marks } => {
                // Flanking context: the characters directly around this run
                // in the emitted output (see `write_text`).
                let prev = out.chars().last();
                let next = next_boundary_char(&inlines[idx + 1..], nl);
                write_text(text, *marks, out, nl, prev, next);
            }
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
/// around it when the delimiters would re-parse (see below), otherwise the
/// run falls back to inline HTML wrappers (`<strong>`/`<em>`/`<del>`),
/// which have no flanking rules and are mapped back onto the same marks by
/// the importer. HTML wrappers (underline/highlight) are always used, since
/// CommonMark has no syntax for them.
///
/// `prev`/`next` are the characters surrounding the run in the emitted line
/// (block start / block end = `None`). CommonMark emphasis delimiters only
/// parse when their flanking is right: an opener fails when it is followed
/// by punctuation and preceded by a word character, a closer fails when it
/// is preceded by punctuation and followed by a word character. Two adjacent
/// delimiter runs of the same character would also merge into one longer run
/// and change the parse. Both cases would silently corrupt the round trip,
/// so they trigger the HTML fallback instead.
#[allow(clippy::too_many_arguments)]
fn write_text(
    text: &str,
    marks: Marks,
    out: &mut String,
    nl: NewlineStyle,
    prev: Option<char>,
    next: Option<char>,
) {
    if text.is_empty() {
        return;
    }
    let has_code = marks.contains(Marks::CODE);
    let core: String = if has_code {
        // Code spans are literal; a newline inside one would be normalized
        // to a space by the parser, so flatten it deterministically. A
        // padding space keeps adjacent code spans from merging their
        // backtick runs (CommonMark strips exactly one space per side).
        let raw = text.replace('\n', " ");
        if prev == Some('`') || next == Some('`') {
            code_span(&format!(" {raw} "))
        } else {
            code_span(&raw)
        }
    } else {
        escape_text(text, nl)
    };

    // Delimiter wrappers, innermost first (strike < bold < italic). Marks
    // never combine with code spans here (code content is literal).
    let opens: [(&str, Marks); 3] = [
        ("~~", Marks::STRIKE),
        ("**", Marks::BOLD),
        ("*", Marks::ITALIC),
    ];
    let active: Vec<(&str, Marks)> = opens
        .into_iter()
        .filter(|(_, m)| !has_code && marks.contains(*m))
        .collect();
    let outer = active.len().saturating_sub(1);

    // Characters adjacent to the outermost delimiter pair. Inner delimiter
    // runs always sit next to the outer run's punctuation, so only the
    // outermost pair can violate the flanking rules.
    let after_open = {
        let mut s: String = active[..outer].iter().map(|(m, _)| *m).collect();
        s.push_str(&core);
        s.chars().next().unwrap_or(' ')
    };
    let before_close = {
        let mut s = core.clone();
        for (md, _) in active[..outer].iter().rev() {
            s.push_str(md);
        }
        s.chars().next_back().unwrap_or(' ')
    };

    // Emphasis whose content starts or ends with whitespace does not parse,
    // so such runs never use delimiters.
    let edge_safe = !core.trim().is_empty()
        && !core.starts_with(char::is_whitespace)
        && !core.ends_with(char::is_whitespace);
    let flank_safe = edge_safe
        && (is_word_char(after_open) || !prev.is_some_and(is_word_char))
        && (is_word_char(before_close) || !next.is_some_and(is_word_char));
    let first_delim = active
        .get(outer)
        .and_then(|(m, _)| m.chars().next())
        .or(has_code.then_some('`'));
    let merge_safe = !matches!(
        (prev, first_delim),
        (Some('*'), Some('*')) | (Some('~'), Some('~')) | (Some('`'), Some('`'))
    );

    let mut s = core;
    if flank_safe && merge_safe {
        for (md, _) in &active {
            s = format!("{md}{s}{md}");
        }
    } else if !active.is_empty() && !has_code {
        // Delimiters would not re-parse: wrap in inline HTML tags instead;
        // the importer maps them back onto the same marks. (Code runs drop
        // their marks instead — a documented degradation for a combination
        // the editor UI does not produce.)
        for (tag, mark) in [
            ("strong", Marks::BOLD),
            ("em", Marks::ITALIC),
            ("del", Marks::STRIKE),
        ] {
            if marks.contains(mark) {
                s = format!("<{tag}>{s}</{tag}>");
            }
        }
    }
    if !has_code {
        // No CommonMark syntax: inline HTML keeps the marks visible in the
        // source and in WYSIWYG rendering; the importer maps `<u>`/`<mark>`
        // back onto the mark set.
        if marks.contains(Marks::UNDERLINE) {
            s = format!("<u>{s}</u>");
        }
        if marks.contains(Marks::HIGHLIGHT) {
            s = format!("<mark>{s}</mark>");
        }
    }
    out.push_str(&s);
}

/// Merge adjacent [`Inline::Text`] runs carrying identical marks (the
/// emitter-side mirror of the importer's canonical form).
fn coalesce_runs(inlines: &[Inline]) -> Vec<Inline> {
    let mut result: Vec<Inline> = Vec::with_capacity(inlines.len());
    for inline in inlines {
        if let Inline::Text { text, marks } = inline {
            if let Some(Inline::Text {
                text: prev,
                marks: prev_marks,
            }) = result.last_mut()
            {
                if prev_marks == marks {
                    prev.push_str(text);
                    continue;
                }
            }
        }
        result.push(inline.clone());
    }
    result
}

/// Word character for the CommonMark flanking rules: alphanumeric only.
/// `_` is ASCII *punctuation* per the spec, so a delimiter run next to a
/// (possibly escaped) `_` must fall back to HTML tags — treating it as a
/// word char let runs like `**\_\_d\_\_**a` emit, which re-parses as
/// literal text when followed by alphanumerics (found by the proptest).
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
}

/// The first character the *next* inline will emit in the output line.
///
/// Right-side flanking context for the current run; `None` means end of
/// block, which behaves like whitespace. Marked runs always open with a
/// punctuation character (delimiter run or HTML tag), code runs with a
/// backtick.
fn next_boundary_char(next: &[Inline], nl: NewlineStyle) -> Option<char> {
    match next.first()? {
        Inline::Text { text, marks } => {
            if text.is_empty() {
                return next_boundary_char(&next[1..], nl);
            }
            if marks.contains(Marks::CODE) {
                Some('`')
            } else if !marks.is_empty() {
                Some('*')
            } else {
                escape_text(text, nl).chars().next()
            }
        }
        Inline::HardBreak => Some(match nl {
            NewlineStyle::Backslash => '\\',
            NewlineStyle::Br => '<',
        }),
        Inline::Link { .. } => Some('['),
        Inline::Image { .. } => Some('!'),
    }
}

#[cfg(test)]
mod tests {
    use super::{doc_to_markdown, escape_line_start, format_dest};
    use crate::doc::{Block, Doc, Inline, List, ListItem, Marks};

    #[cfg(feature = "markdown")]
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

    #[cfg(feature = "markdown")]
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

    #[cfg(feature = "markdown")]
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
            Block::paragraph(vec![
                Inline::text("x  "),
                Inline::HardBreak,
                Inline::text("y"),
            ]),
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

    #[cfg(feature = "markdown")]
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

    #[cfg(all(feature = "markdown", feature = "html"))] // exercises both importers
    #[test]
    fn thematic_break_emits_canonical_form_and_round_trips() {
        // Issue #209: the node exports as the canonical `---` line and the
        // whole chain markdown and HTML round-trips it faithfully.
        let doc = Doc::from_blocks(vec![
            Block::text("a"),
            Block::horizontal_rule(),
            Block::text("b"),
        ]);
        let md = doc_to_markdown(&doc);
        assert_eq!(md, "a\n\n---\n\nb\n", "got: {md:?}");
        assert_eq!(crate::markdown_to_doc(&md), doc);
        // Adjacent rules and a rule at either document edge stay distinct
        // blocks (blank-line joining keeps them from merging).
        let edges = Doc::from_blocks(vec![
            Block::horizontal_rule(),
            Block::horizontal_rule(),
            Block::text("tail"),
        ]);
        let md = doc_to_markdown(&edges);
        assert_eq!(md, "---\n\n---\n\ntail\n", "got: {md:?}");
        assert_eq!(crate::markdown_to_doc(&md), edges);
        // doc -> HTML -> doc preserves the break as well (acceptance).
        let html = crate::doc_to_html(&doc);
        assert!(html.contains("<hr>"), "got: {html}");
        assert_eq!(crate::html_to_doc(&html), doc);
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

    #[cfg(feature = "markdown")]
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
