#![cfg(feature = "accordion")]

use std::cell::RefCell;

use dioxus::prelude::*;
use shadow_design::prelude::*;

/// Collect `(name, value)` pairs of text-valued attributes set during a render
/// pass; dynamic rsx attributes are emitted as `SetAttribute` mutations.
fn rendered_text_attrs(muts: &dioxus::core::Mutations) -> Vec<(&'static str, String)> {
    muts.edits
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

/// Values of a given attribute in render order.
fn attr_values(muts: &dioxus::core::Mutations, name: &str) -> Vec<String> {
    rendered_text_attrs(muts)
        .into_iter()
        .filter(|(attr, _)| *attr == name)
        .map(|(_, value)| value)
        .collect()
}

/// Element ids that received a text-valued attribute of the given name during a
/// render pass, in mutation order.
fn element_ids_with_attr(
    muts: &dioxus::core::Mutations,
    name: &str,
) -> Vec<dioxus::core::ElementId> {
    muts.edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::SetAttribute {
                id,
                name: attr,
                value: dioxus::core::AttributeValue::Text(_),
                ..
            } if *attr == name => Some(*id),
            _ => None,
        })
        .collect()
}

/// Values of a given attribute restricted to the elements that received an
/// `aria-labelledby` attribute in the same render pass. Only `AccordionPanel`
/// emits `aria-labelledby` (panel.rs), so this scopes assertions to panel
/// elements and filters out unrelated decorative `aria-hidden="true"`
/// emissions — e.g. the shadow-icons chevron SVG inside each control.
fn panel_attr_values(muts: &dioxus::core::Mutations, name: &str) -> Vec<String> {
    let panel_ids = element_ids_with_attr(muts, "aria-labelledby");
    muts.edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::SetAttribute {
                id,
                name: attr,
                value: dioxus::core::AttributeValue::Text(value),
                ..
            } if *attr == name && panel_ids.contains(id) => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// Number of `click` event listeners registered by a render pass; proves the
/// controls are actually wired to handlers instead of only being rendered.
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
    /// Handle to the expanded-value signal, captured on first render so the
    /// test can drive the state change a control click performs.
    /// (`VirtualDom::new` requires a plain `fn`, so it cannot be captured.)
    static CAPTURED_ACC_VALUE: RefCell<Option<Signal<Vec<String>>>> =
        const { RefCell::new(None) };
}

fn accordion_interaction_app() -> Element {
    let active = use_signal(|| vec!["item-1".to_string()]);
    CAPTURED_ACC_VALUE.with(|cell| *cell.borrow_mut() = Some(active));
    rsx! {
        Accordion {
            value: Some(active),
            AccordionItem { value: "item-1".to_string(),
                AccordionControl { "Header 1" }
                AccordionPanel { "Content 1" }
            }
            AccordionItem { value: "item-2".to_string(),
                AccordionControl { "Header 2" }
                AccordionPanel { "Content 2" }
            }
        }
    }
}

#[test]
fn test_accordion_variant_classes() {
    assert_eq!(AccordionVariant::Default.as_str(), "sd-accordion--default");
    assert_eq!(
        AccordionVariant::Contained.as_str(),
        "sd-accordion--contained"
    );
    assert_eq!(
        AccordionVariant::Separated.as_str(),
        "sd-accordion--separated"
    );
}

