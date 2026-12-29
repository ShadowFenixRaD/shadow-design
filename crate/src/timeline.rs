use dioxus::prelude::*;

/// Content alignment relative to the timeline axis.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimelineAlign {
    #[default]
    Left,
    Right,
}

impl TimelineAlign {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            Self::Left => "sd-timeline--align-left",
            Self::Right => "sd-timeline--align-right",
        }
    }
}

/// Visual style variant for the connecting line.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimelineLineVariant {
    #[default]
    Solid,
    Dashed,
}

impl TimelineLineVariant {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            Self::Solid => "sd-timeline--line-solid",
            Self::Dashed => "sd-timeline--line-dashed",
        }
    }
}

/// Operational state of the timeline marker (bullet).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimelineBulletState {
    #[default]
    Default,
    Active,
    Completed,
    Pending,
    Error,
}

impl TimelineBulletState {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            Self::Default => "sd-timeline-item--state-default",
            Self::Active => "sd-timeline-item--state-active",
            Self::Completed => "sd-timeline-item--state-completed",
            Self::Pending => "sd-timeline-item--state-pending",
            Self::Error => "sd-timeline-item--state-error",
        }
    }
}

/// Shared timeline context provided by the parent component.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TimelineContext {
    pub active: usize,
    pub align: TimelineAlign,
    pub bullet_size: u32,
    pub line_width: u32,
    pub line_variant: TimelineLineVariant,
}

impl Default for TimelineContext {
    fn default() -> Self {
        Self {
            active: 0,
            align: TimelineAlign::Left,
            bullet_size: 24,
            line_width: 2,
            line_variant: TimelineLineVariant::Solid,
        }
    }
}

/// Builds the root inline style carrying the connecting-line width as a CSS
/// custom property consumed by `scss/components/_timeline.scss`.
/// Zero-config (`line_width = 2`) matches the previous hard-coded stylesheet
/// value, so behavior is unchanged unless the prop is overridden.
#[must_use]
fn timeline_root_style(line_width: u32) -> String {
    format!("--sd-timeline-line-width: {line_width}px;")
}

/// Resolves the visual state of a [`TimelineItem`]: an explicit `state`
/// prop always wins; otherwise an item whose `index` matches the group's
/// `active` index renders as [`TimelineBulletState::Active`]; otherwise
/// [`TimelineBulletState::Default`]. Items without an `index` are never
/// auto-highlighted (zero-config behavior preserved).
#[must_use]
fn resolve_item_state(
    explicit_state: Option<TimelineBulletState>,
    index: Option<usize>,
    active: usize,
) -> TimelineBulletState {
    explicit_state.unwrap_or(if index.is_some_and(|i| i == active) {
        TimelineBulletState::Active
    } else {
        TimelineBulletState::Default
    })
}

/// Timeline component: visual timeline for tracking events, transaction history, or delivery statuses.
///
/// `active` selects which item is highlighted; [`TimelineItem`] reads it when
/// given a matching `index` prop. `line_width` sets the connecting-line width
/// in pixels (default `2`, the previous hard-coded value).
#[component]
pub fn Timeline(
    /// Index of the item highlighted as active (consumed by [`TimelineItem`] `index` props).
    #[props(default)] active: usize,
    #[props(default)] align: TimelineAlign,
    #[props(default = 24)] bullet_size: u32,
    /// Connecting-line width in pixels (default 2).
    #[props(default = 2)] line_width: u32,
    #[props(default)] line_variant: TimelineLineVariant,
    #[props(default)] class: String,
    #[props(default)] id: Option<String>,
    children: Element,
) -> Element {
    let align_class = align.scss_class();
    let line_class = line_variant.scss_class();

    let (base_override, class_modifiers) = crate::util::resolve_component_base_and_modifiers("timeline", &class);

    let combined_class = format!(
        "sd-timeline {align_class} {line_class} {base_override} {class_modifiers} {class}"
    );

    provide_context(TimelineContext {
        active,
        align,
        bullet_size,
        line_width,
        line_variant,
    });

    let root_style = timeline_root_style(line_width);

    rsx! {
        div {
            class: "{combined_class}",
            id: id,
            role: "list",
            style: "{root_style}",
            {children}
        }
    }
}

