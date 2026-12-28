use dioxus::prelude::*;

#[cfg(feature = "icon")]
use shadow_icons::{Icon, IconKind};

/// Direction of the message bubble (sent or received).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum BubbleDirection {
    #[default]
    Incoming,
    Outgoing,
}

impl BubbleDirection {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            BubbleDirection::Incoming => "sd-chat-bubble--incoming",
            BubbleDirection::Outgoing => "sd-chat-bubble--outgoing",
        }
    }

    #[must_use]
    pub fn container_class(&self) -> &'static str {
        match self {
            BubbleDirection::Incoming => "sd-chat-bubble-container--incoming",
            BubbleDirection::Outgoing => "sd-chat-bubble-container--outgoing",
        }
    }
}

/// Message delivery status with tracking micro-icons.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DeliveryStatus {
    /// Currently transmitting or sending (clock).
    Sending,
    /// Successfully transmitted to the server or peer (single check).
    Sent,
    /// Delivered and received by the recipient (double check).
    Delivered,
    /// Sending error or transmission timeout (exclamation mark).
    Failed,
}

impl DeliveryStatus {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            DeliveryStatus::Sending => "sd-chat-bubble__status--sending",
            DeliveryStatus::Sent => "sd-chat-bubble__status--sent",
            DeliveryStatus::Delivered => "sd-chat-bubble__status--delivered",
            DeliveryStatus::Failed => "sd-chat-bubble__status--failed",
        }
    }

    /// Localized status label (#92), resolved from the active
    /// [`crate::locale::Locale`] instead of hardcoded strings.
    #[must_use]
    pub fn label(&self, locale: &crate::locale::Locale) -> String {
        match self {
            DeliveryStatus::Sending => locale.delivery_sending.clone(),
            DeliveryStatus::Sent => locale.delivery_sent.clone(),
            DeliveryStatus::Delivered => locale.delivery_delivered.clone(),
            DeliveryStatus::Failed => locale.delivery_failed.clone(),
        }
    }

    #[cfg(feature = "icon")]
    #[must_use]
    pub fn icon_kind(&self) -> IconKind {
        match self {
            DeliveryStatus::Sending => IconKind::Clock,
            DeliveryStatus::Sent => IconKind::Check,
            DeliveryStatus::Delivered => IconKind::CheckCheck,
            DeliveryStatus::Failed => IconKind::AlertCircle,
        }
    }
}

#[must_use]
fn build_bubble_class(
    direction: BubbleDirection,
    base_override: &str,
    class_modifiers: &str,
    extra_class: &str,
) -> String {
    let dir_class = direction.scss_class();
    format!("sd-chat-bubble {dir_class} {base_override} {class_modifiers} {extra_class}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// MessageBubble component for conversations, instant messages, and P2P feeds.
#[component]
pub fn MessageBubble(
    #[props(default)] direction: BubbleDirection,
    #[props(default)] timestamp: Option<String>,
    #[props(default)] status: Option<DeliveryStatus>,
    #[props(default)] badge: Option<Element>,
    #[props(default)] sender_name: Option<String>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("chat_bubble", &class);
    let bubble_class = build_bubble_class(direction, &base_override, &class_modifiers, &class);
    let container_dir_class = direction.container_class();
    let locale = crate::locale::use_locale();

    rsx! {
        div {
            class: "sd-chat-bubble-container {container_dir_class}",
            div {
                class: "{bubble_class}",

                if let Some(sender) = sender_name {
                    div {
                        class: "sd-chat-bubble__sender",
                        "{sender}"
                    }
                }

                div {
                    class: "sd-chat-bubble__content",
                    {children}
                }

                if timestamp.is_some() || badge.is_some() || status.is_some() {
                    div {
                        class: "sd-chat-bubble__meta",

                        if let Some(custom_badge) = badge {
                            span {
                                class: "sd-chat-bubble__badge",
                                {custom_badge}
                            }
                        }

                        if let Some(time) = timestamp {
                            span {
                                class: "sd-chat-bubble__time",
                                "{time}"
                            }
                        }

                        if let Some(delivery) = status {
                            span {
                                class: "sd-chat-bubble__status {delivery.scss_class()}",
                                title: "{delivery.label(&locale)}",
                                {
                                    #[cfg(feature = "icon")]
                                    {
                                        rsx! { Icon { kind: delivery.icon_kind(), size: 12 } }
                                    }
                                    #[cfg(not(feature = "icon"))]
                                    {
                                        rsx! {}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
