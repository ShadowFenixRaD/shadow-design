//! Document-model I/O converters (issue #166, Fase 3).
//!
//! - [`markdown_to_doc`]: pulldown-cmark events → [`Doc`] (markdown import).
//! - [`doc_to_markdown`]: [`Doc`] → markdown (hand-rolled exporting
//!   serializer, escaping centralized per node kind).
//!
//! Both are pure Rust (no `dioxus`) and part of the public library API of
//! the `shadow-editor` crate. The HTML converters (`html_in`/`html_out`)
//! and the sanitizer (`sanitize`) are issue #167.

mod html_in;
mod html_out;
mod markdown_in;
mod markdown_out;
pub mod sanitize;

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

#[cfg(test)]
mod html_prop;
#[cfg(test)]
mod roundtrip_prop;

pub use html_in::{
    html_to_doc, html_to_doc_with_limits, HtmlImportLimits, ImportCapped, DEFAULT_MAX_INPUT_BYTES,
    DEFAULT_MAX_PARSE_DEPTH,
};
pub use html_out::doc_to_html;
pub use markdown_in::markdown_to_doc;
pub use markdown_out::doc_to_markdown;
