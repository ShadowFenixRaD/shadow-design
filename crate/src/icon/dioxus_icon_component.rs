use dioxus::prelude::*;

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
