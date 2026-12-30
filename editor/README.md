# shadow-editor

Rich text editor component (`RichTextEditor`) with WYSIWYG, Markdown and
Split editing modes, extracted from [`shadow-design`] (issue #163).

`shadow-design`'s `rich_text` feature is a pass-through to this crate, and
`shadow_design::rich_text::*` remains a re-export shim with the exact same
public surface as before the extraction.

Part of the [shadow-design] rich text overhaul; later phases replace the
string-based pipeline with a ProseMirror-like document model.

## Features (issue #316 W3)

The two heavyweight converter engines are optional Cargo features, both **on by
default** so existing manifests keep compiling unchanged:

| Feature | Engine | Gates |
| :--- | :--- | :--- |
| `html` (default) | `html5ever` | HTML → Doc import (`html_to_doc*`, `HtmlImportLimits`, `ImportCapped`, limit constants); with it disabled the crate falls back to a documented degraded tag-stripping importer so internal paths still compile |
| `markdown` (default) | `pulldown-cmark` | Markdown → Doc import (`markdown_to_doc`, the `Selection` markdown bridge, full-fidelity `markdown_to_html`) |

Always compiled (pure Rust, no engine): the exporters `doc_to_html` /
`doc_to_markdown`, the sanitizer (`convert::sanitize`), and `markdown_to_html`
as a plain-text fallback when `markdown` is off. The facade's `rich_text`
feature forwards both engines, so `shadow-design` consumers are unaffected.

[`shadow-design`]: https://source.shadowfenix.net/development/shadow-design
