//! Regression tests for issue #307: runtime prop-change reactivity in the
//! Stepper, Accordion and Breadcrumbs components. PR #292 (fix for #98)
//! replaced the dead peek-based `use_effect` prop sync with render-time
//! guarded writes, but no automated test exercised prop changes across render
//! passes — the actual regression scenario from #98.
//!
//! Each test mounts a component with initial props through the established
//! headless multi-pass harness (`VirtualDom` + captured driving signals +
//! `mark_dirty(ScopeId::ROOT)` + `render_immediate_to_vec`, the pattern used
//! by the issue162/spoiler tests), flips the driving prop in a subsequent
//! pass, and asserts that the shared context / collapse state followed the
//! prop change.
//!
//! The Breadcrumbs re-collapse case additionally drives a real `onclick`
//! through `Runtime::handle_event`, which requires registering a headless
//! event converter (the core test runtime has no renderer to install the
//! platform one).

#![cfg(all(feature = "stepper", feature = "accordion", feature = "breadcrumbs"))]

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

// The point-interaction traits (`InteractionLocation`, `PointerInteraction`,
// ...), `Modifiers` and all event payload types arrive through
// `dioxus::prelude::*` (it re-exports `dioxus_html::{events::*, traits::*}`);
// only the geometry/input-data helpers need explicit paths.
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{decode_mouse_button_set, MouseButton, MouseButtonSet};
use dioxus::prelude::*;
use shadow_design::prelude::*;

// ---------------------------------------------------------------------------
// Stepper: StepperCtx.active / orientation / allow_click_completed propagation
// ---------------------------------------------------------------------------

/// Named alias for the driving-prop-signal tuple of [`STEPPER_PROP_DRIVERS`]:
/// keeps the `thread_local!` annotation free of `clippy::type_complexity`
/// (issue #336 hygiene; pure type-level naming, no behavior change).
type StepperPropDrivers = (Signal<usize>, Signal<StepperOrientation>, Signal<bool>);

thread_local! {
    /// The `Signal<StepperCtx>` handle captured by the probe child at mount.
    static STEPPER_CTX_SIG: RefCell<Option<Signal<StepperCtx>>> =
        const { RefCell::new(None) };
    /// Driving prop signals, so the test can flip them between render passes
    /// (`VirtualDom::new` only accepts a plain `fn`, hence the thread-local).
    static STEPPER_PROP_DRIVERS: RefCell<Option<StepperPropDrivers>> =
        const { RefCell::new(None) };
}

/// Probe rendered inside `Stepper`'s children slot: captures the provided
/// context signal handle so assertions read exactly what steps would see.
#[component]
fn StepperCtxProbe() -> Element {
    let ctx = use_context::<Signal<StepperCtx>>();
    STEPPER_CTX_SIG.with(|cell| *cell.borrow_mut() = Some(ctx));
    rsx! { div {} }
}

fn stepper_prop_reactivity_app() -> Element {
    let active = use_signal(|| 0usize);
    let orientation = use_signal(|| StepperOrientation::Horizontal);
    let allow_click_completed = use_signal(|| true);
    STEPPER_PROP_DRIVERS.with(|cell| {
        *cell.borrow_mut() = Some((active, orientation, allow_click_completed))
    });
    rsx! {
        Stepper {
            active: active(),
            orientation: Some(orientation()),
            allow_click_completed: allow_click_completed(),
            StepperCtxProbe {}
        }
    }
}

