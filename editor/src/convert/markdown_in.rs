//! Markdown → [`Doc`] import via pulldown-cmark (issue #166, Fase 3).
//!
//! Replaces the hand-rolled markdown scanning of the old `markdown.rs`
//! pipeline for the document model: pulldown-cmark's event stream is folded
//! into a frame stack that mirrors [`Doc`]'s block tree (report §B5). This is
//! the root-cause fix for the parsing defect classes #106 (fence/heading/
//! list/table) and audit findings M1 (ragged tables) / L5 (nested emphasis):
//! delimiter parsing is spec-driven instead of heuristic.
//!
//! # Coverage
//!
//! Covered constructs: ATX + setext headings (levels 1–6 → [`Block::heading`]),
//! paragraphs, emphasis/strong/strikethrough (→ `Marks`), inline code
//! (→ `Marks::CODE`), links, images (alt text flattened to a string), hard
//! breaks (backslash / two-space forms), fenced **and** indented code blocks,
//! blockquotes (nested), bullet and ordered lists (with start number, nested
//! items, multi-block items), thematic breaks (`---`/`***`/`___` →
//! [`Block::HorizontalRule`], issue #209) and GFM pipe tables (header/body
//! rows, ragged rows repaired to a rectangular grid — audit M1).
//!
//! # Documented degradations (graceful, never panics)
//!
//! - **Soft breaks** become [`Inline::HardBreak`]: the model has no separate
//!   soft-break node and dropping the break would lose the line boundary; the
//!   emitter reproduces it as a backslash hard break, so the normalized form
//!   is stable across round trips.
//! - **Raw HTML** (block or inline) is preserved as literal text, so pasted
//!   HTML fragments survive as visible content instead of vanishing; it is
//!   not converted into document structure (that is the html_in converter,
//!   issue #167). Exceptions: the inline mark tags the exporter emits
//!   (`<strong>`/`<em>`/`<del>`, plus the `b`/`i`/`s`/`u`/`ins`/`mark`
//!   aliases) map back onto the matching `Marks`, so the flanking-safe HTML
//!   fallback of the emitter round-trips; and `<br>` becomes an explicit
//!   [`Inline::HardBreak`], matching the html_in importer and the emitter's
//!   `<br>` output (keeping the form a fixed point inside table cells).
//! - **Table alignment and cell-level `th`/`td` flags in body rows** are not
//!   representable in the pipe-table markdown the emitter produces. A table
//!   without any header row gains an empty header row on export because GFM
//!   requires one; the import side never invents one.
//! - **Unresolved reference links** (`[text][ref]` without a definition)
//!   arrive from pulldown-cmark as literal text and stay literal text.
//! - **Nesting deeper than `MAX_NESTING_DEPTH` block levels** (hostile
//!   input): further blockquote/list nesting is unwrapped — the content
//!   flows into the nearest open container instead of nesting further, so
//!   the produced doc is always shallow enough for the recursive emitters
//!   and the doc's recursive drop (issue #167 review E1 class).
//! - Smart punctuation, footnotes, definition lists, metadata blocks, math,
//!   superscript/subscript and task-list markers are **not enabled** in the
//!   parser options, so they can never silently mutate text content.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::convert::MAX_NESTING_DEPTH;
use crate::doc::{Block, Cell, Doc, Inline, List, ListItem, Marks, Row, Table};

/// Convert a markdown string into the document tree.
///
/// Every construct the covered grammar defines maps onto typed nodes;
/// anything else degrades gracefully (see the [module docs](self) for the
/// exact list) and never panics. The inverse operation is
/// [`doc_to_markdown`](crate::doc_to_markdown).
#[must_use]
pub fn markdown_to_doc(markdown: &str) -> Doc {
    let mut parser = InParser {
        doc: Doc::new(),
        frames: Vec::new(),
        inline_acc: Vec::new(),
        marks: Vec::new(),
        skipped_nesting: 0,
    };
    for event in Parser::new_ext(markdown, parser_options()) {
        parser.consume(event);
    }
    parser.doc
}

/// Parser options used for the import: GFM tables (the doc model has a
/// `Table` block) and strikethrough (the model has `Marks::STRIKE`). Text-
/// mutating or unrepresentable extensions are deliberately left off.
fn parser_options() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH
}

