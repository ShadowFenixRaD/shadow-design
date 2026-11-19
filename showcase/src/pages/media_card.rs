use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn MediaCardPage() -> Element {
    let mut click_count = use_signal(|| 0);

    let props = vec![
        PropRow {
            name: "image_url",
            r#type: "String",
            default: "-",
            description: "Immersive header image URL for the card header",
        },
        PropRow {
            name: "aspect_ratio",
            r#type: "f64",
            default: "16.0 / 9.0",
            description: "Fixed header aspect ratio to prevent Cumulative Layout Shift (CLS)",
        },
        PropRow {
            name: "title",
            r#type: "Option<String>",
            default: "None",
            description: "Primary card title with hover highlight",
        },
        PropRow {
            name: "badge",
            r#type: "Option<String>",
            default: "None",
            description: "Overlay badge in the upper corner of the header",
        },
        PropRow {
            name: "footer",
            r#type: "Option<Element>",
            default: "None",
            description: "Custom slot for actions and buttons at the card footer",
        },
    ];

    let code_snippet = r#"MediaCard {
    image_url: "https://picsum.photos/seed/cyber/800/450".to_string(),
    aspect_ratio: 16.0 / 9.0,
    title: Some("Quantum Computing Lab".to_string()),
    subtitle: Some("Advanced mesh node simulation".to_string()),
    badge: Some("LIVE".to_string()),
    on_click: move |_| println!("Card clicked!"),
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "MediaCard & CardActionArea" }
                Text { dimmed: true, size: TextSize::Sm, "Container card enriched with fixed aspect ratio media header and tactile surface-wide click effect." }
            }

            FeatureBanner { feature_name: "media_card" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 sm:grid-cols-2 gap-6 w-full p-4",
                        MediaCard {
                            image_url: "https://picsum.photos/seed/cyber/800/450".to_string(),
                            title: Some("Mesh Radio Station".to_string()),
                            subtitle: Some("High frequency P2P encrypted channel".to_string()),
                            badge: Some("ACTIVE".to_string()),
                            on_click: move |_| click_count += 1,
                            footer: rsx! {
                                span { class: "font-mono sd-text-accent font-bold", "Click: {click_count()}" }
                                span { "View details →" }
                            },
                        }

                        MediaCard {
                            image_url: "https://picsum.photos/seed/matrix/800/450".to_string(),
                            title: Some("Telemetry Matrix".to_string()),
                            subtitle: Some("SVG vector analysis & live streaming".to_string()),
                            badge: Some("PROD".to_string()),
                            on_click: move |_| click_count += 1,
                            footer: rsx! {
                                span { class: "text-zinc-500", "Latency: 12ms" }
                                span { class: "text-emerald-400 font-mono", "Online" }
                            },
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}
