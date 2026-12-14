use shadow_icons::*;
use crate::components::props_table::{PropRow, PropsTable};
use dioxus::prelude::*;
use shadow_design::prelude::*;

const SNIPPETS_DIR: Asset = asset!("/assets/snippets");

#[component]
pub fn ShowcaseTabs(
    preview: Element,
    #[props(default)] snippet: &'static str,
    #[props(optional)] code: Option<String>,
    props: &'static [PropRow],
    #[props(default = "rsx")] language: &'static str,
) -> Element {
    let active_tab = use_signal(|| "playground".to_string());
    let mut fetched_code = use_signal(|| None::<String>);
    let has_inline_code = code.is_some();

    use_effect(move || {
        if active_tab.read().as_str() == "code"
            && !has_inline_code
            && !snippet.is_empty()
            && fetched_code.read().is_none()
        {
            let url = format!("{SNIPPETS_DIR}/{snippet}");
            spawn(async move {
                let js = format!(
                    "return await fetch({:?}).then(r => r.ok ? r.text() : '// Failed to load snippet');",
                    url
                );
                if let Ok(val) = document::eval(&js).await {
                    if let Some(text) = val.as_str() {
                        fetched_code.set(Some(text.to_string()));
                    }
                }
            });
        }
    });

    let display_code = code
        .or_else(|| fetched_code.read().clone())
        .unwrap_or_else(|| "// Loading snippet...".to_string());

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
                        code: display_code,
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