/// One open block-level node of the import.
enum Frame {
    Paragraph {
        inlines: Vec<Inline>,
    },
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Quote {
        blocks: Vec<Block>,
    },
    Item {
        blocks: Vec<Block>,
    },
    List {
        ordered: bool,
        start: u32,
        items: Vec<Block>,
    },
    Table {
        rows: Vec<Row>,
    },
    /// Marker frame: rows started while it is on the stack are thead rows.
    TableHead,
    Row {
        cells: Vec<Cell>,
        header: bool,
    },
    Cell {
        inlines: Vec<Inline>,
        header: bool,
    },
    CodeBlock {
        lang: Option<String>,
        text: String,
    },
    HtmlBlock {
        text: String,
    },
    /// Construct pulldown-cmark did not flag as covered (unrepresentable in
    /// the doc model); children are processed normally and land in whatever
    /// container is open, so their content is preserved.
    Opaque,
}

/// One open inline-level accumulator (link/image buffers).
enum InlineAcc {
    Link { href: String, buf: Vec<Inline> },
    Image { src: String, buf: Vec<Inline> },
}

struct InParser {
    doc: Doc,
    frames: Vec<Frame>,
    inline_acc: Vec<InlineAcc>,
    marks: Vec<Marks>,
    /// Number of blockquote/list/item starts skipped by the nesting cap
    /// (see [`InParser::start`]); their matching end events only decrement
    /// this counter instead of popping frames.
    skipped_nesting: usize,
}

impl InParser {
    fn consume(&mut self, event: Event<'_>) {
        // Code blocks receive their content as literal text events (no
        // inline structure); route them into the frame's text buffer.
        // Start/End events must still fall through to the frame machine.
        let is_code_content = matches!(
            event,
            Event::Text(_)
                | Event::Code(_)
                | Event::SoftBreak
                | Event::HardBreak
                | Event::Html(_)
                | Event::InlineHtml(_)
        );
        if is_code_content {
            if let Some(Frame::CodeBlock { text, .. }) = self.frames.last_mut() {
                match event {
                    Event::Text(t) | Event::Code(t) => text.push_str(t.as_ref()),
                    Event::SoftBreak | Event::HardBreak => text.push('\n'),
                    Event::Html(raw) | Event::InlineHtml(raw) => text.push_str(raw.as_ref()),
                    _ => {}
                }
                return;
            }
        }
        match event {
            Event::Start(tag) => self.start(&tag),
            Event::End(end) => self.end(end),
            Event::Text(text) => {
                let marks = self.current_marks();
                self.push_inline(Inline::marked(text.as_ref(), marks));
            }
            Event::Code(code) => {
                let marks = self.current_marks().with_code();
                self.push_inline(Inline::marked(code.as_ref(), marks));
            }
            Event::SoftBreak | Event::HardBreak => {
                // Both become an explicit hard break: the model has no
                // soft-break node (module docs, "Soft breaks").
                self.push_inline(Inline::HardBreak);
            }
            Event::Html(raw) => {
                // Block-level HTML: preserve as literal text (module docs).
                if let Some(Frame::HtmlBlock { text }) = self.frames.last_mut() {
                    text.push_str(raw.as_ref());
                } else {
                    self.push_inline(Inline::text(raw.as_ref()));
                }
            }
            Event::InlineHtml(raw) => self.inline_html(raw.as_ref()),
            Event::Rule => {
                // Thematic break (issue #209): a block node, so close any
                // implicit paragraph first (tight list items) and deliver
                // the rule like any other block.
                self.close_dangling_paragraph();
                self.push_block(Block::horizontal_rule());
            }
            // Uncovered or never-emitted-with-our-options events: drop
            // without panicking. Task markers, footnotes and math are
            // disabled in `parser_options`.
            Event::TaskListMarker(_)
            | Event::FootnoteReference(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_) => {}
        }
    }

