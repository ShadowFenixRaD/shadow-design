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

#[cfg(test)]
mod html_prop;
#[cfg(test)]
mod roundtrip_prop;

pub use html_in::html_to_doc;
pub use html_out::doc_to_html;
pub use markdown_in::markdown_to_doc;
pub use markdown_out::doc_to_markdown;
