//! Project view widget: a generic tree/navigation panel (issue #201).
//!
//! The panel renders an arbitrary tree of labelled rows — for example the
//! file/construct tree of an imported project — with expand/collapse and a
//! selection callback. The tree data is fully generic (`T`): this crate has
//! no Unfold or project-scanning dependency, so any consumer can feed it
//! any hierarchical data.
//!
//! The module splits into two layers:
//!
//! * **Pure tree adapter** ([`ProjectView`], [`ProjectNode`],
//!   [`TreeItemId`], [`FlatRow`]): an owned tree model with monotonic ids,
//!   expand/collapse state, selection state, and a [`flatten`](ProjectView::flatten)
//!   projection that yields the visible rows (collapsed subtrees are
//!   hidden). Everything here is headless and unit-tested.
//! * **Panel component** ([`ProjectViewPanel`]): a Dioxus component that
//!   renders [`flatten`](ProjectView::flatten) rows and reports row
//!   activation through the `on_select` callback.
//!
//! Library neutrality: the adapter has no consumer-specific semantics, the
//! component's only props are the tree and the selection callback, and the
//! emitted classes follow the `sd-` BEM convention styled by the shared
//! shadow-canvas stylesheet.

use dioxus::prelude::*;

/// Stable identifier of a tree node. Allocated monotonically, never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TreeItemId(pub u32);

/// One node of the project tree: a label, opaque payload `T`, expand state,
/// and children in insertion order.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ProjectNode<T> {
    /// Globally unique, monotonically allocated node id.
    pub id: TreeItemId,
    /// Display label rendered for this row; payload semantics stay with the caller.
    pub label: String,
    /// Caller-owned data attached to this node (file path, construct id, ...).
    pub data: T,
    /// Whether the subtree below this node is expanded; defaults to `false`.
    pub expanded: bool,
    /// Child nodes in insertion order.
    pub children: Vec<ProjectNode<T>>,
}

/// One visible row produced by [`ProjectView::flatten`].
///
/// Rows are returned depth-first in visible order; descendants of collapsed
/// nodes are omitted entirely.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatRow<'a, T> {
    /// The tree node this row renders.
    pub node: &'a ProjectNode<T>,
    /// Nesting depth from the root forest (top-level rows have depth 0).
    pub depth: usize,
    /// Whether this row is the currently selected one.
    pub selected: bool,
}

/// The project tree model: a forest of [`ProjectNode`] roots plus selection
/// state, generic over the payload type `T`.
///
/// Determinism contract mirrors the graph model: ids are allocated
/// monotonically and never reused, and every traversal yields insertion
/// order.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ProjectView<T> {
    roots: Vec<ProjectNode<T>>,
    next_id: u32,
    selected: Option<TreeItemId>,
}

impl<T> Default for ProjectView<T> {
    /// Empty forest, id counter at zero, no selection.
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            next_id: 0,
            selected: None,
        }
    }
}

impl<T> ProjectView<T> {
    /// Empty tree with the id counter at zero and no selection.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a top-level node with the given label and payload.
    /// Returns the new node id.
    pub fn add_root(&mut self, label: &str, data: T) -> TreeItemId {
        let id = self.alloc();
        self.roots.push(ProjectNode {
            id,
            label: label.to_string(),
            data,
            expanded: false,
            children: Vec::new(),
        });
        id
    }

    /// Adds a child node to an existing parent. Returns `None` when the
    /// parent does not exist; otherwise the new child id.
    pub fn add_child(
        &mut self,
        parent: TreeItemId,
        label: &str,
        data: T,
    ) -> Option<TreeItemId> {
        let id = self.alloc();
        let node = self.node_mut(parent)?;
        node.children.push(ProjectNode {
            id,
            label: label.to_string(),
            data,
            expanded: false,
            children: Vec::new(),
        });
        Some(id)
    }

    /// Removes a node together with its whole subtree. Returns `true` when
    /// a node was removed. Selection is cleared when the selected node was
    /// part of the removed subtree. Ids are never reused.
    pub fn remove(&mut self, id: TreeItemId) -> bool {
        if let Some(pos) = self.roots.iter().position(|n| n.id == id) {
            self.roots.remove(pos);
        } else {
            let removed = remove_recursive(&mut self.roots, id);
            if !removed {
                return false;
            }
        }
        if self.selected.is_some_and(|s| self.node(s).is_none()) {
            self.selected = None;
        }
        true
    }

    /// Node lookup by id across the whole forest.
    #[must_use]
    pub fn node(&self, id: TreeItemId) -> Option<&ProjectNode<T>> {
        self.roots.iter().find_map(|r| find_node(r, id))
    }

