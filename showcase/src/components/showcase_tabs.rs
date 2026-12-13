use shadow_icons::*;
use crate::components::props_table::{PropRow, PropsTable};
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn ShowcaseTabs(
    preview: Element,
    code: String,
    props: Vec<PropRow>,
    #[props(default = "rsx")] language: &'static str,
) -> Element {
    let active_tab = use_signal(|| "playground".to_string());

    rsx! {
        div { class: "rounded-2xl border sd-border sd-surface shadow-xl overflow-visible relative",
            TabList {
                aria_label: "Exhibitor mode",
                Tab {
                    value: "playground",
                    active: active_tab,
                    icon: Some(IconKind::Eye),
                    "Playground"
                }
                Tab {
                    value: "code",
                    active: active_tab,
                    icon: Some(IconKind::Code),
                    "RSX Code"
                }
                Tab {
                    value: "api",
                    active: active_tab,
                    icon: Some(IconKind::Layers),
                    "API Props"
                }
            }
            div { class: "p-3 sm:p-6 rounded-b-2xl overflow-visible min-w-0",
                TabPanel {
                    value: "playground",
                    active: active_tab,
                    {preview}
                }
                TabPanel {
                    value: "code",
                    active: active_tab,
                    CodeBlock {
                        code: code,
                        language: language,
                    }
                }
                TabPanel {
                    value: "api",
                    active: active_tab,
                    PropsTable { rows: props }
                }
            }
        }
    }
}