use dioxus::prelude::*;

use crate::a11y::ControlSize;

use super::color_math::{
    format_color, hsl_to_rgba, hsv_to_rgb, parse_color, parse_hex, parse_rgb, rgba_to_hsl,
    rgba_to_hsv,
};
use super::logic::{
    commit_color_change, picker_container_class, preview_css_color, saturation_from_coords,
    saturation_step_from_key, swatch_button_class,
};
use super::types::{default_color_swatches, ColorFormat};

/// Properties for configuring the [`ColorPicker`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ColorPickerProps {
    /// Reactive string signal holding the current color value.
    #[props(optional)]
    pub value: Option<Signal<String>>,
    /// Format used to write and parse the color value (Hex, Rgb, Hsl).
    #[props(default = ColorFormat::Hex)]
    pub format: ColorFormat,
    /// Whether to show the alpha transparency slider and encode alpha channel.
    #[props(default = false)]
    pub with_alpha: bool,
    /// List of quick color palette swatch hex values displayed below the picker.
    #[props(default = default_color_swatches())]
    pub swatches: Vec<String>,
    /// Size scaling of the picker controls.
    #[props(default = ControlSize::Md)]
    pub size: ControlSize,
    /// Whether the color picker is disabled and non-interactive.
    #[props(default = false)]
    pub disabled: bool,
    /// Optional additional CSS class names for the container.
    #[props(default)]
    pub class: Option<String>,
    /// Callback triggered whenever the color value changes.
    #[props(default)]
    pub on_change: Option<EventHandler<String>>,
}

#[component]
fn ColorSliderRow(
    label: &'static str,
    range_modifier: &'static str,
    min: &'static str,
    max: &'static str,
    step: &'static str,
    value_attr: String,
    display_value: String,
    aria_label: &'static str,
    disabled: bool,
    oninput: EventHandler<FormEvent>,
) -> Element {
    rsx! {
        div { class: "sd-color-picker__slider-row",
            span { class: "sd-color-picker__slider-label", "{label}" }
            input {
                r#type: "range",
                class: "sd-color-picker__range {range_modifier}",
                min: min,
                max: max,
                step: step,
                value: "{value_attr}",
                disabled: disabled,
                aria_label: aria_label,
                oninput: move |evt| oninput.call(evt),
            }
            span { class: "sd-color-picker__slider-value", "{display_value}" }
        }
    }
}

#[component]
fn RgbChannelInput(
    label: &'static str,
    aria_label: &'static str,
    channel_val: u8,
    disabled: bool,
    oninput: EventHandler<FormEvent>,
) -> Element {
    rsx! {
        div { class: "sd-color-picker__channel",
            input {
                r#type: "number",
                class: "sd-color-picker__channel-input",
                min: "0",
                max: "255",
                value: "{channel_val}",
                disabled: disabled,
                aria_label: aria_label,
                oninput: move |evt| oninput.call(evt),
            }
            span { class: "sd-color-picker__channel-label", "{label}" }
        }
    }
}