    /// Mutable node lookup by id across the whole forest.
    pub fn node_mut(&mut self, id: TreeItemId) -> Option<&mut ProjectNode<T>> {
        self.roots.iter_mut().find_map(|r| find_node_mut(r, id))
    }

    /// Payload lookup by id.
    #[must_use]
    pub fn data(&self, id: TreeItemId) -> Option<&T> {
        self.node(id).map(|n| &n.data)
    }

    /// Label lookup by id.
    #[must_use]
    pub fn label(&self, id: TreeItemId) -> Option<&str> {
        self.node(id).map(|n| n.label.as_str())
    }

    /// Sets the expand state of a node. Returns `true` when the node exists.
    pub fn set_expanded(&mut self, id: TreeItemId, expanded: bool) -> bool {
        match self.node_mut(id) {
            Some(node) => {
                node.expanded = expanded;
                true
            }
            None => false,
        }
    }

    /// Flips the expand state of a node. Returns `true` when the node exists.
    pub fn toggle_expanded(&mut self, id: TreeItemId) -> bool {
        match self.node_mut(id) {
            Some(node) => {
                node.expanded = !node.expanded;
                true
            }
            None => false,
        }
    }

    /// Sets the selected node; `None` clears the selection. Selecting an
    /// unknown id is ignored.
    pub fn select(&mut self, id: Option<TreeItemId>) {
        if id.is_none_or(|i| self.node(i).is_some()) {
            self.selected = id;
        }
    }

    /// Currently selected node id, if any.
    #[must_use]
    pub fn selected(&self) -> Option<TreeItemId> {
        self.selected
    }

    /// Visible rows, depth-first in insertion order. Descendants of
    /// collapsed nodes are omitted.
    #[must_use]
    pub fn flatten(&self) -> Vec<FlatRow<'_, T>> {
        let mut out = Vec::new();
        for root in &self.roots {
            flatten_node(root, 0, self.selected, &mut out);
        }
        out
    }

    /// Moves the selection to the next visible row; selects the first row
    /// when nothing is selected. Returns `true` when the selection moved.
    /// Stops at the last visible row.
    pub fn select_next(&mut self) -> bool {
        self.move_selection(1)
    }

    /// Moves the selection to the previous visible row; selects the last row
    /// when nothing is selected. Returns `true` when the selection moved.
    /// Stops at the first visible row.
    pub fn select_prev(&mut self) -> bool {
        self.move_selection(-1)
    }

    fn move_selection(&mut self, direction: i32) -> bool {
        let rows = self.flatten();
        if rows.is_empty() {
            return false;
        }
        let next = match self.selected.and_then(|s| {
            rows.iter()
                .position(|r| r.node.id == s && r.selected)
        }) {
            Some(pos) => {
                let target = pos as i32 + direction;
                if target < 0 || target >= rows.len() as i32 {
                    return false;
                }
                rows[target as usize].node.id
            }
            None => {
                if direction >= 0 {
                    rows[0].node.id
                } else {
                    rows[rows.len() - 1].node.id
                }
            }
        };
        self.selected = Some(next);
        true
    }

    fn alloc(&mut self) -> TreeItemId {
        let id = TreeItemId(self.next_id);
        self.next_id = self.next_id.wrapping_add(1);
        id
    }
}

fn find_node<T>(node: &ProjectNode<T>, id: TreeItemId) -> Option<&ProjectNode<T>> {
    if node.id == id {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|c| find_node(c, id))
}

fn find_node_mut<T>(node: &mut ProjectNode<T>, id: TreeItemId) -> Option<&mut ProjectNode<T>> {
    if node.id == id {
        return Some(node);
    }
    node.children
        .iter_mut()
        .find_map(|c| find_node_mut(c, id))
}

fn remove_recursive<T>(nodes: &mut Vec<ProjectNode<T>>, id: TreeItemId) -> bool {
    if let Some(pos) = nodes.iter().position(|n| n.id == id) {
        nodes.remove(pos);
        return true;
    }
    nodes
        .iter_mut()
        .any(|n| remove_recursive(&mut n.children, id))
}

fn flatten_node<'a, T>(
    node: &'a ProjectNode<T>,
    depth: usize,
    selected: Option<TreeItemId>,
    out: &mut Vec<FlatRow<'a, T>>,
) {
    out.push(FlatRow {
        node,
        depth,
        selected: selected == Some(node.id),
    });
    if node.expanded {
        for child in &node.children {
            flatten_node(child, depth + 1, selected, out);
        }
    }
}