    fn start(&mut self, tag: &Tag<'_>) {
        // A block-level start inside a list item/blockquote closes the
        // implicit paragraph opened by bare inline content (tight items):
        // `- a` then a nested list must nest the list into the item, not
        // into the item's trailing paragraph.
        let is_block_start = matches!(
            tag,
            Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::BlockQuote(_)
                | Tag::CodeBlock(_)
                | Tag::HtmlBlock
                | Tag::List(_)
                | Tag::Item
                | Tag::Table(_)
                | Tag::TableHead
                | Tag::TableRow
                | Tag::TableCell
                | Tag::FootnoteDefinition(_)
                | Tag::MetadataBlock(_)
        );
        if is_block_start {
            self.close_dangling_paragraph();
        }
        // Depth cap (issue #167 review E1 class): container starts at
        // MAX_NESTING_DEPTH open frames are not nested further — their
        // content flows into the current frame, so the produced doc can
        // never be deep enough to overflow the recursive emitters or the
        // doc's recursive drop. Ends re-sync via `skipped_nesting`.
        if matches!(tag, Tag::BlockQuote(_) | Tag::List(_) | Tag::Item)
            && self.frames.len() >= MAX_NESTING_DEPTH
        {
            self.skipped_nesting += 1;
            return;
        }
        match tag {
            Tag::Paragraph => self.frames.push(Frame::Paragraph {
                inlines: Vec::new(),
            }),
            Tag::Heading { level, .. } => self.frames.push(Frame::Heading {
                level: *level as u8,
                inlines: Vec::new(),
            }),
            Tag::BlockQuote(_) => self.frames.push(Frame::Quote { blocks: Vec::new() }),
            Tag::CodeBlock(kind) => {
                let lang = match kind {
                    CodeBlockKind::Indented => None,
                    CodeBlockKind::Fenced(info) => {
                        let trimmed = info.trim();
                        if trimmed.is_empty() {
                            None
                        } else {
                            Some(trimmed.to_owned())
                        }
                    }
                };
                self.frames.push(Frame::CodeBlock {
                    lang,
                    text: String::new(),
                });
            }
            Tag::HtmlBlock => self.frames.push(Frame::HtmlBlock {
                text: String::new(),
            }),
            Tag::List(start) => self.frames.push(Frame::List {
                ordered: start.is_some(),
                start: u32::try_from(start.unwrap_or(1)).unwrap_or(u32::MAX),
                items: Vec::new(),
            }),
            Tag::Item => self.frames.push(Frame::Item { blocks: Vec::new() }),
            Tag::Table(_) => self.frames.push(Frame::Table { rows: Vec::new() }),
            Tag::TableHead => self.frames.push(Frame::TableHead),
            Tag::TableRow => {
                let header = self.frames.iter().any(|f| matches!(f, Frame::TableHead));
                self.frames.push(Frame::Row {
                    cells: Vec::new(),
                    header,
                });
            }
            Tag::TableCell => {
                // pulldown-cmark emits the header cells directly under
                // `TableHead` without a `TableRow` wrapper; synthesize the
                // row frame first so cells land somewhere (closed on
                // End(TableHead)) and inherit the header flag.
                if matches!(self.frames.last(), Some(Frame::TableHead)) {
                    self.frames.push(Frame::Row {
                        cells: Vec::new(),
                        header: true,
                    });
                }
                let header = self
                    .frames
                    .iter()
                    .rev()
                    .find_map(|f| match f {
                        Frame::Row { header, .. } => Some(*header),
                        _ => None,
                    })
                    .unwrap_or(false);
                self.frames.push(Frame::Cell {
                    inlines: Vec::new(),
                    header,
                });
            }
            Tag::Emphasis => self.marks.push(Marks::ITALIC),
            Tag::Strong => self.marks.push(Marks::BOLD),
            Tag::Strikethrough => self.marks.push(Marks::STRIKE),
            Tag::Link { dest_url, .. } => self.inline_acc.push(InlineAcc::Link {
                href: dest_url.as_ref().to_owned(),
                buf: Vec::new(),
            }),
            Tag::Image { dest_url, .. } => self.inline_acc.push(InlineAcc::Image {
                src: dest_url.as_ref().to_owned(),
                buf: Vec::new(),
            }),
            // Unrepresentable constructs: process children transparently.
            Tag::FootnoteDefinition(_)
            | Tag::DefinitionList
            | Tag::DefinitionListTitle
            | Tag::DefinitionListDefinition
            | Tag::MetadataBlock(_)
            | Tag::Superscript
            | Tag::Subscript => self.frames.push(Frame::Opaque),
        }
    }

