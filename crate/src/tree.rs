use dioxus::prelude::*;

use shadow_icons::{Icon, IconKind, RenderSvgIcon, SvgIcon};

/// Data structure for a single node in the tree hierarchy.
#[derive(Clone, PartialEq, Debug)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    pub sublabel: Option<String>,
    pub badge: Option<String>,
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

/// Compute the roving tabindex for one `[role=treeitem]` (issue #302).
///
/// The APG TreeView pattern keeps exactly ONE tab stop per tree. When a
/// selection is active the tab stop lives on the selected item and nowhere
/// else; with no selection it stays on the initial tab stop (the first root).
/// Selection changes therefore move the stop to the selected item and clear
/// it from the previous one.
#[must_use]
fn tree_item_tabindex(is_tab_stop: bool, is_selected: bool, selection_active: bool) -> i32 {
    if is_selected || (!selection_active && is_tab_stop) {
        0
    } else {
        -1
    }
}

/// Delegated DOM eval (same style as the ArrowUp/ArrowDown handlers): move
/// focus from the current treeitem into its first child row. Used for APG
/// "ArrowRight on an expanded parent descends to the first child" (issue
/// #302). The first `[role=group]` descendant of a treeitem wrapper is its
/// own children group, and the first `[role=treeitem]` inside that group is
/// its first direct child (elements match before their descendants).
const TREE_DESCEND_FIRST_CHILD_JS: &str = "var a=document.activeElement,t=a&&a.closest('[role=treeitem]');if(t){var g=t.querySelector('[role=group]');if(g){var c=g.querySelector('[role=treeitem]');if(c)c.focus();}}";

/// Delegated DOM eval: move focus from the current treeitem to its nearest
/// ancestor treeitem. Used for APG "ArrowLeft on a leaf jumps to its parent"
/// (issue #302). Child rows nest inside their parent's `role=group`, so one
/// `closest` hop from the parent element lands on the ancestor row; root
/// rows have no ancestor treeitem and stay put.
const TREE_FOCUS_PARENT_JS: &str = "var a=document.activeElement,t=a&&a.closest('[role=treeitem]');if(t){var p=t.parentElement&&t.parentElement.closest('[role=treeitem]');if(p)p.focus();}";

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
    // Tracked reactively so a selection change re-renders every row and the
    // roving tabindex moves with it (issue #302).
    let selection_active = selected_id.is_some_and(|sig| sig().is_some());

    let node_class = tree_node_class(is_selected);
    let indent_style = tree_node_indent_style(level);
    let aria_expanded = tree_node_aria_expanded(has_children, is_expanded());

    rsx! {
        div {
            class: "sd-tree-node-wrapper",
            role: "treeitem",
            tabindex: tree_item_tabindex(is_tab_stop, is_selected, selection_active),
            aria_expanded: aria_expanded,
            aria_selected: if is_selected { "true" } else { "false" },
            onkeydown: {
                let id_key = node.id.clone();
                move |evt: KeyboardEvent| match evt.key() {
                    Key::ArrowRight if has_children => {
                        evt.stop_propagation();
                        if !is_expanded() {
                            is_expanded.set(true);
                        } else {
                            // APG: ArrowRight on an expanded parent descends
                            // focus to its first child (issue #302).
                            let _ = document::eval(TREE_DESCEND_FIRST_CHILD_JS);
                        }
                    }
                    Key::ArrowLeft if has_children && is_expanded() => {
                        evt.stop_propagation();
                        is_expanded.set(false);
                    }
                    Key::ArrowLeft => {
                        // APG: ArrowLeft on a leaf (or collapsed parent) jumps
                        // focus to the ancestor node (issue #302).
                        evt.stop_propagation();
                        let _ = document::eval(TREE_FOCUS_PARENT_JS);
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
                            let chevron_class = tree_node_chevron_class(is_expanded());
                            rsx! {
                                Icon {
                                    kind: IconKind::ChevronRight,
                                    size: 14,
                                    class: "{chevron_class}",
                                }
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

#[cfg(test)]
mod tests {
    use super::tree_item_tabindex;

    /// No selection active: the initial tab stop (first root) holds the only
    /// stop; every other row is out of the tab sequence.
    #[test]
    fn tab_stop_without_selection_stays_on_initial_stop() {
        assert_eq!(tree_item_tabindex(true, false, false), 0);
        assert_eq!(tree_item_tabindex(false, false, false), -1);
    }

    /// Selection active elsewhere: the old stop is cleared and only the
    /// selected row keeps tabindex=0 (issue #302 strict roving).
    #[test]
    fn selection_moves_tab_stop_off_previous_stop() {
        assert_eq!(tree_item_tabindex(true, false, true), -1);
        assert_eq!(tree_item_tabindex(false, true, true), 0);
    }

    /// Selecting the initial stop itself keeps exactly one stop.
    #[test]
    fn selected_initial_stop_is_still_single() {
        assert_eq!(tree_item_tabindex(true, true, true), 0);
    }
}
