use dioxus::prelude::*;

/// Display mode and behavior for scrollbars.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScrollType {
    /// Scrollbars are always visible.
    Always,
    /// Scrollbars appear only when the area is hovered or active.
    #[default]
    Hover,
    /// Native browser behavior (visible only when content overflows).
    Auto,
    /// Scrollbars are completely hidden, while content remains scrollable.
    Never,
}

impl ScrollType {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            ScrollType::Always => "sd-scroll-area--always",
            ScrollType::Hover => "sd-scroll-area--hover",
            ScrollType::Auto => "sd-scroll-area--auto",
            ScrollType::Never => "sd-scroll-area--never",
        }
    }
}

/// Props for the [`ScrollArea`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ScrollAreaProps {
    /// Scrollbar display mode (default: `ScrollType::Hover`).
    #[props(default)]
    pub scroll_type: ScrollType,
    /// When enabled, adds padding to separate content from the scrollbar.
    #[props(default)]
    pub offset_scrollbars: bool,
    /// Adds a fade gradient mask on edges to visually indicate overflowing content.
    #[props(default)]
    pub fade_edges: bool,
    /// Enables horizontal scrolling (default: false).
    #[props(default)]
    pub scroll_x: bool,
    /// Enables vertical scrolling (default: true).
    #[props(default = true)]
    pub scroll_y: bool,
    /// Fixed height of the scroll area (e.g., "300px", "100%").
    #[props(default)]
    pub height: Option<String>,
    /// Maximum height of the scroll area (e.g., "450px").
    #[props(default)]
    pub max_height: Option<String>,
    /// Fixed width of the scroll area (e.g., "100%", "500px").
    #[props(default)]
    pub width: Option<String>,
    /// Maximum width of the scroll area.
    #[props(default)]
    pub max_width: Option<String>,
    /// Additional CSS classes applied to the outer container.
    #[props(default)]
    pub class: String,
    /// Additional CSS classes applied to the inner viewport.
    #[props(default)]
    pub viewport_class: String,
    /// Scrollable content.
    pub children: Element,
}

/// ScrollArea component with Shadow Design micro-scrollbars, fade edges, and hover/always/never support.
#[component]
pub fn ScrollArea(props: ScrollAreaProps) -> Element {
    let type_class = props.scroll_type.scss_class();
    let offset_class = if props.offset_scrollbars {
        "sd-scroll-area--offset"
    } else {
        ""
    };
    let fade_class = if props.fade_edges {
        "sd-scroll-area--fade-edges"
    } else {
        ""
    };
    let scroll_x_class = if props.scroll_x {
        "sd-scroll-area--scroll-x"
    } else {
        "sd-scroll-area--no-scroll-x"
    };
    let scroll_y_class = if props.scroll_y {
        "sd-scroll-area--scroll-y"
    } else {
        "sd-scroll-area--no-scroll-y"
    };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("scroll_area", &props.class);


    let mut inline_styles = Vec::new();
    if let Some(ref h) = props.height {
        inline_styles.push(format!("height: {h};"));
    }
    if let Some(ref mh) = props.max_height {
        inline_styles.push(format!("max-height: {mh};"));
    }
    if let Some(ref w) = props.width {
        inline_styles.push(format!("width: {w};"));
    }
    if let Some(ref mw) = props.max_width {
        inline_styles.push(format!("max-width: {mw};"));
    }
    let outer_style = inline_styles.join(" ");

    rsx! {
        div {
            class: "sd-scroll-area {type_class} {offset_class} {fade_class} {scroll_x_class} {scroll_y_class} {base_override} {class_modifiers} {props.class}",
            style: "{outer_style}",
            div {
                class: "sd-scroll-area__viewport {props.viewport_class}",
                div {
                    class: "sd-scroll-area__content",
                    {props.children}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scroll_type_defaults() {
        assert_eq!(ScrollType::default(), ScrollType::Hover);
        assert_eq!(ScrollType::Always.scss_class(), "sd-scroll-area--always");
        assert_eq!(ScrollType::Hover.scss_class(), "sd-scroll-area--hover");
        assert_eq!(ScrollType::Auto.scss_class(), "sd-scroll-area--auto");
        assert_eq!(ScrollType::Never.scss_class(), "sd-scroll-area--never");
    }
}
