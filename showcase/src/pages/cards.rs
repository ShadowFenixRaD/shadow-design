use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::banner::FeatureBanner;
use crate::components::demo::VariantGrid;
use crate::components::props_table::PropRow;
use crate::components::showcase_tabs::ShowcaseTabs;

const PROPS: &[PropRow] = &[
    PropRow {
        name: "id",
        r#type: "Option<String>",
        default: "None",
        description: "Unique HTML identifier for the container.",
    },
    PropRow {
        name: "title",
        r#type: "Option<String>",
        default: "None",
        description: "Primary header title (rendered as an h3).",
    },
    PropRow {
        name: "subtitle",
        r#type: "Option<String>",
        default: "None",
        description: "Secondary text beneath the title in dimmed gray.",
    },
    PropRow {
        name: "avatar",
        r#type: "Option<Element>",
        default: "None",
        description: "Slot for an icon or Avatar component on the left side of the header.",
    },
    PropRow {
        name: "variant",
        r#type: "CardVariant",
        default: "CardVariant::Default",
        description: "Visual variant (Default, Elevated, Interactive, Metric).",
    },
    PropRow {
        name: "shadow",
        r#type: "CardShadow",
        default: "CardShadow::Md",
        description: "Elevation level and optical shadow depth (None, Sm, Md, Lg, Xl).",
    },
    PropRow {
        name: "hover_glow",
        r#type: "bool",
        default: "false",
        description: "Micro-glow coordinated with the active theme color on hover.",
    },
    PropRow {
        name: "glow",
        r#type: "Option<bool>",
        default: "None",
        description: "Explicit control of the card's optical glow.",
    },
    PropRow {
        name: "onclick / on_click",
        r#type: "Option<EventHandler<MouseEvent>>",
        default: "None",
        description:
            "Click callback for CardVariant::Interactive with role='button' and keyboard support.",
    },
    PropRow {
        name: "href",
        r#type: "Option<String>",
        default: "None",
        description:
            "Destination URL for CardVariant::Interactive via an accessible stretched link.",
    },
    PropRow {
        name: "progress",
        r#type: "Option<f32>",
        default: "None",
        description: "Percentage progress (0.0 .. 100.0) with integrated ProgressBar.",
    },
    PropRow {
        name: "buttons",
        r#type: "Option<Element>",
        default: "None",
        description: "Bottom slot for quick actions and buttons.",
    },
    PropRow {
        name: "image",
        r#type: "Option<String>",
        default: "None",
        description: "Full-width bottom image with object-fit cover and corner clipping.",
    },
    PropRow {
        name: "image_height",
        r#type: "Option<String>",
        default: "None",
        description: "Optional custom height for the bottom image (e.g. '160px').",
    },
    PropRow {
        name: "footer",
        r#type: "Option<Element>",
        default: "None",
        description: "Slot for the footer section with dedicated background and divider.",
    },
    PropRow {
        name: "overflow_hidden",
        r#type: "bool",
        default: "false",
        description: "Forces overflow: hidden to clip media without occluding dropdown menus.",
    },
    PropRow {
        name: "class",
        r#type: "String",
        default: "\"\"",
        description: "Additional CSS classes applied to the container.",
    },
];

