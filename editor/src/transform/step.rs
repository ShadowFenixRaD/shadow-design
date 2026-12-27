//! Concrete edit steps over the #164 doc model (issue #168, Fase 4).
//!
//! Each [`Step`] applies to a [`Doc`] and returns the new doc plus the
//! [`StepMap`](crate::stepmap::StepMap) of position changes, and can be
//! inverted from the pre-apply doc (`Step::invert`) — the ProseMirror
//! `Step` contract (`prosemirror-transform` `step.ts`) adapted to the
//! clone-based fixed-schema doc model.
//!
//! # Step kinds
//!
//! - [`Step::Replace`]: marks-aware text replacement inside one inline
//!   block (paragraph/heading): the replaced slice is reconstructed from
//!   `Inline` values, so inserted text can carry marks and links.
//! - [`Step::SetMark`]: add/remove a [`Marks`] bit over a range of one
//!   inline block (splits text runs at the range boundaries; recurses into
//!   link content). Pointwise, so inverting is flipping `add`.
//! - [`Step::SetBlockKind`]: convert one top-level block between paragraph,
//!   heading, quote, code block and list kinds, preserving inline content.
//! - [`Step::SplitBlock`]: split an inline block at a text offset into two
//!   sibling blocks (the inverse of [`Step::JoinBlocks`]).
//! - [`Step::JoinBlocks`]: merge the block below into the block above
//!   (removes the `\n` separator).
//! - [`Step::InsertBlock`] / [`Step::RemoveBlock`]: top-level block
//!   insertion/removal (table insertion and block deletion).
//! - [`Step::ReplaceBlock`]: replace a whole top-level block; the general
//!   carrier used by [`Step::SetBlockKind`]'s inversion.
//!
//! # Position basis and cut points
//!
//! Ranges are byte offsets into the block's plain-text projection (the
//! `Doc::text()` basis, restricted to one block). Any offset inside an
//! `Inline::Text` run is a cut point (the run splits); offsets at node
//! junctions are cut points. Offsets *inside* atomic nodes (hard breaks,
//! image alt text, or partially over links) are not: those edits fail with
//! [`StepError::AtomicNodeOverlap`] rather than corrupting the node.
//! ProseMirror makes this unrepresentable with token-boundary positions;
//! the flat byte-offset basis of #165 keeps it a checked error instead.
//!
//! # Normalization
//!
//! [`Step::Replace`] and [`Step::JoinBlocks`] coalesce adjacent text runs
//! with equal marks after editing (PM normalizes too). Consequence for
//! inversion: a split/join or replace round-trip restores the doc exactly
//! unless the *original* doc contained adjacent same-mark runs that the
//! operation merges — a documented normalization, not a loss.
//!
//! # Inversion of zero-projection nodes
//!
//! Inverting a [`Step::Replace`] locates the inserted slice by its
//! projection length. An inserted atomic node that projects to zero bytes
//! (an image whose alt text is empty — the projection basis is
//! `Inline::append_text`) therefore has no locatable extent, and the
//! inverted step re-inserts the removed content without removing the
//! zero-projection node. This is a documented limitation: callers that
//! need exact inversion should carry non-empty alt text (which is also the
//! accessibility-correct form), and image nodes in this doc model always
//! carry an alt string.

use crate::doc::{Block, Doc, Inline, List, ListItem, Marks};
use crate::stepmap::StepMap;
use std::fmt;

/// A block kind for [`Step::SetBlockKind`]: the target of a block-kind
/// conversion (paragraph/heading/quote/code block/list).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// Plain paragraph.
    Paragraph,
    /// Heading with level 1..=6 (clamped by the doc-model constructor).
    Heading(u8),
    /// Blockquote (single nested paragraph after conversion).
    Quote,
    /// Fenced code block with optional language. Marks inside the former
    /// inline content are dropped (the projection becomes literal text);
    /// PM would reject the conversion, we degrade instead (documented).
    CodeBlock {
        /// Info-string language, if any.
        lang: Option<String>,
    },
    /// Bullet list (single item after conversion).
    BulletList,
    /// Ordered list with the given start number (single item after
    /// conversion).
    OrderedList {
        /// First number of the list.
        start: u32,
    },
}

