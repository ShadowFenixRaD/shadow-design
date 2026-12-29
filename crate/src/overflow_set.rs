use dioxus::prelude::*;

use crate::dropdown::{Dropdown, DropdownItem, DropdownPlacement};
use shadow_icons::{Icon, IconKind};

/// Single action or button for the toolbar.
#[derive(Clone, PartialEq, Debug)]
pub struct ToolbarAction {
    pub id: String,
    pub label: String,
    pub icon: Option<IconKind>,
    pub shortcut: Option<String>,
    pub disabled: bool,
    pub danger: bool,
}

impl ToolbarAction {
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            disabled: false,
            danger: false,
        }
    }

    #[must_use]
    pub fn with_icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    #[must_use]
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn with_danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }
}

/// Builds the accessible tooltip for a toolbar action that declares a
/// shortcut: `label (shortcut)`, so keyboard users discover it without
/// relying on the rendered hint. Actions without a shortcut keep `None` —
/// zero-config actions render exactly the previous DOM (no title attribute).
#[must_use]
fn toolbar_item_title(label: &str, shortcut: &Option<String>) -> Option<String> {
    shortcut
        .as_ref()
        .map(|s| format!("{label} ({s})"))
}

/// Responsive toolbar that automatically moves excess actions into a dropdown.
///
/// Overflow is count-based, not measured: there is no resize observation, so
/// the toolbar cannot know whether actions physically fit. See the prop docs
/// for the exact placement rules (issue #94 doc-clarity finding).
#[component]
pub fn OverflowSet(
    /// Actions shown inline as buttons. When there are more than
    /// `max_visible` items, the items beyond the limit move into the overflow
    /// menu; otherwise all items render inline and no menu is shown for them.
    #[props(default)] items: Vec<ToolbarAction>,
    /// Actions that **always** go into the overflow menu, even when `items`
    /// alone would not overflow (issue #94: this was undocumented, and they
    /// never rendered inline). Use this for a permanent secondary menu; use
    /// `items` + `max_visible` for responsive overflow instead.
    #[props(default)] overflow_items: Vec<ToolbarAction>,
    /// How many `items` render inline before the rest move into the overflow
    /// menu. Defaults to `4`.
    #[props(default)] max_visible: Option<usize>,
    /// `title` tooltip of the overflow trigger button. Defaults to
    /// "More actions".
    #[props(default = "More actions".to_string())] overflow_button_label: String,
    #[props(default)] on_action: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let is_menu_open = use_signal(|| false);
    let limit = max_visible.unwrap_or(4);

    let (visible, excess) = if items.len() > limit {
        let (v, e) = items.split_at(limit);
        (v.to_vec(), e.to_vec())
    } else {
        (items, Vec::new())
    };

    let all_overflow: Vec<ToolbarAction> = excess
        .into_iter()
        .chain(overflow_items.into_iter())
        .collect();

    let has_overflow = !all_overflow.is_empty();

    rsx! {
        div { class: "sd-overflow-set flex items-center gap-1.5 p-1 rounded-xl bg-zinc-950/70 border border-white/[0.08] backdrop-blur-md shadow-sm {class}",
            // Azioni Visibili
            for act in visible {
                {
                    let action_id = act.id.clone();
                    let lbl = act.label.clone();
                    let icon_opt = act.icon;
                    let disabled = act.disabled;
                    let danger = act.danger;
                    let shortcut = act.shortcut.clone();
                    let title = toolbar_item_title(&lbl, &shortcut);
                    let btn_cls = if disabled {
                        "opacity-40 cursor-not-allowed text-zinc-500"
                    } else if danger {
                        "text-red-300 hover:text-white hover:bg-red-500/20 hover:border-red-500/30"
                    } else {
                        "text-zinc-300 hover:text-white hover:bg-white/[0.06] hover:border-white/[0.08]"
                    };

                    rsx! {
                        button {
                            key: "{action_id}",
                            r#type: "button",
                            disabled: disabled,
                            title: title,
                            class: "sd-overflow-set__item flex items-center gap-2 px-3 py-1.5 rounded-lg text-xs font-medium transition-all cursor-pointer border border-transparent {btn_cls}",
                            onclick: {
                                let aid = action_id.clone();
                                move |_| {
                                    if !disabled {
                                        if let Some(handler) = &on_action {
                                            handler.call(aid.clone());
                                        }
                                    }
                                }
                            },
                            if let Some(ik) = icon_opt {
                                Icon { kind: ik, size: 14 }
                            }
                            span { "{lbl}" }
                            if let Some(sc) = shortcut {
                                span { class: "sd-overflow-set__shortcut ml-1 text-[10px] font-mono text-zinc-500 select-none", "{sc}" }
                            }
                        }
                    }
                }
            }

            // Dropdown di Overflow
            if has_overflow {
                div { class: "ml-auto border-l border-white/[0.08] pl-1.5",
                    Dropdown {
                        is_open: is_menu_open,
                        placement: DropdownPlacement::BottomRight,
                        trigger: rsx! {
                            button {
                                r#type: "button",
                                class: "sd-overflow-set__more-btn flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium text-zinc-400 hover:text-white hover:bg-white/[0.06] transition-colors cursor-pointer",
                                title: "{overflow_button_label}",
                                Icon { kind: IconKind::MoreHorizontal, size: 16 }
                            }
                        },
                        for act in all_overflow {
                            {
                                let action_id = act.id.clone();
                                let lbl = act.label.clone();
                                let icon_opt = act.icon;
                                let disabled = act.disabled;
                                let danger = act.danger;
                                let shortcut = act.shortcut.clone();
                                let title = toolbar_item_title(&lbl, &shortcut);
                                rsx! {
                                    DropdownItem {
                                        key: "{action_id}",
                                        icon: icon_opt,
                                        disabled: disabled,
                                        danger: danger,
                                        title: title,
                                        onclick: {
                                            let aid = action_id.clone();
                                            move |_| {
                                                if let Some(h) = &on_action {
                                                    h.call(aid.clone());
                                                }
                                            }
                                        },
                                        span { "{lbl}" }
                                        if let Some(sc) = shortcut {
                                            span { class: "sd-overflow-set__shortcut ml-1 text-[10px] font-mono opacity-60 select-none", "{sc}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolbar_item_title_includes_shortcut_when_present() {
        let sc = Some("Ctrl+S".to_string());
        assert_eq!(
            toolbar_item_title("Save", &sc),
            Some("Save (Ctrl+S)".to_string())
        );
        // Without a shortcut there is no title attribute (zero-config DOM
        // stays identical to the previous behavior).
        assert_eq!(toolbar_item_title("Save", &None), None);
    }
}

/// Alias for a responsive toolbar (Microsoft Fluent UI pattern).
#[component]
pub fn ResponsiveToolbar(
    #[props(default)] items: Vec<ToolbarAction>,
    #[props(default)] overflow_items: Vec<ToolbarAction>,
    #[props(default)] max_visible: Option<usize>,
    #[props(default = "More actions".to_string())] overflow_button_label: String,
    #[props(default)] on_action: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        OverflowSet {
            items: items,
            overflow_items: overflow_items,
            max_visible: max_visible,
            overflow_button_label: overflow_button_label,
            on_action: on_action,
            class: class,
        }
    }
}
