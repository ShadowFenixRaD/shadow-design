use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn CarouselPage() -> Element {
    let active_slide = use_signal(|| 0usize);

    let props = vec![
        PropRow {
            name: "slide_count",
            r#type: "usize",
            default: "0",
            description: "Total number of slides in the carousel",
        },
        PropRow {
            name: "loop",
            r#type: "bool",
            default: "true",
            description: "Automatic infinite loop between the last and first slide",
        },
        PropRow {
            name: "with_controls",
            r#type: "bool",
            default: "true",
            description: "Displays floating previous/next arrow buttons",
        },
        PropRow {
            name: "with_indicators",
            r#type: "bool",
            default: "true",
            description: "Displays bottom dot position indicators",
        },
        PropRow {
            name: "padded",
            r#type: "bool",
            default: "false",
            description: "Applies protected inner spacing between slide content and carousel edges/controls",
        },
        PropRow {
            name: "CarouselSlide",
            r#type: "Component",
            default: "-",
            description: "Container for an individual slide",
        },
    ];

    let code_snippet = r#"// 1. Carousel with protected spacing for cards and text
Carousel {
    slide_count: 3,
    padded: true,
    with_controls: true,
    with_indicators: true,

    CarouselSlide {
        div { class: "p-8 rounded-xl bg-zinc-950 border border-purple-500/20 text-center",
            "Card with edge padding"
        }
    }
}

// 2. Full-Bleed Image Carousel (borderless)
Carousel {
    slide_count: 3,
    padded: false,
    with_controls: true,
    with_indicators: true,

    CarouselSlide {
        img { src: "/assets/banner.jpg", class: "w-full h-64 object-cover" }
    }
}"#
    .to_string();

    let image_slide = use_signal(|| 0usize);

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Carousel" }
                Text { dimmed: true, size: TextSize::Sm, "Interactive carousel slider for info cards with protected padding or edge-to-edge full-bleed image galleries." }
            }

            FeatureBanner { feature_name: "carousel" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-10 shadow-inner",
                        // 1. Content & Card Carousel with Protected Padding
                        div { class: "space-y-3",
                            div { class: "flex items-center justify-between",
                                span { class: "text-xs font-mono text-zinc-300 font-semibold uppercase tracking-wider", "1. Card Carousel with Protected Padding (padded = true)" }
                                span { class: "text-[11px] font-mono text-purple-400", "Protected space for controls and indicators" }
                            }
                            Carousel {
                                slide_count: 3,
                                active_index: Some(active_slide),
                                padded: true,
                                r#loop: true,
                                with_controls: true,
                                with_indicators: true,
                                class: "border border-white/[0.06] bg-zinc-950/40",

                                CarouselSlide {
                                    div { class: "p-8 rounded-xl bg-gradient-to-br from-purple-950/50 via-zinc-950 to-black border border-purple-500/20 flex flex-col items-center justify-center text-center space-y-3",
                                        span { class: "px-2.5 py-1 rounded-full bg-purple-500/10 border border-purple-500/30 text-[10px] font-mono text-purple-300 font-bold", "Preset 1 / 3" }
                                        h3 { class: "text-base font-bold text-white", "Pure SCSS Ultraviolet Aesthetic" }
                                        p { class: "text-xs text-zinc-400 max-w-md", "Pure black void with ultraviolet accents, specular highlights, and glow for a sharp visual impact." }
                                    }
                                }
                                CarouselSlide {
                                    div { class: "p-8 rounded-xl bg-gradient-to-br from-cyan-950/50 via-zinc-950 to-black border border-cyan-500/20 flex flex-col items-center justify-center text-center space-y-3",
                                        span { class: "px-2.5 py-1 rounded-full bg-cyan-500/10 border border-cyan-500/30 text-[10px] font-mono text-cyan-300 font-bold", "Preset 2 / 3" }
                                        h3 { class: "text-base font-bold text-white", "Zero-Bloat Cargo Modularity" }
                                        p { class: "text-xs text-zinc-400 max-w-md", "Every component is enclosed in an independent feature flag without superfluous code." }
                                    }
                                }
                                CarouselSlide {
                                    div { class: "p-8 rounded-xl bg-gradient-to-br from-emerald-950/50 via-zinc-950 to-black border border-emerald-500/20 flex flex-col items-center justify-center text-center space-y-3",
                                        span { class: "px-2.5 py-1 rounded-full bg-emerald-500/10 border border-emerald-500/30 text-[10px] font-mono text-emerald-300 font-bold", "Preset 3 / 3" }
                                        h3 { class: "text-base font-bold text-white", "Dioxus 0.7 Signal Architecture" }
                                        p { class: "text-xs text-zinc-400 max-w-md", "Instant 60 FPS reactivity with cubic-bezier transitions and zero overhead." }
                                    }
                                }
                            }
                        }

                        // 2. Full-Bleed Image Carousel (Edge-to-Edge)
                        div { class: "space-y-3",
                            div { class: "flex items-center justify-between",
                                span { class: "text-xs font-mono text-zinc-300 font-semibold uppercase tracking-wider", "2. Full-Bleed Image Carousel (padded = false, flush)" }
                                span { class: "text-[11px] font-mono text-cyan-400", "Full-width / Edge-to-Edge" }
                            }
                            Carousel {
                                slide_count: 3,
                                active_index: Some(image_slide),
                                padded: false,
                                r#loop: true,
                                with_controls: true,
                                with_indicators: true,
                                class: "border border-white/[0.1] rounded-xl overflow-hidden shadow-2xl",

                                CarouselSlide {
                                    div { class: "relative h-64 w-full bg-gradient-to-r from-purple-900 via-indigo-950 to-black flex items-end p-6",
                                        div { class: "absolute inset-0 bg-gradient-to-t from-black/90 via-black/40 to-transparent" }
                                        div { class: "relative z-10 space-y-1",
                                            span { class: "text-[10px] font-mono text-purple-400 font-bold uppercase tracking-wider", "Optical Scene 01" }
                                            h4 { class: "text-sm font-bold text-white", "Ultraviolet & Dark Cyberpunk Nebula" }
                                            p { class: "text-xs text-zinc-300", "Edge-to-edge borderless rendering for photo galleries and high-impact banners." }
                                        }
                                    }
                                }
                                CarouselSlide {
                                    div { class: "relative h-64 w-full bg-gradient-to-r from-cyan-900 via-blue-950 to-black flex items-end p-6",
                                        div { class: "absolute inset-0 bg-gradient-to-t from-black/90 via-black/40 to-transparent" }
                                        div { class: "relative z-10 space-y-1",
                                            span { class: "text-[10px] font-mono text-cyan-400 font-bold uppercase tracking-wider", "Optical Scene 02" }
                                            h4 { class: "text-sm font-bold text-white", "Neon Cyan Spatial Matrix" }
                                            p { class: "text-xs text-zinc-300", "Translucent controls with backdrop blur overlaid directly on top of the image." }
                                        }
                                    }
                                }
                                CarouselSlide {
                                    div { class: "relative h-64 w-full bg-gradient-to-r from-emerald-900 via-teal-950 to-black flex items-end p-6",
                                        div { class: "absolute inset-0 bg-gradient-to-t from-black/90 via-black/40 to-transparent" }
                                        div { class: "relative z-10 space-y-1",
                                            span { class: "text-[10px] font-mono text-emerald-400 font-bold uppercase tracking-wider", "Optical Scene 03" }
                                            h4 { class: "text-sm font-bold text-white", "Emerald Monolithic Architecture" }
                                            p { class: "text-xs text-zinc-300", "Smooth 60 FPS slider transition with expanded progress indicator." }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}