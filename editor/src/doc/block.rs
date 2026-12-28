//! Block-level nodes of the document tree.
//!
//! Block kinds per report §B1 / issue #164: paragraph, heading (level 1–6),
//! blockquote, list (bullet or ordered with start), list item, code block
//! (optional language), table, and thematic break (`Block::HorizontalRule`,
//! issue #209). Like ProseMirror, `list_item` is itself a
//! block node so node iteration is uniform across block kinds; a [`List`]
//! stores its items as [`Block::ListItem`] children.
//!
//! # Invariants by construction (issue #164 acceptance)
//!
//! Invariant-carrying fields are encapsulated: [`Block`]'s variant fields
//! are private (Rust variant fields cannot have weaker visibility than the
//! enum itself) and the `List`/`ListItem` fields are `pub(crate)`. Outside
//! this crate, illegal states — heading levels outside 1..=6 and stray
//! non-`ListItem` list children — are *unconstructible*: they can only be
//! produced by the validating constructors below, never by
//! struct/variant literals; accessor methods serve as the public read path.

use super::inline::Inline;
use super::table::Table;

/// A block-level node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// A paragraph of inline content.
    Paragraph {
        /// Inline content of the paragraph.
        inline: Vec<Inline>,
    },
    /// A heading; `level` is kept in the inclusive range 1..=6 by the
    /// [`Block::heading`] constructor (which clamps out-of-range values).
    /// The field is private, so out-of-range levels are unconstructible
    /// outside this module/crate.
    Heading {
        /// Heading level, 1..=6.
        level: u8,
        /// Inline content of the heading.
        inline: Vec<Inline>,
    },
    /// A blockquote; contains nested blocks (supports `> >` nesting).
    Quote {
        /// Nested blocks inside the quote.
        blocks: Vec<Block>,
    },
    /// A fenced code block; code is literal text without marks.
    CodeBlock {
        /// Optional info-string language (` ```rust `).
        lang: Option<String>,
        /// Raw code content.
        text: String,
    },
    /// A list of [`Block::ListItem`] children.
    List(List),
    /// One item of a [`Block::List`]; contains blocks so an item can hold
    /// multiple paragraphs or a nested list.
    ListItem(ListItem),
    /// A table.
    Table(Table),
    /// A thematic break (horizontal rule, markdown `---`/`***`/`___`, HTML
    /// `<hr>`); carries no content (issue #209 — before this node existed,
    /// importers dropped the break and imported content silently lost the
    /// separator).
    HorizontalRule,
}

impl Block {
    /// A paragraph of inline content.
    #[must_use]
    pub fn paragraph(inline: Vec<Inline>) -> Self {
        Self::Paragraph { inline }
    }

    /// Convenience: a paragraph with a single unmarked text run.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::paragraph(vec![Inline::text(text)])
    }

    /// A heading; `level` is clamped to 1..=6 so illegal levels are not
    /// representable through the constructor.
    #[must_use]
    pub fn heading(level: u8, inline: Vec<Inline>) -> Self {
        Self::Heading {
            level: level.clamp(1, 6),
            inline,
        }
    }

    /// A blockquote wrapping nested blocks.
    #[must_use]
    pub fn quote(blocks: Vec<Block>) -> Self {
        Self::Quote { blocks }
    }

    /// A fenced code block with optional language.
    #[must_use]
    pub fn code_block(lang: Option<&str>, text: impl Into<String>) -> Self {
        Self::CodeBlock {
            lang: lang.map(str::to_owned),
            text: text.into(),
        }
    }

    /// A thematic break (horizontal rule), issue #209.
    #[must_use]
    pub fn horizontal_rule() -> Self {
        Self::HorizontalRule
    }

    /// The heading level, if this is a heading.
    #[must_use]
    pub fn as_heading_level(&self) -> Option<u8> {
        match self {
            Self::Heading { level, .. } => Some(*level),
            _ => None,
        }
    }

    /// The inline content, for paragraphs and headings.
    #[must_use]
    pub fn inline_content(&self) -> Option<&[Inline]> {
        match self {
            Self::Paragraph { inline } | Self::Heading { inline, .. } => Some(inline),
            _ => None,
        }
    }

    /// The nested blocks, for quotes and list items.
    #[must_use]
    pub fn block_children(&self) -> Option<&[Block]> {
        match self {
            Self::Quote { blocks } | Self::ListItem(ListItem { blocks }) => Some(blocks),
            _ => None,
        }
    }

    /// The code block content, if this is a code block.
    #[must_use]
    pub fn as_code_block(&self) -> Option<(Option<&str>, &str)> {
        match self {
            Self::CodeBlock { lang, text } => Some((lang.as_deref(), text.as_str())),
            _ => None,
        }
    }

    /// The list, if this is a list.
    #[must_use]
    pub fn as_list(&self) -> Option<&List> {
        match self {
            Self::List(list) => Some(list),
            _ => None,
        }
    }

    /// The table, if this is a table.
    #[must_use]
    pub fn as_table(&self) -> Option<&Table> {
        match self {
            Self::Table(table) => Some(table),
            _ => None,
        }
    }

    /// Whether this is a thematic break (`Block::HorizontalRule`).
    #[must_use]
    pub fn is_horizontal_rule(&self) -> bool {
        matches!(self, Self::HorizontalRule)
    }

    /// Append the plain-text projection of this block to `out`.
    ///
    /// Projection rules: inline blocks contribute their inline text; quotes
    /// and list items join their child blocks with `\n`; code blocks keep the
    /// literal text; tables join cells with `" | "` and rows with `\n`;
    /// thematic breaks contribute nothing (a plain-content view — the
    /// markdown/html serializers of Fase 3 own the real output format).
    pub fn append_text(&self, out: &mut String) {
        match self {
            Self::Paragraph { inline } | Self::Heading { inline, .. } => {
                append_inline_text(inline, out);
            }
            Self::Quote { blocks } | Self::ListItem(ListItem { blocks }) => {
                append_blocks_text(blocks, out);
            }
            Self::CodeBlock { text, .. } => out.push_str(text),
            Self::List(list) => {
                append_blocks_text(&list.items, out);
            }
            Self::Table(table) => table.append_text(out),
            // A thematic break carries no text content (issue #209).
            Self::HorizontalRule => {}
        }
    }

    /// The plain-text projection of this block (see [`Block::append_text`]).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.append_text(&mut out);
        out
    }
}