/// Errors a step can fail with. Steps are validated against the doc they
/// apply to; failures leave the doc untouched (the caller keeps the old
/// doc), which is what makes multi-step transactions all-or-nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepError {
    /// Block index out of range for the doc.
    BlockIndexOutOfRange {
        /// The requested index.
        index: usize,
        /// Number of top-level blocks.
        len: usize,
    },
    /// The addressed block has no inline content (not a paragraph or
    /// heading).
    NotAnInlineBlock {
        /// The offending block index.
        index: usize,
    },
    /// The block kind cannot be converted while preserving content (e.g. a
    /// quote with several children, a multi-item list).
    NotConvertible {
        /// The offending block index.
        index: usize,
    },
    /// The range cuts through an atomic inline node (hard break, image, or
    /// partially over a link) — see the module docs.
    AtomicNodeOverlap,
    /// A position/range is outside the addressed text.
    RangeOutOfRange {
        /// The offending position.
        pos: usize,
        /// The available text length.
        len: usize,
    },
    /// [`Step::JoinBlocks`] needs a block below the given one.
    NoBlockBelow {
        /// The `above` index.
        index: usize,
    },
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BlockIndexOutOfRange { index, len } => {
                write!(f, "block index {index} out of range (doc has {len} blocks)")
            }
            Self::NotAnInlineBlock { index } => {
                write!(f, "block {index} has no inline content")
            }
            Self::NotConvertible { index } => {
                write!(
                    f,
                    "block {index} is not convertible while preserving content"
                )
            }
            Self::AtomicNodeOverlap => write!(f, "range cuts through an atomic inline node"),
            Self::RangeOutOfRange { pos, len } => {
                write!(f, "position {pos} out of range (text length {len})")
            }
            Self::NoBlockBelow { index } => {
                write!(f, "no block below block {index} to join")
            }
        }
    }
}

impl std::error::Error for StepError {}

/// One atomic edit over a [`Doc`].
///
/// Port of the ProseMirror `Step` contract (`step.ts`): `apply` returns the
/// new doc and the [`StepMap`] of position changes; `invert` recovers the
/// counter-step from the *pre-apply* doc. See the module docs for the
/// deliberate deviations (concrete enum instead of `dyn` trait, no `merge`).
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Replace the text range `[start, end)` of top-level block `index`
    /// with `inlines` (marks-aware: the inserted nodes carry their own
    /// marks; links and images can be inserted).
    Replace {
        /// Top-level block index.
        index: usize,
        /// Range start (byte offset into the block's plain text).
        start: usize,
        /// Range end (byte offset into the block's plain text).
        end: usize,
        /// The replacement inline nodes.
        inlines: Vec<Inline>,
    },
    /// Add (`add == true`) or remove (`add == false`) `marks` over the text
    /// range `[start, end)` of top-level block `index`. Text runs split at
    /// the range boundaries; link content is marked too; atomic nodes are
    /// left untouched.
    SetMark {
        /// Top-level block index.
        index: usize,
        /// Range start (block-local byte offset).
        start: usize,
        /// Range end (block-local byte offset).
        end: usize,
        /// The mark bit being added/removed.
        marks: Marks,
        /// `true` to add the mark, `false` to remove it.
        add: bool,
    },
    /// Convert top-level block `index` to `kind`, preserving inline
    /// content (see [`BlockKind`] for the per-kind rules).
    SetBlockKind {
        /// Top-level block index.
        index: usize,
        /// The target kind.
        kind: BlockKind,
    },
    /// Split the inline block `index` at block-local text offset `offset`
    /// into two sibling blocks.
    SplitBlock {
        /// Top-level block index.
        index: usize,
        /// Block-local byte offset of the split point.
        offset: usize,
    },
    /// Merge block `above + 1` into block `above` (both must be inline
    /// blocks), removing the `\n` separator between them.
    JoinBlocks {
        /// Index of the upper block.
        above: usize,
    },
    /// Insert `block` as top-level block at `index` (`index == len` appends).
    InsertBlock {
        /// Insertion index.
        index: usize,
        /// The block to insert.
        block: Block,
    },
    /// Remove top-level block `index`.
    RemoveBlock {
        /// Removed block index.
        index: usize,
    },
    /// Replace the whole top-level block `index` with `block`. General
    /// carrier; [`Step::SetBlockKind`] inverts to this.
    ReplaceBlock {
        /// Replaced block index.
        index: usize,
        /// The replacement block.
        block: Block,
    },
}

