use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn PinInputPage() -> Element {
    let pin_4 = use_signal(|| "12".to_string());
    let otp_6 = use_signal(String::new);
    let masked_pin = use_signal(|| "4096".to_string());
    let alpha_code = use_signal(|| "A7".to_string());
    let mut complete_msg = use_signal(String::new);

    let playground_val = use_signal(|| "13".to_string());
    let mut play_len = use_signal(|| 4usize);
    let play_mask = use_signal(|| false);
    let play_numeric = use_signal(|| true);
    let play_disabled = use_signal(|| false);
    let play_error = use_signal(|| false);
    let mut play_size = use_signal(|| ControlSize::Md);

    let props = vec![
        PropRow {
            name: "value",
            r#type: "Signal<String>",
            default: "-",
            description: "Reactive string signal bound to the overall PIN/OTP code value",
        },
        PropRow {
            name: "length",
            r#type: "usize",
            default: "4",
            description: "Number of individual numeric/alphanumeric cells to render (e.g. 4 or 6)",
        },
        PropRow {
            name: "mask",
            r#type: "bool",
            default: "false",
            description: "If true, masks typed characters like password input for privacy",
        },
        PropRow {
            name: "numeric_only",
            r#type: "bool",
            default: "false",
            description: "Strictly filters input accepting only numeric digits (0-9)",
        },
        PropRow {
            name: "size",
            r#type: "ControlSize",
            default: "ControlSize::Md",
            description: "Geometric size of individual cells: Sm (36px), Md (44px), Lg (54px)",
        },
        PropRow {
            name: "disabled",
            r#type: "bool",
            default: "false",
            description: "Disables interaction and editing of cells",
        },
        PropRow {
            name: "error",
            r#type: "bool",
            default: "false",
            description: "Highlights error state with crimson perimeter border and alert glow",
        },
        PropRow {
            name: "placeholder",
            r#type: "Option<String>",
            default: "Some(\"○\")",
            description: "Placeholder character displayed in empty cells",
        },
        PropRow {
            name: "gap",
            r#type: "Option<String>",
            default: "None",
            description: "Custom horizontal CSS spacing between individual cells",
        },
        PropRow {
            name: "auto_focus",
            r#type: "bool",
            default: "false",
            description: "Automatically focuses the first cell on component mount",
        },
        PropRow {
            name: "on_complete",
            r#type: "Option<EventHandler<String>>",
            default: "None",
            description: "Callback invoked as soon as all cells have been completed",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<String>>",
            default: "None",
            description: "Callback invoked on every typing, deletion, or value change",
        },
    ];

    let code_snippet = r#"let mut otp_code = use_signal(String::new);

PinInput {
    value: otp_code,
    length: 6,
    numeric_only: true,
    mask: false,
    size: ControlSize::Md,
    auto_focus: true,
    on_complete: move |code: String| {
        println!("OTP code completed: {}", code);
    },
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "PinInput / InputOTP" }
                Text { dimmed: true, size: TextSize::Sm,
                    "Tactile component for entering PIN codes, 2FA tokens, and multi-cell OTPs. "
                    "Supports automatic focus advancement on typing, backspace deletion, "
                    "rapid paste/autofill distribution across multiple cells, password masking, and numeric filtering."
                }
            }

            FeatureBanner { feature_name: "pin_input" }

            ShowcaseTabs {
                props: props,
                code: code_snippet,
                preview: rsx! {
                    div { class: "space-y-8",
                        Card {
                            div { class: "p-6 space-y-6",
                                Heading { order: HeadingOrder::H3, "Live Playground" }

                                div { class: "flex flex-wrap gap-4 items-center p-4 bg-zinc-950/60 rounded-lg border border-white/5",
                                    div { class: "flex items-center gap-1.5",
                                        span { class: "text-xs text-zinc-400 mr-2", "Length:" }
                                        for len in [4, 6, 8] {
                                            button {
                                                r#type: "button",
                                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}",
                                                    if *play_len.read() == len { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                                onclick: move |_| play_len.set(len),
                                                "{len} digits"
                                            }
                                        }
                                    }

                                    div { class: "flex items-center gap-1.5",
                                        span { class: "text-xs text-zinc-400 mr-2", "Size:" }
                                        for (s, name) in [
                                            (ControlSize::Sm, "Sm"),
                                            (ControlSize::Md, "Md"),
                                            (ControlSize::Lg, "Lg"),
                                        ] {
                                            button {
                                                r#type: "button",
                                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}",
                                                    if *play_size.read() == s { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                                onclick: move |_| play_size.set(s),
                                                "{name}"
                                            }
                                        }
                                    }

                                    Checkbox {
                                        checked: play_mask,
                                        label: "Mask (Password)".to_string(),
                                        size: CheckboxSize::Sm,
                                    }

                                    Checkbox {
                                        checked: play_numeric,
                                        label: "Numeric Only".to_string(),
                                        size: CheckboxSize::Sm,
                                    }

                                    Checkbox {
                                        checked: play_error,
                                        label: "Error".to_string(),
                                        size: CheckboxSize::Sm,
                                    }

                                    Checkbox {
                                        checked: play_disabled,
                                        label: "Disabled".to_string(),
                                        size: CheckboxSize::Sm,
                                    }
                                }

                                div { class: "flex flex-col items-center justify-center p-8 bg-black/40 rounded-xl border border-white/10 gap-4",
                                    PinInput {
                                        value: playground_val,
                                        length: *play_len.read(),
                                        mask: *play_mask.read(),
                                        numeric_only: *play_numeric.read(),
                                        disabled: *play_disabled.read(),
                                        error: *play_error.read(),
                                        size: *play_size.read(),
                                    }

                                    div { class: "text-xs text-zinc-400 font-mono mt-2",
                                        "Live value: "
                                        span { class: "sd-text-accent font-bold", "\"{playground_val}\"" }
                                    }
                                }
                            }
                        }

                        div { class: "grid grid-cols-1 md:grid-cols-2 gap-6",
                            Card {
                                div { class: "p-6 space-y-4",
                                    Heading { order: HeadingOrder::H4, "2FA Authentication (6 Digits)" }
                                    Text { dimmed: true, size: TextSize::Sm,
                                        "Enter the 6-digit security code received on your authenticator device."
                                    }
                                    div { class: "py-2",
                                        PinInput {
                                            value: otp_6,
                                            length: 6,
                                            numeric_only: true,
                                            on_complete: move |val: String| {
                                                complete_msg.set(format!("Code {} validated successfully!", val));
                                            },
                                        }
                                    }
                                    if !complete_msg.read().is_empty() {
                                        Alert {
                                            variant: AlertVariant::Success,
                                            title: "Verification Successful".to_string(),
                                            "{complete_msg}"
                                        }
                                    }
                                }
                            }

                            Card {
                                div { class: "p-6 space-y-4",
                                    Heading { order: HeadingOrder::H4, "Masked PIN (4 Digits)" }
                                    Text { dimmed: true, size: TextSize::Sm,
                                        "Ideal for ATM codes or unlock PINs with character masking."
                                    }
                                    div { class: "py-2",
                                        PinInput {
                                            value: masked_pin,
                                            length: 4,
                                            mask: true,
                                            numeric_only: true,
                                            size: ControlSize::Lg,
                                        }
                                    }
                                    div { class: "text-xs text-zinc-500 font-mono",
                                        "Stored value: {masked_pin}"
                                    }
                                }
                            }

                            Card {
                                div { class: "p-6 space-y-4",
                                    Heading { order: HeadingOrder::H4, "Alphanumeric Voucher Code" }
                                    Text { dimmed: true, size: TextSize::Sm,
                                        "Accepts both letters and numbers for coupons, activation codes, and tickets."
                                    }
                                    div { class: "py-2",
                                        PinInput {
                                            value: alpha_code,
                                            length: 5,
                                            numeric_only: false,
                                            placeholder: Some("•".to_string()),
                                        }
                                    }
                                    div { class: "text-xs text-zinc-500 font-mono",
                                        "Value: {alpha_code}"
                                    }
                                }
                            }

                            Card {
                                div { class: "p-6 space-y-4",
                                    Heading { order: HeadingOrder::H4, "Size Scale (Sm / Md / Lg)" }
                                    div { class: "space-y-4",
                                        div { class: "flex items-center gap-3",
                                            span { class: "w-8 text-xs text-zinc-400", "Sm" }
                                            PinInput {
                                                value: pin_4,
                                                length: 4,
                                                size: ControlSize::Sm,
                                            }
                                        }
                                        div { class: "flex items-center gap-3",
                                            span { class: "w-8 text-xs text-zinc-400", "Md" }
                                            PinInput {
                                                value: pin_4,
                                                length: 4,
                                                size: ControlSize::Md,
                                            }
                                        }
                                        div { class: "flex items-center gap-3",
                                            span { class: "w-8 text-xs text-zinc-400", "Lg" }
                                            PinInput {
                                                value: pin_4,
                                                length: 4,
                                                size: ControlSize::Lg,
                                            }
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
