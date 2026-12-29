use crate::IconKind;
use dioxus::prelude::*;
use std::sync::RwLock;

/// Translator function from `IconKind` to a `dioxus-icon-component` `Element`.
pub type TranslatorFn = fn(IconKind) -> Option<Element>;

static TRANSLATOR: RwLock<Option<TranslatorFn>> = RwLock::new(None);

/// Registers the translator used when `IconPack::DioxusIconComponent` is active.
///
/// A later call replaces a previously registered translator. When no translator is
/// registered, or the registered one returns `None` for a kind, [`translate`] falls
/// back to the built-in Phosphor shape mapping if the `pack-dioxus-icons-phosphor`
/// feature is enabled; otherwise it returns `None` and the embedded fallback renders.
pub fn set_translator(f: TranslatorFn) {
    if let Ok(mut slot) = TRANSLATOR.write() {
        *slot = Some(f);
    }
}

/// Translates an `IconKind` using the registered translator, falling back to the
/// built-in Phosphor mapping when available (see [`set_translator`]).
pub fn translate(kind: IconKind) -> Option<Element> {
    let registered = TRANSLATOR.read().ok().and_then(|slot| *slot);
    if let Some(f) = registered {
        if let Some(elem) = f(kind) {
            return Some(elem);
        }
    }
    #[cfg(feature = "pack-dioxus-icons-phosphor")]
    {
        crate::packs::phosphor::translate(kind)
    }
    #[cfg(not(feature = "pack-dioxus-icons-phosphor"))]
    {
        let _ = kind;
        None
    }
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
