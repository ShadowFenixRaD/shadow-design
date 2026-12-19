use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum TooltipPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl TooltipPosition {
    #[must_use]
    pub fn bubble_class(&self) -> &'static str {
        match self {
            TooltipPosition::Top => "sd-tooltip__bubble--top",
            TooltipPosition::Bottom => "sd-tooltip__bubble--bottom",
            TooltipPosition::Left => "sd-tooltip__bubble--left",
            TooltipPosition::Right => "sd-tooltip__bubble--right",
        }
    }
}

/// Accessible tooltip component displaying supplementary context on hover and focus.
#[component]
pub fn Tooltip(
    /// Optional rich content displayed in the tooltip bubble.
    ///
    /// Prefer passing `children` for rich content; when `children` is
    /// non-empty it takes precedence. `content` is kept as a simple-text
    /// fallback for backward compatibility (deprecated in favor of
    /// children-based content, see RS-25).
    #[props(default)]
    content: Option<String>,
    /// Optional unique identifier for the tooltip.
    #[props(default)]
    id: Option<String>,
    /// Optional ID of an element explicitly described by this tooltip.
    #[props(default)]
    describes_id: Option<String>,
    /// Relative placement of the tooltip bubble.
    #[props(default)]
    position: TooltipPosition,
    /// Perimetric optical glow coordinated with the active theme.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Explicitly control visibility of the tooltip bubble.
    #[props(default)]
    opened: Option<bool>,
    /// Interactive element wrapped by the tooltip.
    #[props(default)]
    children: Element,
    /// Extra native/global attributes (aria-*, data-*, style, ...) spread onto the wrapper root.
    /// Custom CSS classes should be passed via the `class` prop instead.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut is_visible = use_signal(|| false);
    let mut is_dismissed = use_signal(|| false);

    let position_class = position.bubble_class();

    let resolved = crate::util::resolve_component_theme(
        "tooltip",
        crate::a11y::ControlSize::Md,
        glow,
        &class,
        "sd-tooltip__bubble--glow",
    );
    let base_override = resolved.base_override;
    let class_modifiers = resolved.class_modifiers;
    let glow_class = resolved.glow_class;

    let tip_id = crate::a11y::use_unique_id("sd-tooltip", id);
    let describedby_id = describes_id.unwrap_or_else(|| tip_id.clone());

    let should_show = if let Some(controlled) = opened {
        controlled && !is_dismissed()
    } else {
        is_visible() && !is_dismissed()
    };

    let visible_class = if should_show {
        "sd-tooltip--visible"
    } else if is_dismissed() {
        "sd-tooltip--dismissed"
    } else {
        ""
    };

    rsx! {
        div {
            class: "sd-tooltip {visible_class} {class_modifiers} {class}",
            onmouseenter: move |_| {
                is_visible.set(true);
                is_dismissed.set(false);
            },
            onmouseleave: move |_| {
                is_visible.set(false);
                is_dismissed.set(false);
            },
            onfocusin: move |_| {
                is_visible.set(true);
                is_dismissed.set(false);
            },
            onfocusout: move |_| {
                is_visible.set(false);
                is_dismissed.set(false);
            },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Escape {
                    is_dismissed.set(true);
                    is_visible.set(false);
                }
            },
            ..attributes,
            span {
                class: "sd-tooltip__trigger",
                "aria-describedby": "{describedby_id}",
                {children}
            }
            div {
                role: "tooltip",
                id: "{tip_id}",
                class: "sd-tooltip__bubble {base_override} {position_class} {glow_class}",
                if let Some(text) = content.clone().filter(|t| !t.is_empty()) {
                    "{text}"
                }
            }
        }
    }
}
