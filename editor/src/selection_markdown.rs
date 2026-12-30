//! Markdown ↔ doc bridge for [`Selection`] (issue #316 W3 edge inversion).
//!
//! The mode-switch preservation and the UTF-16 textarea projection depend on
//! the markdown import/export converters, so they live in this module behind
//! the optional `markdown` feature: `selection.rs` itself no longer depends
//! on `convert`. With defaults enabled (`default = ["html", "markdown"]`) the
//! public surface of `Selection` is exactly as before.
//!
//! The alignment helpers here map between Markdown byte offsets and flat
//! [`Doc::text()`] byte offsets by aligning non-delimiter plain-text bytes —
//! they are private to this module by design.

use crate::convert::{doc_to_markdown, markdown_to_doc};
use crate::doc::Doc;
use crate::selection::{byte_to_utf16, floor_char_boundary, utf16_to_byte, Selection};
use crate::types::RichTextMode;

impl Selection {
    /// Preserve this selection across a mode switch (`WYSIWYG <-> Markdown <-> Split`).
    ///
    /// When switching between `WYSIWYG` and `Split`, the document structure is
    /// already identical and the bookmark resolves directly. When crossing
    /// the `Markdown` boundary, the doc round-trips through
    /// [`doc_to_markdown`] / [`markdown_to_doc`] and the bookmark is resolved
    /// in the target doc with full UTF-8 boundary normalization.
    #[must_use]
    pub fn preserve_across_mode_switch(
        &self,
        doc: &Doc,
        from_mode: RichTextMode,
        to_mode: RichTextMode,
    ) -> (Doc, Self) {
        let bookmark = self.bookmark(doc);
        let crosses_markdown =
            (from_mode == RichTextMode::Markdown) != (to_mode == RichTextMode::Markdown);
        let target_doc = if crosses_markdown {
            let md = doc_to_markdown(doc);
            markdown_to_doc(&md)
        } else {
            doc.clone()
        };
        let resolved = bookmark.resolve(&target_doc);
        (target_doc, resolved)
    }

    /// Convert a Markdown textarea selection (UTF-16 offsets) into a parsed
    /// [`Doc`] and a normalized doc-position [`Selection`].
    #[must_use]
    pub fn from_markdown_utf16(md: &str, anchor_u16: usize, head_u16: usize) -> (Doc, Self) {
        let anchor_md = utf16_to_byte(md, anchor_u16);
        let head_md = utf16_to_byte(md, head_u16);
        let doc = markdown_to_doc(md);
        let anchor = markdown_byte_to_doc_pos(md, anchor_md, &doc);
        let head = markdown_byte_to_doc_pos(md, head_md, &doc);
        (doc.clone(), Self::new(anchor, head).normalize(&doc))
    }

    /// Serialize `doc` to Markdown and project this doc-position selection
    /// into Markdown UTF-16 textarea offsets.
    #[must_use]
    pub fn to_markdown_utf16(&self, doc: &Doc) -> (String, usize, usize) {
        let norm = self.normalize(doc);
        let md = doc_to_markdown(doc);
        let anchor_md = doc_pos_to_markdown_byte(doc, norm.anchor, &md);
        let head_md = doc_pos_to_markdown_byte(doc, norm.head, &md);
        (
            md.clone(),
            byte_to_utf16(&md, anchor_md),
            byte_to_utf16(&md, head_md),
        )
    }
}

/// Map a byte offset in Markdown text to a flat byte offset in `doc.text()`
/// by aligning non-delimiter plain-text bytes across the two representations.
///
/// Always snaps to a valid UTF-8 char boundary in `doc.text()`.
fn markdown_byte_to_doc_pos(md: &str, md_byte: usize, doc: &Doc) -> usize {
    let doc_text = doc.text();
    if doc_text.is_empty() {
        return 0;
    }
    let clamped_md = floor_char_boundary(md, md_byte);
    let plain_prefix = strip_markdown_syntax(&md[..clamped_md]);
    align_prefix_in_doc(&plain_prefix, &doc_text)
}