/// Tactile ColorPicker component with 2D saturation/brightness gradient picker,
/// format switcher (HEX, RGB, HSL), direct RGB channel controls, rainbow hue slider,
/// alpha slider, and quick theme palette swatches.
#[component]
pub fn ColorPicker(props: ColorPickerProps) -> Element {
    let mut value = crate::util::use_controllable_signal(props.value, || "#a855f7".to_string());
    let current_str = value.read().clone();
    let rgba = parse_color(&current_str);
    let hsla = rgba_to_hsl(&rgba);
    let (hsv_h, hsv_s, hsv_v) = rgba_to_hsv(&rgba);

    let mut active_format = use_signal(|| props.format);
    let mut mounted_area = use_signal(|| None::<MountedEvent>);
    let mut current_hue = use_signal(|| hsla.h);

    use_effect(use_reactive((&hsv_h, &hsv_s, &hsv_v), move |(h, s, v)| {
        if s > 1.0 && v > 1.0 && (*current_hue.read() - h).abs() > 0.5 {
            current_hue.set(h);
        }
    }));
    let hue_val = if hsv_s > 1.0 && hsv_v > 1.0 {
        hsv_h
    } else {
        *current_hue.read()
    };

    let extra_class = props.class.as_deref().unwrap_or("");
    let resolved = crate::util::resolve_component_theme(
        "color_picker",
        props.size,
        None,
        extra_class,
        "",
    );
    let container_class = picker_container_class(
        props.size,
        props.disabled,
        &resolved.base_override,
        &resolved.class_modifiers,
        extra_class,
    );

    let current_css_color = preview_css_color(&rgba, props.with_alpha);
    let cur_alpha = rgba.a;
    let with_alpha = props.with_alpha;
    let on_change = props.on_change;
    let fmt_now = *active_format.read();

    rsx! {
        div { class: "{container_class}",
            div {
                class: "sd-color-picker__saturation",
                style: "background-color: hsl({hue_val:.0}, 100%, 50%);",
                tabindex: "0",
                role: "slider",
                aria_label: "Color saturation and brightness gradient picker",
                "aria-valuenow": "{hsv_s:.0}",
                "aria-valuetext": "Saturation {hsv_s:.0}%, Brightness {hsv_v:.0}%",
                onmounted: move |m| mounted_area.set(Some(m)),
                onkeydown: move |evt: KeyboardEvent| {
                    if props.disabled {
                        return;
                    }
                    let Some((ds, dv)) = saturation_step_from_key(&evt.key()) else {
                        return;
                    };
                    let new_s = (hsv_s + ds).clamp(0.0, 100.0);
                    let new_v = (hsv_v + dv).clamp(0.0, 100.0);
                    let formatted = format_color(&hsv_to_rgb(hue_val, new_s, new_v, cur_alpha), *active_format.read(), with_alpha);
                    commit_color_change(&mut value, on_change, formatted);
                },
                onclick: move |evt: MouseEvent| {
                    if props.disabled {
                        return;
                    }
                    let coords = evt.element_coordinates();
                    let fmt = *active_format.read();
                    if let Some(m) = mounted_area() {
                        spawn(async move {
                            let (w, h) = match m.get_client_rect().await {
                                Ok(rect) => (rect.width(), rect.height()),
                                Err(_) => (242.0, 130.0),
                            };
                            let (s_pct, v_pct) = saturation_from_coords(coords.x, coords.y, w, h);
                            let formatted = format_color(&hsv_to_rgb(hue_val, s_pct, v_pct, cur_alpha), fmt, with_alpha);
                            commit_color_change(&mut value, on_change, formatted);
                        });
                    }
                },
                div { class: "sd-color-picker__saturation-white" },
                div { class: "sd-color-picker__saturation-black" },
                div {
                    class: "sd-color-picker__saturation-thumb",
                    style: "left: {hsv_s:.1}%; top: {100.0 - hsv_v:.1}%; background-color: {current_css_color};",
                }
            }

            div { class: "sd-color-picker__header",
                div {
                    class: "sd-color-picker__preview",
                    style: "background-color: {current_css_color};",
                    title: "Selected color preview",
                    role: "img",
                    aria_label: "Selected color preview",
                }
                div { class: "sd-color-picker__code",
                    input {
                        r#type: "text",
                        class: "sd-color-picker__hex-input",
                        value: "{current_str}",
                        disabled: props.disabled,
                        placeholder: fmt_now.placeholder(),
                        aria_label: "Color code",
                        oninput: move |evt: FormEvent| {
                            let text = evt.value();
                            if let Some(parsed) = parse_hex(&text).or_else(|| parse_rgb(&text)) {
                                let formatted = format_color(&parsed, *active_format.read(), with_alpha);
                                commit_color_change(&mut value, on_change, formatted);
                            }
                        },
                    }
                }
                button {
                    r#type: "button",
                    class: "sd-color-picker__format-btn",
                    disabled: props.disabled,
                    title: "Switch color format (HEX, RGB, HSL)",
                    aria_label: "Format selector",
                    onclick: move |_| {
                        let next = active_format.read().next();
                        active_format.set(next);
                        let formatted = format_color(&rgba, next, with_alpha);
                        commit_color_change(&mut value, on_change, formatted);
                    },
                    "{fmt_now.label()}"
                }
            }

            div { class: "sd-color-picker__sliders",
                ColorSliderRow {
                    label: "H",
                    range_modifier: "sd-color-picker__range--hue",
                    min: "0",
                    max: "360",
                    step: "1",
                    value_attr: format!("{hue_val}"),
                    display_value: format!("{}°", hue_val as u32),
                    aria_label: "Hue slider in degrees",
                    disabled: props.disabled,
                    oninput: move |evt: FormEvent| {
                        if let Ok(h) = evt.value().parse::<f32>() {
                            current_hue.set(h);
                            let new_rgba = hsv_to_rgb(h, hsv_s, hsv_v, rgba.a);
                            let formatted = format_color(&new_rgba, *active_format.read(), with_alpha);
                            commit_color_change(&mut value, on_change, formatted);
                        }
                    },
                }

                if fmt_now == ColorFormat::Rgb {
                    ColorSliderRow {
                        label: "R",
                        range_modifier: "sd-color-picker__range--red",
                        min: "0",
                        max: "255",
                        step: "1",
                        value_attr: rgba.r.to_string(),
                        display_value: rgba.r.to_string(),
                        aria_label: "Red slider (0-255)",
                        disabled: props.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(r) = evt.value().parse::<u8>() {
                                let mut updated = rgba;
                                updated.r = r;
                                let formatted = format_color(&updated, ColorFormat::Rgb, with_alpha);
                                commit_color_change(&mut value, on_change, formatted);
                            }
                        },
                    }
                    ColorSliderRow {
                        label: "G",
                        range_modifier: "sd-color-picker__range--green",
                        min: "0",
                        max: "255",
                        step: "1",
                        value_attr: rgba.g.to_string(),
                        display_value: rgba.g.to_string(),
                        aria_label: "Green slider (0-255)",
                        disabled: props.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(g) = evt.value().parse::<u8>() {
                                let mut updated = rgba;
                                updated.g = g;
                                let formatted = format_color(&updated, ColorFormat::Rgb, with_alpha);
                                commit_color_change(&mut value, on_change, formatted);
                            }
                        },
                    }
                    ColorSliderRow {
                        label: "B",
                        range_modifier: "sd-color-picker__range--blue",
                        min: "0",
                        max: "255",
                        step: "1",
                        value_attr: rgba.b.to_string(),
                        display_value: rgba.b.to_string(),
                        aria_label: "Blue slider (0-255)",
                        disabled: props.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(b) = evt.value().parse::<u8>() {
                                let mut updated = rgba;
                                updated.b = b;
                                let formatted = format_color(&updated, ColorFormat::Rgb, with_alpha);
                                commit_color_change(&mut value, on_change, formatted);
                            }
                        },
                    }

                    div { class: "sd-color-picker__channels",
                        RgbChannelInput {
                            label: "R",
                            aria_label: "Red value",
                            channel_val: rgba.r,
                            disabled: props.disabled,
                            oninput: move |evt: FormEvent| {
                                if let Ok(r) = evt.value().parse::<u8>() {
                                    let mut updated = rgba;
                                    updated.r = r;
                                    let formatted = format_color(&updated, ColorFormat::Rgb, with_alpha);
                                    commit_color_change(&mut value, on_change, formatted);
                                }
                            },
                        }
                        RgbChannelInput {
                            label: "G",
                            aria_label: "Green value",
                            channel_val: rgba.g,
                            disabled: props.disabled,
                            oninput: move |evt: FormEvent| {
                                if let Ok(g) = evt.value().parse::<u8>() {
                                    let mut updated = rgba;
                                    updated.g = g;
                                    let formatted = format_color(&updated, ColorFormat::Rgb, with_alpha);
                                    commit_color_change(&mut value, on_change, formatted);
                                }
                            },
                        }
                        RgbChannelInput {
                            label: "B",
                            aria_label: "Blue value",
                            channel_val: rgba.b,
                            disabled: props.disabled,
                            oninput: move |evt: FormEvent| {
                                if let Ok(b) = evt.value().parse::<u8>() {
                                    let mut updated = rgba;
                                    updated.b = b;
                                    let formatted = format_color(&updated, ColorFormat::Rgb, with_alpha);
                                    commit_color_change(&mut value, on_change, formatted);
                                }
                            },
                        }
                    }
                } else {
                    ColorSliderRow {
                        label: "S",
                        range_modifier: "sd-color-picker__range--sat",
                        min: "0",
                        max: "100",
                        step: "1",
                        value_attr: format!("{0}", hsla.s),
                        display_value: format!("{}%", hsla.s as u32),
                        aria_label: "Saturation slider in percent",
                        disabled: props.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(s) = evt.value().parse::<f32>() {
                                let mut updated = hsla;
                                updated.s = s;
                                let formatted = format_color(&hsl_to_rgba(&updated), *active_format.read(), with_alpha);
                                commit_color_change(&mut value, on_change, formatted);
                            }
                        },
                    }
                    ColorSliderRow {
                        label: "L",
                        range_modifier: "sd-color-picker__range--light",
                        min: "0",
                        max: "100",
                        step: "1",
                        value_attr: format!("{0}", hsla.l),
                        display_value: format!("{}%", hsla.l as u32),
                        aria_label: "Lightness slider in percent",
                        disabled: props.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(l) = evt.value().parse::<f32>() {
                                let mut updated = hsla;
                                updated.l = l;
                                let formatted = format_color(&hsl_to_rgba(&updated), *active_format.read(), with_alpha);
                                commit_color_change(&mut value, on_change, formatted);
                            }
                        },
                    }
                }

                if with_alpha {
                    ColorSliderRow {
                        label: "A",
                        range_modifier: "sd-color-picker__range--alpha",
                        min: "0",
                        max: "1",
                        step: "0.01",
                        value_attr: format!("{:.2}", rgba.a),
                        display_value: format!("{}%", (rgba.a * 100.0) as u32),
                        aria_label: "Alpha opacity slider in percent",
                        disabled: props.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(a) = evt.value().parse::<f32>() {
                                let mut updated = rgba;
                                updated.a = a.clamp(0.0, 1.0);
                                let formatted = format_color(&updated, *active_format.read(), with_alpha);
                                commit_color_change(&mut value, on_change, formatted);
                            }
                        },
                    }
                }
            }

            if !props.swatches.is_empty() {
                div { class: "sd-color-picker__swatches",
                    for swatch in &props.swatches {
                        {
                            let sw = swatch.clone();
                            let sw_cls = swatch_button_class(current_str.eq_ignore_ascii_case(&sw));
                            let sw_click = sw.clone();

                            rsx! {
                                button {
                                    key: "{sw}",
                                    r#type: "button",
                                    class: "{sw_cls}",
                                    style: "background-color: {sw};",
                                    title: "{sw}",
                                    aria_label: format!("Preset color {}", sw),
                                    disabled: props.disabled,
                                    onclick: move |_| {
                                        let mut parsed = parse_color(&sw_click);
                                        if !with_alpha {
                                            parsed.a = 1.0;
                                        }
                                        let formatted = format_color(&parsed, fmt_now, with_alpha);
                                        commit_color_change(&mut value, on_change, formatted);
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