    fn end(&mut self, end: TagEnd) {
        // Counterpart of the nesting cap in `start`: the matching end of a
        // skipped container start only decrements the counter (ends arrive
        // strictly nested, so the innermost skip pairs first).
        if self.skipped_nesting > 0
            && matches!(end, TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Item)
        {
            self.skipped_nesting -= 1;
            return;
        }
        match end {
            TagEnd::Paragraph => {
                if let Some(Frame::Paragraph { inlines }) = self.frames.pop() {
                    if !inlines.is_empty() {
                        let block = Block::paragraph(coalesce(inlines));
                        self.push_block(block);
                    }
                }
            }
            TagEnd::Heading(_) => {
                if let Some(Frame::Heading { level, inlines }) = self.frames.pop() {
                    let block = Block::heading(level, coalesce(inlines));
                    self.push_block(block);
                }
            }
            TagEnd::BlockQuote(_) => {
                self.close_dangling_paragraph();
                if let Some(Frame::Quote { blocks }) = self.frames.pop() {
                    let block = Block::quote(blocks);
                    self.push_block(block);
                }
            }
            TagEnd::CodeBlock => {
                if let Some(Frame::CodeBlock { lang, text }) = self.frames.pop() {
                    let block = Block::code_block(lang.as_deref(), text);
                    self.push_block(block);
                }
            }
            TagEnd::HtmlBlock => {
                if let Some(Frame::HtmlBlock { text }) = self.frames.pop() {
                    // Degrade to a paragraph of literal text (module docs).
                    let block = Block::paragraph(vec![Inline::text(text.trim_end_matches('\n'))]);
                    self.push_block(block);
                }
            }
            TagEnd::List(_) => {
                if let Some(Frame::List {
                    ordered,
                    start,
                    items,
                }) = self.frames.pop()
                {
                    let list = List {
                        ordered,
                        start,
                        items,
                    };
                    self.push_block(Block::List(list));
                }
            }
            TagEnd::Item => {
                // Tight list items carry bare text without a Paragraph
                // wrapper (pulldown-cmark 0.13); close the implicit one.
                self.close_dangling_paragraph();
                if let Some(Frame::Item { blocks }) = self.frames.pop() {
                    let item = Block::ListItem(ListItem { blocks });
                    self.push_block(item);
                }
            }
            TagEnd::TableHead => {
                // Close the synthesized header row (cells had no TableRow
                // wrapper), then the marker frame itself.
                if matches!(self.frames.last(), Some(Frame::Row { header: true, .. })) {
                    self.close_pending_header_row();
                }
                debug_assert!(matches!(self.frames.last(), Some(Frame::TableHead)));
                self.frames.pop();
            }
            TagEnd::TableRow => {
                // The Table frame may sit below an open TableHead frame;
                // `close_pending_header_row` searches for it by index.
                self.close_pending_header_row();
            }
            TagEnd::TableCell => {
                if let Some(Frame::Cell { inlines, header }) = self.frames.pop() {
                    let cell = Cell {
                        blocks: vec![Block::paragraph(coalesce(inlines))],
                        colspan: 1,
                        rowspan: 1,
                        header,
                    };
                    if let Some(Frame::Row { cells, .. }) = self.frames.last_mut() {
                        cells.push(cell);
                    }
                }
            }
            TagEnd::Table => {
                if let Some(Frame::Table { rows }) = self.frames.pop() {
                    let table = repair_table(rows);
                    self.push_block(Block::Table(table));
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                self.marks.pop();
            }
            TagEnd::Link => {
                if let Some(InlineAcc::Link { href, buf }) = self.inline_acc.pop() {
                    let link = Inline::link(href, coalesce(buf));
                    self.push_inline(link);
                }
            }
            TagEnd::Image => {
                if let Some(InlineAcc::Image { src, buf }) = self.inline_acc.pop() {
                    // Alt text is a plain string in the model: flatten the
                    // collected inlines, dropping marks (module docs).
                    let alt: String = buf.iter().map(Inline::to_text).collect();
                    let image = Inline::image(src, alt);
                    self.push_inline(image);
                }
            }
            // End events of constructs without a doc-model representation:
            // only close a possible transparent wrapper frame.
            TagEnd::FootnoteDefinition
            | TagEnd::DefinitionList
            | TagEnd::DefinitionListTitle
            | TagEnd::DefinitionListDefinition
            | TagEnd::MetadataBlock(_)
            | TagEnd::Superscript
            | TagEnd::Subscript => {
                if matches!(self.frames.last(), Some(Frame::Opaque)) {
                    self.frames.pop();
                }
            }
        }
    }

    /// Inline HTML: the mark tags emitted by [`doc_to_markdown`] map back
    /// onto the mark set; anything else degrades to literal text.
    fn inline_html(&mut self, raw: &str) {
        // `<br>` is the one structural inline tag: mapping it onto the
        // hard-break node keeps the emitter's `<br>` output a fixed point
        // (notably inside table cells, where the exporter emits `<br>`).
        let trimmed = raw.trim().to_ascii_lowercase();
        if trimmed == "<br>" || trimmed == "<br/>" || trimmed == "<br />" {
            self.push_inline(Inline::HardBreak);
            return;
        }
        if let Some((closing, mark)) = mark_tag(raw) {
            if closing {
                if self.marks.last() == Some(&mark) {
                    self.marks.pop();
                    return;
                }
                // Mismatched closing tag: fall through to literal text.
            } else {
                self.marks.push(mark);
                return;
            }
        }
        self.push_inline(Inline::text(raw));
    }

    /// Close an implicit paragraph opened by [`InParser::push_inline`]
    /// (tight list items and bare blockquote text carry inline content
    /// without a `Paragraph` wrapper).
    fn close_dangling_paragraph(&mut self) {
        // Guard first: `pop()` in an `if let` pattern would *discard* a
        // non-paragraph top frame instead of leaving it untouched.
        if !matches!(self.frames.last(), Some(Frame::Paragraph { .. })) {
            return;
        }
        if let Some(Frame::Paragraph { inlines }) = self.frames.pop() {
            if !inlines.is_empty() {
                let block = Block::paragraph(coalesce(inlines));
                self.push_block(block);
            }
        }
    }

    /// Push the open (synthesized) header [`Frame::Row`] into the table.
    fn close_pending_header_row(&mut self) {
        // Guard first (see `close_dangling_paragraph`).
        if !matches!(self.frames.last(), Some(Frame::Row { .. })) {
            return;
        }
        if let Some(Frame::Row { cells, header }) = self.frames.pop() {
            let table_ix = self
                .frames
                .iter()
                .rposition(|f| matches!(f, Frame::Table { .. }));
            if let Some(Frame::Table { rows }) = table_ix.and_then(|ix| self.frames.get_mut(ix)) {
                rows.push(Row { header, cells });
            }
        }
    }

    /// Union of the marks currently open (emphasis/strong/strike frames).
    fn current_marks(&self) -> Marks {
        let mut marks = Marks::NONE;
        for &m in &self.marks {
            marks = marks.insert(m);
        }
        marks
    }

    /// Push an inline node into the innermost open inline sink
    /// (paragraph / heading / table cell) or the innermost link/image
    /// buffer.
    fn push_inline(&mut self, inline: Inline) {
        if let Some(acc) = self.inline_acc.last_mut() {
            match acc {
                InlineAcc::Link { buf, .. } | InlineAcc::Image { buf, .. } => {
                    buf.push(inline);
                    return;
                }
            }
        }
        for frame in self.frames.iter_mut().rev() {
            match frame {
                Frame::Paragraph { inlines }
                | Frame::Heading { inlines, .. }
                | Frame::Cell { inlines, .. } => {
                    inlines.push(inline);
                    return;
                }
                _ => {}
            }
        }
        // No inline sink open. Inside a list item or blockquote, inline
        // content without a `Paragraph` wrapper (tight list items) gets an
        // implicit paragraph, closed when the container ends.
        if matches!(
            self.frames.last(),
            Some(Frame::Item { .. }) | Some(Frame::Quote { .. })
        ) {
            self.frames.push(Frame::Paragraph {
                inlines: Vec::new(),
            });
            if let Some(Frame::Paragraph { inlines }) = self.frames.last_mut() {
                inlines.push(inline);
            }
        }
        // Anything else (e.g. a stray break at block level): drop it.
    }

    /// Close a block frame and deliver its [`Block`] to the parent container
    /// (quote / list item / list / document root).
    fn push_block(&mut self, block: Block) {
        match self.frames.last_mut() {
            Some(Frame::Quote { blocks }) | Some(Frame::Item { blocks }) => blocks.push(block),
            Some(Frame::List { items, .. }) => items.push(block),
            Some(Frame::Opaque) => {
                // Transparent wrapper: close it and keep delivering upward.
                self.frames.pop();
                self.push_block(block);
            }
            // Table/row/cell frames never receive block children from
            // pulldown-cmark; unreachable defensively.
            Some(Frame::Table { .. })
            | Some(Frame::TableHead)
            | Some(Frame::Row { .. })
            | Some(Frame::Cell { .. }) => {}
            // Document root, or a block frame that pulldown-cmark does not
            // nest blocks inside: keep the content at the document root.
            _ => self.doc.push(block),
        }
    }
}

/// Merge adjacent [`Inline::Text`] runs carrying identical marks so the
/// imported doc is in canonical form (the emitter's output is then stable).
fn coalesce(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::with_capacity(inlines.len());
    for inline in inlines {
        if let Inline::Text { text, marks } = &inline {
            if let Some(Inline::Text {
                text: prev,
                marks: prev_marks,
            }) = out.last_mut()
            {
                if prev_marks == marks {
                    prev.push_str(text);
                    continue;
                }
            }
        }
        out.push(inline);
    }
    out
}

/// Table repair (issue #166 / audit M1, superseded by issue #170 Fase 5):
/// delegates to [`tables::repair`](crate::tables::repair), the span-aware
/// cell-map repair — pad every free grid slot so the grid is rectangular,
/// clamp overlong rowspans, never drop cells. For span-free GFM tables the
/// result is the same rectangular padding as the old max-cell-count version
/// (pulldown-cmark already pads short rows itself); the cell-map version is
/// the single implementation the table commands and later import/UI slices
/// share.
fn repair_table(rows: Vec<Row>) -> Table {
    crate::tables::repair(&Table::new(rows)).0
}

/// Recognize the inline mark tags emitted by [`doc_to_markdown`] (plus the
/// common HTML aliases) as `(closing, mark)`. Anything unexpected —
/// attributes, unknown tags, stray text — degrades to `None` (literal text).
fn mark_tag(raw: &str) -> Option<(bool, Marks)> {
    let inner = raw.strip_prefix('<')?.strip_suffix('>')?;
    let (closing, name) = match inner.strip_prefix('/') {
        Some(rest) => (true, rest),
        None => (false, inner),
    };
    let name: String = name.chars().take_while(char::is_ascii_alphabetic).collect();
    let mark = match name.to_ascii_lowercase().as_str() {
        "strong" | "b" => Marks::BOLD,
        "em" | "i" => Marks::ITALIC,
        "del" | "s" | "strike" => Marks::STRIKE,
        "u" | "ins" => Marks::UNDERLINE,
        "mark" => Marks::HIGHLIGHT,
        _ => return None,
    };
    Some((closing, mark))
}

#[cfg(test)]
mod tests {
    use super::markdown_to_doc;
    use crate::doc::{Block, Doc, Inline, Marks};

