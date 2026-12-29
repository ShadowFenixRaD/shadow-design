#![cfg(feature = "tree")]

//! Regression tests for issue #302: TreeView strict roving tabindex.
//!
//! The APG TreeView pattern keeps exactly ONE `[role=treeitem]` at
//! `tabindex=0`. Before the fix, `tabindex: if is_tab_stop || is_selected`
//! emitted TWO zero stops whenever a non-root node was selected (the first
//! root stayed a stop while the selected row became one). These headless
//! renders pin the single-stop invariant for both selection states.

use dioxus::prelude::*;
use shadow_design::prelude::*;

/// Stringify a non-listener attribute value for test assertions.
///
/// Dioxus emits typed Rust values without converting them to text first:
/// the `i32` tabindex arrives as `AttributeValue::Int(i64)`, not `Text`
/// (see the scalar conversions in `dioxus-core`). Matching only `Text`
/// silently dropped every numeric/boolean attribute mutation, so all other
/// value variants are stringified here.
fn attr_value_to_string(value: &dioxus::core::AttributeValue) -> Option<String> {
    use dioxus::core::{AnyValue, AttributeValue};
    match value {
        AttributeValue::Text(text) => Some(text.clone()),
        AttributeValue::Int(int) => Some(int.to_string()),
        AttributeValue::Float(float) => Some(float.to_string()),
        AttributeValue::Bool(flag) => Some(flag.to_string()),
        // `Any` carries an opaque value; stringify the common scalar types
        // it can hold via downcast.
        AttributeValue::Any(any) => {
            let any = any.as_ref();
            if let Some(text) = any.as_any().downcast_ref::<String>() {
                Some(text.clone())
            } else if let Some(text) = any.as_any().downcast_ref::<&str>() {
                Some((*text).to_string())
            } else if let Some(int) = any.as_any().downcast_ref::<i64>() {
                Some(int.to_string())
            } else if let Some(float) = any.as_any().downcast_ref::<f64>() {
                Some(float.to_string())
            } else if let Some(flag) = any.as_any().downcast_ref::<bool>() {
                Some(flag.to_string())
            } else {
                None
            }
        }
        // Listeners and attribute removals carry no representable text.
        AttributeValue::Listener(_) | AttributeValue::None => None,
    }
}

/// Collect attribute values set during a render pass, filtered by
/// attribute name (same pattern as the other compat tests in this suite).
fn attr_values(muts: &dioxus::core::Mutations, name: &str) -> Vec<String> {
    muts.edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::SetAttribute { name: n, value, .. } if *n == name => {
                attr_value_to_string(value)
            }
            _ => None,
        })
        .collect()
}

/// Runs `alloc` inside the root scope of a leaked detached `VirtualDom` and
/// returns its result (detached-host pattern shared with `issue103_tests`).
///
/// dioxus-signals allocates every `Signal` from the current runtime's scope
/// arena, so a bare `Signal::new` outside a Dioxus runtime panics; the tiny
/// host provides that arena and is leaked for the process lifetime.
fn alloc_detached<T>(alloc: impl FnOnce() -> T) -> T {
    fn detached_signal_host() -> Element {
        rsx! { div {} }
    }
    let mut host = VirtualDom::new(detached_signal_host);
    host.rebuild_in_place();
    let value = host.in_scope(ScopeId::ROOT, alloc);
    std::mem::forget(host);
    value
}

/// Root app for the VirtualDom renders (`VirtualDom::new_with_props` needs a
/// plain fn; props arrive as a tuple).
#[allow(clippy::type_complexity)]
fn tree_app((nodes, selected): (Vec<TreeNode>, Option<Signal<Option<String>>>)) -> Element {
    rsx! {
        TreeView { nodes, selected_id: selected }
    }
}

/// Two roots; the first is expanded by default so its child row renders too.
fn sample_nodes() -> Vec<TreeNode> {
    vec![
        TreeNode::new("r1", "Root one").with_children(vec![TreeNode::new("c1", "Child one")]),
        TreeNode::new("r2", "Root two"),
    ]
}

/// No selection: exactly one treeitem is the tab stop (the first root) and
/// every other rendered row is out of the tab sequence.
#[test]
fn default_render_has_exactly_one_tab_stop() {
    let mut dom = VirtualDom::new_with_props(tree_app, (sample_nodes(), None));
    let muts = dom.rebuild_to_vec();

    let tabindexes = attr_values(&muts, "tabindex");
    // Both roots and the expanded child are mounted: three rows total.
    assert_eq!(
        tabindexes.iter().filter(|v| v.as_str() == "0").count(),
        1,
        "exactly one treeitem may hold the tab stop; got {tabindexes:?}"
    );
    assert_eq!(
        tabindexes.iter().filter(|v| v.as_str() == "-1").count(),
        tabindexes.len() - 1,
        "all other rows must be tabindex=-1; got {tabindexes:?}"
    );
}

/// A selection on a NON-root node must move the tab stop onto the selected
/// row and clear it from the first root (the pre-fix bug emitted two zero
/// stops in this state).
#[test]
fn selecting_non_root_node_keeps_exactly_one_tab_stop() {
    let selected = alloc_detached(|| Signal::new(Some("c1".to_string())));
    let mut dom = VirtualDom::new_with_props(tree_app, (sample_nodes(), Some(selected)));
    let muts = dom.rebuild_to_vec();

    let tabindexes = attr_values(&muts, "tabindex");
    assert_eq!(
        tabindexes.iter().filter(|v| v.as_str() == "0").count(),
        1,
        "the selected non-root node must be the ONLY tab stop; got {tabindexes:?}"
    );

    // Sanity: exactly one row is marked aria-selected=true.
    let selected_rows = attr_values(&muts, "aria-selected");
    assert_eq!(
        selected_rows.iter().filter(|v| v.as_str() == "true").count(),
        1,
        "exactly one selected row expected; got {selected_rows:?}"
    );
}
