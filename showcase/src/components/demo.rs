use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn DemoSection(
    title: &'static str,
    #[props(default)] subtitle: Option<&'static str>,
    children: Element,
) -> Element {
    rsx! {
        Card {
            title: title.to_string(),
            subtitle: subtitle.unwrap_or_default().to_string(),
            shadow: CardShadow::Md,
            {children}
        }
    }
}

#[component]
pub fn VariantGrid(
    #[props(default = "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4")] class: &'static str,
    children: Element,
) -> Element {
    rsx! {
        div { class: "{class}", {children} }
    }
}

#[component]
pub fn CodePreview(
    code: String,
    #[props(default = "rsx")] language: &'static str,
) -> Element {
    rsx! {
        CodeBlock {
            code: code,
            language: language,
        }
    }
}
