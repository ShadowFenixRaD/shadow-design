use dioxus::prelude::*;

use shadow_icons::{Icon, IconKind, RenderSvgIcon, SvgIcon};

/// Available sizes for the `Avatar` component.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum AvatarSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl AvatarSize {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            AvatarSize::Xs => "sd-avatar--xs",
            AvatarSize::Sm => "sd-avatar--sm",
            AvatarSize::Md => "sd-avatar--md",
            AvatarSize::Lg => "sd-avatar--lg",
            AvatarSize::Xl => "sd-avatar--xl",
        }
    }

    #[must_use]
    pub fn px_size(&self) -> u32 {
        match self {
            AvatarSize::Xs => 24,
            AvatarSize::Sm => 32,
            AvatarSize::Md => 40,
            AvatarSize::Lg => 48,
            AvatarSize::Xl => 64,
        }
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            AvatarSize::Xs => "xs",
            AvatarSize::Sm => "sm",
            AvatarSize::Md => "md",
            AvatarSize::Lg => "lg",
            AvatarSize::Xl => "xl",
        }
    }
}

/// Presence and connectivity status for user profiles and P2P/mesh nodes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PresenceStatus {
    /// Active, connected user (pulsing green dot).
    Online,
    /// Disconnected user (neutral gray dot).
    Offline,
    /// Busy or do-not-disturb user (red/amber dot).
    Busy,
    /// Direct Peer-to-Peer or radio mesh connection (high-intensity pulsing cyan/violet dot).
    DirectP2P,
}

impl PresenceStatus {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            PresenceStatus::Online => "sd-avatar__status--online",
            PresenceStatus::Offline => "sd-avatar__status--offline",
            PresenceStatus::Busy => "sd-avatar__status--busy",
            PresenceStatus::DirectP2P => "sd-avatar__status--direct-p2p",
        }
    }

    /// Localized status label (#92), resolved from the active
    /// [`crate::locale::Locale`] instead of hardcoded strings.
    #[must_use]
    pub fn label(&self, locale: &crate::locale::Locale) -> String {
        match self {
            PresenceStatus::Online => locale.presence_online.clone(),
            PresenceStatus::Offline => locale.presence_offline.clone(),
            PresenceStatus::Busy => locale.presence_busy.clone(),
            PresenceStatus::DirectP2P => locale.presence_direct_p2p.clone(),
        }
    }
}

/// Computes 1 or 2 initials from a display name.
fn compute_initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().filter(|s| !s.is_empty()).collect();
    match words.len() {
        0 => String::new(),
        1 => {
            let mut chars = words[0].chars();
            chars
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default()
        }
        _ => {
            let first = words[0]
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default();
            let last = words[words.len() - 1]
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default();
            format!("{first}{last}")
        }
    }
}

/// Generates a consistent, deterministic HSL hue from a name for dark backgrounds.
fn deterministic_hue(name: &str) -> u32 {
    let mut hash: u32 = 5381;
    for byte in name.bytes() {
        hash = hash.wrapping_mul(33).wrapping_add(byte as u32);
    }
    hash % 360
}

/// Avatar component for user profiles, contact lists, and mesh nodes in Shadow Design.
#[component]
pub fn Avatar(
    #[props(default)] src: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default)] size: AvatarSize,
    #[props(default)] status: Option<PresenceStatus>,
    #[props(default)] class: String,
    #[props(default)] alt: Option<String>,
    #[props(default)] icon: Option<SvgIcon>,
) -> Element {
    let size_class = size.scss_class();
    let locale = crate::locale::use_locale();

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("avatar", &class);

    let initials = name.as_deref().map(compute_initials).unwrap_or_default();
    let alt_text = alt
        .or_else(|| name.clone())
        .unwrap_or_else(|| "Avatar".to_string());

    // Dynamic background style for initials when no image is provided
    let bg_style = if src.is_none() && !initials.is_empty() {
        let hue = name.as_deref().map(deterministic_hue).unwrap_or(270);
        let hue2 = (hue + 40) % 360;
        format!(
            "background: linear-gradient(135deg, hsl({hue}, 55%, 18%) 0%, hsl({hue2}, 60%, 10%) 100%); border-color: hsla({hue}, 60%, 45%, 0.4);"
        )
    } else {
        String::new()
    };

    rsx! {
        div {
            class: "sd-avatar {size_class} {base_override} {class_modifiers} {class}",
            style: "{bg_style}",
            title: "{alt_text}",

            if let Some(img_url) = src {
                img {
                    src: "{img_url}",
                    alt: "{alt_text}",
                    class: "sd-avatar__img",
                }
            } else if !initials.is_empty() {
                span {
                    class: "sd-avatar__initials",
                    "{initials}"
                }
            } else {
                if let Some(custom_icon) = icon {
                    RenderSvgIcon {
                        icon: custom_icon,
                        size: size.px_size() / 2,
                        class: "sd-avatar__icon".to_string(),
                    }
                } else {
                    Icon {
                        kind: IconKind::User,
                        size: size.px_size() / 2,
                        class: "sd-avatar__icon text-zinc-400".to_string(),
                    }
                }
            }

            if let Some(pres) = status {
                span {
                    class: "sd-avatar__status {pres.scss_class()}",
                    title: "{pres.label(&locale)}",
                }
            }
        }
    }
}

/// Gruppo di avatar sovrapposti con spaziatura negativa.
#[component]
pub fn AvatarGroup(children: Element, #[props(default)] class: String) -> Element {
    rsx! {
        div {
            class: "sd-avatar-group {class}",
            {children}
        }
    }
}

/// Person props for collaborators, document authors, timelines, and facepiles.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct PersonaProps {
    pub name: String,
    pub avatar_url: Option<String>,
    pub status: Option<PresenceStatus>,
    pub role: Option<String>,
}

impl PersonaProps {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            avatar_url: None,
            status: None,
            role: None,
        }
    }

    #[must_use]
    pub fn with_avatar(mut self, url: impl Into<String>) -> Self {
        self.avatar_url = Some(url.into());
        self
    }

    #[must_use]
    pub fn with_status(mut self, status: PresenceStatus) -> Self {
        self.status = Some(status);
        self
    }

    #[must_use]
    pub fn with_role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }
}
