use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn ColorPickerPage() -> Element {
    let picker_color = use_signal(|| "#a855f7".to_string());
    let alpha_color = use_signal(|| "rgba(168, 85, 247, 0.85)".to_string());
    let input_color = use_signal(|| "#06b6d4".to_string());
    let brand_color = use_signal(|| "#10b981".to_string());

    // Playground state
    let play_color = use_signal(|| "#a855f7".to_string());
    let mut play_format = use_signal(|| ColorFormat::Hex);
    let play_alpha = use_signal(|| true);
    let play_disabled = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "value",
            r#type: "Option<Signal<String>>",
            default: "None",
            description: "Optional reactive signal governing and reflecting the color string value (uncontrolled if omitted)",
        },
        PropRow {
            name: "format",
            r#type: "ColorFormat",
            default: "ColorFormat::Hex",
            description: "Color serialization and display format: Hex, Rgb, or Hsl",
        },
        PropRow {
            name: "with_alpha",
            r#type: "bool",
            default: "false",
            description: "Enables the transparency channel (alpha slider and rgba/hsla formats)",
        },
        PropRow {
            name: "swatches",
            r#type: "Vec<String>",
            default: "default_color_swatches()",
            description: "List of quick-pick color swatches displayed beneath the picker",
        },
        PropRow {
            name: "size",
            r#type: "ControlSize",
            default: "ControlSize::Md",
            description: "Size scale of the picker (Sm, Md, Lg)",
        },
        PropRow {
            name: "disabled",
            r#type: "bool",
            default: "false",
            description: "Disables all slider controls and the selection palette",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<String>>",
            default: "None",
            description: "Callback invoked whenever the selected color changes",
        },
    ];

    let code_snippet = r##"let mut primary_color = use_signal(|| "#a855f7".to_string());

// Standalone ColorPicker
ColorPicker {
    value: primary_color,
    format: ColorFormat::Hex,
    with_alpha: true,
}

// ColorInput Form Control with Popover
ColorInput {
    value: primary_color,
    label: "Brand Accent Color".to_string(),
    description: "Defines the UI glow and specular highlights".to_string(),
    with_alpha: true,
    clearable: true,
}"##
    .to_string();

    let cur_play_str = play_color.read().clone();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "ColorPicker & ColorInput" }
                Text { dimmed: true, size: TextSize::Sm,
                    "Advanced tools for color selection and adjustment. Includes a 360° rainbow hue slider, "
                    "HSL saturation and brightness sliders, alpha channel for transparency, theme swatch palette, and "
                    "ColorInput form control with an anchored popover."
                }
            }

            FeatureBanner { feature_name: "color_picker" }

            ShowcaseTabs {
                props: props,
                code: code_snippet,
                preview: rsx! {
                    div { class: "space-y-8",
                        // Live Playground
                        Card {
                            div { class: "p-6 space-y-6",
                                Heading { order: HeadingOrder::H3, "Live Playground" }

                                div { class: "flex flex-wrap gap-4 items-center p-4 bg-zinc-950/60 rounded-lg border border-white/5",
                                    div { class: "flex items-center gap-1.5",
                                        span { class: "text-xs text-zinc-400 mr-2", "Format:" }
                                        for (fmt, name) in [
                                            (ColorFormat::Hex, "HEX"),
                                            (ColorFormat::Rgb, "RGB"),
                                            (ColorFormat::Hsl, "HSL"),
                                        ] {
                                            button {
                                                r#type: "button",
                                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}",
                                                    if *play_format.read() == fmt { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                                onclick: move |_| play_format.set(fmt),
                                                "{name}"
                                            }
                                        }
                                    }

                                    Checkbox {
                                        checked: play_alpha,
                                        label: "Alpha Channel (Transparency)".to_string(),
                                        size: CheckboxSize::Sm,
                                    }

                                    Checkbox {
                                        checked: play_disabled,
                                        label: "Disabled".to_string(),
                                        size: CheckboxSize::Sm,
                                    }
                                }

                                div { class: "grid grid-cols-1 md:grid-cols-2 gap-8 items-center justify-items-center p-6 bg-black/40 rounded-xl border border-white/10",
                                    ColorPicker {
                                        value: play_color,
                                        format: *play_format.read(),
                                        with_alpha: *play_alpha.read(),
                                        disabled: *play_disabled.read(),
                                    }

                                    div { class: "flex flex-col items-center gap-4 w-full max-w-xs",
                                        div {
                                            class: "w-full h-32 rounded-xl border border-white/15 shadow-2xl flex items-center justify-center transition-all",
                                            style: "background-color: {cur_play_str}; box-shadow: 0 0 30px {cur_play_str};",
                                            span { class: "px-3 py-1.5 rounded bg-black/70 backdrop-blur text-white font-mono text-sm font-bold border border-white/20",
                                                "{cur_play_str}"
                                            }
                                        }
                                        div { class: "text-xs text-zinc-400 font-mono text-center",
                                            "Real-time live update"
                                        }
                                    }
                                }
                            }
                        }

                        // ColorInput Showcase
                        div { class: "grid grid-cols-1 md:grid-cols-2 gap-6",
                            Card {
                                div { class: "p-6 space-y-4",
                                    Heading { order: HeadingOrder::H4, "ColorInput Form Control" }
                                    Text { dimmed: true, size: TextSize::Sm,
                                        "Text field synchronized with a swatch button that opens the color picker in an overlay."
                                    }
                                    div { class: "py-2",
                                        ColorInput {
                                            value: input_color,
                                            label: "Primary Color".to_string(),
                                            description: "Click the color swatch to change the value".to_string(),
                                            clearable: true,
                                        }
                                    }
                                }
                            }

                            Card {
                                div { class: "p-6 space-y-4",
                                    Heading { order: HeadingOrder::H4, "ColorInput with Alpha Transparency" }
                                    Text { dimmed: true, size: TextSize::Sm,
                                        "Supports RGBA values with opacity slider and checkerboard rendering."
                                    }
                                    div { class: "py-2",
                                        ColorInput {
                                            value: alpha_color,
                                            label: "Overlay Background".to_string(),
                                            with_alpha: true,
                                            format: ColorFormat::Rgb,
                                        }
                                    }
                                }
                            }

                            Card {
                                div { class: "p-6 space-y-4",
                                    Heading { order: HeadingOrder::H4, "Error State" }
                                    Text { dimmed: true, size: TextSize::Sm,
                                        "Validation border highlight for non-compliant palettes and contrast ratios."
                                    }
                                    div { class: "py-2",
                                        ColorInput {
                                            value: brand_color,
                                            label: "Non-Compliant Color".to_string(),
                                            error: Some("Contrast with background is below 4.5:1 (WCAG AA)".to_string()),
                                        }
                                    }
                                }
                            }

                            Card {
                                div { class: "p-6 space-y-4",
                                    Heading { order: HeadingOrder::H4, "Standalone Hex ColorPicker" }
                                    Text { dimmed: true, size: TextSize::Sm,
                                        "Usable inline inside toolbars, graphic editors, and dashboards."
                                    }
                                    div { class: "flex justify-center py-2",
                                        ColorPicker {
                                            value: picker_color,
                                            size: ControlSize::Sm,
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}