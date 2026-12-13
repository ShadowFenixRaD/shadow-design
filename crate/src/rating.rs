use dioxus::prelude::*;

use shadow_icons::{Icon, IconKind};

/// Helper to compute the clamped and rounded value based on count and fractions.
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
        (
            "sd-rating__item--empty",
            "rgba(255, 255, 255, 0.04)".to_string(),
        )
    }
}

/// Star or vector-icon `Rating` component supporting half-ratings (0.5 fractions),
/// dynamic hover preview, and keyboard accessibility.
#[component]
pub fn Rating(
    #[props(optional)] value: Option<Signal<f64>>,
    #[props(default = 5)] count: usize,
    #[props(default = 1)] fractions: usize,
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
                                    Icon { kind: custom_ic, size }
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
}