    #[test]
    fn deep_container_nesting_stays_bounded() {
        // E1-class hardening (issue #167 review round 2): 5000 levels of
        // nested blockquote/list input must not produce a doc deep enough
        // to overflow the recursive emitters (html_out/markdown_out) or
        // the doc's recursive drop.
        use crate::{doc_to_html, doc_to_markdown};
        let md = format!("{}x", ">".repeat(5000));
        let doc = markdown_to_doc(&md);
        assert!(doc.text().contains('x'));
        let html = doc_to_html(&doc);
        assert!(html.contains('x'));
        let markdown = doc_to_markdown(&doc);
        assert!(markdown.contains('x'));
        let nested_list = format!("{}x", "- ".repeat(3000));
        let doc = markdown_to_doc(&nested_list);
        assert!(doc.text().contains('x'));
        assert!(doc_to_html(&doc).contains('x'));
        assert!(doc_to_markdown(&doc).contains('x'));
    }

    #[test]
    fn headings_levels_one_to_six_map_to_heading_blocks() {
        for level in 1..=6u8 {
            let md = format!("{} Title", "#".repeat(usize::from(level)));
            let doc = markdown_to_doc(&md);
            assert_eq!(
                doc.blocks().first().and_then(Block::as_heading_level),
                Some(level)
            );
        }
        // Setext headings are covered too.
        let doc = markdown_to_doc("Title\n=====");
        assert_eq!(
            doc.blocks().first().and_then(Block::as_heading_level),
            Some(1)
        );
    }

