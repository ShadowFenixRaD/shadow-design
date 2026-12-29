use dioxus::prelude::*;

/// Geometric shape of the Skeleton placeholder.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum SkeletonShape {
    Circle,
    Rectangle,
    #[default]
    Text,
}

impl SkeletonShape {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            SkeletonShape::Circle => "sd-skeleton--circle",
            SkeletonShape::Rectangle => "sd-skeleton--rectangle",
            SkeletonShape::Text => "sd-skeleton--text",
        }
    }
}

#[must_use]
fn build_skeleton_style(width: Option<&str>, height: Option<&str>) -> String {
    match (width, height) {
        (Some(w), Some(h)) => format!("width: {w}; height: {h};"),
        (Some(w), None) => format!("width: {w};"),
        (None, Some(h)) => format!("height: {h};"),
        (None, None) => String::new(),
    }
}

#[must_use]
fn line_skeleton_style(
    idx: usize,
    count: usize,
    has_explicit_width: bool,
    base_style: &str,
) -> String {
    if idx + 1 == count && !has_explicit_width {
        "width: 70%;".to_string()
    } else {
        base_style.to_string()
    }
}

#[must_use]
fn build_skeleton_class(
    shape: SkeletonShape,
    animate: bool,
    base_override: &str,
    class_modifiers: &str,
    extra_class: &str,
) -> String {
    let shape_class = shape.scss_class();
    let anim_class = if animate { "sd-skeleton--animated" } else { "" };
    format!(
        "sd-skeleton {shape_class} {anim_class} {base_override} {class_modifiers} {extra_class}"
    )
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ")
}

#[must_use]
fn build_skeleton_group_class(extra_class: &str) -> String {
    format!("sd-skeleton-group {extra_class}")
        .trim()
        .to_string()
}

/// Skeleton component for showing animated placeholders while loading data, messages, or peers.
#[component]
pub fn Skeleton(
    #[props(default)] width: Option<String>,
    #[props(default)] height: Option<String>,
    #[props(default)] shape: SkeletonShape,
    #[props(default = true)] animate: bool,
    #[props(default = 1)] count: usize,
    #[props(default)] class: String,
) -> Element {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("skeleton", &class);
    let custom_style = build_skeleton_style(width.as_deref(), height.as_deref());
    let has_explicit_width = width.is_some();

    if count > 1 && shape == SkeletonShape::Text {
        let group_class = build_skeleton_group_class(&class);
        let item_class = build_skeleton_class(shape, animate, &base_override, &class_modifiers, "");
        rsx! {
            div {
                class: "{group_class}",
                for idx in 0..count {
                    {
                        let line_style =
                            line_skeleton_style(idx, count, has_explicit_width, &custom_style);
                        rsx! {
                            div {
                                key: "{idx}",
                                class: "{item_class}",
                                style: "{line_style}",
                                aria_hidden: "true",
                            }
                        }
                    }
                }
            }
        }
    } else {
        let single_class =
            build_skeleton_class(shape, animate, &base_override, &class_modifiers, &class);
        rsx! {
            div {
                class: "{single_class}",
                style: "{custom_style}",
                aria_hidden: "true",
            }
        }
    }
}
