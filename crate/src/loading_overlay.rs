use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// Semi-transparent backdrop with animated spinner positioned over containers to block interaction during async operations.
#[component]
pub fn LoadingOverlay(
    /// Whether the loading overlay is currently active.
    #[props(default)]
    visible: bool,
    /// Backdrop blur radius in pixels. Defaults to 3px.
    #[props(default = 3)]
    blur_px: u32,
    /// Size of the central animated spinner icon in pixels. Defaults to 32px.
    #[props(default = 32)]
    loader_size: u32,
    /// Optional status description text rendered below the spinner.
    #[props(default)]
    description: Option<String>,
    /// Additional CSS classes for the root container.
    #[props(default)]
    class: String,
    /// Content wrapped by the loading overlay.
    #[props(default)]
    children: Element,
) -> Element {
    let backdrop_style =
        format!("backdrop-filter: blur({blur_px}px); -webkit-backdrop-filter: blur({blur_px}px);");

    // While the overlay is visible the wrapped content must not be
    // focusable or exposed to assistive tech (issue #107). `inert` removes
    // it from tab order and interaction; `aria-hidden` hides it from AT.
    let content_attrs: Vec<Attribute> = if visible {
        vec![
            Attribute::new("inert", "true", None, false),
            Attribute::new("aria-hidden", "true", None, false),
        ]
    } else {
        Vec::new()
    };

    rsx! {
        div { class: "sd-loading-overlay-wrapper {class}",
            div { class: "sd-loading-overlay__content", ..content_attrs,
                {children}
            }
            if visible {
                div {
                    class: "sd-loading-overlay",
                    style: "{backdrop_style}",
                    "aria-busy": "true",
                    "aria-live": "polite",
                    div { class: "sd-loading-overlay-content",
                        div { class: "sd-loading-spinner animate-spin text-purple-400",
                            Icon { kind: IconKind::Spinner, size: loader_size }
                        }
                        if let Some(desc) = description {
                            p { class: "sd-loading-overlay-desc", "{desc}" }
                        }
                    }
                }
            }
        }
    }
}
