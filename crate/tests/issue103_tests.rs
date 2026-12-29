#![cfg(feature = "theme")]

//! Regression tests for issue #103: theme engine fixes — reactive
//! `ThemeProvider` prop, `use_theme()` fallback without a provider, and
//! `use_focus_restore` lifecycle (mount must not steal focus; restore only on
//! the open -> closed transition).

use dioxus::prelude::*;
use shadow_design::a11y::use_focus_restore;
use shadow_design::prelude::*;

/// Probe component: mirrors the active theme signal into `seen` via an effect
/// and hands the signal itself back through `holder` so the test can mutate
/// it imperatively (the way consumers would).
#[component]
fn ThemeProbe(
    seen: Signal<ThemeState>,
    holder: Signal<Option<Signal<ThemeState>>>,
) -> Element {
    // Shadow the props as `mut`: `Signal::write` takes `&mut self` (round-2
    // findings N2/N4), and the effect closure below needs mutable access to
    // its captured copies.
    let mut seen = seen;
    let mut holder = holder;
    let theme = use_theme();
    // `WriteLock` derefs to the value; it has no `.set` method (N4).
    *holder.write() = Some(theme);
    use_effect(move || {
        // `read()` returns a `GenerationalRef`; deref and clone the value out
        // (ThemeState is not Copy, round-2 finding N5).
        let current: ThemeState = (*theme.read()).clone();
        *seen.write() = current;
    });
    rsx! { div {} }
}

/// Root app for the VirtualDom test. `VirtualDom::new` only accepts
/// non-capturing function pointers, so the signals are passed as props via
/// `VirtualDom::new_with_props` (tuple props).
#[allow(clippy::type_complexity)]
fn provider_probe_app(
    (
        prop,
        seen,
        holder,
    ): (
        Signal<ThemeState>,
        Signal<ThemeState>,
        Signal<Option<Signal<ThemeState>>>,
    ),
) -> Element {
    rsx! {
        ThemeProvider {
            theme: Some(prop()),
            ThemeProbe { seen, holder }
        }
    }
}

#[test]
fn theme_provider_reflects_prop_changes_after_mount() {
    let mut prop = Signal::new(ThemeState::shadow());
    let seen = Signal::new(ThemeState::shadow());
    let holder = Signal::new(None);
    let mut dom =
        VirtualDom::new_with_props(provider_probe_app, (prop, seen, holder));
    dom.rebuild_in_place();
    dom.process_events();
    assert_eq!(seen.read().kind, ThemeKind::Shadow);

    // Change the prop after mount: the context signal (and therefore the
    // rendered `data-theme`/`style`) must follow (issue #103 item 2).
    let mut dyn_theme = DynamicTheme::empty();
    set_color_scheme(&mut dyn_theme, ColorScheme::Light);
    *prop.write() = ThemeState::dynamic(dyn_theme);
    dom.process_events();
    assert_eq!(seen.read().kind, ThemeKind::Dynamic);
    assert_eq!(seen.read().color_scheme, ColorScheme::Light);

    // While the prop stays unchanged, imperative edits through the context
    // signal are preserved: the provider must not clobber them back to the
    // stale prop value.
    // `Option<Signal<ThemeState>>` is Copy: copy the value out of the
    // `GenerationalRef` instead of `.clone()` (round-2 finding N7,
    // clippy::clone_on_copy).
    let snapshot: Option<Signal<ThemeState>> = *holder.read();
    let sig = snapshot.expect("probe captured theme signal");
    ThemeManager::set_token(sig, "--sd-accent", "#123456");
    dom.process_events();
    assert_eq!(seen.read().kind, ThemeKind::Dynamic);
    assert_eq!(
        seen.read().dynamic.tokens.get("--sd-accent").map(String::as_str),
        Some("#123456")
    );
    // The prop was never changed since the last sync, so the accent edit
    // survived; the prop-driven value was not re-applied over it.
}

#[test]
fn use_theme_without_provider_falls_back_without_panic() {
    // Inside a runtime but without any ThemeProvider above: the local
    // use_signal fallback must work and mutations must not panic (issue #103
    // item 1: no unguarded Runtime::current(), no ROOT context re-provision).
    let mut dom = VirtualDom::new(|| {
        // `mut`: the effect closure below calls `Signal::write(&mut self)` on
        // its captured copy (round-2 finding N6).
        let mut theme = use_theme();
        use_effect(move || {
            *theme.write() = ThemeState::dynamic(DynamicTheme::empty());
        });
        rsx! { div {} }
    });
    dom.rebuild_in_place();
    dom.process_events();
}

/// Root app for the VirtualDom test (plain `fn` + props, see above).
fn focus_restore_app(open: Signal<bool>) -> Element {
    use_focus_restore(open, "issue103-test-overlay".to_string());
    rsx! { div {} }
}

#[test]
fn focus_restore_lifecycle_survives_mount_open_close_unmount() {
    // Mount with is_open == false must not consume the snapshot or restore
    // focus (issue #103 item 3). On native targets `document::eval` is a
    // safe no-op, so this test locks in that the effect bookkeeping runs
    // cleanly across all transitions.
    let mut open = Signal::new(false);
    let mut dom = VirtualDom::new_with_props(focus_restore_app, open);
    dom.rebuild_in_place();
    dom.process_events();

    *open.write() = true;
    dom.process_events();
    *open.write() = false;
    dom.process_events();
    // Re-open/close again to exercise the re-snapshot path.
    *open.write() = true;
    dom.process_events();
    *open.write() = false;
    dom.process_events();
    drop(dom);
}