/// Issue #307 / #98 regression: `active`, `orientation` and
/// `allow_click_completed` prop changes in a later render pass must be
/// re-synced into `StepperCtx` by the guarded write in `Stepper`'s render
/// body. The pre-#292 `use_effect` + `peek()` sync never re-ran, so these
/// values stayed stuck at their mount values.
#[test]
fn stepper_prop_changes_reach_stepper_context() {
    let mut dom = VirtualDom::new(stepper_prop_reactivity_app);
    dom.rebuild_in_place();

    let ctx = STEPPER_CTX_SIG
        .with(|cell| *cell.borrow().as_ref().expect("probe captured the context signal"));

    // Mount-time state mirrors the initial props.
    assert_eq!(ctx.read().active, 0);
    assert_eq!(ctx.read().orientation, StepperOrientation::Horizontal);
    assert!(ctx.read().allow_click_completed);

    // Second render pass with changed props.
    let (mut active, mut orientation, mut allow_click) = STEPPER_PROP_DRIVERS.with(|cell| {
        *cell.borrow()
            .as_ref()
            .expect("app captured the prop driver signals")
    });
    active.set(2);
    orientation.set(StepperOrientation::Vertical);
    allow_click.set(false);
    dom.mark_dirty(dioxus::core::ScopeId::ROOT);
    dom.render_immediate_to_vec();

    assert_eq!(
        ctx.read().active,
        2,
        "StepperCtx.active must follow the `active` prop across render passes"
    );
    assert_eq!(
        ctx.read().orientation,
        StepperOrientation::Vertical,
        "StepperCtx.orientation must follow the `orientation` prop"
    );
    assert!(
        !ctx.read().allow_click_completed,
        "StepperCtx.allow_click_completed must follow its prop"
    );
}

// ---------------------------------------------------------------------------
// Accordion: AccordionContext.multiple toggle-mode propagation
// ---------------------------------------------------------------------------

thread_local! {
    /// `AccordionContext` captured by the probe child at mount. Its signal
    /// handles are stable across renders (`use_prop_signal` keeps the same
    /// `use_signal` instance inside the `Accordion` scope), so reading them
    /// later observes exactly what items would observe.
    static ACC_CTX_SIG: RefCell<Option<AccordionContext>> = const { RefCell::new(None) };
    /// Driving `multiple` prop signal for the second render pass.
    static ACC_MULT_DRIVER: RefCell<Option<Signal<bool>>> = const { RefCell::new(None) };
}

/// Probe rendered inside `Accordion`'s children slot: captures the provided
/// context so assertions read the same signals the items toggle through.
#[component]
fn AccordionCtxProbe() -> Element {
    let ctx = use_context::<AccordionContext>();
    ACC_CTX_SIG.with(|cell| *cell.borrow_mut() = Some(ctx));
    rsx! { div {} }
}

fn accordion_prop_reactivity_app() -> Element {
    let multiple = use_signal(|| false);
    ACC_MULT_DRIVER.with(|cell| *cell.borrow_mut() = Some(multiple));
    rsx! {
        Accordion {
            multiple: multiple(),
            default_value: Some(vec!["item-1".to_string()]),
            AccordionCtxProbe {}
        }
    }
}

/// Issue #307 / #98 regression: flipping the `multiple` prop at runtime must
/// update the signal behind `AccordionContext.multiple`, so
/// `AccordionContext::toggle` switches between single- and multi-expansion
/// modes. The pre-#292 `use_effect` sync captured `multiple` once at mount
/// and left `toggle` stuck in the old mode.
#[test]
fn accordion_multiple_prop_change_switches_toggle_mode() {
    let mut dom = VirtualDom::new(accordion_prop_reactivity_app);
    dom.rebuild_in_place();

    let ctx = ACC_CTX_SIG
        .with(|cell| cell.borrow().clone().expect("probe captured the context"));

    // Mount-time state: single-select mode from the initial `multiple` prop.
    assert!(!(*ctx.multiple.read()));
    {
        let mut ctx_mut = ctx.clone();
        // Toggle a second item while in single mode: it replaces item-1.
        ctx_mut.toggle("item-2");
        assert!(ctx.is_expanded("item-2"));
        assert!(!ctx.is_expanded("item-1"), "single mode must replace, not accumulate");
    }

    // Second render pass with the flipped `multiple` prop: the guarded sync
    // (`use_prop_signal`) inside `Accordion` must update the same signal.
    let mut multiple = ACC_MULT_DRIVER
        .with(|cell| *cell.borrow().as_ref().expect("app captured the multiple driver"));
    multiple.set(true);
    dom.mark_dirty(dioxus::core::ScopeId::ROOT);
    dom.render_immediate_to_vec();

    assert!(
        (*ctx.multiple.read()),
        "AccordionContext.multiple must follow the `multiple` prop across render passes"
    );

    // Behavioural proof of the mode switch through the context: toggling a
    // third item now accumulates instead of replacing — impossible in single
    // mode, so this can only pass if the toggle actually read the new mode.
    {
        let mut ctx_mut = ctx.clone();
        ctx_mut.toggle("item-1");
        assert!(ctx.is_expanded("item-1"));
        assert!(
            ctx.is_expanded("item-2"),
            "multi mode must keep previously expanded items"
        );
    }
}