fn option_pills<T: Copy + PartialEq + std::fmt::Debug + 'static>(
    label: &'static str,
    options: &'static [T],
    mut signal: Signal<T>,
) -> Element {
    rsx! {
        div {
            span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "{label}" }
            div { class: "flex flex-wrap gap-1.5",
                for opt in options.iter().copied() {
                    button {
                        key: "{opt:?}",
                        r#type: "button",
                        class: if signal() == opt {
                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer shadow-sm"
                        } else {
                            "px-2.5 py-1 rounded bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors"
                        },
                        onclick: move |_| signal.set(opt),
                        "{opt:?}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn CardsPage() -> Element {
    let selected_variant = use_signal(|| CardVariant::Default);
    let selected_shadow = use_signal(|| CardShadow::Md);
    let with_avatar = use_signal(|| true);
    let with_title = use_signal(|| true);
    let with_subtitle = use_signal(|| true);
    let with_progress = use_signal(|| false);
    let with_buttons = use_signal(|| true);
    let with_image = use_signal(|| false);
    let enable_glow = use_signal(|| false);
    let with_max_height = use_signal(|| false);

    let max_h_class = if with_max_height() {
        "max-h-[420px]"
    } else {
        ""
    };

    let variants: &[CardVariant] = &[
        CardVariant::Default,
        CardVariant::Elevated,
        CardVariant::Interactive,
        CardVariant::Metric,
    ];
    let shadows: &[CardShadow] = &[
        CardShadow::None,
        CardShadow::Sm,
        CardShadow::Md,
        CardShadow::Lg,
        CardShadow::Xl,
    ];
    let section_toggles = [
        (with_avatar, "Avatar"),
        (with_title, "Title"),
        (with_subtitle, "Subtitle"),
        (with_progress, "Progress Bar"),
        (with_buttons, "Bottom Buttons"),
        (with_image, "Bottom Image"),
    ];
    let extra_toggles = [
        (enable_glow, "Enable Hover Micro-Glow"),
        (with_max_height, "Test Max Height (Image Crop)"),
    ];
    let example_cards = [
        (
            CardVariant::Metric,
            false,
            "Average Latency",
            "1.2 ms",
            IconKind::SignalHigh,
            "+14% performance",
            "text-emerald-400",
            "bg-emerald-500/10 border border-emerald-500/20 text-emerald-400",
            IconKind::Sparkles,
        ),
        (
            CardVariant::Interactive,
            true,
            "Total Requests",
            "4.8M",
            IconKind::Layers,
            "Hover for micro-glow",
            "sd-text-accent-bright",
            "bg-white/[0.06] border sd-border-accent sd-text-accent-bright",
            IconKind::Layers,
        ),
        (
            CardVariant::Elevated,
            false,
            "Reliability",
            "99.99%",
            IconKind::CheckCircle,
            "Surface Level 2",
            "text-zinc-400",
            "bg-zinc-800/60 border border-white/10 text-zinc-300",
            IconKind::CheckCircle,
        ),
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Card (Unified)" }
                Text { dimmed: true, size: TextSize::Sm, "Advanced modular surface: native support for avatar, centered or inline title, subtitle, progress bar, dedicated action buttons, and bottom cover image with edge clipping and max-height." }
            }

            FeatureBanner { feature_name: "card" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        div { class: "w-full flex justify-center",
                            Card {
                                class: "{max_h_class} w-full max-w-sm",
                                avatar: if with_avatar() {
                                    Some(rsx! {
                                        Avatar {
                                            name: Some("Shadow Core".to_string()),
                                            size: AvatarSize::Md,
                                            status: PresenceStatus::Online,
                                        }
                                    })
                                } else {
                                    None
                                },
                                title: if with_title() { Some("Cluster Mesh #07".to_string()) } else { None },
                                subtitle: if with_subtitle() { Some("Kyber-1024 Post-Quantum • 4 active nodes".to_string()) } else { None },
                                variant: selected_variant(),
                                shadow: selected_shadow(),
                                hover_glow: enable_glow(),
                                progress: if with_progress() { Some(68.0) } else { None },
                                buttons: if with_buttons() {
                                    Some(rsx! {
                                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Primary, "Sync" }
                                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, "Inspect" }
                                    })
                                } else {
                                    None
                                },
                                image: if with_image() {
                                    Some("https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?auto=format&fit=crop&w=600&q=80".to_string())
                                } else {
                                    None
                                },
                                div { class: "space-y-2",
                                    p { class: "text-xs text-zinc-300", "Card informative content with high-contrast typography and calibrated optical borders." }
                                    Badge { content: "Zero-Knowledge Validated".to_string(), variant: BadgeVariant::Success, dot: true }
                                }
                            }
                        }

                        div { class: "space-y-4 text-xs font-mono",
                            {option_pills("Card Variant:", variants, selected_variant)}
                            {option_pills("Shadow Level:", shadows, selected_shadow)}

                            div { class: "pt-2 border-t border-white/[0.06] space-y-2.5",
                                span { class: "text-zinc-400 block uppercase tracking-wider text-[10px]", "Active Sections:" }
                                div { class: "grid grid-cols-2 gap-2 text-zinc-300",
                                    for (checked, label) in section_toggles {
                                        Checkbox {
                                            key: "{label}",
                                            checked: checked,
                                            label: Some(label.to_string()),
                                            size: CheckboxSize::Sm,
                                        }
                                    }
                                }
                            }

                            div { class: "pt-2 border-t border-white/[0.06] space-y-2",
                                for (checked, label) in extra_toggles {
                                    Checkbox {
                                        key: "{label}",
                                        checked: checked,
                                        label: Some(label.to_string()),
                                        size: CheckboxSize::Sm,
                                    }
                                }
                            }
                        }
                    }
                },
                snippet: "cards_1.rs",
                props: PROPS,
            }

            VariantGrid { class: "grid grid-cols-1 md:grid-cols-3 gap-5",
                for (variant, glow, title, value, sub_icon, sub_text, sub_cls, badge_cls, badge_icon) in example_cards {
                    Card {
                        key: "{title}",
                        variant: variant,
                        hover_glow: glow,
                        onclick: if glow { Some(EventHandler::new(|_| {})) } else { None },
                        div { class: "flex items-start justify-between gap-3",
                            div { class: "space-y-1.5",
                                span { class: "text-[11px] font-mono uppercase tracking-wider text-zinc-400 block", "{title}" }
                                div { class: "text-2xl font-extrabold text-white tracking-tight", "{value}" }
                                span { class: "text-[11px] {sub_cls} font-mono flex items-center gap-1",
                                    Icon { kind: sub_icon, size: 12 }
                                    "{sub_text}"
                                }
                            }
                            span { class: "p-2.5 rounded-xl {badge_cls} flex items-center justify-center shrink-0",
                                Icon { kind: badge_icon, size: 18 }
                            }
                        }
                    }
                }
            }
        }
    }
}