    #[test]
    fn nested_emphasis_maps_to_combined_marks() {
        // Audit L5 regression: `***bold italic***` is em(strong(text)).
        let doc = markdown_to_doc("***bold italic***");
        let inlines = doc.blocks()[0].inline_content().unwrap();
        assert_eq!(inlines.len(), 1, "adjacent marked runs are coalesced");
        let marks = inlines[0].marks();
        assert!(marks.contains(Marks::BOLD));
        assert!(marks.contains(Marks::ITALIC));
        assert_eq!(inlines[0].to_text(), "bold italic");

        let doc = markdown_to_doc("~~struck~~");
        assert!(doc.blocks()[0].inline_content().unwrap()[0]
            .marks()
            .contains(Marks::STRIKE));

        let doc = markdown_to_doc("`code`");
        assert!(doc.blocks()[0].inline_content().unwrap()[0]
            .marks()
            .contains(Marks::CODE));
    }

    #[test]
    fn links_images_and_breaks() {
        let doc = markdown_to_doc("see [the docs](https://x.dev)!\n");
        let inlines = doc.blocks()[0].inline_content().unwrap();
        assert!(
            matches!(&inlines[1], Inline::Link { href, .. } if href == "https://x.dev"),
            "link node with href, got {inlines:?}"
        );

        let doc = markdown_to_doc("![*alt* text](img.png)\n");
        let inlines = doc.blocks()[0].inline_content().unwrap();
        assert_eq!(
            inlines[0],
            Inline::image("img.png", "alt text"),
            "image alt is flattened to plain text"
        );

        // Backslash hard break, two-space hard break and a soft break all
        // map to Inline::HardBreak (module docs, "Soft breaks").
        let doc = markdown_to_doc("a\\\nb\nc  \nd");
        let inlines = doc.blocks()[0].inline_content().unwrap();
        assert_eq!(inlines.iter().filter(|i| i.is_hard_break()).count(), 3);
    }

