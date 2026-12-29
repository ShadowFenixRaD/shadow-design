#![cfg(feature = "all")]

//! Acceptance tests for issue #108: dead public APIs and unguarded
//! `use_context` panics.
//!
//! Rendering assertions follow the crate test conventions (VirtualDom
//! rebuild without panicking; no HTML serializer is available in
//! dev-dependencies). Behavioural logic that can be tested as pure
//! functions lives inline in `src/dropzone.rs`.

use dioxus::prelude::*;
use shadow_design::prelude::*;

// ---------------------------------------------------------------------------
// Tooltip: children-only usage must not panic and must not render bubble text
// ---------------------------------------------------------------------------

#[test]
fn test_tooltip_children_only_renders_without_panic() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Tooltip {
                // No `content`: the bubble has no text to show; the tooltip
                // used to require it. Children are the trigger, not the bubble.
                opened: Some(true),
                position: TooltipPosition::Top,
                button { "Hover me" }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_tooltip_with_content_and_children_renders() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Tooltip {
                content: Some("Bubble text".to_string()),
                button { "Trigger" }
            }
        }
    });
    dom.rebuild_in_place();
}

// ---------------------------------------------------------------------------
// Coachmark: position and target_id are now wired into the rendered output
// ---------------------------------------------------------------------------

#[test]
fn test_coachmark_position_class_names() {
    // Bottom is the default and maps to no modifier class, so zero-config
    // usage keeps the previous markup.
    assert_eq!(CoachmarkPosition::Bottom.class_name(), "");
    assert_eq!(CoachmarkPosition::Top.class_name(), "sd-coachmark--top");
    assert_eq!(CoachmarkPosition::Left.class_name(), "sd-coachmark--left");
    assert_eq!(CoachmarkPosition::Right.class_name(), "sd-coachmark--right");
}

#[test]
fn test_coachmark_with_target_id_and_position_renders() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Coachmark {
                step: 2,
                total_steps: 3,
                title: "Step title".to_string(),
                target_id: Some("save-button".to_string()),
                position: CoachmarkPosition::Right,
                glow: Some(true),
                "Coachmark body"
            }
        }
    });
    dom.rebuild_in_place();
}

// ---------------------------------------------------------------------------
// NavigationMenu: href items render as anchors, href-less items stay buttons
// ---------------------------------------------------------------------------

#[test]
fn test_navigation_menu_with_href_and_plain_items_renders() {
    let mut dom = VirtualDom::new(|| {
        let items = vec![NavigationMenuItem::new(
            "Product",
            vec![NavigationMenuSection {
                heading: Some("Columns".to_string()),
                links: vec![
                    NavigationLinkItem::new("Docs")
                        .with_href("/docs")
                        .with_description("Read the docs".to_string()),
                    NavigationLinkItem::new("Feedback")
                        .with_description("Opens a handler instead".to_string()),
                ],
            }],
        )];
        rsx! {
            NavigationMenu {
                items,
                on_select: Some(EventHandler::new(|_item: NavigationLinkItem| {})),
            }
        }
    });
    dom.rebuild_in_place();
}

// ---------------------------------------------------------------------------
// Context guards: subcomponents must not panic outside their parent
// ---------------------------------------------------------------------------

#[test]
fn test_list_item_outside_list_renders() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div {
                ListItem { "Orphan list item" }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_accordion_parts_outside_accordion_render() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div {
                AccordionItem {
                    value: "orphan".to_string(),
                    AccordionControl { "Header" }
                    AccordionPanel { "Body" }
                }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_accordion_control_outside_item_renders() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div {
                AccordionControl { "Detached control" }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_popover_parts_outside_popover_render() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div {
                PopoverTrigger {
                    button { "Open" }
                }
                PopoverDropdown { "Never opened outside a Popover" }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_hover_card_parts_outside_hover_card_render() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div {
                HoverCardTrigger {
                    span { "Hover me" }
                }
                HoverCardDropdown { "Never opened outside a HoverCard" }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_context_menu_parts_outside_menu_render() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div {
                ContextMenuTrigger {
                    span { "Right-click surface" }
                }
                ContextMenuContent {
                    ContextMenuItem { label: "Action".to_string() }
                    ContextMenuSeparator {}
                    ContextMenuCheckboxItem {
                        label: "Toggle".to_string(),
                        checked: true,
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_use_context_menu_outside_menu_returns_detached_handle() {
    // Must not panic outside a ContextMenu subtree; the returned handle is
    // detached (driving it has no visible effect).
    let mut dom = VirtualDom::new(|| {
        let mut handle = use_context_menu();
        handle.open_at((10.0, 20.0));
        assert!(handle.is_open());
        handle.close();
        assert!(!handle.is_open());
        rsx! { div {} }
    });
    dom.rebuild_in_place();
}

// ---------------------------------------------------------------------------
// CopyButton renders in both states (clipboard success is JS-reported; the
// copied feedback is only set when the clipboard write actually succeeds).
// ---------------------------------------------------------------------------

#[test]
fn test_copy_button_renders_without_panic() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CopyButton {
                value: "copy me".to_string(),
                label: Some("Copy".to_string()),
            }
        }
    });
    dom.rebuild_in_place();
}
