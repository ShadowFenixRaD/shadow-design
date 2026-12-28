#![cfg(feature = "rich_text")]

//! Public-API parity compile check for issue #163 (crate extraction): every
//! item that was publicly exported from the old in-crate
//! `shadow_design::rich_text` module must remain reachable through the
//! re-export shim — both via the direct module path and via the prelude glob.
//! The runtime behavior of the moved code is covered by `rich_text_tests.rs`
//! and `issue93_tests.rs`, which run unchanged against the shim.

use dioxus::prelude::*;
use shadow_design::rich_text::{
    html_to_markdown, markdown_to_html, sanitize_url, RichTextCommand, RichTextControl,
    RichTextControlsGroup, RichTextEditor, RichTextMode, RichTextToolbar,
};

#[test]
fn function_surface_still_reachable() {
    assert!(markdown_to_html("# x").contains("<h1>x</h1>"));
    // The doc-pipeline markdown exporter terminates blocks with a newline;
    // the content itself is unchanged (issue #167).
    assert_eq!(html_to_markdown("<p>x</p>"), "x\n");
    assert_eq!(sanitize_url("javascript:alert(1)"), "");
}

#[test]
fn enum_surface_still_reachable() {
    // Public enum variants, methods and defaults of RichTextCommand/RichTextMode.
    let cmd = RichTextCommand::Heading(2);
    assert_eq!(cmd.label(), "Heading 2");
    assert_eq!(cmd.apply_to_text("Title"), "## Title");
    let _ = cmd.icon();
    assert_eq!(RichTextMode::default(), RichTextMode::Wysiwyg);
    let _ = RichTextCommand::Bold;
    let _ = RichTextCommand::Italic;
    let _ = RichTextCommand::Underline;
    let _ = RichTextCommand::Strikethrough;
    let _ = RichTextCommand::Highlight;
    let _ = RichTextCommand::ClearFormat;
    let _ = RichTextCommand::Blockquote;
    let _ = RichTextCommand::BulletList;
    let _ = RichTextCommand::OrderedList;
    let _ = RichTextCommand::CodeBlock;
    let _ = RichTextCommand::InsertTable;
    let _ = RichTextCommand::InsertLink;
    let _ = RichTextCommand::InsertImage;
    let _ = RichTextMode::Markdown;
    let _ = RichTextMode::Split;
}

#[test]
fn toolbar_component_surface_still_renders() {
    // RichTextToolbar / RichTextControlsGroup / RichTextControl must remain
    // usable as components through the shim.
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RichTextToolbar {
                RichTextControlsGroup {
                    RichTextControl {
                        command: RichTextCommand::Bold,
                        onclick: move |_| {},
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.process_events();
}

#[test]
fn prelude_glob_still_exports_rich_text_items() {
    // The prelude used to glob `crate::rich_text::*`; it must keep doing so
    // through the shim (issue93_tests.rs already relies on this path).
    fn assert_prelude_paths() {
        use shadow_design::prelude::*;
        let _cmd: RichTextCommand = RichTextCommand::Bold;
        let _md = markdown_to_html("prelude");
        let _ = RichTextMode::default();
    }
    assert_prelude_paths();
    // RichTextEditor renders through the shim (see rich_text_tests.rs for the
    // behavioral coverage); referencing the component fn locks its path.
    let _editor = RichTextEditor;
}
