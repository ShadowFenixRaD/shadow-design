use std::collections::HashMap;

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

/// Compute the roving tabindex for one `[role=treeitem]` (issue #302,
/// non-rendered-selection fallback in issue #333).
///
/// The APG TreeView pattern keeps exactly ONE tab stop per tree. While the
/// selection is active AND rendered the tab stop lives on the selected item
/// and nowhere else; with no selection — or with a selection that points at
/// a node which is not currently rendered (a collapsed ancestor, or an id
/// filtered out of the data) — it stays on the initial tab stop (the first
/// root). The fallback keeps the tree keyboard-reachable in states where the
/// selected row does not exist in the DOM, preserving the exactly-one-stop
/// invariant either way.
#[must_use]
fn tree_item_tabindex(
    is_tab_stop: bool,
    is_selected: bool,
    selection_active: bool,
    selection_rendered: bool,
) -> i32 {
    // Strict roving only applies while the selected row actually renders;
    // an active-but-unrendered selection falls back to the initial stop.
    let strict_selection = selection_active && selection_rendered;
    if is_selected || (!strict_selection && is_tab_stop) {
        0
    } else {
        -1
    }
}

/// Seed the expansion-state map from each node's `default_expanded` flag,
/// recursively (issue #333). Node ids are unique across the tree — the same
/// invariant the row keys already rely on.
#[must_use]
fn collect_default_expanded(nodes: &[TreeNode]) -> HashMap<String, bool> {
    fn walk(nodes: &[TreeNode], out: &mut HashMap<String, bool>) {
        for node in nodes {
            out.insert(node.id.clone(), node.default_expanded);
            walk(&node.children, out);
        }
    }
    let mut map = HashMap::new();
    walk(nodes, &mut map);
    map
}

/// True when `target` exists in the tree AND is currently rendered, i.e. its
/// ancestors are all expanded (issue #333). A target id missing from the
/// data entirely (filtered out) reports false, as does a target hidden under
/// a collapsed ancestor.
#[must_use]
fn selection_is_rendered(
    nodes: &[TreeNode],
    target: Option<&str>,
    expanded: &HashMap<String, bool>,
) -> bool {
    let Some(target) = target else {
        return false;
    };
    nodes
        .iter()
        .any(|node| node_subtree_has_rendered(node, target, expanded))
}

