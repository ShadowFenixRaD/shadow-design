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

/// One mounted option (tab, radio, radio card, ...) as recorded in a group
/// registry, in mount order.
#[derive(Clone, PartialEq)]
pub(crate) struct RegisteredOption {
    pub(crate) value: String,
    pub(crate) disabled: bool,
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
