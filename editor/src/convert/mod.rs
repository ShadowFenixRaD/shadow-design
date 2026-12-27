//! Document-model I/O converters (issue #166, Fase 3).
//!
//! - [`markdown_to_doc`]: pulldown-cmark events → [`Doc`] (markdown import).
//! - [`doc_to_markdown`]: [`Doc`] → markdown (hand-rolled exporting
//!   serializer, escaping centralized per node kind).
//!
//! Both are pure Rust (no `dioxus`) and part of the public library API of
//! the `shadow-editor` crate. The HTML converters (`html_in`/`html_out`,
//! issue #167) land in this module tree later.

mod markdown_in;
mod markdown_out;

#[cfg(test)]
mod roundtrip_prop;

pub use markdown_in::markdown_to_doc;
pub use markdown_out::doc_to_markdown;