    #[test]
    fn code_blocks_cover_fenced_indented_and_lang() {
        let doc = markdown_to_doc("```rust\nfn main() {}\n```\n");
        let (lang, text) = doc.blocks()[0].as_code_block().unwrap();
        assert_eq!(lang, Some("rust"));
        assert_eq!(text, "fn main() {}\n");

        let doc = markdown_to_doc("    indented code\n");
        let (lang, text) = doc.blocks()[0].as_code_block().unwrap();
        assert_eq!(lang, None);
        assert_eq!(text, "indented code\n");

        // Unclosed fence (issue #106 defect class): content runs to EOF.
        let doc = markdown_to_doc("```\nabc\n");
        assert!(doc.blocks()[0].as_code_block().is_some());
    }

    #[test]
    fn quotes_lists_and_nesting() {
        let doc = markdown_to_doc("> outer\n>\n> > inner\n");
        assert!(matches!(doc.blocks()[0], Block::Quote { .. }));

        let doc = markdown_to_doc("- a\n- b\n  - nested\n");
        let list = doc.blocks()[0].as_list().expect("bullet list");
        assert!(!list.is_ordered());
        assert_eq!(list.items().len(), 2);
        // The nested list lives inside item b.
        let item_b = list.items()[1].block_children().unwrap();
        assert!(matches!(item_b.last(), Some(Block::List(_))));

        let doc = markdown_to_doc("3. c\n4. d\n");
        let ordered = doc.blocks()[0].as_list().expect("ordered list");
        assert!(ordered.is_ordered());
        assert_eq!(ordered.start(), 3);
    }

    #[test]
    fn table_import_repairs_ragged_rows() {
        // Audit M1 shape: pulldown-cmark pads the short body row; cells
        // beyond the header count are GFM-truncated by the parser itself.
        let doc = markdown_to_doc("| A | B |\n| --- | --- |\n| 1 |\n");
        let table = doc.blocks()[0].as_table().expect("table");
        assert_eq!(table.rows().len(), 2);
        for row in table.rows() {
            assert_eq!(row.cells().len(), 2, "rows are repaired to rectangular");
        }
        assert!(table.rows()[0].is_header());
        assert!(table.rows()[0].cells()[0].is_header(), "thead cells are th");
        assert!(!table.rows()[1].cells()[0].is_header());
    }