#[test]
fn test_accordion_single_selection() {
    let mut dom = VirtualDom::new(|| {
        let val = use_signal(|| vec!["first".to_string()]);
        let mult = use_signal(|| false);
        let mut ctx = AccordionContext {
            multiple: mult,
            value: val,
            variant: AccordionVariant::Default,
            base_id: "test-acc".into(),
        };

        assert!(ctx.is_expanded("first"));
        assert!(!ctx.is_expanded("second"));

        // Expanding "second" closes "first"
        ctx.toggle("second");
        assert!(!ctx.is_expanded("first"));
        assert!(ctx.is_expanded("second"));

        // Collapsing "second" leaves nothing open
        ctx.toggle("second");
        assert!(!ctx.is_expanded("second"));

        rsx! { div {} }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_accordion_multiple_selection() {
    let mut dom = VirtualDom::new(|| {
        let val = use_signal(|| vec!["alpha".to_string()]);
        let mult = use_signal(|| true);
        let mut ctx = AccordionContext {
            multiple: mult,
            value: val,
            variant: AccordionVariant::Separated,
            base_id: "test-multi".into(),
        };

        assert!(ctx.is_expanded("alpha"));
        assert!(!ctx.is_expanded("beta"));

        // Expanding "beta" keeps "alpha"
        ctx.toggle("beta");
        assert!(ctx.is_expanded("alpha"));
        assert!(ctx.is_expanded("beta"));

        // Collapsing "alpha" leaves "beta" open
        ctx.toggle("alpha");
        assert!(!ctx.is_expanded("alpha"));
        assert!(ctx.is_expanded("beta"));

        rsx! { div {} }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_accordion_component_interaction() {
    let mut dom = VirtualDom::new(accordion_interaction_app);
    let initial = dom.rebuild_to_vec();

    // Both control buttons are actually wired to click handlers: the
    // component-to-context interactivity is mounted, not just rendered.
    assert_eq!(click_listener_count(&initial), 2);

    // Context-driven rendering: item-1 starts expanded, item-2 collapsed.
    // Attribute values appear in DOM order (item-1, then item-2), so a broken
    // Accordion -> item -> control/panel context wiring turns these red.
    assert_eq!(attr_values(&initial, "data-expanded"), ["true", "false"]);
    assert_eq!(attr_values(&initial, "aria-expanded"), ["true", "false"]);
    // `aria-hidden` is also emitted by the decorative chevron icons inside each
    // control (shadow-icons sets `aria-hidden="true"` on their SVGs), so the raw
    // positional list contains icon emissions. Correlate mutations by element id
    // instead: panels are the only elements that receive `aria-labelledby`, so
    // scope the assertion to those two elements and check the exact expanded (A:
    // hidden=false) / collapsed (B: hidden=true) pairing.
    assert_eq!(
        element_ids_with_attr(&initial, "aria-labelledby").len(),
        2,
        "expected exactly two accordion panels"
    );
    assert_eq!(
        panel_attr_values(&initial, "aria-hidden"),
        ["false", "true"]
    );

    let classes = attr_values(&initial, "class");
    assert_eq!(
        classes
            .iter()
            .filter(|c| c.contains("sd-accordion__panel--expanded"))
            .count(),
        1,
        "exactly one expanded panel expected; classes: {classes:?}"
    );
    assert_eq!(
        classes
            .iter()
            .filter(|c| c.contains("sd-accordion__panel--collapsed"))
            .count(),
        1,
        "exactly one collapsed panel expected; classes: {classes:?}"
    );

    // Simulate a click on item-2's control. The headless test runtime cannot
    // synthesize real platform mouse events, so instead of a bare rebuild we
    // drive the exact state change the single-select accordion's handler
    // performs (the expanded set becomes exactly ["item-2"]) and assert the
    // whole component tree re-renders around the new state.
    let mut active = CAPTURED_ACC_VALUE.with(|cell| cell.borrow().expect("root scope rendered"));
    active.set(vec!["item-2".to_string()]);
    let rerender = dom.render_immediate_to_vec();

    // Both items flipped in the rendered output (same DOM order as above).
    assert_eq!(attr_values(&rerender, "data-expanded"), ["false", "true"]);
    assert_eq!(attr_values(&rerender, "aria-expanded"), ["false", "true"]);
    assert_eq!(attr_values(&rerender, "aria-hidden"), ["true", "false"]);

    let classes = attr_values(&rerender, "class");
    assert!(
        classes
            .iter()
            .any(|c| c.contains("sd-accordion__item--expanded")),
        "expanded item class missing after toggle; classes: {classes:?}"
    );
    assert!(
        classes
            .iter()
            .any(|c| c.contains("sd-accordion__panel--expanded")),
        "expanded panel class missing after toggle; classes: {classes:?}"
    );
}