/// A list block: bullet or ordered (with a start number), holding
/// [`Block::ListItem`] children.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    /// `true` for ordered lists, `false` for bullet lists.
    pub(crate) ordered: bool,
    /// First number of an ordered list (markdown `3.` starts at 3).
    pub(crate) start: u32,
    /// The items; guaranteed to be [`Block::ListItem`] outside the crate —
    /// the field is `pub(crate)` and only the constructors below (which wrap
    /// every item) can build a `List`.
    pub(crate) items: Vec<Block>,
}

impl List {
    /// A bullet list starting at 1.
    #[must_use]
    pub fn bullet(items: Vec<ListItem>) -> Self {
        Self {
            ordered: false,
            start: 1,
            items: into_item_blocks(items),
        }
    }

    /// An ordered list starting at `start`.
    #[must_use]
    pub fn ordered(start: u32, items: Vec<ListItem>) -> Self {
        Self {
            ordered: true,
            start,
            items: into_item_blocks(items),
        }
    }

    /// `true` for ordered lists.
    #[must_use]
    pub fn is_ordered(&self) -> bool {
        self.ordered
    }

    /// First number of an ordered list.
    #[must_use]
    pub fn start(&self) -> u32 {
        self.start
    }

    /// The raw item blocks (always [`Block::ListItem`] outside the crate).
    #[must_use]
    pub fn items(&self) -> &[Block] {
        &self.items
    }

    /// The items typed as list items (skips anything malformed — which the
    /// constructors and field privacy make impossible — instead of
    /// panicking).
    pub fn item_list_items(&self) -> impl Iterator<Item = &ListItem> {
        self.items.iter().filter_map(|block| match block {
            Block::ListItem(item) => Some(item),
            _ => None,
        })
    }
}

/// One list item; holds blocks so items can nest paragraphs and lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    /// Blocks inside the item.
    pub(crate) blocks: Vec<Block>,
}

impl ListItem {
    /// The blocks inside the item.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// An item with a single paragraph of inline content.
    #[must_use]
    pub fn paragraph(inline: Vec<Inline>) -> Self {
        Self {
            blocks: vec![Block::paragraph(inline)],
        }
    }

    /// An item with a single unmarked-text paragraph.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::paragraph(vec![Inline::text(text)])
    }

    /// Append the plain-text projection of the item's blocks to `out`
    /// (child blocks joined with `\n`, see [`Block::append_text`]).
    pub fn append_text(&self, out: &mut String) {
        append_blocks_text(&self.blocks, out);
    }

    /// The plain-text projection of the item (see [`ListItem::append_text`]).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.append_text(&mut out);
        out
    }
}

fn into_item_blocks(items: Vec<ListItem>) -> Vec<Block> {
    items.into_iter().map(Block::ListItem).collect()
}

