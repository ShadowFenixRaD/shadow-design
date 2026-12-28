use dioxus::prelude::*;

#[cfg(feature = "icon")]
use shadow_icons::{Icon, IconKind, RenderSvgIcon, SvgIcon};

/// Data structure for a single node in the tree hierarchy.
#[derive(Clone, PartialEq, Debug)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    pub sublabel: Option<String>,
    pub badge: Option<String>,
    #[cfg(feature = "icon")]
    pub icon: Option<SvgIcon>,
    pub children: Vec<TreeNode>,
    pub default_expanded: bool,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new_inner(id.into(), label.into())
    }

    fn new_inner(id: String, label: String) -> Self {
        Self {
            id,
            label,
            sublabel: None,
            badge: None,
            #[cfg(feature = "icon")]
            icon: None,
            children: Vec::new(),
            default_expanded: true,
        }
    }

    #[must_use]
    pub fn with_sublabel(self, sublabel: impl Into<String>) -> Self {
        self.with_sublabel_inner(sublabel.into())
    }

    fn with_sublabel_inner(mut self, sublabel: String) -> Self {
        self.sublabel = Some(sublabel);
        self
    }

    #[must_use]
    pub fn with_badge(self, badge: impl Into<String>) -> Self {
        self.with_badge_inner(badge.into())
    }

    fn with_badge_inner(mut self, badge: String) -> Self {
        self.badge = Some(badge);
        self
    }

    #[cfg(feature = "icon")]
    #[must_use]
    pub fn with_icon(mut self, icon: SvgIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn with_children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }

    #[must_use]
    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }
}

#[must_use]
fn tree_view_class(base_override: &str, class_modifiers: &str, extra_class: &str) -> String {
    format!("sd-tree-view {base_override} {class_modifiers} {extra_class}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
fn tree_node_class(is_selected: bool) -> &'static str {
    if is_selected {
        "sd-tree-node sd-tree-node--selected"
    } else {
        "sd-tree-node"
    }
}

#[must_use]
fn tree_node_chevron_class(is_expanded: bool) -> &'static str {
    if is_expanded {
        "sd-tree-node__chevron sd-tree-node__chevron--open"
    } else {
        "sd-tree-node__chevron"
    }
}

#[must_use]
fn tree_node_indent_style(level: usize) -> String {
    format!("padding-left: {}px;", level * 18)
}

#[must_use]
fn tree_node_aria_expanded(has_children: bool, is_expanded: bool) -> Option<&'static str> {
    if has_children {
        Some(if is_expanded { "true" } else { "false" })
    } else {
        None
    }
}

