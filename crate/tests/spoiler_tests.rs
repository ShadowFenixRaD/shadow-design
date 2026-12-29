#![cfg(feature = "spoiler")]

use std::cell::RefCell;

use dioxus::prelude::*;
use shadow_design::prelude::*;

/// Collect text-node values emitted by a render pass (`CreateTextNode` and
/// `SetText` mutations).
fn rendered_text(muts: &dioxus::core::Mutations) -> Vec<String> {
    muts
        .edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::CreateTextNode { value, .. } => Some(value.clone()),
            dioxus::core::Mutation::SetText { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// Collect `(name, value)` pairs of text-valued attributes set during a render
/// pass; dynamic rsx attributes are emitted as `SetAttribute` mutations.
fn rendered_text_attrs(muts: &dioxus::core::Mutations) -> Vec<(&'static str, String)> {
    muts
        .edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::SetAttribute {
                name,
                value: dioxus::core::AttributeValue::Text(value),
                ..
            } => Some((*name, value.clone())),
            _ => None,
        })
        .collect()
}

/// Number of `click` event listeners registered by a render pass; proves the
/// toggle control is actually wired to a handler instead of only rendered.
fn click_listener_count(muts: &dioxus::core::Mutations) -> usize {
    muts
        .edits
        .iter()
        .filter(|m| {
            matches!(m, dioxus::core::Mutation::NewEventListener { name, .. } if name == "click")
        })
        .count()
}

thread_local! {
    /// Handle to the spoiler's expanded signal, captured on first render so
    /// the test can drive the state change the toggle button performs.
    /// (`VirtualDom::new` requires a plain `fn`, so it cannot be captured.)
    static CAPTURED_SPOILER_EXPANDED: RefCell<Option<Signal<bool>>> =
        const { RefCell::new(None) };
}

fn spoiler_toggle_app() -> Element {
    let is_expanded = use_signal(|| false);
    CAPTURED_SPOILER_EXPANDED.with(|cell| *cell.borrow_mut() = Some(is_expanded));
    rsx! {
        Spoiler {
            max_height: 100,
            show_label: "More".to_string(),
            hide_label: "Less".to_string(),
            expanded: Some(is_expanded),
            p { "Hidden contents" }
        }
    }
}

#[test]
fn test_spoiler_toggle_state() {
    let mut dom = VirtualDom::new(spoiler_toggle_app);
    let initial = dom.rebuild_to_vec();

    // The toggle control renders and is wired to a real click handler.
    assert!(
        click_listener_count(&initial) >= 1,
        "spoiler toggle button has no click handler"
    );

    // Collapsed state is observable in the rendered output: the content is
    // clamped to max_height, the state class and data attribute say collapsed,
    // and the button shows the "show" label.
    let attrs = rendered_text_attrs(&initial);
    assert!(
        attrs
            .iter()
            .any(|(name, value)| *name == "data-expanded" && value == "false"),
        "collapsed data-expanded not rendered; attrs: {attrs:?}"
    );
    assert!(
        attrs
            .iter()
            .any(|(name, value)| *name == "style" && value == "max-height: 100px;"),
        "collapsed max-height style not rendered; attrs: {attrs:?}"
    );
    let classes: Vec<&str> = attrs
        .iter()
        .filter(|(name, _)| *name == "class")
        .map(|(_, value)| value.as_str())
        .collect();
    assert!(
        classes.iter().any(|c| c.contains("sd-spoiler--collapsed")),
        "collapsed state class not rendered; classes: {classes:?}"
    );
    assert!(
        !classes.iter().any(|c| c.contains("sd-spoiler--expanded")),
        "unexpected expanded state class; classes: {classes:?}"
    );
    let texts = rendered_text(&initial);
    assert!(
        texts.iter().any(|t| t == "More"),
        "show label not rendered while collapsed; texts: {texts:?}"
    );

    // Expand through the same state change the toggle button's handler
    // performs (the headless runtime cannot dispatch platform mouse events),
    // then assert the component re-renders in the expanded state.
    let mut expanded =
        CAPTURED_SPOILER_EXPANDED.with(|cell| cell.borrow().expect("root scope rendered"));
    expanded.set(true);
    let rerender = dom.render_immediate_to_vec();

    let attrs = rendered_text_attrs(&rerender);
    assert!(
        attrs
            .iter()
            .any(|(name, value)| *name == "data-expanded" && value == "true"),
        "expanded data-expanded not rendered after toggle; attrs: {attrs:?}"
    );
    assert!(
        attrs
            .iter()
            .any(|(name, value)| *name == "style" && value == "max-height: none;"),
        "expanded max-height style not rendered after toggle; attrs: {attrs:?}"
    );
    let classes: Vec<&str> = attrs
        .iter()
        .filter(|(name, _)| *name == "class")
        .map(|(_, value)| value.as_str())
        .collect();
    assert!(
        classes.iter().any(|c| c.contains("sd-spoiler--expanded")),
        "expanded state class missing after toggle; classes: {classes:?}"
    );
    // The button now shows the "hide" label and no longer the "show" one.
    let texts = rendered_text(&rerender);
    assert!(
        texts.iter().any(|t| t == "Less"),
        "hide label not rendered after toggle; texts: {texts:?}"
    );
    assert!(
        !texts.iter().any(|t| t == "More"),
        "show label still rendered after toggle; texts: {texts:?}"
    );
}