/// Project view panel component: renders [`ProjectView::flatten`] rows with
/// expand/collapse chevrons and reports row activation through `on_select`.
///
/// The tree is generic over its payload `T`; the panel only ever displays
/// `label` text and forwards the activated node id to the callback, so the
/// consumer decides what a selection means. All styling comes from the
/// shared `sd-project-view` classes in the shadow-canvas stylesheet.
///
/// ```rust,ignore
/// let tree = Signal::from(ProjectView::new());
/// rsx! { ProjectViewPanel { tree, on_select: move |id: TreeItemId| log(id) } }
/// ```
#[component]
pub fn ProjectViewPanel<T>(
    /// Tree model to render; read reactively.
    tree: Signal<ProjectView<T>>,
    /// Selection callback fired with the activated row id.
    on_select: EventHandler<TreeItemId>,
) -> Element
where
    T: Clone + 'static,
{
    let snapshot = tree();
    let rows = snapshot.flatten();
    rsx! {
        div {
            class: "sd-project-view",
            role: "tree",
            for row in rows {
                {
                    let id = row.node.id;
                    let label = row.node.label.clone();
                    let depth = row.depth;
                    let selected = row.selected;
                    let expanded = row.node.expanded;
                    let has_children = !row.node.children.is_empty();
                    let glyph = if expanded { '\u{25be}' } else { '\u{25b8}' };
                    rsx! {
                        div {
                            key: "{id.0}",
                            class: if selected {
                                "sd-project-view__row sd-project-view__row--selected"
                            } else {
                                "sd-project-view__row"
                            },
                            role: "treeitem",
                            tabindex: "0",
                            "aria-selected": "{selected}",
                            "aria-expanded": if has_children { Some("{expanded}".to_string()) } else { None },
                            style: "padding-left: {depth * 16}px",
                            onclick: move |_| {
                                tree.write().select(Some(id));
                                on_select.call(id);
                            },
                            if has_children {
                                button {
                                    class: if expanded {
                                        "sd-project-view__chevron sd-project-view__chevron--open"
                                    } else {
                                        "sd-project-view__chevron"
                                    },
                                    r#type: "button",
                                    tabindex: "-1",
                                    "aria-label": if expanded { "Collapse" } else { "Expand" },
                                    onclick: move |ev: MouseEvent| {
                                        ev.stop_propagation();
                                        tree.write().toggle_expanded(id);
                                    },
                                    "{glyph}"
                                }
                            } else {
                                span { class: "sd-project-view__spacer" }
                            }
                            span { class: "sd-project-view__label", "{label}" }
                        }
                    }
                }
            }
        }
    }
}

impl<T> ProjectNode<T> {
    /// Whether this node has child nodes.
    #[must_use]
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A two-level fixture: crate -> (src -> main.rs, lib.rs), docs -> README.md
    fn fixture() -> (ProjectView<&'static str>, TreeItemId, TreeItemId, TreeItemId) {
        let mut t = ProjectView::new();
        let src = t.add_root("src", "src");
        t.set_expanded(src, true);
        let main_rs = t.add_child(src, "main.rs", "main.rs").unwrap();
        let lib_rs = t.add_child(src, "lib.rs", "lib.rs").unwrap();
        let docs = t.add_root("docs", "docs");
        t.add_child(docs, "README.md", "README.md").unwrap();
        (t, src, main_rs, lib_rs)
    }

    #[test]
    fn add_and_lookup_nodes() {
        let (t, src, main_rs, lib_rs) = fixture();
        assert_eq!(t.label(src), Some("src"));
        assert_eq!(t.data(main_rs), Some(&"main.rs"));
        assert_eq!(t.node(lib_rs).unwrap().children.len(), 0);
        assert!(t.node(src).unwrap().has_children());
        assert_eq!(t.node(TreeItemId(99)), None);
        assert_eq!(t.label(TreeItemId(99)), None);
        assert_eq!(t.data(TreeItemId(99)), None::<&&str>);
    }

    #[test]
    fn add_child_requires_existing_parent() {
        let mut t = ProjectView::new();
        assert!(t.add_child(TreeItemId(0), "x", ()).is_none());
        let root = t.add_root("root", ());
        assert!(t.add_child(root, "child", ()).is_some());
    }

    #[test]
    fn ids_are_monotonic_and_not_reused() {
        let mut t = ProjectView::<()>::new();
        let a = t.add_root("a", ());
        let b = t.add_root("b", ());
        let c = t.add_child(a, "c", ());
        assert!(b > a);
        assert!(c.unwrap() > b);
        t.remove(c.unwrap());
        let d = t.add_root("d", ());
        assert!(d > c.unwrap());
    }

