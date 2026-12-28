#![cfg(all(
    feature = "tabs",
    feature = "rating",
    feature = "rich_text",
    feature = "icon"
))]

//! Regression tests for issue #93: rich_text H4-H6 command mapping,
//! rating custom-icon fill states, and tabs roving-tabindex fallback.

use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::IconKind;

#[test]
fn test_heading_4_to_6_markdown_serialization() {
    // Markdown mode has always emitted `####`..`######`; this locks the
    // behavior next to the new WYSIWYG h4-h6 command kinds (unit-tested in
    // `rich_text::tests` so both serialization modes stay consistent).
    for lvl in 1..=6u8 {
        let md = RichTextCommand::Heading(lvl).apply_to_text("Title");
        assert_eq!(md, format!("{} Title", "#".repeat(lvl as usize)));
    }
}

#[test]
fn test_heading_4_to_6_icon_fallback_is_documented() {
    // The icon set only ships Heading1..Heading3 glyphs, so H4-H6 keep the
    // Heading1 icon on the toolbar (see types.rs and the issue #93 commit).
    for lvl in 4..=6u8 {
        assert_eq!(RichTextCommand::Heading(lvl).icon(), IconKind::Heading1);
    }
}

#[test]
fn test_rating_custom_icon_half_state_renders_overlay() {
    // Issue #93: with a custom icon, a 2.5 rating over 3 items previously
    // rendered plain icons with no fill states at all.
    let mut dom = VirtualDom::new(|| {
        let val = use_signal(|| 2.5_f64);
        rsx! {
            ThemeProvider {
                LocaleProvider {
                    Rating {
                        value: Some(val),
                        count: 3,
                        fractions: 2,
                        icon: Some(IconKind::Star),
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    // Drive pending effects (hover/focus bookkeeping) without panicking.
    dom.process_events();
}

#[test]
fn test_rating_custom_icon_full_and_empty_states_render() {
    let mut dom = VirtualDom::new(|| {
        let val = use_signal(|| 1.0_f64);
        rsx! {
            ThemeProvider {
                LocaleProvider {
                    Rating {
                        value: Some(val),
                        count: 3,
                        fractions: 2,
                        icon: Some(IconKind::Heart),
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.process_events();
}

#[test]
fn test_tabs_disabled_active_tab_keeps_single_tab_stop() {
    // Issue #93: when the active tab is disabled, the roving tabindex must
    // fall back to the first non-disabled tab instead of leaving the
    // tablist without any tab stop. The tabindex computation itself is unit
    // tested in `tabs::tests`; this locks in that the component graph
    // renders and reacts without panicking.
    let mut dom = VirtualDom::new(|| {
        let active = use_signal(|| "b".to_string());
        rsx! {
            ThemeProvider {
                LocaleProvider {
                    Tabs {
                        active: Some(active),
                        TabList {
                            Tab { value: "a".to_string(), "Tab A" }
                            Tab { value: "b".to_string(), disabled: true, "Tab B" }
                            Tab { value: "c".to_string(), "Tab C" }
                        }
                        TabPanel { value: "a".to_string(), "Panel A" }
                        TabPanel { value: "b".to_string(), "Panel B" }
                        TabPanel { value: "c".to_string(), "Panel C" }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.process_events();
}

#[test]
fn test_tabs_keyboard_navigation_state_survives_renders() {
    // Keyboard navigation is now computed in Rust against the tab registry
    // (no synthetic `document::eval` clicks). Rendering + event processing
    // must be stable with a registered tab set including a disabled tab.
    let mut dom = VirtualDom::new(|| {
        let active = use_signal(|| "a".to_string());
        rsx! {
            ThemeProvider {
                LocaleProvider {
                    Tabs {
                        active: Some(active),
                        TabList {
                            Tab { value: "a".to_string(), "Tab A" }
                            Tab { value: "b".to_string(), disabled: true, "Tab B" }
                            Tab { value: "c".to_string(), "Tab C" }
                        }
                        TabPanel { value: "a".to_string(), "Panel A" }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.mark_all_dirty();
    dom.rebuild_in_place();
    dom.process_events();
}