impl Step {
    /// Apply this step to `doc`: the ProseMirror `Step.apply` contract —
    /// returns the new doc and the [`StepMap`] mapping old positions to new
    /// ones. On error the doc is untouched.
    pub fn apply(&self, doc: &Doc) -> Result<(Doc, StepMap), StepError> {
        match self {
            Self::Replace {
                index,
                start,
                end,
                inlines,
            } => {
                let block = self_block(doc, *index)?;
                let current = block
                    .inline_content()
                    .ok_or(StepError::NotAnInlineBlock { index: *index })?;
                let replaced = replace_inlines(current, *start, *end, inlines)?;
                // The map covers the *replaced slice* (flat block start +
                // block-local range start), not the whole block; the new
                // size is the inserted content length (coalescing never
                // changes the projection length).
                let inserted_len = inline_text_len(inlines);
                let mut blocks = doc.blocks().to_vec();
                blocks[*index] = rebuild_inline_block(block, replaced);
                let map = StepMap::replace(
                    block_flat_start(doc, *index) + *start,
                    *end - *start,
                    inserted_len,
                );
                Ok((Doc::from_blocks(blocks), map))
            }
            Self::SetMark {
                index,
                start,
                end,
                marks,
                add,
            } => {
                let block = self_block(doc, *index)?;
                let current = block
                    .inline_content()
                    .ok_or(StepError::NotAnInlineBlock { index: *index })?;
                let updated = coalesce(set_marks_inlines(current, *start, *end, *marks, *add));
                let mut blocks = doc.blocks().to_vec();
                blocks[*index] = rebuild_inline_block(block, updated);
                // Mark changes do not move positions.
                Ok((Doc::from_blocks(blocks), StepMap::empty()))
            }
            Self::SetBlockKind { index, kind } => {
                let block = self_block(doc, *index)?;
                let content = extract_inline_content(block)
                    .ok_or(StepError::NotConvertible { index: *index })?;
                let new_block = kind.to_block(content);
                let new_len = new_block.to_text().len();
                let mut blocks = doc.blocks().to_vec();
                blocks[*index] = new_block;
                // Kind conversions preserve the plain-text projection, so
                // the map is the identity unless projections differ (code
                // blocks with marks: the projection is kept, still equal).
                let old_len = block.to_text().len();
                let map = if old_len == new_len {
                    StepMap::empty()
                } else {
                    StepMap::replace(block_flat_start(doc, *index), old_len, new_len)
                };
                Ok((Doc::from_blocks(blocks), map))
            }
            Self::SplitBlock { index, offset } => {
                let block = self_block(doc, *index)?;
                let current = block
                    .inline_content()
                    .ok_or(StepError::NotAnInlineBlock { index: *index })?;
                let (left, right) = split_inlines(current, *offset)?;
                let mut blocks = doc.blocks().to_vec();
                blocks[*index] = rebuild_inline_block(block, left);
                blocks.insert(*index + 1, rebuild_inline_block(block, right));
                // The `\n` separator between the new siblings is inserted
                // at the split point.
                let map = StepMap::insert(block_flat_start(doc, *index) + *offset, 1);
                Ok((Doc::from_blocks(blocks), map))
            }
            Self::JoinBlocks { above } => {
                let upper = self_block(doc, *above)?;
                let lower = doc
                    .blocks()
                    .get(*above + 1)
                    .ok_or(StepError::NoBlockBelow { index: *above })?;
                let upper_inlines = upper
                    .inline_content()
                    .ok_or(StepError::NotAnInlineBlock { index: *above })?;
                let lower_inlines = lower
                    .inline_content()
                    .ok_or(StepError::NotAnInlineBlock { index: *above + 1 })?;
                let mut merged = upper_inlines.to_vec();
                merged.extend_from_slice(lower_inlines);
                let merged = coalesce(merged);
                let mut blocks = doc.blocks().to_vec();
                blocks[*above] = rebuild_inline_block(upper, merged);
                blocks.remove(*above + 1);
                // The separator `\n` between the two blocks is deleted.
                let sep = block_flat_start(doc, *above) + upper.to_text().len();
                Ok((Doc::from_blocks(blocks), StepMap::delete(sep, 1)))
            }
            Self::InsertBlock { index, block } => {
                let len = doc.blocks().len();
                if *index > len {
                    return Err(StepError::BlockIndexOutOfRange { index: *index, len });
                }
                let mut blocks = doc.blocks().to_vec();
                blocks.insert(*index, block.clone());
                let (pos, size) = insert_position_and_size(doc, *index, block);
                Ok((Doc::from_blocks(blocks), StepMap::insert(pos, size)))
            }
            Self::RemoveBlock { index } => {
                let len = doc.blocks().len();
                let block = self_block(doc, *index)?;
                let mut blocks = doc.blocks().to_vec();
                blocks.remove(*index);
                let start = block_flat_start(doc, *index);
                let text_len = block.to_text().len();
                // Delete the block text plus exactly one `\n` separator:
                // the one after it, unless it is the last block (then the
                // one before it); a single-block doc has no separator.
                let (del_start, del_size) = if len == 1 {
                    (start, text_len)
                } else if *index + 1 < len {
                    (start, text_len + 1)
                } else {
                    (start - 1, text_len + 1)
                };
                Ok((
                    Doc::from_blocks(blocks),
                    StepMap::delete(del_start, del_size),
                ))
            }
            Self::ReplaceBlock { index, block } => {
                let old = self_block(doc, *index)?;
                let mut blocks = doc.blocks().to_vec();
                blocks[*index] = block.clone();
                let map = StepMap::replace(
                    block_flat_start(doc, *index),
                    old.to_text().len(),
                    block.to_text().len(),
                );
                Ok((Doc::from_blocks(blocks), map))
            }
        }
    }

