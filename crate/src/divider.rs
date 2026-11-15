use dioxus::prelude::*;

/// Orientamento della linea separatrice.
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

/// Componente Divider: separatore semitrasparente con orientamento e supporto a etichetta centrata.
/// Ideale per date nella chat ("Oggi", "Ieri") o separatori di sezioni nelle impostazioni.
#[component]
pub fn Divider(
    #[props(default)] orientation: Orientation,
    #[props(default)] label: Option<String>,
    #[props(default)] class: String,
) -> Element {
    let orient_class = orientation.scss_class();

    let (base_override, class_modifiers) = crate::util::resolve_component_base_and_modifiers("divider", &class);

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