// ---------------------------------------------------------------------------
// Breadcrumbs: re-collapse on `max_items` change
// ---------------------------------------------------------------------------

thread_local! {
    /// Driving `max_items` prop signal for the later render passes.
    static BC_MAX_ITEMS_SIG: RefCell<Option<Signal<Option<usize>>>> = const { RefCell::new(None) };
}

fn breadcrumb_prop_reactivity_app() -> Element {
    let max_items = use_signal(|| Some(3usize));
    BC_MAX_ITEMS_SIG.with(|cell| *cell.borrow_mut() = Some(max_items));
    rsx! {
        Breadcrumbs {
            items: Some(
                (0..5)
                    .map(|i| {
                        BreadcrumbData::new(format!("Crumb {i}")).with_href(format!("/crumb/{i}"))
                    })
                    .collect::<Vec<BreadcrumbData>>(),
            ),
            max_items: max_items(),
        }
    }
}

/// Minimal platform event payload for the headless click dispatch below.
#[derive(Clone, Copy)]
struct FakeClickData;

impl HasMouseData for FakeClickData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl InteractionLocation for FakeClickData {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::new(0.0, 0.0)
    }
    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::new(0.0, 0.0)
    }
    fn page_coordinates(&self) -> PagePoint {
        PagePoint::new(0.0, 0.0)
    }
}

impl InteractionElementOffset for FakeClickData {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::new(0.0, 0.0)
    }
}

impl ModifiersInteraction for FakeClickData {
    fn modifiers(&self) -> Modifiers {
        Modifiers::default()
    }
}

impl PointerInteraction for FakeClickData {
    fn trigger_button(&self) -> Option<MouseButton> {
        None
    }
    fn held_buttons(&self) -> MouseButtonSet {
        decode_mouse_button_set(0)
    }
}

/// Headless event converter. The core test runtime has no renderer, so nobody
/// installs the platform converter `dioxus_html` needs to turn raw event data
/// into typed payloads (`with_event_converter` unwraps a global slot that is
/// otherwise empty in tests). Only the mouse path is exercised by these tests;
/// every other group stays `unimplemented!`, mirroring how `dioxus-native-dom`
/// ships partial converters.
struct HeadlessClickConverter;

impl HtmlEventConverter for HeadlessClickConverter {
    fn convert_mouse_data(&self, event: &PlatformEventData) -> MouseData {
        assert!(
            event.downcast::<FakeClickData>().is_some(),
            "headless converter expects the FakeClickData payload"
        );
        MouseData::new(FakeClickData)
    }

    fn convert_animation_data(&self, _event: &PlatformEventData) -> AnimationData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_cancel_data(&self, _event: &PlatformEventData) -> CancelData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_clipboard_data(&self, _event: &PlatformEventData) -> ClipboardData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_composition_data(&self, _event: &PlatformEventData) -> CompositionData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_drag_data(&self, _event: &PlatformEventData) -> DragData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_focus_data(&self, _event: &PlatformEventData) -> FocusData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_form_data(&self, _event: &PlatformEventData) -> FormData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_image_data(&self, _event: &PlatformEventData) -> ImageData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_keyboard_data(&self, _event: &PlatformEventData) -> KeyboardData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_media_data(&self, _event: &PlatformEventData) -> MediaData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_mounted_data(&self, _event: &PlatformEventData) -> MountedData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_pointer_data(&self, _event: &PlatformEventData) -> PointerData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_resize_data(&self, _event: &PlatformEventData) -> ResizeData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_scroll_data(&self, _event: &PlatformEventData) -> ScrollData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_selection_data(&self, _event: &PlatformEventData) -> SelectionData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_toggle_data(&self, _event: &PlatformEventData) -> ToggleData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_touch_data(&self, _event: &PlatformEventData) -> TouchData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_transition_data(&self, _event: &PlatformEventData) -> TransitionData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_visible_data(&self, _event: &PlatformEventData) -> VisibleData {
        unimplemented!("headless test converter only supports mouse data")
    }
    fn convert_wheel_data(&self, _event: &PlatformEventData) -> WheelData {
        unimplemented!("headless test converter only supports mouse data")
    }
}