    #[test]
    fn remove_cascades_subtree() {
        let (mut t, src, main_rs, lib_rs) = fixture();
        assert!(t.remove(src));
        assert!(t.node(src).is_none());
        assert!(t.node(main_rs).is_none());
        assert!(t.node(lib_rs).is_none());
        assert!(!t.remove(src));
        // Only the docs root survives.
        assert_eq!(t.roots.len(), 1);
    }

    #[test]
    fn removing_selected_subtree_clears_selection() {
        let (mut t, src, _main, _lib) = fixture();
        t.select(Some(_main));
        assert_eq!(t.selected(), Some(_main));
        t.remove(src);
        assert_eq!(t.selected(), None);
    }

    #[test]
    fn select_ignores_unknown_ids() {
        let (mut t, src, _main, _lib) = fixture();
        t.select(Some(src));
        t.select(Some(TreeItemId(99)));
        assert_eq!(t.selected(), Some(src));
        t.select(None);
        assert_eq!(t.selected(), None);
    }

    #[test]
    fn flatten_hides_collapsed_subtrees() {
        let (t, src, main_rs, lib_rs) = fixture();
        let docs = t.roots[1].id;
        // src expanded: src, main.rs, lib.rs, docs.
        let rows = t.flatten();
        let ids: Vec<TreeItemId> = rows.iter().map(|r| r.node.id).collect();
        assert_eq!(ids, vec![src, main_rs, lib_rs, docs]);
        let depths: Vec<usize> = rows.iter().map(|r| r.depth).collect();
        assert_eq!(depths, vec![0, 1, 1, 0]);
        // Collapse src: only roots remain visible.
        let mut collapsed = t.clone();
        collapsed.set_expanded(src, false);
        let rows = collapsed.flatten();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.depth == 0));
    }

    #[test]
    fn flatten_marks_selected_row() {
        let (mut t, src, main_rs, _lib) = fixture();
        t.select(Some(main_rs));
        let rows = t.flatten();
        let selected: Vec<TreeItemId> = rows
            .iter()
            .filter(|r| r.selected)
            .map(|r| r.node.id)
            .collect();
        assert_eq!(selected, vec![main_rs]);
        let row = rows.iter().find(|r| r.node.id == main_rs).unwrap();
        assert_eq!(row.depth, 1);
        // main.rs is a leaf: collapsed default, no children.
        assert!(!row.node.expanded);
        assert!(!row.node.has_children());
        let src_row = rows.iter().find(|r| r.node.id == src).unwrap();
        assert!(src_row.node.has_children());
        assert!(src_row.node.expanded);
    }

    #[test]
    fn keyboard_selection_walks_visible_rows() {
        let (mut t, src, main_rs, _lib_rs) = fixture();
        assert!(t.select_next());
        assert_eq!(t.selected(), Some(src));
        assert!(t.select_next());
        assert_eq!(t.selected(), Some(main_rs));
        assert!(t.select_prev());
        assert_eq!(t.selected(), Some(src));
        // Stop at boundaries.
        assert!(!t.select_prev());
        assert_eq!(t.selected(), Some(src));
        // Next from nothing selects the first row; prev from nothing the last.
        t.select(None);
        assert!(t.select_next());
        assert_eq!(t.selected(), Some(src));
        t.select(None);
        assert!(t.select_prev());
        let docs = t.roots[1].id;
        assert_eq!(t.selected(), Some(docs)); // last visible row in [src, main.rs, lib.rs, docs]
    }

    #[test]
    fn keyboard_selection_on_empty_tree_is_noop() {
        let mut t = ProjectView::<()>::new();
        assert!(!t.select_next());
        assert!(!t.select_prev());
        assert_eq!(t.selected(), None);
    }

    #[test]
    fn collapse_does_not_disturb_selection_of_hidden_nodes() {
        let (mut t, src, main_rs, _lib) = fixture();
        t.select(Some(main_rs));
        t.set_expanded(src, false);
        // Selection survives; the row is simply not visible.
        assert_eq!(t.selected(), Some(main_rs));
        assert!(t.flatten().iter().all(|r| !r.selected));
        // select_next skips hidden rows: from src next visible row is docs.
        let docs = t.roots[1].id;
        t.select(Some(src));
        t.select_next();
        assert_eq!(t.selected(), Some(docs));
    }

    #[test]
    fn default_is_empty_and_neutral() {
        let t = ProjectView::<()>::default();
        assert!(t.roots.is_empty());
        assert_eq!(t.selected(), None);
        assert!(t.flatten().is_empty());
        assert!(t.node(TreeItemId(0)).is_none());
    }
}
