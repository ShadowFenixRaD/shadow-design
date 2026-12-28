//! [`Doc`] → HTML export: the hand-rolled serializer of issue #167.
//!
//! Design mirrors [`doc_to_markdown`](crate::doc_to_markdown): **one writer
//! per node kind**, and **escaping centralized per context** — text nodes
//! go through [`escape_text`], attribute values through [`escape_attr`], and
//! URLs through
//! [`normalize_url`](crate::convert::sanitize::normalize_url) on the way
//! out. That is the HTML form of the lookalike-line class of bugs (#166):
//! text that could reparse as markup (`<script>`, `</p>`, `"`, `<a href=
//! "javascript:...">` payloads in hand-built docs) is escaped or
//! neutralized, never embedded raw.
//!
//! # Escaping strategy
//!
//! - Text content: `&` `<` `>` are escaped. That is sufficient for text
//!   positions (a `<`/`>` pair can no longer form a tag), and escaping `>`
//!   as well also neutralizes `--!>`-style comment terminators.
//! - Attribute values (href, src, alt, class, start, colspan/rowspan are
//!   numeric): `&` `"` `<` `>` are escaped, so no value can break out of
//!   its quoted attribute.
//! - URLs are re-sanitized at emit time (defense in depth): a hand-built
//!   `Doc` with a `javascript:` href exports as plain content without the
//!   `<a>` wrapper; an unsafe image src exports nothing.
//!
//! # Round-trip guarantees
//!
//! # Recursion bound
//!
//! The emitter recurses over the doc tree. Every untrusted-input path
//! (`html_to_doc`, `markdown_to_doc`) caps nesting at `MAX_NESTING_DEPTH`
//! (issue #167 review E1), so docs produced from pasted/loaded content are
//! always shallow enough for the recursion; a hand-built `Doc` nested deeper
//! than that is trusted local construction, outside the hostile-input
//! contract.
//!
//! The output is a normalized form: `parse(emit(doc))` re-imports to an
//! equivalent document and `emit(parse(emit(doc))) == emit(doc)`
//! (property-tested). Paragraph blocks inside containers (list items,
//! table cells, blockquotes) are always wrapped in `<p>` so re-import
//! reconstructs the same block list; empty paragraphs/headings emit
//! nothing; list `start` is emitted only when it differs from 1; cell
//! spans only when above 1; tables group header rows into `<thead>` and
//! the rest into `<tbody>` (no phantom sections — audit L10).

use crate::convert::sanitize::normalize_url;
use crate::doc::{Block, Cell, Doc, Inline, Marks, Row};

/// Export a document tree as sanitized HTML.
///
/// Faithful inverse of [`html_to_doc`](crate::html_to_doc) for the covered
/// constructs; see the [module docs](self) for the escaping strategy.
#[must_use]
pub fn doc_to_html(doc: &Doc) -> String {
    let mut out = String::new();
    emit_blocks(doc.blocks(), &mut out);
    out
}

// ---------------------------------------------------------------------------
// Escaping (centralized — every writer goes through these)
// ---------------------------------------------------------------------------