/// Recursive component for rendering a tree node.
#[component]
fn TreeNodeRow(
    node: TreeNode,
    level: usize,
    is_tab_stop: bool,
    selected_id: Option<Signal<Option<String>>>,
    on_select: Option<EventHandler<String>>,
) -> Element {
    let mut is_expanded = use_signal(|| node.default_expanded);
    let has_children = !node.children.is_empty();

    let node_id = node.id.clone();
    let is_selected = selected_id.is_some_and(|sig| sig().as_deref() == Some(&node_id));

    let node_class = tree_node_class(is_selected);
    let indent_style = tree_node_indent_style(level);
    let aria_expanded = tree_node_aria_expanded(has_children, is_expanded());

    rsx! {
        div {
            class: "sd-tree-node-wrapper",
            role: "treeitem",
            tabindex: if is_tab_stop || is_selected { 0 } else { -1 },
            aria_expanded: aria_expanded,
            aria_selected: if is_selected { "true" } else { "false" },
            onkeydown: {
                let id_key = node.id.clone();
                move |evt: KeyboardEvent| match evt.key() {
                    Key::ArrowRight if has_children && !is_expanded() => {
                        evt.stop_propagation();
                        is_expanded.set(true);
                    }
                    Key::ArrowLeft if has_children && is_expanded() => {
                        evt.stop_propagation();
                        is_expanded.set(false);
                    }
                    Key::Enter => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        if let Some(mut sig) = selected_id {
                            *sig.write() = Some(id_key.clone());
                        }
                        if let Some(handler) = &on_select {
                            handler.call(id_key.clone());
                        }
                    }
                    Key::Character(ref c) if c == " " => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        if let Some(mut sig) = selected_id {
                            *sig.write() = Some(id_key.clone());
                        }
                        if let Some(handler) = &on_select {
                            handler.call(id_key.clone());
                        }
                    }
                    Key::ArrowDown => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        let _ = document::eval("var a=document.activeElement,t=a&&a.closest('[role=tree]');if(t){var l=[...t.querySelectorAll('[role=treeitem]')],i=l.indexOf(a);if(i>=0&&i+1<l.length)l[i+1].focus();}");
                    }
                    Key::ArrowUp => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        let _ = document::eval("var a=document.activeElement,t=a&&a.closest('[role=tree]');if(t){var l=[...t.querySelectorAll('[role=treeitem]')],i=l.indexOf(a);if(i>0)l[i-1].focus();}");
                    }
                    Key::Home => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        let _ = document::eval("var a=document.activeElement,t=a&&a.closest('[role=tree]');if(t){var l=t.querySelectorAll('[role=treeitem]');if(l.length)l[0].focus();}");
                    }
                    Key::End => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        let _ = document::eval("var a=document.activeElement,t=a&&a.closest('[role=tree]');if(t){var l=t.querySelectorAll('[role=treeitem]');if(l.length)l[l.length-1].focus();}");
                    }
                    _ => {}
                }
            },

            div {
                class: "{node_class}",
                style: "{indent_style}",
                onclick: {
                    let id_click = node.id.clone();
                    move |_| {
                        if let Some(mut sig) = selected_id {
                            *sig.write() = Some(id_click.clone());
                        }
                        if let Some(handler) = &on_select {
                            handler.call(id_click.clone());
                        }
                    }
                },

                // Chevron button to expand if it has children
                if has_children {
                    button {
                        r#type: "button",
                        class: "sd-tree-node__toggle",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            let current = is_expanded();
                            *is_expanded.write() = !current;
                        },
                        {
                            #[cfg(feature = "icon")]
                            {
                                let chevron_class = tree_node_chevron_class(is_expanded());
                                rsx! {
                                    Icon {
                                        kind: IconKind::ChevronRight,
                                        size: 14,
                                        class: "{chevron_class}",
                                    }
                                }
                            }
                            #[cfg(not(feature = "icon"))]
                            {
                                let _ = tree_node_chevron_class(is_expanded());
                                rsx! {}
                            }
                        }
                    }
                } else {
                    span { class: "sd-tree-node__toggle-spacer" }
                }

                // Node icon
                if let Some(custom_icon) = &node.icon {
                    RenderSvgIcon {
                        icon: custom_icon.clone(),
                        size: 16,
                        class: "sd-tree-node__icon".to_string(),
                    }
                }

                // Primary text and sublabel
                div {
                    class: "sd-tree-node__content",
                    span { class: "sd-tree-node__label", "{node.label}" }
                    if let Some(sub) = &node.sublabel {
                        span { class: "sd-tree-node__sublabel", "{sub}" }
                    }
                }

                // Optional badge
                if let Some(b) = &node.badge {
                    span { class: "sd-tree-node__badge", "{b}" }
                }
            }

            // Recursive children if expanded. The wrapper carries
            // role="group" so assistive tech keeps the APG TreeView
            // hierarchy treeitem > group (issue #91).
            if has_children && is_expanded() {
                div {
                    role: "group",
                    class: "sd-tree-node__children",
                    for child in node.children {
                        TreeNodeRow {
                            key: "{child.id}",
                            node: child,
                            level: level + 1,
                            is_tab_stop: false,
                            selected_id: selected_id,
                            on_select: on_select,
                        }
                    }
                }
            }
        }
    }
}

/// TreeView component for representing mesh network topologies, directory trees, and complex hierarchies.
#[component]
pub fn TreeView(
    #[props(default)] nodes: Vec<TreeNode>,
    #[props(default)] selected_id: Option<Signal<Option<String>>>,
    #[props(default)] on_select: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("tree_view", &class);
    let root_class = tree_view_class(&base_override, &class_modifiers, &class);

    rsx! {
        div {
            class: "{root_class}",
            role: "tree",

            for (idx, node) in nodes.into_iter().enumerate() {
                TreeNodeRow {
                    key: "{node.id}",
                    node: node,
                    level: 0,
                    is_tab_stop: idx == 0,
                    selected_id: selected_id,
                    on_select: on_select,
                }
            }
        }
    }
}
