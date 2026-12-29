pub(crate) mod item;
pub use item::{BreadcrumbItem, BreadcrumbItemProps};

use shadow_icons::{Icon, IconKind, SvgIcon};
use dioxus::prelude::*;

/// Data structure defining a step in the breadcrumb hierarchy in data-driven mode.
#[derive(Clone, PartialEq, Debug)]
pub struct BreadcrumbData {
    /// Visible item text.
    pub label: String,
    /// Optional navigation URL.
    pub href: Option<String>,
    /// Optional icon positioned before the text.
    pub icon: Option<SvgIcon>,
}

impl BreadcrumbData {
    /// Creates a new breadcrumb item with a label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
            icon: None,
        }
    }

    /// Sets the navigation URL.
    #[must_use]
    pub fn with_href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Sets an associated vector icon.
    #[must_use]
    pub fn with_icon(mut self, icon: SvgIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Props for the [`Breadcrumbs`] component.
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbsProps {
    /// Declarative list of navigation items (supports automatic ellipsis with `max_items`).
    #[props(default)]
    pub items: Option<Vec<BreadcrumbData>>,
    /// Maximum number of visible items before the ellipsis (`...`) activates.
    #[props(default)]
    pub max_items: Option<usize>,
    /// Number of items kept at the beginning before the ellipsis (default: 1).
    #[props(default = 1)]
    pub items_before_collapse: usize,
    /// Number of items kept at the end after the ellipsis (default: 1).
    #[props(default = 1)]
    pub items_after_collapse: usize,
    /// Optional controlled expansion state (when provided, overrides internal state).
    #[props(default)]
    pub expanded: Option<Signal<bool>>,
    /// Callback invoked when the expansion state changes (via clicking the ellipsis or collapse button).
    #[props(default)]
    pub on_toggle_expand: Option<EventHandler<bool>>,
    /// Custom visual element for the separator (overrides the default separator).
    #[props(default)]
    pub separator: Option<Element>,
    /// Plain text separator (e.g., "/", ">", "•").
    #[props(default)]
    pub separator_text: Option<String>,
    /// Additional CSS classes for the `<nav>` navigation container.
    #[props(default)]
    pub class: String,
    /// Custom compositional content (instances of [`BreadcrumbItem`]).
    #[props(default)]
    pub children: Element,
}

/// Computes whether the path should collapse and how many items to preserve at the head and tail.
/// When `max_items` is set and `items_before_collapse + items_after_collapse < max`, distributes the
/// visible items to show exactly `max` items.
#[must_use]
pub fn calculate_collapse_bounds(
    total: usize,
    max_items: Option<usize>,
    items_before_collapse: usize,
    items_after_collapse: usize,
) -> (bool, usize, usize) {
    let Some(max) = max_items else {
        return (false, items_before_collapse, items_after_collapse);
    };

    if total <= max || max == 0 {
        return (false, items_before_collapse, items_after_collapse);
    }

    // Unless the user set an explicit sum >= max,
    // distribute the visible items to reach exactly `max`.
    let (before, after) = if items_before_collapse + items_after_collapse < max {
        let b = items_before_collapse.max(1);
        let a = items_after_collapse.max(max.saturating_sub(b));
        (b, a)
    } else {
        (items_before_collapse, items_after_collapse)
    };

    let should_collapse = total > (before + after);
    (should_collapse, before, after)
}

/// Breadcrumbs component for hierarchical navigation, wayfinding, and structured paths.
#[component]
pub fn Breadcrumbs(props: BreadcrumbsProps) -> Element {
    let mut internal_expanded = use_signal(|| false);
    let mut last_max_items = use_signal(|| props.max_items);

    // Detect `max_items` changes during render (issue #98) and re-collapse
    // the expanded path. The previous `use_effect` + `peek()` never re-ran
    // after mount, so changing `max_items` at runtime left an expanded
    // breadcrumb path open. Running this before `is_expanded` is computed
    // means the collapsed view shows up on the very next render.
    if *last_max_items.peek() != props.max_items {
        last_max_items.set(props.max_items);
        internal_expanded.set(false);
    }

    let is_expanded = match props.expanded {
        Some(s) => s(),
        None => internal_expanded(),
    };

    let mut set_expanded = move |val: bool| {
        if let Some(mut ext_sig) = props.expanded {
            ext_sig.set(val);
        } else {
            internal_expanded.set(val);
        }
        if let Some(ref handler) = props.on_toggle_expand {
            handler.call(val);
        }
    };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("breadcrumbs", &props.class);


    let render_separator = |idx: usize| -> Element {
        if let Some(ref custom_sep) = props.separator {
            rsx! {
                li { key: "sep-{idx}", class: "sd-breadcrumbs__separator", "aria-hidden": "true",
                    {custom_sep.clone()}
                }
            }
        } else if let Some(ref text) = props.separator_text {
            rsx! {
                li { key: "sep-{idx}", class: "sd-breadcrumbs__separator sd-breadcrumbs__separator--text", "aria-hidden": "true",
                    "{text}"
                }
            }
        } else {
            rsx! {
                li { key: "sep-{idx}", class: "sd-breadcrumbs__separator", "aria-hidden": "true",
                    Icon { kind: IconKind::ChevronRight, size: 12 }
                }
            }
        }
    };

    rsx! {
        nav {
            class: "sd-breadcrumbs {base_override} {class_modifiers} {props.class}",
            "aria-label": "Breadcrumb",
            ol { class: "sd-breadcrumbs__list",
                if let Some(ref items) = props.items {
                    {
                        let total = items.len();
                        let (can_collapse, before_count, after_count) = calculate_collapse_bounds(
                            total,
                            props.max_items,
                            props.items_before_collapse,
                            props.items_after_collapse,
                        );

                        if can_collapse && !is_expanded {
                            let head = &items[0..before_count.min(total)];
                            let tail_start = total.saturating_sub(after_count).max(head.len());
                            let tail = &items[tail_start..total];

                            rsx! {
                                for (idx, item) in head.iter().enumerate() {
                                    BreadcrumbItem {
                                        key: "item-head-{idx}",
                                        href: item.href.clone(),
                                        icon: item.icon.clone(),
                                        "{item.label}"
                                    }
                                    {render_separator(idx)}
                                }
                                li {
                                    class: "sd-breadcrumbs__ellipsis",
                                    button {
                                        r#type: "button",
                                        class: "sd-breadcrumbs__ellipsis-button",
                                        title: "{crate::locale::use_locale().show_full_path}",
                                        onclick: move |_| set_expanded(true),
                                        "..."
                                    }
                                }
                                {render_separator(head.len())}
                                for (idx, item) in tail.iter().enumerate() {
                                    {
                                        let is_last = idx + 1 == tail.len();
                                        rsx! {
                                            BreadcrumbItem {
                                                key: "item-tail-{idx}",
                                                href: if is_last { None } else { item.href.clone() },
                                                is_current: is_last,
                                                icon: item.icon.clone(),
                                                "{item.label}"
                                            }
                                            if !is_last {
                                                {render_separator(total - tail.len() + idx)}
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            rsx! {
                                for (idx, item) in items.iter().enumerate() {
                                    {
                                        let is_last = idx + 1 == total;
                                        rsx! {
                                            BreadcrumbItem {
                                                key: "item-{idx}",
                                                href: if is_last { None } else { item.href.clone() },
                                                is_current: is_last,
                                                icon: item.icon.clone(),
                                                "{item.label}"
                                            }
                                            if !is_last {
                                                {render_separator(idx)}
                                            }
                                        }
                                    }
                                }
                                if can_collapse && is_expanded {
                                    li {
                                        class: "sd-breadcrumbs__ellipsis",
                                        button {
                                            r#type: "button",
                                            class: "sd-breadcrumbs__ellipsis-button",
                                            title: "{crate::locale::use_locale().collapse_path}",
                                            onclick: move |_| set_expanded(false),
                                            "«"
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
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
    fn test_breadcrumb_data_builder() {
        let b = BreadcrumbData::new("Home").with_href("/");
        assert_eq!(b.label, "Home");
        assert_eq!(b.href, Some("/".to_string()));
    }

    #[test]
    fn test_collapse_bounds_with_max_3() {
        // 5 elementi con max_items = 3: deve collassare e mostrare 1 elemento in testa e 2 in coda (totale 3 visibili)
        let (should_collapse, before, after) = calculate_collapse_bounds(5, Some(3), 1, 1);
        assert!(should_collapse);
        assert_eq!(before, 1);
        assert_eq!(after, 2);
        assert_eq!(before + after, 3);
    }

    #[test]
    fn test_collapse_bounds_not_exceeding_max() {
        // 3 elementi con max_items = 3: non deve collassare
        let (should_collapse, _, _) = calculate_collapse_bounds(3, Some(3), 1, 1);
        assert!(!should_collapse);
    }

    #[test]
    fn test_collapse_bounds_custom_overrides() {
        // Utente definisce esplicitamente 2 in testa e 2 in coda con max_items = 4
        let (should_collapse, before, after) = calculate_collapse_bounds(6, Some(4), 2, 2);
        assert!(should_collapse);
        assert_eq!(before, 2);
        assert_eq!(after, 2);
    }
}
