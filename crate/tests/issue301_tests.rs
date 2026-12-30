#![cfg(all(feature = "tabs", feature = "radio"))]

//! Regression tests for issue #301: the shared roving registry must not
//! retain stale entries when an option's `value` prop changes dynamically.
//! The registration bookkeeping itself is unit-tested in `roving::tests`
//! (`register_option`/`deregister_option`: stale entry replaced in place,
//! drop cleanup removes the last registered value). These tests lock in
//! that the component graphs (`Tab`, `Radio`) drive the shared helper
//! through a dynamic `value` prop change — and an unmount afterwards —
//! without panicking or render churn.

use dioxus::prelude::*;
use shadow_design::prelude::*;

/// Drive the headless runtime through bounded incremental rounds so the
/// registration effects run and the scopes they invalidate settle (same
/// helper as `tabs212_tests`).
fn converge(dom: &mut VirtualDom, rounds: u32) {
    for _ in 0..rounds {
        dom.render_immediate_to_vec();
    }
}

thread_local! {
    /// Handle to the tabs app's `value` signal of the second tab, captured
    /// on first render so the test can change the `value` prop dynamically.
    static CAPTURED_TABS_VALUE_B: std::cell::RefCell<Option<Signal<String>>> =
        const { std::cell::RefCell::new(None) };
    /// Handles to the tabs unmount app's signals (changed value + visibility).
    static CAPTURED_TABS_UNMOUNT: std::cell::RefCell<Option<(Signal<String>, Signal<bool>)>> =
        const { std::cell::RefCell::new(None) };
    /// Handle to the radio app's `value` signal of the second radio.
    static CAPTURED_RADIO_VALUE_B: std::cell::RefCell<Option<Signal<String>>> =
        const { std::cell::RefCell::new(None) };
    /// Handles to the radio unmount app's signals (changed value + visibility).
    static CAPTURED_RADIO_UNMOUNT: std::cell::RefCell<Option<(Signal<String>, Signal<bool>)>> =
        const { std::cell::RefCell::new(None) };
}

fn tabs_value_change_app() -> Element {
    let active = use_signal(|| "b".to_string());
    let value_b = use_signal(|| "b".to_string());
    CAPTURED_TABS_VALUE_B.with(|cell| *cell.borrow_mut() = Some(value_b));
    rsx! {
        Tabs {
            active: Some(active),
            TabList {
                Tab { value: "a".to_string(), "Tab A" }
                Tab { value: value_b.read().clone(), "Tab B" }
                Tab { value: "c".to_string(), "Tab C" }
            }
        }
    }
}

#[test]
fn test_tabs_dynamic_value_change_updates_registry() {
    // Issue #301: changing a tab's `value` prop must replace this scope's
    // registry entry (in place) instead of pushing the new value and
    // orphaning the old one. The registration effect re-runs through the
    // shared helper without panicking or invalidation churn.
    let mut dom = VirtualDom::new(tabs_value_change_app);
    dom.rebuild_in_place();
    converge(&mut dom, 20);

    let mut value_b = CAPTURED_TABS_VALUE_B.with(|cell| cell.borrow().expect("root scope rendered"));
    value_b.set("b2".to_string());
    dom.rebuild_in_place();
    converge(&mut dom, 20);
}

fn tabs_change_unmount_app() -> Element {
    let value_b = use_signal(|| "b".to_string());
    let show_group = use_signal(|| true);
    CAPTURED_TABS_UNMOUNT.with(|cell| *cell.borrow_mut() = Some((value_b, show_group)));
    rsx! {
        Tabs {
            TabList {
                if *show_group.read() {
                    Tab { value: "a".to_string(), "Tab A" }
                    Tab { value: value_b.read().clone(), "Tab B" }
                }
            }
        }
    }
}

#[test]
fn test_tabs_unmount_after_dynamic_value_change_cleans_up_registry() {
    // Issue #301 drop path: after a dynamic `value` change, unmounting the
    // tab must remove the entry registered LAST (the changed value), not
    // only the mount-time value snapshot.
    let mut dom = VirtualDom::new(tabs_change_unmount_app);
    dom.rebuild_in_place();
    converge(&mut dom, 20);

    let (mut value_b, mut show_group) =
        CAPTURED_TABS_UNMOUNT.with(|cell| cell.borrow().expect("root scope rendered"));
    value_b.set("b2".to_string());
    dom.rebuild_in_place();
    converge(&mut dom, 20);

    // Unmount the tab list: both tabs' drop cleanups run against their own
    // last registered values.
    show_group.set(false);
    dom.rebuild_in_place();
    converge(&mut dom, 20);
}

fn radio_value_change_app() -> Element {
    let checked = use_signal(String::new);
    let value_b = use_signal(|| "b".to_string());
    CAPTURED_RADIO_VALUE_B.with(|cell| *cell.borrow_mut() = Some(value_b));
    rsx! {
        RadioGroup {
            value: Some(checked),
            Radio { value: "a".to_string(), label: Some("Radio A".to_string()) }
            Radio { value: value_b.read().clone(), label: Some("Radio B".to_string()) }
        }
    }
}

#[test]
fn test_radio_dynamic_value_change_updates_registry() {
    // Issue #301 for the radiogroup side (PR #272 mirrored the tablist
    // pattern): a dynamic `value` prop change replaces the radio's registry
    // entry instead of orphaning the old one.
    let mut dom = VirtualDom::new(radio_value_change_app);
    dom.rebuild_in_place();
    converge(&mut dom, 20);

    let mut value_b = CAPTURED_RADIO_VALUE_B.with(|cell| cell.borrow().expect("root scope rendered"));
    value_b.set("b2".to_string());
    dom.rebuild_in_place();
    converge(&mut dom, 20);
}

fn radio_change_unmount_app() -> Element {
    let value_b = use_signal(|| "b".to_string());
    let show_group = use_signal(|| true);
    CAPTURED_RADIO_UNMOUNT.with(|cell| *cell.borrow_mut() = Some((value_b, show_group)));
    rsx! {
        RadioGroup {
            if *show_group.read() {
                Radio { value: "a".to_string(), label: Some("Radio A".to_string()) }
                Radio { value: value_b.read().clone(), label: Some("Radio B".to_string()) }
            }
        }
    }
}

#[test]
fn test_radio_unmount_after_dynamic_value_change_cleans_up_registry() {
    // Issue #301 drop path for radios: unmounting after a dynamic value
    // change removes the entries registered last, leaving no phantom
    // options in the group registry.
    let mut dom = VirtualDom::new(radio_change_unmount_app);
    dom.rebuild_in_place();
    converge(&mut dom, 20);

    let (mut value_b, mut show_group) =
        CAPTURED_RADIO_UNMOUNT.with(|cell| cell.borrow().expect("root scope rendered"));
    value_b.set("b2".to_string());
    dom.rebuild_in_place();
    converge(&mut dom, 20);

    show_group.set(false);
    dom.rebuild_in_place();
    converge(&mut dom, 20);
}
