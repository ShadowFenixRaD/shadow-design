//! Shared roving-tabindex and keyboard-navigation rules for option groups.
//!
//! Extracted from the tablist implementation (issues #93/#212) so every
//! grouped option control follows the same rules from a single source of
//! truth — the radiogroup keyboard support (issue #88) and any future
//! grouped control (tree/list/select) reuse them instead of re-deriving:
//!
//! * exactly one roving tab stop (`tabindex=0`): the active option when it
//!   is enabled, otherwise the first enabled option, so the group always
//!   has exactly one tab stop;
//! * Arrow/Home/End navigation computed in Rust against a registry of the
//!   mounted options in render order, skipping disabled options and
//!   wrapping around at the ends.
//!
//! Registry bookkeeping itself lives in [`use_option_registration`], shared
//! by every grouped option control so all of them track dynamic `value`
//! prop changes identically (issue #301).

// Glob import matches the crate convention (tabs/radio/etc.) and brings
// `WritableExt` into scope for the signal writes in this module.
use dioxus::prelude::*;

/// One mounted option (tab, radio, radio card, ...) as recorded in a group
/// registry, in mount order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RegisteredOption {
    pub(crate) value: String,
    pub(crate) disabled: bool,
}

/// Records this scope's entry in the group registry and remembers the value
/// it registered last. Pure half of [`use_option_registration`], split out
/// so the bookkeeping is unit-testable without a runtime.
///
/// `registered` carries the value this registration scope wrote on its
/// previous run (`None` before the first run). Issue #301: when the option's
/// `value` prop changes dynamically, the stale entry for the previous value
/// is replaced **in place** — replacing in place preserves the render order
/// in the registry; removing and re-pushing would make the option jump to
/// the end of the keyboard-navigation order.
pub(crate) fn register_option(
    entries: &mut Vec<RegisteredOption>,
    registered: &mut Option<String>,
    value: &str,
    disabled: bool,
) {
    let stale_index = registered.as_deref().and_then(|previous| {
        if previous == value {
            None
        } else {
            entries.iter().position(|o| o.value == previous)
        }
    });
    if let Some(index) = stale_index {
        // Pathological value collision: another entry already holds the
        // incoming `value` (e.g. a sibling registered it while this scope's
        // stale cleanup had not run yet). Replacing our stale entry in place
        // would duplicate the value in the registry, so drop our stale entry
        // instead and claim no entry — ownership of `value` stays with its
        // current owner, and deregistration below stays a no-op for us.
        let collision = entries
            .iter()
            .enumerate()
            .any(|(i, o)| i != index && o.value == value);
        if collision {
            entries.remove(index);
            *registered = None;
        } else {
            let entry = &mut entries[index];
            entry.value = value.to_string();
            entry.disabled = disabled;
            *registered = Some(value.to_string());
        }
        return;
    }
    // First run for this scope, unchanged `value` (e.g. a `disabled` prop
    // change), or the stale entry was already removed: refresh in place or
    // push a new entry — the original registration behavior.
    match entries.iter_mut().find(|o| o.value == value) {
        Some(entry) if entry.disabled != disabled => entry.disabled = disabled,
        Some(_) => {}
        None => entries.push(RegisteredOption {
            value: value.to_string(),
            disabled,
        }),
    }
    *registered = Some(value.to_string());
}

/// Removes this scope's entry from the group registry on unmount, so removed
/// options stop participating in keyboard navigation and the roving tabindex.
///
/// Issue #301: removes whichever value this scope registered **last** — after
/// a dynamic `value` prop change that is the changed value, not the value
/// captured at mount time. A no-op when the registration effect never ran
/// (`registered` is `None`).
pub(crate) fn deregister_option(
    entries: &mut Vec<RegisteredOption>,
    registered: &mut Option<String>,
) {
    if let Some(value) = registered.take() {
        entries.retain(|o| o.value != value);
    }
}

