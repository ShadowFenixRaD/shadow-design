HoverCard {
    open_delay: 150,
    close_delay: 200,
    HoverCardTrigger {
        span { class: "sd-text-accent font-semibold cursor-pointer underline underline-offset-4",
            "@shadowfenix"
        }
    }
    HoverCardDropdown {
        div { class: "flex items-start gap-3.5",
            Avatar {
                name: "Shadow Fenix".to_string(),
                size: AvatarSize::Md,
            }
            div { class: "space-y-1.5 flex-1 min-w-0",
                div { class: "flex items-center justify-between",
                    h4 { class: "font-bold text-sm text-white", "Shadowfenix RaD" }
                    Badge { content: "Core Team".to_string(), variant: BadgeVariant::Primary, pill: true }
                }
                p { class: "text-xs text-zinc-400", "High-performance component ecosystem for Dioxus 0.7." }
            }
        }
    }
}