/// Singolo evento o voce all'interno di una `Timeline`.
///
/// # Panics
/// Panics if used outside a [`Timeline`] ancestor: the item reads its layout
/// from the `TimelineContext` provided by `Timeline` via `use_context`. This
/// mirrors the library's panicking-hook convention (cf.
/// [`crate::notification::use_notification`]); wrap standalone usage in a
/// [`Timeline`] to avoid the panic.
#[component]
pub fn TimelineItem(
    #[props(default)] title: Option<String>,
    #[props(default)] time: Option<String>,
    #[props(default)] bullet: Option<Element>,
    /// Position of this item within the parent [`Timeline`]. When it matches
    /// the group's `active` index and no explicit `state` is given, the item
    /// renders with the active highlight and `aria-current="step"`.
    #[props(default)] index: Option<usize>,
    #[props(default)] state: Option<TimelineBulletState>,
    #[props(default)] line_variant: Option<TimelineLineVariant>,
    #[props(default)] class: String,
    #[props(default)] id: Option<String>,
    children: Element,
) -> Element {
    let ctx = use_context::<TimelineContext>();

    let is_active_item = index.is_some_and(|i| i == ctx.active);
    let effective_state = resolve_item_state(state, index, ctx.active);
    let state_class = effective_state.scss_class();
    let effective_line = line_variant.unwrap_or(ctx.line_variant);
    let line_class = effective_line.scss_class();

    let (base_override, class_modifiers) = crate::util::resolve_component_base_and_modifiers("timeline_item", &class);

    let combined_class = format!(
        "sd-timeline-item {state_class} {line_class} {base_override} {class_modifiers} {class}"
    );

    let b_size = ctx.bullet_size;

    rsx! {
        div {
            class: "{combined_class}",
            id: id,
            role: "listitem",
            aria_current: if is_active_item { Some("step") } else { None },
            // Linea connettiva
            div {
                class: "sd-timeline-item__line",
                style: "left: {b_size / 2}px;",
                aria_hidden: "true",
            }
            // Circular bullet with optional icon
            div {
                class: "sd-timeline-item__bullet",
                style: "width: {b_size}px; height: {b_size}px; min-width: {b_size}px;",
                aria_hidden: "true",
                if let Some(b) = bullet {
                    {b}
                } else {
                    span { class: "sd-timeline-item__dot" }
                }
            }
            // Corpo informativo (intestazione, timestamp, contenuto)
            div {
                class: "sd-timeline-item__body",
                if title.is_some() || time.is_some() {
                    div {
                        class: "sd-timeline-item__header",
                        if let Some(t) = title {
                            span { class: "sd-timeline-item__title", "{t}" }
                        }
                        if let Some(tm) = time {
                            span { class: "sd-timeline-item__time", "{tm}" }
                        }
                    }
                }
                div {
                    class: "sd-timeline-item__content",
                    {children}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_root_style_defaults_to_two_px() {
        // Zero-config reproduces the previous hard-coded 2px stylesheet value.
        assert_eq!(timeline_root_style(2), "--sd-timeline-line-width: 2px;");
        assert_eq!(timeline_root_style(4), "--sd-timeline-line-width: 4px;");
    }

    #[test]
    fn resolve_item_state_explicit_state_wins() {
        assert_eq!(
            resolve_item_state(
                Some(TimelineBulletState::Completed),
                Some(1),
                1
            ),
            TimelineBulletState::Completed
        );
    }

    #[test]
    fn resolve_item_state_index_matches_active() {
        assert_eq!(
            resolve_item_state(None, Some(2), 2),
            TimelineBulletState::Active
        );
        assert_eq!(
            resolve_item_state(None, Some(0), 2),
            TimelineBulletState::Default
        );
    }

    #[test]
    fn resolve_item_state_without_index_never_auto_highlights() {
        // Zero-config: items without an index prop are never auto-activated,
        // even when the group carries the default active = 0.
        assert_eq!(
            resolve_item_state(None, None, 0),
            TimelineBulletState::Default
        );
    }
}