/// Registers this option in a group registry from post-render effects and
/// deregisters it on unmount — the shared bookkeeping used by `tabs::Tab`,
/// `radio::Radio` and `radio::RadioCard` (issues #93/#212, #301).
///
/// The render body stays pure: registration happens in an effect whose
/// dependencies mirror the `value`/`disabled` props via [`use_reactive`], so
/// prop changes update this scope's own entry instead of re-deriving it by
/// value matching alone. Each scope remembers the value it last registered
/// (issue #301), so a dynamic `value` prop change replaces the stale entry in
/// place and the drop cleanup removes exactly this scope's entry — previously
/// the cleanup retained against the mount-time value snapshot and orphaned
/// changed entries.
///
/// When `registry` is `None` (standalone usage outside a group context) the
/// hook does nothing: standalone options never participate in group
/// navigation.
pub(crate) fn use_option_registration(
    registry: Option<Signal<Vec<RegisteredOption>>>,
    value: String,
    disabled: bool,
) {
    // The value this scope last registered, created exactly once per scope by
    // `use_hook` and shared with the effect and drop closures below.
    let registered = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None::<String>)));

    // `registry` is `Copy` (`Option<Signal<Vec<RegisteredOption>>>`), so the
    // closure copies below need no `.clone()` (clippy::clone_on_copy).
    let reg_registry = registry;
    let reg_registered = registered.clone();
    use_effect(use_reactive(
        (&value, &disabled),
        move |(value, disabled)| {
            let Some(mut registry) = reg_registry else {
                return;
            };
            let mut entries = registry.write();
            register_option(&mut entries, &mut reg_registered.borrow_mut(), &value, disabled);
        },
    ));

    // Deregister on unmount (issue #301: against the last registered value,
    // not a mount-time snapshot).
    use_drop(move || {
        let Some(mut registry) = registry else {
            return;
        };
        let mut entries = registry.write();
        deregister_option(&mut entries, &mut registered.borrow_mut());
    });
}

/// Keyboard navigation direction within an option group (APG patterns).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyboardDirection {
    Next,
    Prev,
    Home,
    End,
}

/// Resolves which option should carry `tabindex=0` for the roving tabindex
/// pattern (issue #93): the active option when it is enabled, otherwise the
/// first non-disabled option so the group always has exactly one tab stop
/// even if the active option becomes disabled.
pub(crate) fn roving_tabindex_target(
    options: &[RegisteredOption],
    active_value: &str,
) -> Option<String> {
    if options
        .iter()
        .any(|o| o.value == active_value && !o.disabled)
    {
        Some(active_value.to_string())
    } else {
        options
            .iter()
            .find(|o| !o.disabled)
            .map(|o| o.value.clone())
    }
}

/// Whether this option carries the single roving-tabindex stop
/// (`tabindex=0`).
///
/// Once the option is present in the registry the answer is registry-driven
/// (issue #93 rules, via [`roving_tabindex_target`]). Before the registration
/// effect has run (the first render after mount, issue #212) the registry
/// does not know about this option yet, so fall back to this option's own
/// state only: an enabled active option is the stop. That keeps the default
/// configuration correct on the very first render pass; states that need
/// sibling information on the first pass (e.g. a disabled active option)
/// keep the old value until the effects converge, which is one pass later
/// than the removed render-time registration provided.
pub(crate) fn roving_tabindex_stop(
    options: &[RegisteredOption],
    active_value: &str,
    value: &str,
    disabled: bool,
    is_active: bool,
) -> bool {
    if !options.iter().any(|o| o.value == value) {
        return is_active && !disabled;
    }
    let target = roving_tabindex_target(options, active_value);
    !disabled && target.as_deref() == Some(value)
}

