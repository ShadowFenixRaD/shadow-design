# shadow-richtext

Rich text editor component (`RichTextEditor`) with WYSIWYG, Markdown and
Split editing modes, extracted from [`shadow-design`] (issue #163).

`shadow-design`'s `rich_text` feature is a pass-through to this crate, and
`shadow_design::rich_text::*` remains a re-export shim with the exact same
public surface as before the extraction.

Part of the [shadow-design] rich text overhaul; later phases replace the
string-based pipeline with a ProseMirror-like document model.

[`shadow-design`]: https://source.shadowfenix.net/development/shadow-design