#[must_use]
fn node_subtree_has_rendered(
    node: &TreeNode,
    target: &str,
    expanded: &HashMap<String, bool>,
) -> bool {
    if node.id == target {
        return true;
    }
    // Entries missing from the map (nodes added after mount) fall back to
    // the node's own default, mirroring the rows' expansion read.
    let is_expanded = expanded
        .get(&node.id)
        .copied()
        .unwrap_or(node.default_expanded);
    !node.children.is_empty()
        && is_expanded
        && node
            .children
            .iter()
            .any(|child| node_subtree_has_rendered(child, target, expanded))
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
    expanded_map: Signal<HashMap<String, bool>>,
    selected_id: Option<Signal<Option<String>>>,
    on_select: Option<EventHandler<String>>,
    selection_rendered: bool,
) -> Element {
    // Expansion state lives in TreeView's shared map (issue #333) so the tree
    // itself can tell whether the selected node is currently rendered and
    // seat the fallback tab stop on the first root when it is not. Entries
    // missing from the map (nodes added after mount) fall back to this node's
    // own default.
    let node_default_expanded = node.default_expanded;
    let is_expanded = expanded_map
        .read()
        .get(&node.id)
        .copied()
        .unwrap_or(node_default_expanded);
    let has_children = !node.children.is_empty();

    let node_id = node.id.clone();
    let is_selected = selected_id.is_some_and(|sig| sig().as_deref() == Some(&node_id));
    // Tracked reactively so a selection change re-renders every row and the
    // roving tabindex moves with it (issue #302).
    let selection_active = selected_id.is_some_and(|sig| sig().is_some());

    let node_class = tree_node_class(is_selected);
    let indent_style = tree_node_indent_style(level);
    let aria_expanded = tree_node_aria_expanded(has_children, is_expanded);

    rsx! {
        div {
            class: "sd-tree-node-wrapper",
            role: "treeitem",
            tabindex: tree_item_tabindex(
                is_tab_stop,
                is_selected,
                selection_active,
                selection_rendered,
            ),
            aria_expanded: aria_expanded,
            aria_selected: if is_selected { "true" } else { "false" },
            onkeydown: {
                let id_key = node.id.clone();
                move |evt: KeyboardEvent| match evt.key() {
                    Key::ArrowRight if has_children => {
                        evt.stop_propagation();
                        if !is_expanded {
                            let mut map = expanded_map.write();
                            map.insert(id_key.clone(), true);
                        } else {
                            // APG: ArrowRight on an expanded parent descends
                            // focus to its first child (issue #302).
                            let _ = document::eval(TREE_DESCEND_FIRST_CHILD_JS);
                        }
                    }
                    Key::ArrowLeft if has_children && is_expanded => {
                        evt.stop_propagation();
                        let mut map = expanded_map.write();
                        map.insert(id_key.clone(), false);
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
                        onclick: {
                            let toggle_id = node.id.clone();
                            move |evt| {
                                evt.stop_propagation();
                                let mut map = expanded_map.write();
                                let current = map
                                    .get(&toggle_id)
                                    .copied()
                                    .unwrap_or(node_default_expanded);
                                map.insert(toggle_id.clone(), !current);
                            }
                        },
                        {
                            let chevron_class = tree_node_chevron_class(is_expanded);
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
            if has_children && is_expanded {
                div {
                    role: "group",
                    class: "sd-tree-node__children",
                    for child in node.children {
                        TreeNodeRow {
                            key: "{child.id}",
                            node: child,
                            level: level + 1,
                            is_tab_stop: false,
                            expanded_map: expanded_map,
                            selected_id: selected_id,
                            on_select: on_select,
                            selection_rendered: selection_rendered,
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

    // Expansion state is owned here (issue #333): rows read/write their entry
    // in this shared map so the TreeView can compute below whether the
    // selected node is currently rendered.
    let expanded_map = use_signal(|| collect_default_expanded(&nodes));

    // Issue #333 fallback: strict roving keeps the only tab stop on the
    // selected row, but when the selection points at a node that is not
    // rendered (collapsed ancestor, or an id filtered out of `nodes`) no
    // rendered treeitem would carry tabindex=0 and the tree lost its single
    // keyboard entry point. Report "not rendered" in that state so the rows
    // seat the initial stop (first root) instead — exactly one stop either way.
    let selection_rendered = selected_id.is_some_and(|sig| {
        let map = expanded_map.read();
        sig()
            .as_deref()
            .is_some_and(|sel| selection_is_rendered(&nodes, Some(sel), &map))
    });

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
                    expanded_map: expanded_map,
                    selected_id: selected_id,
                    on_select: on_select,
                    selection_rendered: selection_rendered,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{collect_default_expanded, selection_is_rendered, tree_item_tabindex};
    use super::TreeNode;

    /// No selection active: the initial tab stop (first root) holds the only
    /// stop; every other row is out of the tab sequence.
    #[test]
    fn tab_stop_without_selection_stays_on_initial_stop() {
        assert_eq!(tree_item_tabindex(true, false, false, false), 0);
        assert_eq!(tree_item_tabindex(false, false, false, false), -1);
    }

    /// Selection active and rendered elsewhere: the old stop is cleared and
    /// only the selected row keeps tabindex=0 (issue #302 strict roving).
    #[test]
    fn selection_moves_tab_stop_off_previous_stop() {
        assert_eq!(tree_item_tabindex(true, false, true, true), -1);
        assert_eq!(tree_item_tabindex(false, true, true, true), 0);
    }

    /// Selecting the initial stop itself keeps exactly one stop.
    #[test]
    fn selected_initial_stop_is_still_single() {
        assert_eq!(tree_item_tabindex(true, true, true, true), 0);
    }

    /// Issue #333: an active selection that is NOT rendered must fall back to
    /// the initial stop (first root) instead of leaving zero tab stops — and
    /// still exactly one.
    #[test]
    fn non_rendered_selection_falls_back_to_initial_stop() {
        // First root keeps the fallback stop; every other row stays out.
        assert_eq!(tree_item_tabindex(true, false, true, false), 0);
        assert_eq!(tree_item_tabindex(false, false, true, false), -1);
    }

    /// The renderability probe behind the fallback: collapsed ancestors hide
    /// their subtrees, unknown (filtered-out) ids are never rendered, and an
    /// expanded tree renders everything it contains.
    #[test]
    fn selection_renderability_tracks_collapse_and_filtering() {
        let nodes = vec![
            TreeNode::new("r1", "Root one").with_children(vec![TreeNode::new("c1", "Child one")]),
            TreeNode::new("r2", "Root two"),
        ];

        // Fully expanded (defaults): every contained id renders.
        let all_open = collect_default_expanded(&nodes);
        assert!(selection_is_rendered(&nodes, Some("c1"), &all_open));
        assert!(selection_is_rendered(&nodes, Some("r2"), &all_open));

        // Collapsing r1 hides its child subtree but not the other root.
        let mut collapsed = all_open.clone();
        collapsed.insert("r1".to_string(), false);
        assert!(!selection_is_rendered(&nodes, Some("c1"), &collapsed));
        assert!(selection_is_rendered(&nodes, Some("r2"), &collapsed));

        // Filtered out: an id absent from the data never renders.
        assert!(!selection_is_rendered(&nodes, Some("ghost"), &all_open));

        // No selection at all is never "rendered".
        assert!(!selection_is_rendered(&nodes, None, &all_open));

        // A missing map entry (node added after mount) falls back to the
        // node's own default_expanded flag.
        let empty: HashMap<String, bool> = HashMap::new();
        assert!(selection_is_rendered(&nodes, Some("c1"), &empty));
    }
}
