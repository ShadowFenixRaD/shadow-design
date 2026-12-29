use dioxus::prelude::*;

use shadow_icons::{Icon, IconKind};

/// Helper to compute the clamped and rounded value based on count and fractions.
///
/// Only two `fractions` values are meaningful (issue #94): `1` rounds to whole
/// stars (step 1.0) and `2` enables half stars (step 0.5). Any other value
/// behaves exactly like `1`.
#[must_use]
pub fn clamp_rating_value(val: f64, count: usize, fractions: usize) -> f64 {
    let step = if fractions == 2 { 0.5 } else { 1.0 };
    let clamped = val.clamp(0.0, count as f64);
    let steps = (clamped / step).round();
    steps * step
}

/// Builds the CSS class string for the `Rating` wrapper element.
#[must_use]
fn build_rating_wrapper_classes(class: &str) -> String {
    let (_, class_modifiers) = crate::util::resolve_component_base_and_modifiers("rating", class);
    ["sd-rating-wrapper", class_modifiers.as_str(), class]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds the CSS class string for the `Rating` interactive group.
#[must_use]
fn build_rating_classes(disabled: bool, readonly: bool, class: &str) -> String {
    let (base_override, _) = crate::util::resolve_component_base_and_modifiers("rating", class);
    let disabled_class = if disabled { "sd-rating--disabled" } else { "" };
    let readonly_class = if readonly { "sd-rating--readonly" } else { "" };
    [
        "sd-rating",
        disabled_class,
        readonly_class,
        base_override.as_str(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Fill used for an "empty" rating star (issue #94: was a hardcoded
/// `rgba(255, 255, 255, 0.04)`, invisible in the light theme). The empty state
/// is now drawn purely by the token-driven stroke: the `--empty` state class
/// sets `color: var(--sd-border-default)`, which the polygon picks up through
/// `stroke: currentColor`, so the outline adapts to both color schemes.
const RATING_EMPTY_FILL: &str = "none";

/// Icon layers required for a custom-icon rating item (issue #93): the
/// custom-icon branch must honor the same full/half/empty states as the
/// default star. `Half` renders a muted base icon plus a left-half clipped
/// filled copy; `Full` a single filled icon; `Empty` a single muted icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CustomIconLayer {
    Full,
    Half,
    Empty,
}

/// Maps the computed fill-state class of a rating item to the icon layers
/// needed to visualize that state with a custom icon.
#[must_use]
pub(crate) fn custom_icon_layer(fill_state: &str) -> CustomIconLayer {
    match fill_state {
        "sd-rating__item--half" => CustomIconLayer::Half,
        "sd-rating__item--empty" => CustomIconLayer::Empty,
        _ => CustomIconLayer::Full,
    }
}

/// Computes the CSS state class and SVG fill value for a single rating star.
#[must_use]
fn rating_star_appearance(
    display_val: f64,
    star_idx: f64,
    fractions: usize,
    grad_id: &str,
) -> (&'static str, String) {
    let is_full = display_val >= star_idx;
    let is_half = !is_full && fractions == 2 && display_val >= (star_idx - 0.5);
    if is_full {
        ("sd-rating__item--full", "currentColor".to_string())
    } else if is_half {
        ("sd-rating__item--half", format!("url(#{grad_id})"))
    } else {
        ("sd-rating__item--empty", RATING_EMPTY_FILL.to_string())
    }
}

/// Star or vector-icon `Rating` component supporting half-ratings (0.5 fractions),
/// dynamic hover preview, and keyboard accessibility.
#[component]
pub fn Rating(
    #[props(optional)] value: Option<Signal<f64>>,
    /// Number of rating items (stars by default). Defaults to `5`.
    #[props(default = 5)]
    count: usize,
    /// Rating granularity: `1` = whole steps, `2` = half steps (0.5).
    /// Only these two values are meaningful; any other value behaves like `1`
    /// (issue #94: previously undocumented and silently accepted).
    /// Defaults to `1`.
    #[props(default = 1)]
    fractions: usize,
    #[props(default)] readonly: bool,
    #[props(default)] disabled: bool,
    #[props(default)] icon: Option<IconKind>,
    #[props(default = 22)] size: u32,
    #[props(default)] label: Option<String>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] on_change: Option<EventHandler<f64>>,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, || 0.0);
    let rating_id = crate::a11y::use_unique_id("sd-rating", id);
    let mut hover_val: Signal<Option<f64>> = use_signal(|| None);

    let active_val = *value.read();
    let display_val = hover_val().unwrap_or(active_val);

    let wrapper_class = build_rating_wrapper_classes(&class);
    let rating_class = build_rating_classes(disabled, readonly, &class);
    let step = if fractions == 2 { 0.5 } else { 1.0 };

    let do_select = move |val: f64| {
        if !readonly && !disabled {
            let clamped = clamp_rating_value(val, count, fractions);
            *value.write() = clamped;
            if let Some(handler) = &on_change {
                handler.call(clamped);
            }
        }
    };

    rsx! {
        div {
            class: "{wrapper_class}",
            if let Some(lbl) = &label {
                label {
                    r#for: "{rating_id}",
                    class: "sd-rating-label",
                    "{lbl}"
                }
            }

            div {
                id: "{rating_id}",
                role: "slider",
                "aria-label": label.as_deref().unwrap_or("Rating"),
                "aria-valuenow": "{active_val}",
                "aria-valuemin": "0",
                "aria-valuemax": "{count}",
                "aria-readonly": if readonly { "true" } else { "false" },
                tabindex: if disabled || readonly { "-1" } else { "0" },
                class: "{rating_class}",
                onmouseleave: move |_| {
                    if !readonly && !disabled {
                        hover_val.set(None);
                    }
                },
                onkeydown: {
                    let mut do_select = do_select;
                    move |e| {
                        if !readonly && !disabled {
                            let curr = *value.read();
                            match e.key() {
                                Key::ArrowRight | Key::ArrowUp => {
                                    e.prevent_default();
                                    do_select((curr + step).min(count as f64));
                                }
                                Key::ArrowLeft | Key::ArrowDown => {
                                    e.prevent_default();
                                    do_select((curr - step).max(0.0));
                                }
                                Key::Home => {
                                    e.prevent_default();
                                    do_select(0.0);
                                }
                                Key::End => {
                                    e.prevent_default();
                                    do_select(count as f64);
                                }
                                _ => {}
                            }
                        }
                    }
                },

                for i in 1..=count {
                    {
                        let star_idx = i as f64;
                        let grad_id = format!("{rating_id}-grad-{i}");
                        let (fill_state, fill_color) =
                            rating_star_appearance(display_val, star_idx, fractions, &grad_id);
                        // Issue #93: decide the custom-icon fill layers outside
                        // the rsx template (`let` is not an rsx statement).
                        let icon_layer = custom_icon_layer(fill_state);

                        rsx! {
                            div {
                                key: "{i}",
                                class: "sd-rating__item {fill_state}",
                                style: "width: {size}px; height: {size}px;",

                                // Interactivity overlay for fractions (left half / right half)
                                if !readonly && !disabled {
                                    if fractions == 2 {
                                        div {
                                            class: "sd-rating__hitbox sd-rating__hitbox--left",
                                            onmouseenter: move |_| hover_val.set(Some(star_idx - 0.5)),
                                            onclick: {
                                                let mut do_select = do_select;
                                                move |e| {
                                                    e.stop_propagation();
                                                    do_select(star_idx - 0.5);
                                                }
                                            },
                                        }
                                        div {
                                            class: "sd-rating__hitbox sd-rating__hitbox--right",
                                            onmouseenter: move |_| hover_val.set(Some(star_idx)),
                                            onclick: {
                                                let mut do_select = do_select;
                                                move |e| {
                                                    e.stop_propagation();
                                                    do_select(star_idx);
                                                }
                                            },
                                        }
                                    } else {
                                        div {
                                            class: "sd-rating__hitbox sd-rating__hitbox--full",
                                            onmouseenter: move |_| hover_val.set(Some(star_idx)),
                                            onclick: {
                                                let mut do_select = do_select;
                                                move |e| {
                                                    e.stop_propagation();
                                                    do_select(star_idx);
                                                }
                                            },
                                        }
                                    }
                                }

                                // Visual Symbol (Custom icon or native geometric star)
                                if let Some(custom_ic) = icon {
                                    // Issue #93: custom icons must honor the same
                                    // full/half/empty fill states as the default star.
                                    // The item wrapper already carries the
                                    // `--full`/`--half`/`--empty` state class, which
                                    // drives `currentColor`; for the half state a
                                    // muted base icon is overlaid by a left-half
                                    // clipped filled copy (same visual split the
                                    // default branch gets from its gradient fill).
                                    // NOTE: `match`/`let` are not rsx statements, so
                                    // the precomputed layer is dispatched via if/else.
                                    if icon_layer == CustomIconLayer::Half {
                                        span {
                                            class: "sd-rating__icon sd-rating__icon--empty",
                                            Icon { kind: custom_ic, size }
                                        }
                                        span {
                                            class: "sd-rating__icon sd-rating__icon--fill",
                                            Icon { kind: custom_ic, size }
                                        }
                                    } else if icon_layer == CustomIconLayer::Empty {
                                        span {
                                            class: "sd-rating__icon sd-rating__icon--empty",
                                            Icon { kind: custom_ic, size }
                                        }
                                    } else {
                                        span {
                                            class: "sd-rating__icon sd-rating__icon--full",
                                            Icon { kind: custom_ic, size }
                                        }
                                    }
                                } else {
                                    svg {
                                        view_box: "0 0 24 24",
                                        class: "sd-rating__star-svg",
                                        defs {
                                            linearGradient {
                                                id: "{grad_id}",
                                                x1: "0%", y1: "0%", x2: "100%", y2: "0%",
                                                stop { offset: "50%", stop_color: "currentColor" }
                                                stop { offset: "50%", stop_color: "transparent" }
                                            }
                                        }
                                        polygon {
                                            points: "12,2 15.09,8.26 22,9.27 17,14.14 18.18,21.02 12,17.77 5.82,21.02 7,14.14 2,9.27 8.91,8.26",
                                            fill: "{fill_color}",
                                            stroke: "currentColor",
                                            stroke_width: "1.5",
                                            stroke_linejoin: "round",
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamp_rating_whole_stars() {
        assert_eq!(clamp_rating_value(3.2, 5, 1), 3.0);
        assert_eq!(clamp_rating_value(3.7, 5, 1), 4.0);
        assert_eq!(clamp_rating_value(-1.0, 5, 1), 0.0);
        assert_eq!(clamp_rating_value(6.0, 5, 1), 5.0);
    }

    #[test]
    fn test_clamp_rating_half_stars() {
        assert_eq!(clamp_rating_value(3.2, 5, 2), 3.0);
        assert_eq!(clamp_rating_value(3.4, 5, 2), 3.5);
        assert_eq!(clamp_rating_value(3.8, 5, 2), 4.0);
    }

    #[test]
    fn test_rating_star_appearance_states() {
        assert_eq!(
            rating_star_appearance(3.0, 2.0, 2, "g1").0,
            "sd-rating__item--full"
        );
        assert_eq!(
            rating_star_appearance(2.5, 3.0, 2, "g1").0,
            "sd-rating__item--half"
        );
        assert_eq!(
            rating_star_appearance(2.0, 3.0, 2, "g1").0,
            "sd-rating__item--empty"
        );
    }

    #[test]
    fn test_custom_icon_layer_maps_fill_states() {
        // Regression for issue #93: the custom-icon branch previously ignored
        // fill state entirely and always rendered a plain icon.
        assert_eq!(
            custom_icon_layer("sd-rating__item--full"),
            CustomIconLayer::Full
        );
        assert_eq!(
            custom_icon_layer("sd-rating__item--half"),
            CustomIconLayer::Half,
            "half state needs base + clipped filled overlay"
        );
        assert_eq!(
            custom_icon_layer("sd-rating__item--empty"),
            CustomIconLayer::Empty
        );
    }
}
