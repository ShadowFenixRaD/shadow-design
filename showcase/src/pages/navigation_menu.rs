use shadow_icons::*;
use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn NavigationMenuPage() -> Element {
    let mut selected_link = use_signal(|| "None".to_string());

    let menu_items = vec![
        NavigationMenuItem::new(
            "Products",
            vec![
                NavigationMenuSection {
                    heading: Some("Core Systems".to_string()),
                    links: vec![
                        NavigationLinkItem::new("Shadow Engine")
                            .with_description("Ultra-high performance graphics framework")
                            .with_icon(IconKind::Sparkles)
                            .with_badge("v0.4"),
                        NavigationLinkItem::new("Mesh Gateway")
                            .with_description("Encrypted decentralized P2P routing")
                            .with_icon(IconKind::Radio),
                        NavigationLinkItem::new("Telemetry Suite")
                            .with_description("SVG charts & real-time tracking")
                            .with_icon(IconKind::Layers),
                    ],
                },
                NavigationMenuSection {
                    heading: Some("Security & Access".to_string()),
                    links: vec![
                        NavigationLinkItem::new("Zero Trust Auth")
                            .with_description("Continuous identity & permission verification")
                            .with_icon(IconKind::Lock),
                        NavigationLinkItem::new("Hardware Keytips")
                            .with_description("Keyboard navigation shortcuts")
                            .with_icon(IconKind::Terminal),
                    ],
                },
            ],
        )
        .with_preview(NavigationPreviewCard {
            title: "Shadow Design v0.4".to_string(),
            description: "New SVG chart suite and advanced navigation components ready to use.".to_string(),
            cta_label: Some("Learn more".to_string()),
            image_url: Some("https://picsum.photos/seed/navprev/400/200".to_string()),
            on_cta_click: Some(EventHandler::new(move |_| {
                selected_link.set("CTA Preview: Shadow Design v0.4".to_string());
            })),
        }),
        NavigationMenuItem::new(
            "Documentation",
            vec![
                NavigationMenuSection {
                    heading: Some("Guides & Quickstart".to_string()),
                    links: vec![
                        NavigationLinkItem::new("Installation")
                            .with_description("Add library to Cargo workspace")
                            .with_icon(IconKind::Code),
                        NavigationLinkItem::new("Theme Customization")
                            .with_description("Color palettes, radius & micro-glow")
                            .with_icon(IconKind::Palette),
                    ],
                },
            ],
        ),
    ];

    let props = vec![
        PropRow {
            name: "items",
            r#type: "Vec<NavigationMenuItem>",
            default: "-",
            description: "Data structure of main items, column sections, and preview cards",
        },
        PropRow {
            name: "on_select",
            r#type: "Option<EventHandler<NavigationLinkItem>>",
            default: "None",
            description: "Callback triggered when user clicks a MegaMenu link",
        },
    ];

    let code_snippet = r#"NavigationMenu {
    items: menu_items,
    on_select: move |link| println!("Navigation: {}", link.title),
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "NavigationMenu (Mega-Menu)" }
                Text { dimmed: true, size: TextSize::Sm, "Navigation bar for high-complexity applications with wide dropdown panels, split into multiple columns with embedded preview cards." }
            }

            FeatureBanner { feature_name: "navigation_menu" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "w-full p-8 rounded-2xl bg-zinc-950/70 border border-white/[0.08] min-h-[360px] flex flex-col justify-between",
                        NavigationMenu {
                            items: menu_items,
                            on_select: move |item: NavigationLinkItem| {
                                selected_link.set(item.title);
                            },
                        }

                        div { class: "mt-12 p-3 rounded-xl bg-white/[0.02] border border-white/[0.06] text-xs font-mono text-zinc-400 flex items-center justify-between",
                            span { "Last clicked link:" }
                            span { class: "sd-text-accent font-bold", "{selected_link()}" }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}
