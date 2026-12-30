//! Document-model I/O converters (issue #166, Fase 3).
//!
//! - [`markdown_to_doc`]: pulldown-cmark events → [`Doc`] (markdown import).
//! - [`doc_to_markdown`]: [`Doc`] → markdown (hand-rolled exporting
//!   serializer, escaping centralized per node kind).
//!
//! Both are pure Rust (no `dioxus`) and part of the public library API of
//! the `shadow-editor` crate. The HTML converters (`html_in`/`html_out`)
//! and the sanitizer (`sanitize`) are issue #167.
//!
//! Feature gating (issue #316 W3): the *importers* depend on optional
//! engine crates — `html_in` needs `html5ever` (`html` feature),
//! `markdown_in` needs `pulldown-cmark` (`markdown` feature). Both are on by
//! default, so the full surface is unchanged for existing consumers. The
//! *exporters* (`doc_to_html`, `doc_to_markdown`) and `sanitize` are pure
//! Rust and always compiled.

#[cfg(feature = "html")]
mod html_in;
mod html_out;
#[cfg(feature = "markdown")]
mod markdown_in;
mod markdown_out;
pub mod sanitize;

// Gated to match its only consumers (`html_in` behind `html`,
// `markdown_in` behind `markdown`); otherwise it is dead code under
// `--no-default-features` (issue #344).
#[cfg(any(feature = "html", feature = "markdown"))]
/// Maximum element nesting depth the importers recurse into when converting
/// untrusted input (issue #167 review E1). html5ever and pulldown-cmark both
/// parse iteratively, but the crate-side tree conversion and the doc emitters
/// recurse: a hostile clipboard paste with thousands of nested tags used to
/// overflow the stack (uncatchable SIGABRT). Past this depth the importers
/// degrade gracefully — the HTML importer unwraps the remaining structure to
/// plain text, the markdown importer lets further blockquote/list nesting
/// flow into the nearest open container — so text content is preserved and
/// the produced doc is always shallow enough for the recursive emitters,
/// projections and drop. 128 is far above realistic nesting (real documents
/// nest tables/lists/quotes a few dozen levels at most) and keeps the
/// recursion a tiny fraction of even a small thread stack.
pub(crate) const MAX_NESTING_DEPTH: usize = 128;

#[cfg(all(test, feature = "html"))]
mod html_prop;
#[cfg(all(test, feature = "markdown"))]
mod roundtrip_prop;

#[cfg(feature = "html")]
pub use html_in::{
    html_to_doc, html_to_doc_with_limits, HtmlImportLimits, ImportCapped, DEFAULT_MAX_INPUT_BYTES,
    DEFAULT_MAX_PARSE_DEPTH,
};
pub use html_out::doc_to_html;
#[cfg(feature = "markdown")]
pub use markdown_in::markdown_to_doc;
pub use markdown_out::doc_to_markdown;

/// Degraded HTML → Doc import used only when the optional `html` feature is
/// disabled (issue #316 W3). Without html5ever there is no real parse, so
/// tags are stripped and text kept line-by-line: formatting (headings,
/// lists, marks, tables) is lost by design. This exists so the internal
/// editor paste path keeps compiling under `--no-default-features` instead
/// of the crate failing to build; enable `html` for the real pipeline.
#[cfg(not(feature = "html"))]
pub(crate) mod html_in_degraded {
    use crate::doc::{Block, Doc};

    /// Decode the small entity set the degraded importer handles.
    fn decode_entity(entity: &str) -> Option<char> {
        match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "nbsp" => Some('\u{A0}'),
            _ => {
                if let Some(hex) = entity
                    .strip_prefix("#x")
                    .or_else(|| entity.strip_prefix("#X"))
                {
                    u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                } else {
                    entity
                        .strip_prefix('#')
                        .and_then(|d| d.parse::<u32>().ok())
                        .and_then(char::from_u32)
                }
            }
        }
    }

    /// At `&start` (index of `&` in the source), try to match a decodable
    /// entity `&#...;` / `&name;`. Returns `(replacement, end_index_after_semicolon)`
    /// or `None` when the scan finds no valid entity — the caller then emits
    /// a literal `&` and rescans from the next byte.
    fn try_entity(html: &str, start: usize) -> Option<(char, usize)> {
        let rest = &html[start + 1..];
        let end = rest.find(';')?;
        if end == 0 || end > 12 {
            return None;
        }
        let name = &rest[..end];
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '#') {
            return None;
        }
        decode_entity(name).map(|ch| (ch, start + 1 + end + 1))
    }

    /// Strip tags from `html`, decode basic entities, and emit one paragraph
    /// block per line of the remaining text. `<br>` becomes a hard newline;
    /// anything else structural is lost by design (see module docs).
    #[must_use]
    pub fn html_to_doc(html: &str) -> Doc {
        let mut text = String::with_capacity(html.len());
        let bytes = html.as_bytes();
        let mut i = 0usize;
        while i < html.len() {
            match bytes[i] {
                b'<' => {
                    // Find the tag end; an unterminated '<' stays literal.
                    let Some(rel) = html[i..].find('>') else {
                        text.push('<');
                        i += 1;
                        continue;
                    };
                    let raw = &html[i + 1..i + rel];
                    let name = raw
                        .trim_start_matches(['/', '!', '?'])
                        .chars()
                        .take_while(|c| c.is_ascii_alphabetic())
                        .collect::<String>()
                        .to_ascii_lowercase();
                    if name == "br" {
                        text.push('\n');
                    }
                    i += rel + 1;
                }
                b'&' => match try_entity(html, i) {
                    Some((ch, next)) => {
                        text.push(ch);
                        i = next;
                    }
                    None => {
                        text.push('&');
                        i += 1;
                    }
                },
                _ => {
                    let ch = html[i..].chars().next().expect("i < len");
                    text.push(ch);
                    i += ch.len_utf8();
                }
            }
        }
        Doc::from_blocks(text.split('\n').map(Block::text).collect())
    }
}
