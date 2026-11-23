use std::sync::OnceLock;
use dioxus::prelude::*;
use crate::icon::IconKind;

/// Translator function from `IconKind` to a `dioxus-icon-component` `Element`.
pub type TranslatorFn = fn(IconKind) -> Option<Element>;

static TRANSLATOR: OnceLock<TranslatorFn> = OnceLock::new();

/// Registers the translator used when `IconPack::DioxusIconComponent` is active.
pub fn set_translator(f: TranslatorFn) {
    let _ = TRANSLATOR.set(f);
}

/// Translates an `IconKind` using the registered `dioxus-icon-component` translator.
pub fn translate(kind: IconKind) -> Option<Element> {
    TRANSLATOR.get().and_then(|f| f(kind))
}

/// Renders a `dioxus-icon-component` `IconShape` with optional size, color, and class.
pub fn render_shape<T>(
    icon: T,
    width: Option<&'static str>,
    height: Option<&'static str>,
    color: Option<&'static str>,
    class: String,
) -> Element
where
    T: ::dioxus_icon_component::IconShape + Clone + PartialEq + 'static,
{
    rsx! {
        ::dioxus_icon_component::Icon {
            icon,
            width,
            height,
            fill: color.unwrap_or("currentColor"),
            class,
        }
    }
}
