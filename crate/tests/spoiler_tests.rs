#![cfg(feature = "spoiler")]

use std::cell::RefCell;
use std::rc::Rc;
use std::task::{Context, Poll};

use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::prelude::*;
use generational_box::Owner;
use shadow_design::prelude::*;

/// Collect text-node values emitted by a render pass (`CreateTextNode` and
/// `SetText` mutations).
fn rendered_text(muts: &dioxus::core::Mutations) -> Vec<String> {
    muts.edits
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

/// Number of `click` event listeners registered by a render pass; proves the
/// toggle control is actually wired to a handler instead of only rendered.
fn click_listener_count(muts: &dioxus::core::Mutations) -> usize {
    muts.edits
        .iter()
        .filter(|m| {
            matches!(m, dioxus::core::Mutation::NewEventListener { name, .. } if name == "click")
        })
        .count()
}

// ---------------------------------------------------------------------------
// Test-only document that simulates a browser measuring overflowing content.
//
// Headless `VirtualDom` runs use dioxus' `NoOpDocument`: every `document::eval`
// fails immediately with `EvalError::Unsupported`, so the `Spoiler` measure
// future (`while let Ok(val) = eval.recv()`) never receives a verdict and
// `is_overflowing` stays `None`. Since the tri-valued overflow state landed
// (issue #90 / PR #251, commit e201db3 — the failing test arrived with
// PR #274), the toggle button only renders when the measurement
// says `Some(true)` — so the old thread-local/synchronous-render harness could
// never observe the toggle at all, no matter which suite ran first.
//
// Injecting this document through `VirtualDom::with_root_context` makes the
// measure path deterministic and fully hermetic: the measure script receives
// exactly one verdict — overflowing (`true`) — after which the evaluator is
// `Finished`, so the component's receive loop terminates instead of spinning.
// This replaces the browser measurement with a fixed, order-independent input;
// no component behavior is stubbed out.
// ---------------------------------------------------------------------------

/// Evaluator for the measure script: delivers a single overflow verdict and
/// then completes, ending the component's `recv` loop deterministically.
struct ProbeMeasureEvaluator {
    delivered: bool,
}

impl Evaluator for ProbeMeasureEvaluator {
    fn send(&self, _data: serde_json::Value) -> Result<(), EvalError> {
        // The measure script only sends verdicts to Rust; nothing is pushed back.
        Err(EvalError::Finished)
    }

    fn poll_recv(
        &mut self,
        _cx: &mut Context<'_>,
    ) -> Poll<Result<serde_json::Value, EvalError>> {
        if self.delivered {
            // Second receive: complete the eval so the component's loop exits
            // with `is_overflowing` pinned at `Some(true)`.
            return Poll::Ready(Err(EvalError::Finished));
        }
        self.delivered = true;
        // One measurement verdict: content overflows max-height.
        Poll::Ready(Ok(serde_json::json!(true)))
    }

    fn poll_join(
        &mut self,
        _cx: &mut Context<'_>,
    ) -> Poll<Result<serde_json::Value, EvalError>> {
        Poll::Ready(Err(EvalError::Finished))
    }
}

/// Evaluator for scripts whose messages are never received by the component
/// (the max-height re-sync and the drop cleanup): an inert no-op, mirroring
/// what those call sites already tolerate (`let _ = document::eval(..)`).
struct ProbeNoOpEvaluator;

impl Evaluator for ProbeNoOpEvaluator {
    fn send(&self, _data: serde_json::Value) -> Result<(), EvalError> {
        Err(EvalError::Unsupported)
    }

    fn poll_recv(
        &mut self,
        _cx: &mut Context<'_>,
    ) -> Poll<Result<serde_json::Value, EvalError>> {
        Poll::Ready(Err(EvalError::Unsupported))
    }

    fn poll_join(
        &mut self,
        _cx: &mut Context<'_>,
    ) -> Poll<Result<serde_json::Value, EvalError>> {
        Poll::Ready(Err(EvalError::Unsupported))
    }
}

/// Test-only document injecting a deterministic overflow measurement.
///
/// The `Owner` MUST outlive every evaluator it hands out: dropping an owner
/// recycles all inserted boxes (generational-box `OwnerInner::drop`), after
/// which the measure task's first `Eval.recv()` fails with
/// `BorrowMutError::Dropped` and resolves `Err(Finished)` without ever calling
/// `poll_recv` — the verdict would never be delivered. Storing the owner in
/// the document struct (an `Rc<dyn Document>` owned by the test) keeps it
/// alive for the whole test, covering the measure task.
struct SpoilerProbeDocument {
    _owner: Owner,
}

impl Document for SpoilerProbeDocument {
    fn eval(&self, js: String) -> Eval {
        if js.contains("dioxus.send") {
            // The mount-time measure script reports its verdict via
            // `dioxus.send(...)`; answer it once with "overflowing".
            Eval::new(self._owner.insert(Box::new(ProbeMeasureEvaluator {
                delivered: false,
            })))
        } else {
            Eval::new(self._owner.insert(Box::new(ProbeNoOpEvaluator)))
        }
    }
}

/// Harness props (issue #94 pattern, same as the unit tests in
/// `crate/src/spoiler/mod.rs`): the captured signal travels with the DOM via
/// `VirtualDom::new_with_props`, so no thread-local or other shared state is
/// involved and the test cannot be affected by anything another suite does.
#[derive(Clone)]
struct SpoilerHarness {
    expanded_slot: Rc<RefCell<Option<Signal<bool>>>>,
}

fn spoiler_app(cx: SpoilerHarness) -> Element {
    let is_expanded = use_signal(|| false);
    *cx.expanded_slot.borrow_mut() = Some(is_expanded);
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
    let harness = SpoilerHarness {
        expanded_slot: Rc::new(RefCell::new(None)),
    };
    let doc: Rc<dyn Document> = Rc::new(SpoilerProbeDocument {
        _owner: Owner::default(),
    });
    let mut dom = VirtualDom::new_with_props(spoiler_app, harness.clone())
        .with_root_context(doc);

    // Mount. The mount mutations alone show the collapsed container (the
    // toggle is still unmeasured at this point).
    let mut collapsed = dom.rebuild_to_vec();

    // Pump the synchronous scheduler until the measured verdict has been
    // delivered and the toggle mounted. Everything here is deterministic —
    // effects, tasks and signal writes are driven synchronously by
    // `render_immediate`, with no timers or threads — but the bounded loop
    // keeps the test robust against internal scheduling order inside dioxus.
    for _ in 0..8 {
        if click_listener_count(&collapsed) >= 1 {
            break;
        }
        collapsed.edits.extend(dom.render_immediate_to_vec().edits);
    }

    // The toggle control renders and is wired to a real click handler.
    assert!(
        click_listener_count(&collapsed) >= 1,
        "spoiler toggle button has no click handler"
    );

    // Collapsed state is observable in the rendered output: the content is
    // clamped to max_height, the state class and data attribute say collapsed,
    // and the button shows the "show" label.
    let attrs = rendered_text_attrs(&collapsed);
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
    let texts = rendered_text(&collapsed);
    assert!(
        texts.iter().any(|t| t == "More"),
        "show label not rendered while collapsed; texts: {texts:?}"
    );

    // Expand through the same state change the toggle button's handler
    // performs (the headless runtime cannot dispatch platform mouse events),
    // then assert the component re-renders in the expanded state. The signal
    // comes from this DOM's own harness — never from shared state.
    let mut expanded = *harness
        .expanded_slot
        .borrow()
        .as_ref()
        .expect("root scope rendered");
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