/// Map a flat byte offset in `doc.text()` to a byte offset in serialized
/// Markdown `md` by aligning the doc's plain-text prefix against `md`.
///
/// Always snaps to a valid UTF-8 char boundary in `md`.
fn doc_pos_to_markdown_byte(doc: &Doc, doc_pos: usize, md: &str) -> usize {
    if md.is_empty() {
        return 0;
    }
    let doc_text = doc.text();
    let clamped_doc = floor_char_boundary(&doc_text, doc_pos);
    let target_plain = &doc_text[..clamped_doc];
    if target_plain.is_empty() {
        return skip_leading_block_prefix(md);
    }

    let mut md_idx = 0usize;
    let mut doc_iter = target_plain.chars().peekable();
    let md_bytes = md.as_bytes();
    let mut at_line_start = true;
    while let Some(&target_ch) = doc_iter.peek() {
        if md_idx >= md.len() {
            break;
        }
        if at_line_start && target_ch != '\n' {
            let skipped = skip_leading_block_prefix(&md[md_idx..]);
            md_idx += skipped;
            at_line_start = false;
            continue;
        }
        let ch = md[md_idx..].chars().next().expect("md_idx < md.len()");
        if ch == target_ch {
            md_idx += ch.len_utf8();
            doc_iter.next();
            at_line_start = ch == '\n';
            continue;
        }
        // Skip markdown inline delimiter characters or backslash escapes.
        if ch == '\\' && md_idx + 1 < md.len() {
            md_idx += 1;
            continue;
        }
        if is_inline_delimiter(ch) || (ch == '\n' && target_ch == '\n') {
            md_idx += ch.len_utf8();
            if ch == '\n' {
                at_line_start = true;
                doc_iter.next();
            }
            continue;
        }
        // Skip HTML inline tags emitted by the serializer (e.g. `<u>`, `</u>`, `<mark>`, `</mark>`).
        if md_bytes[md_idx] == b'<' {
            if let Some(close_rel) = md[md_idx..].find('>') {
                md_idx += close_rel + 1;
                continue;
            }
        }
        // Skip extra blank lines between blocks when doc joins blocks with single '\n'.
        if ch == '\n' {
            md_idx += 1;
            at_line_start = true;
            continue;
        }
        // Skip pipe/whitespace formatting in tables or unmatched syntax.
        if ch == '|' && target_ch != '|' {
            md_idx += 1;
            continue;
        }
        // Advance both to avoid stalling on normalized differences.
        md_idx += ch.len_utf8();
        at_line_start = ch == '\n';
    }
    floor_char_boundary(md, md_idx)
}

/// Skip a leading Markdown block-level prefix (`# `, `> `, `- `, `* `, `N. `,
/// or opening fence line) at the start of a line.
fn skip_leading_block_prefix(line: &str) -> usize {
    let bytes = line.as_bytes();
    // Fenced code block opening line: ```[lang]\n
    if line.starts_with("```") {
        if let Some(nl) = line.find('\n') {
            return nl + 1;
        }
        return line.len();
    }
    let mut i = 0usize;
    // Blockquote prefix(es): `> `
    while bytes.get(i) == Some(&b'>') {
        i += 1;
        if bytes.get(i) == Some(&b' ') {
            i += 1;
        }
    }
    if i > 0 {
        return i;
    }
    // Heading prefix: `#{1..6} `
    let hashes = bytes.iter().take_while(|&&b| b == b'#').count();
    if (1..=6).contains(&hashes) && bytes.get(hashes) == Some(&b' ') {
        return hashes + 1;
    }
    // Unordered list prefix: `- ` or `* `
    if matches!(bytes.first(), Some(b'-' | b'*')) && bytes.get(1) == Some(&b' ') {
        return 2;
    }
    // Ordered list prefix: `N. `
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && bytes.get(digits) == Some(&b'.') && bytes.get(digits + 1) == Some(&b' ') {
        return digits + 2;
    }
    0
}

fn is_inline_delimiter(ch: char) -> bool {
    matches!(ch, '*' | '~' | '`')
}

/// Strip Markdown block prefixes and inline delimiters from a prefix slice
/// so its plain text can be aligned against `Doc::text()`.
fn strip_markdown_syntax(md_prefix: &str) -> String {
    let mut out = String::with_capacity(md_prefix.len());
    for (line_idx, line) in md_prefix.split('\n').enumerate() {
        if line_idx > 0 {
            out.push('\n');
        }
        let skip = skip_leading_block_prefix(line);
        let rest = &line[skip..];
        let mut chars = rest.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
                continue;
            }
            if is_inline_delimiter(ch) {
                continue;
            }
            if ch == '<' {
                let mut tag_buf = String::new();
                let mut closed = false;
                for tc in chars.by_ref() {
                    if tc == '>' {
                        closed = true;
                        break;
                    }
                    tag_buf.push(tc);
                }
                if !closed {
                    out.push('<');
                    out.push_str(&tag_buf);
                }
                continue;
            }
            out.push(ch);
        }
    }
    out
}