    /// Invert this step against the *pre-apply* doc `doc`: the
    /// ProseMirror `Step.invert` contract. The returned step, applied to
    /// the post-apply doc, restores `doc` (up to the documented text-run
    /// coalescing normalization).
    pub fn invert(&self, doc: &Doc) -> Result<Step, StepError> {
        match self {
            Self::Replace {
                index,
                start,
                end,
                inlines,
            } => {
                let block = self_block(doc, *index)?;
                let current = block
                    .inline_content()
                    .ok_or(StepError::NotAnInlineBlock { index: *index })?;
                let old_slice = slice_inlines(current, *start, *end);
                // In the post-apply doc the replaced region occupies
                // [start, start + new text length).
                let new_len = inline_text_len(inlines);
                Ok(Step::Replace {
                    index: *index,
                    start: *start,
                    end: *start + new_len,
                    inlines: old_slice,
                })
            }
            Self::SetMark {
                index,
                start,
                end,
                marks,
                add,
            } => Ok(Step::SetMark {
                index: *index,
                start: *start,
                end: *end,
                marks: *marks,
                add: !*add,
            }),
            Self::SetBlockKind { index, .. } => {
                let block = self_block(doc, *index)?;
                Ok(Step::ReplaceBlock {
                    index: *index,
                    block: block.clone(),
                })
            }
            Self::SplitBlock { index, .. } => {
                // Re-joining at the split point restores the block. The
                // offset stays valid: joining only removes the separator.
                Ok(Step::JoinBlocks { above: *index })
            }
            Self::JoinBlocks { above } => {
                let upper = self_block(doc, *above)?;
                Ok(Step::SplitBlock {
                    index: *above,
                    offset: upper.to_text().len(),
                })
            }
            Self::InsertBlock { index, .. } => Ok(Step::RemoveBlock { index: *index }),
            Self::RemoveBlock { index } => {
                let block = self_block(doc, *index)?;
                Ok(Step::InsertBlock {
                    index: *index,
                    block: block.clone(),
                })
            }
            Self::ReplaceBlock { index, .. } => {
                let block = self_block(doc, *index)?;
                Ok(Step::ReplaceBlock {
                    index: *index,
                    block: block.clone(),
                })
            }
        }
    }
}

