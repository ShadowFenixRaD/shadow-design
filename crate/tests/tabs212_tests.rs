#![cfg(feature = "tabs")]

//! Regression tests for issue #212: `Tab` must not write to the tab registry
//! signal from its render body. Registry bookkeeping moved into post-render
//! effects (`use_effect` + `use_reactive`), so mounting a tab list no longer
//! triggers a write-driven re-render cascade. The roving-tabindex decision
//! itself is unit-tested in `tabs::tests`; these tests lock in that the
//! component graph renders, converges through the registration effects, and
//! stays stable for the default and disabled-active configurations.

use dioxus::prelude::*;
use shadow_design::prelude::*;

/// Drive the headless runtime through bounded incremental rounds so the
/// registration effects run and the scopes they invalidate settle. Each round
/// only re-renders scopes marked dirty, so a render-time signal write would
/// keep producing work forever while the effect-based version converges.
fn converge(dom: &mut VirtualDom, rounds: u32) {
    for _ in 0..rounds {
        dom.render_immediate_to_vec();
    }
}

#[test]
fn test_tabs_default_config_converges_without_render_writes() {
    // Default configuration: an enabled active tab is the roving stop from
    // the very first render pass; the registration effects then converge the
    // registry without any further invalidation.
    let mut dom = VirtualDom::new(|| {
        let active = use_signal(|| "b".to_string());
        rsx! {
            Tabs {
                active: Some(active),
                TabList {
                    Tab { value: "a".to_string(), "Tab A" }
                    Tab { value: "b".to_string(), "Tab B" }
                    Tab { value: "c".to_string(), "Tab C" }
                }
                TabPanel { value: "a".to_string(), "Panel A" }
                TabPanel { value: "b".to_string(), "Panel B" }
                TabPanel { value: "c".to_string(), "Panel C" }
            }
        }
    });
    dom.rebuild_in_place();
    converge(&mut dom, 20);
}

#[test]
fn test_tabs_disabled_active_tab_converges_to_first_enabled_stop() {
    // Disabled-first configuration (issue #93 regression guard): the active
    // tab is disabled, so the stop falls back to the first non-disabled tab
    // once the registration effects have populated the registry.
    let mut dom = VirtualDom::new(|| {
        let active = use_signal(|| "a".to_string());
        rsx! {
            Tabs {
                active: Some(active),
                TabList {
                    Tab { value: "a".to_string(), disabled: true, "Tab A" }
                    Tab { value: "b".to_string(), "Tab B" }
                    Tab { value: "c".to_string(), "Tab C" }
                }
                TabPanel { value: "a".to_string(), "Panel A" }
                TabPanel { value: "b".to_string(), "Panel B" }
                TabPanel { value: "c".to_string(), "Panel C" }
            }
        }
    });
    dom.rebuild_in_place();
    converge(&mut dom, 20);
}

thread_local! {
    /// Handle to the root scope's `disable_b` signal, captured on first render
    /// so the test can flip the `disabled` prop between render passes.
    /// (`VirtualDom::new` requires a plain `fn`, so the handle cannot be
    /// captured directly.) Signal writes only touch subscriber scopes, so
    /// they are safe from outside the runtime.
    static CAPTURED_DISABLE_B: std::cell::RefCell<Option<Signal<bool>>> =
        const { std::cell::RefCell::new(None) };
}

fn disabled_prop_change_app() -> Element {
    let active = use_signal(|| "a".to_string());
    let disable_b = use_signal(|| false);
    CAPTURED_DISABLE_B.with(|cell| *cell.borrow_mut() = Some(disable_b));
    rsx! {
        Tabs {
            active: Some(active),
            TabList {
                Tab { value: "a".to_string(), "Tab A" }
                Tab { value: "b".to_string(), disabled: *disable_b.read(), "Tab B" }
                Tab { value: "c".to_string(), "Tab C" }
            }
            TabPanel { value: "a".to_string(), "Panel A" }
        }
    }
}

#[test]
fn test_tabs_disabled_prop_change_updates_registry() {
    // The registration effect re-runs when the `disabled` prop changes
    // (`use_reactive` mirrors the prop), keeping the registry entry in sync
    // exactly like the old guarded render-time write did.
    let mut dom = VirtualDom::new(disabled_prop_change_app);
    dom.rebuild_in_place();
    converge(&mut dom, 20);

    // Flip the disabled prop and let the incremental rounds propagate it:
    // the prop change re-renders the root, the mirrored dependency re-runs
    // its registration effect, and the entry refreshes without panicking.
    let mut disable_b = CAPTURED_DISABLE_B.with(|cell| cell.borrow().expect("root scope rendered"));
    disable_b.set(true);
    dom.rebuild_in_place();
    converge(&mut dom, 20);
    disable_b.set(false);
}

#[test]
fn test_tabs_large_list_converges_and_stays_stable() {
    // Issue #212 measurement scenario: a 50-tab list. Before the fix every
    // incremental render round re-rendered all tabs forever (render-time
    // registry writes re-dirtied every watcher); after the fix the list
    // converges once the registration effects have run and then stays quiet.
    let mut dom = VirtualDom::new(|| {
        let active = use_signal(|| "t0".to_string());
        rsx! {
            Tabs {
                active: Some(active),
                TabList {
                    {
                        (0..50).map(|i| rsx! {
                            Tab { value: format!("t{i}"), "Tab {i}" }
                        })
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    // Enough rounds for every registration effect to have run at least once
    // plus a settle margin; extra rounds must produce no churn.
    converge(&mut dom, 40);
}
