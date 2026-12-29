use dioxus::prelude::*;

/// Orientation of the divider line.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

impl Orientation {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            Orientation::Horizontal => "sd-divider--horizontal",
            Orientation::Vertical => "sd-divider--vertical",
        }
    }
}

/// Divider component: semi-transparent separator with orientation and centered label support.
/// Ideal for chat date separators ("Today", "Yesterday") or section dividers in settings.
#[component]
pub fn Divider(
    #[props(default)] orientation: Orientation,
    #[props(default)] label: Option<String>,
    #[props(default)] class: String,
) -> Element {
    let orient_class = orientation.scss_class();

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("divider", &class);

    if let Some(lbl) = label {
        rsx! {
            div {
                class: "sd-divider-with-label {orient_class} {base_override} {class_modifiers} {class}",
                role: "separator",
                div { class: "sd-divider__line" }
                span { class: "sd-divider__label", "{lbl}" }
                div { class: "sd-divider__line" }
            }
        }
    } else {
        rsx! {
            div {
                class: "sd-divider {orient_class} {base_override} {class_modifiers} {class}",
                role: "separator",
            }
        }
    }
}
