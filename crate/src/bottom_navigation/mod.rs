pub mod item;
pub use item::{BottomNavItem, BottomNavItemProps};

use dioxus::prelude::*;

/// Positioning mode for the bottom navigation bar.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum BottomNavPosition {
    /// Fixed at the bottom of the screen (`fixed bottom-0 left-0 right-0`).
    #[default]
    Fixed,
    /// Positioned absolutely inside a relative container (ideal for previews/mockups).
    Absolute,
    /// Standard relative flow inside the layout.
    Relative,
}

impl BottomNavPosition {
    pub const ALL: &'static [BottomNavPosition] = &[
        BottomNavPosition::Fixed,
        BottomNavPosition::Absolute,
        BottomNavPosition::Relative,
    ];

    #[must_use]
    pub fn as_class(&self) -> &'static str {
        match self {
            BottomNavPosition::Fixed => "sd-bottom-nav--fixed",
            BottomNavPosition::Absolute => "sd-bottom-nav--absolute",
            BottomNavPosition::Relative => "sd-bottom-nav--relative",
        }
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            BottomNavPosition::Fixed => "Fixed",
            BottomNavPosition::Absolute => "Absolute",
            BottomNavPosition::Relative => "Relative",
        }
    }
}

/// Props for the [`BottomNavigation`] container component.
#[derive(Props, Clone, PartialEq)]
pub struct BottomNavigationProps {
    /// Positioning mode (default: `BottomNavPosition::Fixed`).
    #[props(default)]
    pub position: Option<BottomNavPosition>,
    /// Adds automatic bottom padding for mobile device safe areas (`env(safe-area-inset-bottom)`). Defaults to true.
    #[props(default = true)]
    pub safe_area: bool,
    /// Shows the thin semi-transparent top border (Specular Hairline `border-t border-white/10`). Defaults to true.
    #[props(default = true)]
    pub border: bool,
    /// Enables the background blur effect (glassmorphism backdrop blur). Defaults to true.
    #[props(default = true)]
    pub blur: bool,
    /// Additional CSS classes applied to the container.
    #[props(default)]
    pub class: String,
    /// Child items or destinations ([`BottomNavItem`]).
    #[props(default)]
    pub children: Element,
}

/// Fixed bottom navigation bar designed for mobile devices and compact screens.
/// Supports 3 to 5 destinations, smooth icon and label transitions, notification badges,
/// and built-in safe area handling.
#[component]
pub fn BottomNavigation(props: BottomNavigationProps) -> Element {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("bottom_navigation", &props.class);

    let pos = props.position.unwrap_or_default();
    let pos_class = pos.as_class();
    let safe_area_class = if props.safe_area {
        "sd-bottom-nav--safe-area"
    } else {
        ""
    };
    let border_class = if props.border {
        "sd-bottom-nav--border"
    } else {
        ""
    };
    let blur_class = if props.blur {
        "sd-bottom-nav--blur"
    } else {
        ""
    };

    rsx! {
        nav {
            role: "navigation",
            "aria-label": "Primary bottom navigation",
            class: "sd-bottom-nav {pos_class} {safe_area_class} {border_class} {blur_class} {base_override} {class_modifiers} {props.class}",
            div { class: "sd-bottom-nav__container",
                {props.children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bottom_nav_position_classes() {
        assert_eq!(BottomNavPosition::Fixed.as_class(), "sd-bottom-nav--fixed");
        assert_eq!(
            BottomNavPosition::Absolute.as_class(),
            "sd-bottom-nav--absolute"
        );
        assert_eq!(
            BottomNavPosition::Relative.as_class(),
            "sd-bottom-nav--relative"
        );
    }

    #[test]
    fn test_bottom_nav_position_names() {
        assert_eq!(BottomNavPosition::Fixed.name(), "Fixed");
        assert_eq!(BottomNavPosition::Absolute.name(), "Absolute");
        assert_eq!(BottomNavPosition::Relative.name(), "Relative");
        assert_eq!(BottomNavPosition::ALL.len(), 3);
    }
}