/// Match characters of `plain_prefix` sequentially against `doc_text`,
/// returning the resulting byte offset in `doc_text` (always a char boundary).
fn align_prefix_in_doc(plain_prefix: &str, doc_text: &str) -> usize {
    let mut doc_idx = 0usize;
    for target_ch in plain_prefix.chars() {
        if doc_idx >= doc_text.len() {
            break;
        }
        let doc_ch = doc_text[doc_idx..]
            .chars()
            .next()
            .expect("doc_idx < doc_text.len()");
        if doc_ch == target_ch {
            doc_idx += doc_ch.len_utf8();
        } else if target_ch == '\n' {
            // Skip duplicate blank lines in markdown that collapse to one `\n` in Doc::text().
            continue;
        } else {
            // Try scanning ahead a short distance for the matching character
            // (handles minor serializer whitespace normalization).
            if let Some(rel) = doc_text[doc_idx..].find(target_ch) {
                if rel <= 4 {
                    doc_idx += rel + target_ch.len_utf8();
                }
            }
        }
    }
    floor_char_boundary(doc_text, doc_idx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Block, Inline, Marks};
    use crate::transform::step::block_flat_start;
    #[test]
    fn caret_preserved_across_all_mode_switches_with_emoji_and_multibyte() {
        let doc = Doc::from_blocks(vec![
            Block::heading(2, vec![Inline::text("Title 🚀")]),
            Block::paragraph(vec![
                Inline::text("Café "),
                Inline::marked("bold 🌍", Marks::BOLD),
                Inline::text(" 日本語"),
            ]),
        ]);
        let b1_start = block_flat_start(&doc, 1);
        let caret = b1_start + "Café bold 🌍".len();
        let sel = Selection::collapsed(caret);

        // WYSIWYG -> Markdown -> Split -> WYSIWYG
        let (d_md, s_md) =
            sel.preserve_across_mode_switch(&doc, RichTextMode::Wysiwyg, RichTextMode::Markdown);
        assert_eq!(s_md, sel, "WYSIWYG -> Markdown preserves exact caret");
        assert_eq!(&d_md.text()[..s_md.head], &doc.text()[..sel.head]);

        let (d_split, s_split) =
            s_md.preserve_across_mode_switch(&d_md, RichTextMode::Markdown, RichTextMode::Split);
        assert_eq!(s_split, sel, "Markdown -> Split preserves exact caret");

        let (d_wys, s_wys) = s_split.preserve_across_mode_switch(
            &d_split,
            RichTextMode::Split,
            RichTextMode::Wysiwyg,
        );
        assert_eq!(s_wys, sel, "Split -> WYSIWYG preserves exact caret");
        assert_eq!(d_wys.text(), doc.text());
    }

    #[test]
    fn markdown_utf16_round_trip_with_heading_emoji_and_bold() {
        let md = "# Hello 🌍 world\n\nCafé **🎉 party** 日本語";
        // Caret right after `🌍` in markdown: "# Hello " (8) + "🌍" (2 u16) = 10.
        let caret_u16 = "# Hello 🌍".encode_utf16().count();
        let (doc, sel) = Selection::from_markdown_utf16(md, caret_u16, caret_u16);
        assert_eq!(&doc.text()[..sel.head], "Hello 🌍");

        let (md_out, out_a, out_h) = sel.to_markdown_utf16(&doc);
        assert_eq!(out_a, out_h);
        let out_byte = utf16_to_byte(&md_out, out_a);
        assert!(
            md_out[..out_byte].ends_with("Hello 🌍"),
            "expected caret right after 'Hello 🌍' in {md_out:?}, got {:?}",
            &md_out[..out_byte]
        );
    }

    #[test]
    fn markdown_utf16_caret_after_emoji_in_body_paragraph() {
        let md = "First line\n\nSecond 🎉 line";
        let caret_u16 = "First line\n\nSecond 🎉".encode_utf16().count();
        let (doc, sel) = Selection::from_markdown_utf16(md, caret_u16, caret_u16);
        assert!(doc.text()[..sel.head].ends_with("Second 🎉"));

        let (md_out, out_a, _) = sel.to_markdown_utf16(&doc);
        let out_byte = utf16_to_byte(&md_out, out_a);
        assert!(
            md_out[..out_byte].ends_with("Second 🎉"),
            "got {:?}",
            &md_out[..out_byte]
        );
    }
}