    #[test]
    fn raw_html_degrades_to_literal_text() {
        // Unknown tags stay literal; the mark tags emitted by the exporter
        // (`<b>`, `<u>`, …) map back onto the mark set instead.
        let doc = markdown_to_doc("<div>hi</div>\n\ntext <span>x</span> end\n");
        assert_eq!(doc.blocks().len(), 2);
        assert_eq!(doc.blocks()[0].to_text(), "<div>hi</div>");
        assert_eq!(doc.blocks()[1].to_text(), "text <span>x</span> end");
    }

    #[test]
    fn inline_mark_tags_map_back_onto_marks() {
        let doc = markdown_to_doc(
            "a <b>bold</b> <em>it</em> <del>no</del> <u>un</u> <mark>hi</mark> z\n",
        );
        let inlines = doc.blocks()[0].inline_content().expect("paragraph");
        let marked: Vec<_> = inlines
            .iter()
            .filter_map(|i| match i {
                Inline::Text { text, marks } if !marks.is_empty() => {
                    Some((text.as_str(), marks.bits()))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            marked,
            vec![
                ("bold", Marks::BOLD.bits()),
                ("it", Marks::ITALIC.bits()),
                ("no", Marks::STRIKE.bits()),
                ("un", Marks::UNDERLINE.bits()),
                ("hi", Marks::HIGHLIGHT.bits()),
            ]
        );
    }

    #[test]
    fn thematic_breaks_import_as_horizontal_rule_blocks() {
        // Issue #209: the break survives import as a dedicated node.
        let doc = markdown_to_doc("a\n\n---\n\nb\n");
        assert_eq!(doc.blocks().len(), 3);
        assert!(doc.blocks()[1].is_horizontal_rule());

        // All three CommonMark rule characters import the same way (the
        // model does not record the delimiter character).
        for md in ["***", "___", " -  - - "] {
            let doc = markdown_to_doc(&format!("x\n\n{md}\n\ny\n"));
            assert!(
                doc.blocks().iter().any(Block::is_horizontal_rule),
                "{md:?} did not import as a rule"
            );
        }

        // A rule inside a blockquote and inside a list item nests too.
        let doc = markdown_to_doc("> q\n>\n> ---\n");
        let quote = doc.blocks()[0].block_children().expect("quote blocks");
        assert!(quote.iter().any(Block::is_horizontal_rule));

        let doc = markdown_to_doc("- a\n\n---\n");
        assert!(doc.blocks().last().is_some_and(Block::is_horizontal_rule));
    }

    #[test]
    fn thematic_break_text_projection_is_contentless() {
        let doc = markdown_to_doc("a\n\n---\n\nb\n");
        assert_eq!(doc.text(), "a\n\nb");
    }

    #[test]
    fn unresolved_reference_link_stays_literal_text() {
        let doc = markdown_to_doc("[ref link][r]\n");
        assert_eq!(doc.blocks()[0].to_text(), "[ref link][r]");
    }

    #[test]
    fn garbage_input_never_panics() {
        // Fuzz-ish smoke: assorted malformed inputs must parse gracefully.
        for md in [
            "",
            "#",
            "###",
            "```",
            "`````\n```\n``",
            "- ",
            "-",
            ">",
            "> > >",
            "|",
            "|||\n|-|",
            "[",
            "](",
            "![",
            "\\ ",
            "***",
            "____",
            "\u{1ffff}",
        ] {
            let _ = markdown_to_doc(md);
        }
    }

    #[test]
    fn text_coalesces_adjacent_same_mark_runs() {
        // `**a**b` is strong(a) followed by plain b: two runs, different
        // marks — not coalesced. `**a b**` arrives as separate Text events
        // around nothing; the coalescer merges identical adjacent runs.
        let doc: Doc = markdown_to_doc("**a**b");
        let inlines = doc.blocks()[0].inline_content().unwrap();
        assert_eq!(inlines.len(), 2);
        assert!(inlines[0].marks().contains(Marks::BOLD));
        assert_eq!(inlines[1].marks(), Marks::NONE);
    }
}