impl BlockKind {
    /// Build a block of this kind from preserved inline content.
    fn to_block(&self, inlines: Vec<Inline>) -> Block {
        match self {
            Self::Paragraph => Block::paragraph(inlines),
            Self::Heading(level) => Block::heading(*level, inlines),
            Self::Quote => Block::quote(vec![Block::paragraph(inlines)]),
            Self::CodeBlock { lang } => {
                let mut text = String::new();
                for inline in &inlines {
                    inline.append_text(&mut text);
                }
                Block::code_block(lang.as_deref(), text)
            }
            Self::BulletList => Block::List(List::bullet(vec![ListItem::paragraph(inlines)])),
            Self::OrderedList { start } => {
                Block::List(List::ordered(*start, vec![ListItem::paragraph(inlines)]))
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Doc/position helpers
// ---------------------------------------------------------------------------

fn self_block(doc: &Doc, index: usize) -> Result<&Block, StepError> {
    doc.blocks()
        .get(index)
        .ok_or(StepError::BlockIndexOutOfRange {
            index,
            len: doc.blocks().len(),
        })
}

/// Flat start position of top-level block `index` in the `Doc::text()`
/// projection (blocks are joined with a single `\n`).
pub(crate) fn block_flat_start(doc: &Doc, index: usize) -> usize {
    let mut pos = 0usize;
    for block in doc.blocks().iter().take(index) {
        pos += block.to_text().len() + 1;
    }
    pos
}

/// The index of the top-level block containing flat position `pos`
/// (positions at a block's end belong to that block; `pos == text().len()`
/// resolves to the last block). `None` only for an empty doc.
pub(crate) fn block_at(doc: &Doc, pos: usize) -> Option<usize> {
    for (index, block) in doc.blocks().iter().enumerate() {
        let start = block_flat_start(doc, index);
        if pos <= start + block.to_text().len() {
            return Some(index);
        }
    }
    doc.blocks().len().checked_sub(1)
}

/// Top-level blocks overlapping the flat range `[start, end)`, as
/// `(index, local_start, local_end)` triples clipped to each block's text.
/// Empty-text blocks are skipped (they carry no inline range to edit).
pub(crate) fn blocks_in_range(doc: &Doc, start: usize, end: usize) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    for (index, block) in doc.blocks().iter().enumerate() {
        let block_start = block_flat_start(doc, index);
        let block_end = block_start + block.to_text().len();
        if block_end <= block_start {
            continue; // empty block: no inline range
        }
        if start < block_end && end > block_start {
            out.push((
                index,
                start.saturating_sub(block_start),
                end.min(block_end) - block_start,
            ));
        }
    }
    out
}

/// Position and map size for inserting `block` at top-level `index`: the
/// insertion point plus the number of projection bytes added (block text
/// plus one `\n` separator, except when appending to an empty doc).
fn insert_position_and_size(doc: &Doc, index: usize, block: &Block) -> (usize, usize) {
    let len = doc.blocks().len();
    let pos = if index < len {
        block_flat_start(doc, index)
    } else {
        doc.text().len()
    };
    let size = block.to_text().len()
        + if index < len || !doc.blocks().is_empty() {
            1
        } else {
            0
        };
    (pos, size)
}

/// Rebuild an inline block (paragraph or heading) with new inline content,
/// preserving its kind and heading level.
fn rebuild_inline_block(block: &Block, inlines: Vec<Inline>) -> Block {
    match block.as_heading_level() {
        Some(level) => Block::heading(level, inlines),
        None => Block::paragraph(inlines),
    }
}

/// Extract the inline content a block can be converted while preserving:
/// paragraphs/headings give their inlines; quotes and single-item lists
/// recurse into their single inline child; code blocks degrade to a single
/// plain text run. `None` when the content cannot be preserved (multi-child
/// quote, multi-item list).
fn extract_inline_content(block: &Block) -> Option<Vec<Inline>> {
    if let Some(inlines) = block.inline_content() {
        return Some(inlines.to_vec());
    }
    if let Some((lang, text)) = block.as_code_block() {
        let _ = lang;
        return Some(vec![Inline::text(text)]);
    }
    if let Some(children) = block.block_children() {
        return match children {
            [single] => extract_inline_content(single),
            _ => None,
        };
    }
    if let Some(list) = block.as_list() {
        let items: Vec<&Block> = list.items().iter().collect();
        return match items.as_slice() {
            [single] => extract_inline_content(single),
            _ => None,
        };
    }
    None
}

// ---------------------------------------------------------------------------
// Inline-content helpers (text-range editing with node splitting)
// ---------------------------------------------------------------------------

/// Projection length of a block's inline content (must match
/// `Inline::append_text`).
pub(crate) fn inline_len(inline: &Inline) -> usize {
    match inline {
        Inline::Text { text, .. } => text.len(),
        Inline::HardBreak => 1,
        Inline::Image { alt, .. } => alt.len(),
        Inline::Link { content, .. } => content.iter().map(inline_len).sum(),
    }
}

/// Total projection length of `inlines`.
fn inline_text_len(inlines: &[Inline]) -> usize {
    inlines.iter().map(inline_len).sum()
}

/// Merge adjacent `Inline::Text` runs with equal marks (normalization after
/// Replace/Join; see module docs).
fn coalesce(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::with_capacity(inlines.len());
    for inline in inlines {
        if let (
            Some(Inline::Text {
                text: prev,
                marks: pm,
            }),
            Inline::Text {
                text: next,
                marks: nm,
            },
        ) = (out.last_mut(), &inline)
        {
            if pm == nm {
                prev.push_str(next);
                continue;
            }
        }
        out.push(inline);
    }
    out
}

/// Marks-aware replacement of the text range `[start, end)` with `new`.
/// Text runs split at the boundaries; whole atomic nodes inside the range
/// are removed; partial atomic overlap is [`StepError::AtomicNodeOverlap`].
/// An empty range is a pure insertion (splits the text run at `start`).
pub(crate) fn replace_inlines(
    inlines: &[Inline],
    start: usize,
    end: usize,
    new: &[Inline],
) -> Result<Vec<Inline>, StepError> {
    let total = inline_text_len(inlines);
    if start > end || end > total {
        return Err(StepError::RangeOutOfRange {
            pos: end,
            len: total,
        });
    }
    if start == end {
        // Pure insertion: split at `start`, splice `new` in.
        let (left, right) = split_inlines(inlines, start)?;
        let mut out = left;
        out.extend_from_slice(new);
        out.extend(right);
        return Ok(coalesce(out));
    }
    let mut out: Vec<Inline> = Vec::new();
    let mut pos = 0usize;
    let mut inserted = false;
    for inline in inlines {
        let len = inline_len(inline);
        let (node_start, node_end) = (pos, pos + len);
        pos = node_end;
        if node_end <= start || node_start >= end {
            out.push(inline.clone());
            continue;
        }
        match inline {
            Inline::Text { text, marks } => {
                if node_start < start {
                    out.push(Inline::marked(&text[..start - node_start], *marks));
                }
                if !inserted {
                    out.extend_from_slice(new);
                    inserted = true;
                }
                if node_end > end {
                    out.push(Inline::marked(&text[end - node_start..], *marks));
                }
            }
            _ => {
                // Atomic nodes: only whole-node coverage is allowed.
                if node_start == start && node_end == end {
                    if !inserted {
                        out.extend_from_slice(new);
                        inserted = true;
                    }
                } else {
                    return Err(StepError::AtomicNodeOverlap);
                }
            }
        }
    }
    Ok(coalesce(out))
}

/// Add/remove `marks` over the text range `[start, end)`: text runs split
/// at the boundaries, link content is recursed into (its offsets align with
/// the same coordinate space), atomic nodes are left untouched.
pub(crate) fn set_marks_inlines(
    inlines: &[Inline],
    start: usize,
    end: usize,
    marks: Marks,
    add: bool,
) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::with_capacity(inlines.len());
    let mut pos = 0usize;
    for inline in inlines {
        let len = inline_len(inline);
        let (node_start, node_end) = (pos, pos + len);
        pos = node_end;
        match inline {
            Inline::Text { text, marks: m } if node_end > start && node_start < end => {
                let new_m = if add {
                    m.insert(marks)
                } else {
                    m.remove(marks)
                };
                if new_m == *m {
                    // Nothing changes for this run: keep it whole.
                    out.push(inline.clone());
                    continue;
                }
                // Split into at most three pieces: before / inside / after.
                let inside_start = start.saturating_sub(node_start);
                let inside_end = (end.min(node_end) - node_start).min(text.len());
                if inside_start > 0 {
                    out.push(Inline::marked(&text[..inside_start], *m));
                }
                if inside_end > inside_start {
                    out.push(Inline::marked(&text[inside_start..inside_end], new_m));
                }
                if inside_end < text.len() {
                    out.push(Inline::marked(&text[inside_end..], *m));
                }
            }
            Inline::Link { href, content } if node_end > start && node_start < end => {
                let from = start.saturating_sub(node_start);
                let to = (end.min(node_end) - node_start).min(len);
                out.push(Inline::link(
                    href.clone(),
                    set_marks_inlines(content, from, to, marks, add),
                ));
            }
            _ => out.push(inline.clone()),
        }
    }
    out
}

/// Split `inlines` at block-local text offset `offset` into
/// `(left, right)`. Text runs split cleanly; atomic nodes must not be cut.
pub(crate) fn split_inlines(
    inlines: &[Inline],
    offset: usize,
) -> Result<(Vec<Inline>, Vec<Inline>), StepError> {
    let total = inline_text_len(inlines);
    if offset > total {
        return Err(StepError::RangeOutOfRange {
            pos: offset,
            len: total,
        });
    }
    let mut left: Vec<Inline> = Vec::new();
    let mut right: Vec<Inline> = Vec::new();
    let mut pos = 0usize;
    for inline in inlines {
        let len = inline_len(inline);
        let (node_start, node_end) = (pos, pos + len);
        pos = node_end;
        if node_end <= offset {
            left.push(inline.clone());
        } else if node_start >= offset {
            right.push(inline.clone());
        } else {
            match inline {
                Inline::Text { text, marks } => {
                    let cut = offset - node_start;
                    left.push(Inline::marked(&text[..cut], *marks));
                    right.push(Inline::marked(&text[cut..], *marks));
                }
                Inline::Link { href, content } => {
                    let cut = offset - node_start;
                    let (l, r) = split_inlines(content, cut)?;
                    left.push(Inline::link(href.clone(), l));
                    right.push(Inline::link(href.clone(), r));
                }
                // HardBreak (1 byte) and Image: cutting inside is refused.
                _ => return Err(StepError::AtomicNodeOverlap),
            }
        }
    }
    Ok((coalesce(left), coalesce(right)))
}

/// Collect the inline nodes covering the text range `[start, end)` as they
/// would be re-inserted: text runs contribute marked slices, whole atomic
/// nodes are cloned, partially-overlapped atomic nodes are dropped. Used
/// for link content and step inversion.
pub(crate) fn slice_inlines(inlines: &[Inline], start: usize, end: usize) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();
    let mut pos = 0usize;
    for inline in inlines {
        let len = inline_len(inline);
        let (node_start, node_end) = (pos, pos + len);
        pos = node_end;
        if node_end <= start || node_start >= end {
            continue;
        }
        match inline {
            Inline::Text { text, marks } => {
                let from = start.saturating_sub(node_start);
                let to = (end.min(node_end) - node_start).min(text.len());
                if to > from {
                    out.push(Inline::marked(&text[from..to], *marks));
                }
            }
            Inline::Link { href: _, content } => {
                if node_start == start && node_end == end {
                    out.push(inline.clone());
                } else {
                    // Partial link: keep the inner slices, drop the wrapper.
                    out.extend(slice_inlines(
                        content,
                        start.saturating_sub(node_start),
                        (end.min(node_end) - node_start).min(inline_text_len(content)),
                    ));
                }
            }
            // Whole atomic nodes only.
            _ => {
                if node_start == start && node_end == end {
                    out.push(inline.clone());
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc_with(text: &str) -> Doc {
        Doc::from_blocks(vec![Block::text(text)])
    }

    #[test]
    fn replace_splits_text_and_preserves_marks() {
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::marked("hello", Marks::BOLD),
            Inline::text(" world"),
        ])]);
        let (new, map) = Step::Replace {
            index: 0,
            start: 5,
            end: 6,
            inlines: vec![Inline::marked("L", Marks::ITALIC)],
        }
        .apply(&doc)
        .expect("apply");
        let inlines = new.blocks()[0].inline_content().unwrap();
        // Position 5 is the space between the runs: it is replaced by the
        // italic "L", the rest of the " world" run stays unmarked.
        assert_eq!(
            inlines,
            vec![
                Inline::marked("hello", Marks::BOLD),
                Inline::marked("L", Marks::ITALIC),
                Inline::marked("world", Marks::NONE),
            ]
        );
        // -1 old + 1 new: identity map.
        assert_eq!(map.map(0), 0);
        assert_eq!(map.map(11), 11);
    }

    #[test]
    fn replace_coalesces_adjacent_same_mark_runs() {
        let doc = doc_with("ab");
        let (new, _) = Step::Replace {
            index: 0,
            start: 2,
            end: 2,
            inlines: vec![Inline::text("cd")],
        }
        .apply(&doc)
        .expect("apply");
        assert_eq!(
            new.blocks()[0].inline_content().unwrap(),
            vec![Inline::text("abcd")]
        );
    }

    #[test]
    fn set_mark_splits_and_inverts() {
        let doc = doc_with("abcdef");
        let (mid, _) = Step::SetMark {
            index: 0,
            start: 2,
            end: 4,
            marks: Marks::BOLD,
            add: true,
        }
        .apply(&doc)
        .expect("apply");
        assert_eq!(
            mid.blocks()[0].inline_content().unwrap(),
            vec![
                Inline::text("ab"),
                Inline::marked("cd", Marks::BOLD),
                Inline::text("ef"),
            ]
        );
        // Inverting the forward step against the pre-apply doc gives the
        // remove-mark counter-step; applying it restores the original.
        let inverted = Step::SetMark {
            index: 0,
            start: 2,
            end: 4,
            marks: Marks::BOLD,
            add: true,
        }
        .invert(&doc)
        .expect("invert");
        assert_eq!(
            inverted,
            Step::SetMark {
                index: 0,
                start: 2,
                end: 4,
                marks: Marks::BOLD,
                add: false,
            }
        );
        let (restored, _) = inverted.apply(&mid).expect("invert apply");
        assert_eq!(restored, doc);
    }

    #[test]
    fn split_and_join_round_trip() {
        let doc = Doc::from_blocks(vec![Block::text("hello world"), Block::text("next")]);
        let (split, map) = Step::SplitBlock {
            index: 0,
            offset: 5,
        }
        .apply(&doc)
        .expect("split");
        assert_eq!(split.blocks().len(), 3);
        assert_eq!(split.blocks()[0].to_text(), "hello");
        assert_eq!(split.blocks()[1].to_text(), " world");
        // The separator inserted at position 5 shifts later positions
        // (assoc-after: the position at the insert point jumps over it).
        assert_eq!(map.map(5), 6);
        assert_eq!(map.map(6), 7);
        let inverted = Step::SplitBlock {
            index: 0,
            offset: 5,
        }
        .invert(&doc)
        .expect("invert");
        let (restored, _) = inverted.apply(&split).expect("invert apply");
        assert_eq!(restored, doc);
    }

    #[test]
    fn insert_remove_block_round_trip_and_maps() {
        let doc = doc_with("aaa");
        let block = Block::text("new");
        let (inserted, map) = Step::InsertBlock {
            index: 0,
            block: block.clone(),
        }
        .apply(&doc)
        .expect("insert");
        assert_eq!(inserted.text(), "new\naaa");
        // "new\n" inserted at 0: old position 0 (assoc after) lands at 4.
        assert_eq!(map.map(0), 4);
        assert_eq!(map.map(3), 7);
        let inverted = Step::InsertBlock { index: 0, block }
            .invert(&inserted)
            .expect("invert");
        assert!(matches!(inverted, Step::RemoveBlock { index: 0 }));
        let (restored, _) = inverted.apply(&inserted).expect("invert apply");
        assert_eq!(restored, doc);
    }

    #[test]
    fn remove_last_block_deletes_preceding_separator() {
        let doc = Doc::from_blocks(vec![Block::text("a"), Block::text("bb")]);
        let (removed, map) = Step::RemoveBlock { index: 1 }.apply(&doc).expect("remove");
        assert_eq!(removed.text(), "a");
        // Separator at 1 + "bb" (2 bytes) deleted.
        assert_eq!(map.map(0), 0);
        assert!(map.map_result(3).deleted());
    }

    #[test]
    fn set_block_kind_preserves_content_and_inverts() {
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![Inline::marked(
            "title",
            Marks::BOLD,
        )])]);
        let (heading, map) = Step::SetBlockKind {
            index: 0,
            kind: BlockKind::Heading(2),
        }
        .apply(&doc)
        .expect("apply");
        assert_eq!(heading.blocks()[0].as_heading_level(), Some(2));
        assert_eq!(heading.text(), doc.text());
        assert_eq!(map.ranges().len(), 0, "identity conversions map to empty");
        let inverted = Step::SetBlockKind {
            index: 0,
            kind: BlockKind::Heading(2),
        }
        .invert(&doc)
        .expect("invert");
        let (restored, _) = inverted.apply(&heading).expect("invert apply");
        assert_eq!(restored, doc);
    }

    #[test]
    fn replace_rejects_atomic_overlap() {
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::text("ab"),
            Inline::image("i.png", "alt"),
        ])]);
        // Cuts through the image alt text.
        let err = Step::Replace {
            index: 0,
            start: 1,
            end: 3,
            inlines: vec![Inline::text("X")],
        }
        .apply(&doc)
        .expect_err("atomic overlap");
        assert_eq!(err, StepError::AtomicNodeOverlap);
    }

    #[test]
    fn out_of_range_indices_fail_cleanly() {
        let doc = doc_with("a");
        assert!(matches!(
            Step::Replace {
                index: 5,
                start: 0,
                end: 0,
                inlines: vec![],
            }
            .apply(&doc),
            Err(StepError::BlockIndexOutOfRange { .. })
        ));
        assert!(matches!(
            Step::Replace {
                index: 0,
                start: 0,
                end: 9,
                inlines: vec![],
            }
            .apply(&doc),
            Err(StepError::RangeOutOfRange { .. })
        ));
    }
}