/// Escape a text node so it can never reparse as markup.
fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Clean a code-block language to the bare-identifier form the importer
/// accepts back (`[A-Za-z0-9_-]`), so the emitted HTML is a fixed point
/// even for hand-built docs with exotic language strings. `None` (or an
/// all-exotic value) emits no class, mirroring the importer's cleanup.
fn clean_lang(lang: Option<&str>) -> Option<String> {
    let cleaned: String = lang?
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

/// Escape an attribute value (always emitted double-quoted).
fn escape_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Block writers
// ---------------------------------------------------------------------------

/// The inline mark tags, in a fixed open/close order (outermost first).
/// Shared semantics with the importer's `mark_of_tag` and the markdown
/// exporter's inline-HTML fallback.
const MARK_TAGS: [(Marks, &str); 6] = [
    (Marks::BOLD, "strong"),
    (Marks::ITALIC, "em"),
    (Marks::UNDERLINE, "u"),
    (Marks::STRIKE, "del"),
    (Marks::HIGHLIGHT, "mark"),
    (Marks::CODE, "code"),
];

fn emit_blocks(blocks: &[Block], out: &mut String) {
    for block in blocks {
        emit_block(block, out);
    }
}

fn emit_block(block: &Block, out: &mut String) {
    match block {
        Block::Paragraph { inline } => emit_paragraph(inline, out),
        Block::Heading { level, inline } => {
            if is_blank_inline(inline) {
                return; // empty headings emit nothing (mirrors the importer)
            }
            out.push_str(&format!("<h{level}>"));
            emit_inlines(inline, out);
            out.push_str(&format!("</h{level}>"));
        }
        Block::Quote { blocks } => {
            out.push_str("<blockquote>");
            emit_blocks(blocks, out);
            out.push_str("</blockquote>");
        }
        Block::CodeBlock { lang, text } => {
            out.push_str("<pre><code");
            if let Some(lang) = clean_lang(lang.as_deref()) {
                out.push_str(&format!(" class=\"language-{}\"", escape_attr(&lang)));
            }
            out.push('>');
            out.push_str(&escape_text(text));
            out.push_str("</code></pre>");
        }
        Block::List(list) => {
            if list.is_ordered() {
                if list.start() > 1 {
                    out.push_str(&format!("<ol start=\"{}\">", list.start()));
                } else {
                    out.push_str("<ol>");
                }
            } else {
                out.push_str("<ul>");
            }
            for item in list.item_list_items() {
                out.push_str("<li>");
                emit_blocks(item.blocks(), out);
                out.push_str("</li>");
            }
            out.push_str(if list.is_ordered() { "</ol>" } else { "</ul>" });
        }
        Block::ListItem(item) => {
            // A stray list item outside a list (only constructible in-crate):
            // emit its content as a paragraph so nothing is lost.
            emit_blocks(item.blocks(), out);
        }
        Block::Table(table) => emit_table(table, out),
        // Thematic break (issue #209): the html_in importer maps `<hr>`
        // back onto the same node, keeping doc->HTML->doc a fixed point.
        Block::HorizontalRule => out.push_str("<hr>"),
    }
}

fn emit_paragraph(inline: &[Inline], out: &mut String) {
    if is_blank_inline(inline) {
        return; // empty paragraphs emit nothing (mirrors the importer)
    }
    out.push_str("<p>");
    emit_inlines(inline, out);
    out.push_str("</p>");
}

/// Whether an inline run carries no visible content (empty, or only
/// whitespace text nodes) — the importer never produces such paragraphs
/// from HTML, so the emitter drops them for symmetry.
fn is_blank_inline(inline: &[Inline]) -> bool {
    !inline.iter().any(|node| match node {
        Inline::Text { text, .. } => !text.chars().all(char::is_whitespace),
        _ => true,
    })
}

fn emit_table(table: &crate::doc::Table, out: &mut String) {
    out.push_str("<table>");
    // Group by section in document order: thead runs, then tbody runs.
    let mut index = 0;
    let rows = table.rows();
    while index < rows.len() {
        let header = rows[index].is_header();
        out.push_str(if header { "<thead>" } else { "<tbody>" });
        while index < rows.len() && rows[index].is_header() == header {
            emit_row(&rows[index], out);
            index += 1;
        }
        out.push_str(if header { "</thead>" } else { "</tbody>" });
    }
    out.push_str("</table>");
}

fn emit_row(row: &Row, out: &mut String) {
    out.push_str("<tr>");
    for cell in row.cells() {
        emit_cell(cell, out);
    }
    out.push_str("</tr>");
}

fn emit_cell(cell: &Cell, out: &mut String) {
    let tag = if cell.is_header() { "th" } else { "td" };
    out.push_str(&format!(
        "<{tag}{}{}>",
        if cell.colspan() > 1 {
            format!(" colspan=\"{}\"", cell.colspan())
        } else {
            String::new()
        },
        if cell.rowspan() > 1 {
            format!(" rowspan=\"{}\"", cell.rowspan())
        } else {
            String::new()
        },
    ));
    emit_blocks(cell.blocks(), out);
    out.push_str(&format!("</{tag}>"));
}

// ---------------------------------------------------------------------------
// Inline writer
// ---------------------------------------------------------------------------

/// Inline writer with an open-mark state machine: runs whose mark set is
/// unchanged continue inside the same open tags (adjacent same-mark runs
/// share one pair), and on a mark-set change all open tags are closed
/// (innermost first) and the new set re-opened in the canonical order.
/// Close-then-reopen keeps the tag nesting well-formed for any mark
/// transition (an incremental open/close scheme can interleave tags and
/// produce mismatched nesting like `<em>a<strong>b</em></strong>`).
struct InlineWriter {
    out: String,
    /// Open mark tags, outermost first (the open stack).
    open_stack: Vec<&'static str>,
    open: Marks,
}

impl InlineWriter {
    fn new(out: &mut String) -> Self {
        Self {
            out: std::mem::take(out),
            open_stack: Vec::new(),
            open: Marks::NONE,
        }
    }

    fn text(&mut self, text: &str, marks: Marks) {
        if text.is_empty() {
            return;
        }
        if marks != self.open {
            for &tag in self.open_stack.iter().rev() {
                self.out.push_str(&format!("</{tag}>"));
            }
            self.open_stack.clear();
            for &(mark, tag) in MARK_TAGS.iter() {
                if marks.contains(mark) {
                    self.out.push_str(&format!("<{tag}>"));
                    self.open_stack.push(tag);
                }
            }
            self.open = marks;
        }
        self.out.push_str(&escape_text(text));
    }

    fn raw(&mut self, fragment: &str) {
        self.out.push_str(fragment);
    }

    /// Emit content in an isolated mark scope: close every open mark tag
    /// first, run `f` with fresh mark state, then close whatever `f` left
    /// open. Prevents marks opened inside a nested inline container (a
    /// link's content) from leaking across its closing tag and crossing
    /// the container's tag nesting.
    fn scope<F: FnOnce(&mut Self)>(&mut self, f: F) {
        self.close_open_marks();
        f(self);
        self.close_open_marks();
    }

    fn close_open_marks(&mut self) {
        for &tag in self.open_stack.iter().rev() {
            self.out.push_str(&format!("</{tag}>"));
        }
        self.open_stack.clear();
        self.open = Marks::NONE;
    }

    fn finish(mut self) -> String {
        self.close_open_marks();
        std::mem::take(&mut self.out)
    }
}

fn emit_inlines(inline: &[Inline], out: &mut String) {
    let mut writer = InlineWriter::new(out);
    emit_inlines_into(&mut writer, inline);
    *out = writer.finish();
}

fn emit_inlines_into(writer: &mut InlineWriter, inline: &[Inline]) {
    for node in inline {
        match node {
            Inline::Text { text, marks } => writer.text(text, *marks),
            Inline::HardBreak => writer.raw("<br>"),
            Inline::Link { href, content } => {
                // Defense in depth: re-sanitize on the way out, so a
                // hand-built Doc can never export an unsafe URL.
                let href = normalize_url(href);
                if href.is_empty() {
                    // Neutralized: emit the content without the link.
                    emit_inlines_into(writer, content);
                    continue;
                }
                // The whole `<a>...</a>` gets its own mark scope: outer
                // marks are closed before the `<a>` opens, and marks
                // opened inside it close before `</a>`, so tag nesting
                // can never cross.
                writer.scope(|w| {
                    w.raw(&format!("<a href=\"{}\">", escape_attr(&href)));
                    emit_inlines_into(w, content);
                    w.raw("</a>");
                });
            }
            Inline::Image { src, alt } => {
                let src = normalize_url(src);
                if src.is_empty() {
                    continue; // unsafe src: the image is dropped
                }
                writer.raw(&format!(
                    "<img src=\"{}\" alt=\"{}\">",
                    escape_attr(&src),
                    escape_attr(alt)
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests;
