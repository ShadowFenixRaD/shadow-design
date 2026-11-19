use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn MasonryPage() -> Element {
    let sample_items = vec![
        MasonryItem::new("1", "https://picsum.photos/seed/shadow1/600/400")
            .with_title("Cyber Architecture")
            .with_subtitle("Dark surfaces and specular highlights"),
        MasonryItem::new("2", "https://picsum.photos/seed/shadow2/600/750")
            .with_title("Neon Telemetry")
            .with_subtitle("Cartesian axis data visualization"),
        MasonryItem::new("3", "https://picsum.photos/seed/shadow3/600/500")
            .with_title("Mesh Radio")
            .with_subtitle("Decentralized P2P connectivity"),
        MasonryItem::new("4", "https://picsum.photos/seed/shadow4/600/650")
            .with_title("Obsidian Titanium")
            .with_subtitle("High contrast pure monochrome"),
        MasonryItem::new("5", "https://picsum.photos/seed/shadow5/600/450")
            .with_title("Crimson Phoenix")
            .with_subtitle("Crimson glow and volcanic gradient"),
        MasonryItem::new("6", "https://picsum.photos/seed/shadow6/600/800")
            .with_title("Emerald Matrix")
            .with_subtitle("SLA telemetry emerald green"),
    ];

    let props = vec![
        PropRow {
            name: "items",
            r#type: "Vec<MasonryItem>",
            default: "-",
            description: "Collection of media items with source URL, title, and caption",
        },
        PropRow {
            name: "cols",
            r#type: "ResponsiveCols",
            default: "ResponsiveCols::default()",
            description: "Responsive column configuration (base, sm, md, lg, xl)",
        },
        PropRow {
            name: "gap",
            r#type: "ComponentSpacing",
            default: "ComponentSpacing::Sm",
            description: "Horizontal and vertical gap between columns",
        },
        PropRow {
            name: "with_lightbox",
            r#type: "bool",
            default: "true",
            description: "Enables fullscreen modal lightbox with zoom and navigation",
        },
    ];

    let code_snippet = r#"ImageList {
    items: sample_items,
    cols: ResponsiveCols::responsive(1, 2, 3, 3, 3),
    gap: ComponentSpacing::Sm,
    with_lightbox: true,
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "MasonryGrid & ImageList" }
                Text { dimmed: true, size: TextSize::Sm, "Pinterest-style waterfall grid with smoothly distributed variable heights and built-in modal Lightbox viewer." }
            }

            FeatureBanner { feature_name: "masonry" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "w-full p-4 rounded-2xl bg-zinc-950/70 border border-white/[0.08]",
                        ImageList {
                            items: sample_items,
                            cols: ResponsiveCols::responsive(1, 2, 3, 3, 3),
                            gap: ComponentSpacing::Sm,
                            with_lightbox: true,
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}
