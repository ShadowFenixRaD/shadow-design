use dioxus::prelude::*;

/// Specialized contact card built on top of the `Card` engine.
/// Provides a focused, minimal API for displaying profiles, users, or network nodes:
/// - `name`: Contact or node name (card title)
/// - `avatar`: Optional avatar element (automatically falls back to `Avatar` with HSL-hashed initials)
/// - `subtitle`: Optional subtitle (role, handle, presence, or network metadata)
/// - `description`: Optional text description
/// - `children`: Optional RSX body for additional info or badges
/// - `on_click`: Click interaction callback
#[component]
pub fn ContactCard(
    #[props(default)] name: String,
    #[props(default)] avatar: Option<Element>,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)] class: String,
    #[props(default)] children: Element,
) -> Element {
    let resolved_avatar = if let Some(custom_av) = avatar {
        Some(custom_av)
    } else {
        Some(rsx! {
            crate::avatar::Avatar {
                name: Some(name.clone()),
                size: crate::avatar::AvatarSize::Md,
            }
        })
    };

    rsx! {
        crate::card::Card {
            class: "sd-contact-card {class}",
            avatar: resolved_avatar,
            title: Some(name),
            subtitle: subtitle,
            on_click: on_click,

            if let Some(desc) = description {
                p { class: "sd-contact-card__desc text-xs text-zinc-300 leading-relaxed mb-1", "{desc}" }
            }
            {children}
        }
    }
}