/// `(element_id, value)` pairs of every `title` attribute set during a render
/// pass. The ellipsis expand/collapse buttons are the only elements carrying
/// locale-derived titles here, so this identifies both the button element and
/// its current mode (show-full-path vs collapse-path).
fn title_texts(muts: &dioxus::core::Mutations) -> Vec<(dioxus::core::ElementId, String)> {
    muts.edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::SetAttribute {
                id,
                name,
                value: dioxus::core::AttributeValue::Text(value),
                ..
            } if *name == "title" => Some((*id, value.clone())),
            _ => None,
        })
        .collect()
}

/// Issue #307 / #98 regression: changing the `max_items` prop while the path
/// is expanded must re-collapse it. Expanding first requires driving a real
/// click on the ellipsis button through the listener machinery, so this test
/// registers the headless event converter and dispatches through
/// `Runtime::handle_event`. Without the guarded write from PR #292 the render
/// after the prop change would keep the expanded branch and emit no
/// expand-button title again.
#[test]
fn breadcrumb_max_items_change_recollapses_expanded_path() {
    dioxus::prelude::set_event_converter(Box::new(HeadlessClickConverter));

    let mut dom = VirtualDom::new(breadcrumb_prop_reactivity_app);
    let initial = dom.rebuild_to_vec();

    let locale = shadow_design::locale::Locale::english();

    // Collapsed view (5 items, max 3): exactly one ellipsis expand button and
    // no collapse button.
    let titles = title_texts(&initial);
    let mut expand_ids = titles
        .iter()
        .filter(|(_, t)| *t == locale.show_full_path)
        .map(|(id, _)| *id);
    let button_id = expand_ids
        .next()
        .expect("collapsed view must render the ellipsis expand button");
    assert!(
        expand_ids.next().is_none(),
        "exactly one ellipsis button expected while collapsed"
    );
    assert!(
        !titles.iter().any(|(_, t)| *t == locale.collapse_path),
        "no collapse button may exist while the path is collapsed"
    );

    // Real click on the ellipsis through the event machinery: expands the path.
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(FakeClickData)));
    dom.runtime()
        .handle_event("click", dioxus::core::Event::new(data, true), button_id);
    let expanded = dom.render_immediate_to_vec();
    assert!(
        title_texts(&expanded)
            .iter()
            .any(|(_, t)| *t == locale.collapse_path),
        "clicking the ellipsis must expand the path"
    );

    // The regression scenario: change `max_items` at runtime while expanded.
    // The guarded write in `Breadcrumbs` must reset the internal expansion
    // state before `is_expanded` is computed, so this very render pass shows
    // the collapsed branch again.
    let mut max_items = BC_MAX_ITEMS_SIG.with(|cell| {
        *cell.borrow()
            .as_ref()
            .expect("app captured the max_items driver")
    });
    max_items.set(Some(4));
    dom.mark_dirty(dioxus::core::ScopeId::ROOT);
    let rerender = dom.render_immediate_to_vec();

    let titles = title_texts(&rerender);
    assert!(
        titles.iter().any(|(_, t)| *t == locale.show_full_path),
        "a max_items change must re-collapse the expanded path (guarded write from PR #292)"
    );
    assert!(
        !titles.iter().any(|(_, t)| *t == locale.collapse_path),
        "the re-collapsed view must not keep the collapse button"
    );
}