/// Computes the next option value for keyboard navigation: skips disabled
/// options and wraps around at the ends. Returns `None` when the current
/// option is unknown or every option is disabled.
pub(crate) fn keyboard_nav_target(
    options: &[RegisteredOption],
    current_value: &str,
    direction: KeyboardDirection,
) -> Option<String> {
    let enabled: Vec<&RegisteredOption> = options.iter().filter(|o| !o.disabled).collect();
    let pos = enabled.iter().position(|o| o.value == current_value)?;
    match direction {
        KeyboardDirection::Home => enabled.first().map(|o| o.value.clone()),
        KeyboardDirection::End => enabled.last().map(|o| o.value.clone()),
        KeyboardDirection::Next | KeyboardDirection::Prev => {
            // `enabled` is non-empty here: `position` above just succeeded.
            let len = enabled.len() as i32;
            let delta = if direction == KeyboardDirection::Next {
                1
            } else {
                -1
            };
            let idx = (pos as i32 + delta).rem_euclid(len) as usize;
            enabled.get(idx).map(|o| o.value.clone())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(value: &str, disabled: bool) -> RegisteredOption {
        RegisteredOption {
            value: value.to_string(),
            disabled,
        }
    }

    #[test]
    fn test_roving_tabindex_prefers_enabled_active_option() {
        let options = vec![option("a", false), option("b", false), option("c", false)];
        assert_eq!(
            roving_tabindex_target(&options, "b").as_deref(),
            Some("b"),
            "the enabled active option keeps tabindex=0"
        );
    }

    #[test]
    fn test_roving_tabindex_falls_back_when_active_disabled() {
        // Regression for issue #93: a disabled active option must not leave
        // the group without any tabindex=0 stop.
        let options = vec![option("a", true), option("b", false), option("c", false)];
        assert_eq!(
            roving_tabindex_target(&options, "a").as_deref(),
            Some("b"),
            "falls back to the first non-disabled option"
        );
    }

    #[test]
    fn test_roving_tabindex_falls_back_when_active_unset() {
        let options = vec![option("a", false), option("b", false)];
        assert_eq!(
            roving_tabindex_target(&options, "").as_deref(),
            Some("a"),
            "an unset active value falls back to the first option"
        );
    }

    #[test]
    fn test_roving_tabindex_all_disabled_has_no_tab_stop() {
        let options = vec![option("a", true), option("b", true)];
        assert_eq!(roving_tabindex_target(&options, "a"), None);
    }

    #[test]
    fn test_keyboard_nav_wraps_and_skips_disabled() {
        let options = vec![option("a", false), option("b", true), option("c", false)];
        assert_eq!(
            keyboard_nav_target(&options, "a", KeyboardDirection::Next).as_deref(),
            Some("c"),
            "ArrowRight skips the disabled option and wraps"
        );
        assert_eq!(
            keyboard_nav_target(&options, "c", KeyboardDirection::Prev).as_deref(),
            Some("a"),
            "ArrowLeft wraps backwards over the disabled option"
        );
    }

    #[test]
    fn test_keyboard_nav_home_end() {
        let options = vec![option("a", false), option("b", true), option("c", false)];
        assert_eq!(
            keyboard_nav_target(&options, "c", KeyboardDirection::Home).as_deref(),
            Some("a")
        );
        assert_eq!(
            keyboard_nav_target(&options, "a", KeyboardDirection::End).as_deref(),
            Some("c"),
            "Home/End skip disabled options"
        );
    }

    #[test]
    fn test_roving_stop_registry_driven_when_registered() {
        let options = vec![option("a", false), option("b", false), option("c", false)];
        // Enabled active option keeps the stop (issue #93 rule).
        assert!(roving_tabindex_stop(&options, "b", "b", false, true));
        assert!(!roving_tabindex_stop(&options, "b", "a", false, false));
        // Disabled active option: the first non-disabled option takes the
        // stop. The registry entry for the disabled active option mirrors
        // its prop.
        let disabled_first = vec![option("a", true), option("b", false), option("c", false)];
        assert!(!roving_tabindex_stop(&disabled_first, "a", "a", true, true));
        assert!(roving_tabindex_stop(
            &disabled_first,
            "a",
            "b",
            false,
            false
        ));
        assert!(!roving_tabindex_stop(
            &disabled_first,
            "a",
            "c",
            false,
            false
        ));
    }

    #[test]
    fn test_roving_stop_unregistered_first_render_uses_local_state() {
        // Issue #212: before the registration effect runs the registry is
        // empty. An enabled active option is already the single stop on the
        // first pass, so the default configuration is correct immediately.
        assert!(roving_tabindex_stop(&[], "a", "a", false, true));
        // A disabled active option or a foreign active value cannot be
        // resolved from local state alone; nobody claims the stop until the
        // effects have registered the list and one more pass converges.
        assert!(!roving_tabindex_stop(&[], "a", "a", true, true));
        assert!(!roving_tabindex_stop(&[], "b", "a", false, false));
    }

    // --- Registry bookkeeping (issue #301) -------------------------------

    #[test]
    fn test_register_option_first_run_pushes_entry() {
        let mut entries = vec![option("a", false)];
        let mut registered = None;
        register_option(&mut entries, &mut registered, "b", false);
        assert_eq!(registered.as_deref(), Some("b"));
        // Unchanged `value` semantics: a fresh scope pushes in mount order.
        assert_eq!(entries, vec![option("a", false), option("b", false)]);
    }

    #[test]
    fn test_register_option_stable_value_only_refreshes_disabled() {
        // Zero-config neutrality: with an unchanged `value` the behavior must
        // match the original registration exactly — refresh disabled in place,
        // no duplicate, no reorder.
        let mut entries = vec![option("a", false), option("b", false)];
        let mut registered = Some("a".to_string());
        register_option(&mut entries, &mut registered, "a", true);
        assert_eq!(entries, vec![option("a", true), option("b", false)]);
        // Re-run with identical state: pure no-op on the entries.
        register_option(&mut entries, &mut registered, "a", true);
        assert_eq!(entries, vec![option("a", true), option("b", false)]);
    }

    #[test]
    fn test_register_option_dynamic_value_change_replaces_stale_entry_in_place() {
        // Issue #301 regression guard: a `value` prop change from "x" to "z"
        // must remove the stale "x" entry. Replacing in place keeps the
        // render order ("z" stays where "x" was); the old behavior pushed "z"
        // and never removed "x".
        let mut entries = vec![option("x", false), option("y", false)];
        let mut registered = Some("x".to_string());
        register_option(&mut entries, &mut registered, "z", true);
        assert_eq!(registered.as_deref(), Some("z"));
        assert_eq!(entries, vec![option("z", true), option("y", false)]);
    }

    #[test]
    fn test_register_option_dynamic_value_change_when_stale_entry_already_gone() {
        // The stale entry was removed by something else (e.g. a sibling's
        // cleanup): fall through to the original find/push path instead of
        // dropping the registration.
        let mut entries = vec![option("y", false)];
        let mut registered = Some("x".to_string());
        register_option(&mut entries, &mut registered, "z", false);
        assert_eq!(registered.as_deref(), Some("z"));
        assert_eq!(entries, vec![option("y", false), option("z", false)]);
    }

    #[test]
    fn test_register_option_value_collision_drops_stale_without_duplicate() {
        // Pathological collision guard: another entry already owns the
        // incoming value, so replacing our stale entry in place would
        // duplicate it — drop our stale entry and claim nothing instead.
        let mut entries = vec![option("x", false), option("z", false)];
        let mut registered = Some("x".to_string());
        register_option(&mut entries, &mut registered, "z", true);
        assert_eq!(registered.as_deref(), None);
        assert_eq!(entries, vec![option("z", false)]);
        // Deregistration is a no-op: the remaining "z" belongs to its owner.
        deregister_option(&mut entries, &mut registered);
        assert_eq!(entries, vec![option("z", false)]);
    }

    #[test]
    fn test_deregister_option_removes_last_registered_value_after_change() {
        // Issue #301 regression guard: after a dynamic value change the drop
        // cleanup must remove the CHANGED value, not the mount-time value.
        let mut entries = vec![option("z", false), option("y", false)];
        let mut registered = Some("z".to_string());
        deregister_option(&mut entries, &mut registered);
        assert_eq!(entries, vec![option("y", false)]);
    }

    #[test]
    fn test_deregister_option_without_registration_is_noop() {
        // Registration effect never ran (e.g. no group context): nothing to
        // remove, and other scopes' entries are untouched.
        let mut entries = vec![option("a", false)];
        let mut registered = None;
        deregister_option(&mut entries, &mut registered);
        assert_eq!(entries, vec![option("a", false)]);
    }

    #[test]
    fn test_keyboard_nav_unknown_current_or_all_disabled() {
        let options = vec![option("a", false), option("b", false)];
        assert_eq!(
            keyboard_nav_target(&options, "zzz", KeyboardDirection::Next),
            None
        );
        let all_disabled = vec![option("a", true)];
        assert_eq!(
            keyboard_nav_target(&all_disabled, "a", KeyboardDirection::Next),
            None
        );
    }
}
