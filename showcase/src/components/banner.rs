use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

#[component]
pub fn FeatureBanner(feature_name: &'static str) -> Element {
    rsx! {
        div { class: "sd-banner flex flex-wrap items-center justify-between gap-3 text-xs sm:text-sm",
            div { class: "flex items-center gap-2",
                span { class: "sd-text-accent flex items-center gap-1.5 font-semibold",
                    BoxIcon { size: 15 }
                    "Cargo Feature:"
                }
                Code {
                    "shadow-design = {{ version = \"{VERSION}\", default-features = false, features = [\"{feature_name}\"] }}"
                }
            }
            span { class: "text-xs text-zinc-500 font-mono", "Zero bloat: import only what you use" }
        }
    }
}