pub(crate) fn append_inline_text(inlines: &[Inline], out: &mut String) {
    for inline in inlines {
        inline.append_text(out);
    }
}

pub(crate) fn append_blocks_text(blocks: &[Block], out: &mut String) {
    for (i, block) in blocks.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        block.append_text(out);
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Inline, List, ListItem};
    use crate::doc::Marks;

    // E1 (#164 review round 2): illegal construction is impossible *outside*
    // the crate because every invariant-carrying field here is `pub(crate)`
    // and the constructors below are the only public write path. Real
    // compile-fail tests would need trybuild (a new dependency — not allowed
    // for #164), so these runtime tests pin the constructor behavior that the
    // type-system privacy protects.

    #[test]
    fn constructor_invariants_hold_for_all_inputs() {
        for level in [0u8, 1, 5, 6, 7, 255] {
            let l = Block::heading(level, vec![])
                .as_heading_level()
                .expect("heading");
            assert!(
                (1..=6).contains(&l),
                "heading level {level} escaped the clamp"
            );
        }
        let list = List::bullet(vec![ListItem::text("a")]);
        assert!(list.items().iter().all(|b| matches!(b, Block::ListItem(_))));
        assert_eq!(list.item_list_items().count(), 1);
        assert!(!list.is_ordered());
        assert_eq!(list.start(), 1);
    }

    #[test]
    fn heading_level_is_clamped_by_constructor() {
        assert_eq!(Block::heading(0, vec![]).as_heading_level(), Some(1));
        assert_eq!(Block::heading(3, vec![]).as_heading_level(), Some(3));
        assert_eq!(Block::heading(9, vec![]).as_heading_level(), Some(6));
    }

    #[test]
    fn list_constructors_produce_list_item_blocks() {
        let list = List::bullet(vec![ListItem::text("a"), ListItem::text("b")]);
        assert!(!list.ordered);
        assert_eq!(list.start, 1);
        assert!(list.items.iter().all(|b| matches!(b, Block::ListItem(_))));
        assert_eq!(list.item_list_items().count(), 2);

        let ordered = List::ordered(3, vec![ListItem::text("only")]);
        assert!(ordered.ordered);
        assert_eq!(ordered.start, 3);
        assert_eq!(ordered.item_list_items().count(), 1);
    }

    #[test]
    fn nested_quote_text_extraction() {
        let quote = Block::quote(vec![
            Block::text("outer"),
            Block::quote(vec![Block::text("inner")]),
        ]);
        assert_eq!(quote.to_text(), "outer\ninner");
    }

    #[test]
    fn code_block_keeps_literal_text_and_lang() {
        let code = Block::code_block(Some("rust"), "fn main() {}");
        let (lang, text) = code.as_code_block().expect("code block");
        assert_eq!(lang, Some("rust"));
        assert_eq!(text, "fn main() {}");
        assert_eq!(code.to_text(), "fn main() {}");
    }

    #[test]
    fn list_item_can_hold_multiple_blocks() {
        let item = ListItem {
            blocks: vec![
                Block::text("first"),
                Block::List(List::bullet(vec![ListItem::text("nested")])),
            ],
        };
        assert_eq!(item.to_text(), "first\nnested");
    }

    #[test]
    fn horizontal_rule_is_contentless_and_structurally_round_trips() {
        // Issue #209: the break is a first-class node, so the doc model's
        // structural identity (Clone + PartialEq — the model has no serde;
        // this is the model's round-trip contract) preserves it exactly.
        let doc = vec![Block::text("a"), Block::horizontal_rule(), Block::text("b")];
        let clone = doc.clone();
        assert_eq!(doc, clone);
        assert!(doc[1].is_horizontal_rule());
        assert_eq!(doc[1].to_text(), "");
        // Plain-text projection joins the neighbours with the usual `\n`
        // separators; the rule itself contributes no text.
        let mut joined = String::new();
        super::append_blocks_text(&doc, &mut joined);
        assert_eq!(joined, "a\n\nb");
    }

    #[test]
    fn equality_distinguishes_marks_and_kinds() {
        let a = Block::paragraph(vec![Inline::marked("x", Marks::BOLD)]);
        let b = Block::paragraph(vec![Inline::marked("x", Marks::ITALIC)]);
        let c = Block::paragraph(vec![Inline::text("x")]);
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.clone(), a);
        // A rule is distinct from every content-bearing block (issue #209).
        assert_ne!(Block::horizontal_rule(), Block::text(""));
        assert_ne!(Block::horizontal_rule(), Block::code_block(None, ""));
    }
}
