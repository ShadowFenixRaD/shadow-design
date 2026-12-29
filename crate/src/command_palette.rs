use crate::typography::Kbd;
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};
use std::sync::{Arc, Mutex};

/// Represents a single action inside [`CommandPalette`].
#[derive(Clone, PartialEq, Debug)]
pub struct CommandAction {
    /// Unique identifier for the action.
    pub id: String,
    /// Visible title of the action.
    pub title: String,
    /// Optional description or secondary context.
    pub description: Option<String>,
    /// Grouping category (e.g., "Navigation", "System", "Themes").
    pub category: Option<String>,
    /// Associated keyboard shortcut displayed as a Kbd badge (e.g., "Ctrl+P").
    pub shortcut: Option<String>,
    /// Associated icon.
    pub icon: Option<IconKind>,
    /// Additional keywords for fuzzy search.
    pub keywords: Vec<String>,
}

impl CommandAction {
    /// Creates a new action with the minimum required parameters.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self::new_inner(id.into(), title.into())
    }

    fn new_inner(id: String, title: String) -> Self {
        Self {
            id,
            title,
            description: None,
            category: None,
            shortcut: None,
            icon: None,
            keywords: Vec::new(),
        }
    }

    /// Sets the secondary description.
    #[must_use]
    pub fn with_description(self, desc: impl Into<String>) -> Self {
        self.with_description_inner(desc.into())
    }

    fn with_description_inner(mut self, desc: String) -> Self {
        self.description = Some(desc);
        self
    }

    /// Sets the grouping category.
    #[must_use]
    pub fn with_category(self, cat: impl Into<String>) -> Self {
        self.with_category_inner(cat.into())
    }

    fn with_category_inner(mut self, cat: String) -> Self {
        self.category = Some(cat);
        self
    }

    /// Sets the keyboard shortcut.
    #[must_use]
    pub fn with_shortcut(self, sc: impl Into<String>) -> Self {
        self.with_shortcut_inner(sc.into())
    }

    fn with_shortcut_inner(mut self, sc: String) -> Self {
        self.shortcut = Some(sc);
        self
    }

    /// Sets the graphic icon.
    #[must_use]
    pub fn with_icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds keywords for search.
    #[must_use]
    pub fn with_keywords(self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let collected: Vec<String> = keywords.into_iter().map(Into::into).collect();
        self.with_keywords_inner(collected)
    }

    fn with_keywords_inner(mut self, keywords: Vec<String>) -> Self {
        self.keywords.extend(keywords);
        self
    }
}

#[must_use]
fn action_matches_query(action: &CommandAction, query_lower: &str) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    if action.title.to_lowercase().contains(query_lower) {
        return true;
    }
    if action
        .description
        .as_deref()
        .is_some_and(|d| d.to_lowercase().contains(query_lower))
    {
        return true;
    }
    if action
        .category
        .as_deref()
        .is_some_and(|c| c.to_lowercase().contains(query_lower))
    {
        return true;
    }
    action
        .keywords
        .iter()
        .any(|kw| kw.to_lowercase().contains(query_lower))
}

#[must_use]
fn filter_command_actions(actions: &[CommandAction], query: &str) -> Vec<CommandAction> {
    let query_lower = query.trim().to_lowercase();
    actions
        .iter()
        .filter(|action| action_matches_query(action, &query_lower))
        .cloned()
        .collect()
}

#[must_use]
fn group_actions_with_headers(actions: &[CommandAction]) -> Vec<(bool, CommandAction)> {
    let mut last_category: Option<&str> = None;
    actions
        .iter()
        .map(|action| {
            let current_cat = action.category.as_deref();
            let is_new = current_cat != last_category;
            if is_new {
                last_category = current_cat;
            }
            (is_new, action.clone())
        })
        .collect()
}

#[must_use]
fn clamp_active_index(active: usize, count: usize) -> usize {
    if count == 0 {
        0
    } else {
        active.min(count - 1)
    }
}

#[must_use]
fn command_palette_dialog_class(extra_class: &str) -> String {
    crate::util::join_classes(&["sd-command-palette-dialog", extra_class])
}

#[must_use]
fn command_palette_item_class(is_active: bool) -> &'static str {
    if is_active {
        "sd-command-palette-item sd-command-palette-item--active"
    } else {
        "sd-command-palette-item"
    }
}

fn close_command_palette(mut opened: Signal<bool>, mut search_query: Signal<String>) {
    opened.set(false);
    search_query.set(String::new());
}

fn scroll_item_script(idx: usize) -> String {
    format!(
        "setTimeout(()=>{{const e=document.getElementById(\"sd-command-palette-item-{idx}\");if(e)e.scrollIntoView({{block:\"nearest\",behavior:\"smooth\"}});}},15);"
    )
}

/// Universal quick-command and search modal (Spotlight-style) with reactive filtering,
/// category grouping, and full keyboard navigation.
#[component]
pub fn CommandPalette(
    /// Signal controlling whether the palette is open.
    #[props(optional)]
    opened: Option<Signal<bool>>,
    /// List of all available actions.
    #[props(default)]
    actions: Vec<CommandAction>,
    /// Search input placeholder text. Defaults to `locale.search_commands`.
    #[props(optional)]
    placeholder: Option<String>,
    /// Callback invoked when an action is selected.
    #[props(default)]
    on_select: Option<EventHandler<CommandAction>>,
    /// Whether to automatically close the palette when an action is selected. Defaults to true.
    #[props(default = true)]
    close_on_select: bool,
    /// Additional CSS classes for the modal container.
    #[props(default)]
    class: String,
) -> Element {
    let opened = crate::util::use_controllable_signal(opened, || false);
    let locale = crate::locale::use_locale();
    let placeholder_text = placeholder.unwrap_or_else(|| locale.search_commands.clone());
    let search_query = use_signal(String::new);
    let mut active_index = use_signal(|| 0usize);

    let filtered_actions = filter_command_actions(&actions, &search_query.read());
    // Snapshot handle shared with the global key listener below: refreshed on
    // every render so arrow navigation and Enter always resolve against the
    // current filtered list, never a clone captured when the effect ran (#97).
    let filtered_handle = use_hook(|| Arc::new(Mutex::new(Vec::<CommandAction>::new())));
    if let Ok(mut guard) = filtered_handle.lock() {
        *guard = filtered_actions.clone();
    }
    let current_idx = clamp_active_index(*active_index.read(), filtered_actions.len());
    let dialog_class = command_palette_dialog_class(&class);
    let grouped_actions = group_actions_with_headers(&filtered_actions);

    use_effect(move || {
        if *opened.read() {
            let _ = document::eval(
                r#"
                setTimeout(() => {
                    const input = document.getElementById("sd-command-palette-input");
                    if (input) {
                        input.focus();
                        input.select();
                    }
                }, 25);
                "#,
            );
        }
    });

    use_effect(move || {
        let idx = *active_index.read();
        if *opened.read() {
            let _ = document::eval(&scroll_item_script(idx));
        }
    });

    let handle_select = move |action: CommandAction| {
        if let Some(ref handler) = on_select {
            handler.call(action);
        }
        if close_on_select {
            close_command_palette(opened, search_query);
        }
    };

    // Native / global keyboard event handler when the palette is open
    use_effect(move || {
        if !*opened.read() {
            // Remove the global listener when the palette closes, not only on
            // unmount (#97). The install script is idempotent per window.
            let _ = document::eval(
                r#"
                if (window._sdCmdPaletteCleanup) {
                    window._sdCmdPaletteCleanup();
                }
                "#,
            );
            return;
        }

        let mut eval = document::eval(
            r#"
            if (window._sdCmdPaletteCleanup) {
                window._sdCmdPaletteCleanup();
            }
            const onKeyDown = (e) => {
                if (e.key === "ArrowDown") {
                    e.preventDefault();
                    dioxus.send("down");
                } else if (e.key === "ArrowUp") {
                    e.preventDefault();
                    dioxus.send("up");
                } else if (e.key === "Enter") {
                    e.preventDefault();
                    dioxus.send("enter");
                } else if (e.key === "Escape") {
                    e.preventDefault();
                    dioxus.send("escape");
                }
            };
            window.addEventListener("keydown", onKeyDown, true);
            window._sdCmdPaletteCleanup = () => {
                window.removeEventListener("keydown", onKeyDown, true);
                window._sdCmdPaletteCleanup = null;
            };
            "#,
        );

        let handle_sel = handle_select;
        // Clone the Arc (not move): the effect closure must stay FnMut and
        // can re-run, so the captured handle is only borrowed here.
        let filtered = filtered_handle.clone();

        spawn(async move {
            while let Ok(msg) = eval.recv::<String>().await {
                // Resolve the list on every key event: the handle is refreshed
                // on each render, so navigation and Enter always see the
                // current filtered actions (query and props included) (#97).
                let len = filtered.lock().map(|g| g.len()).unwrap_or(0);
                match msg.as_str() {
                    "down" if len > 0 => {
                        // Clamp first: the active index may exceed the list
                        // after the query filtered it down (#97).
                        let cur = clamp_active_index(*active_index.read(), len);
                        active_index.set((cur + 1) % len);
                    }
                    "up" if len > 0 => {
                        let cur = clamp_active_index(*active_index.read(), len);
                        active_index.set(if cur == 0 { len - 1 } else { cur - 1 });
                    }
                    "enter" => {
                        // Resolve against the same clamped index the UI shows.
                        let cur = clamp_active_index(*active_index.read(), len);
                        let act = filtered
                            .lock()
                            .ok()
                            .and_then(|g| g.get(cur).cloned());
                        if let Some(act) = act {
                            handle_sel(act);
                        }
                    }
                    "escape" => close_command_palette(opened, search_query),
                    _ => {}
                }
            }
        });
    });

    use_drop(move || {
        let _ = document::eval(
            r#"
            if (window._sdCmdPaletteCleanup) {
                window._sdCmdPaletteCleanup();
            }
            "#,
        );
    });

    if !*opened.read() {
        return rsx! {};
    }

    const FOOTER_HINTS: &[(&[&str], &str)] = &[
        (&["↑", "↓"], "to navigate"),
        (&["↵"], "to select"),
        (&["Esc"], "to close"),
    ];

    rsx! {
        div {
            class: "sd-command-palette-backdrop",
            onclick: move |_| close_command_palette(opened, search_query),
            div {
                class: "{dialog_class}",
                tabindex: "-1",
                onclick: move |e| e.stop_propagation(),

                // Input bar superiore
                div { class: "sd-command-palette-input-wrap",
                    Icon { kind: IconKind::Search, size: 18, class: "sd-command-palette-search-icon" }
                    input {
                        id: "sd-command-palette-input",
                        r#type: "text",
                        autofocus: true,
                        class: "sd-command-palette-input",
                        placeholder: "{placeholder_text}",
                        value: "{search_query()}",
                        oninput: move |e| {
                            let mut sq = search_query;
                            sq.set(e.value());
                            active_index.set(0);
                        },
                    }
                    div { class: "sd-command-palette-badges",
                        Kbd { "Esc" }
                    }
                }

                // Action list
                div { class: "sd-command-palette-list",
                    if grouped_actions.is_empty() {
                        div { class: "sd-command-palette-empty",
                            Icon { kind: IconKind::Info, size: 24 }
                            span { "{locale.no_results}: \"{search_query()}\"" }
                        }
                    } else {
                        for (i, (is_new_category, action)) in grouped_actions.into_iter().enumerate() {
                            {
                                let item_class = command_palette_item_class(i == current_idx);
                                let act_copy = action.clone();

                                rsx! {
                                    if is_new_category {
                                        if let Some(cat) = &action.category {
                                            div { class: "sd-command-palette-group-title", "{cat}" }
                                        }
                                    }
                                    div {
                                        id: "sd-command-palette-item-{i}",
                                        class: "{item_class}",
                                        onclick: move |_| handle_select(act_copy.clone()),
                                        div { class: "sd-command-palette-item-left",
                                            if let Some(icon) = action.icon {
                                                Icon { kind: icon, size: 16, class: "sd-command-palette-item-icon" }
                                            }
                                            div { class: "sd-command-palette-item-text",
                                                span { class: "sd-command-palette-item-title", "{action.title}" }
                                                if let Some(desc) = &action.description {
                                                    span { class: "sd-command-palette-item-desc", "{desc}" }
                                                }
                                            }
                                        }
                                        if let Some(sc) = &action.shortcut {
                                            div { class: "sd-command-palette-item-shortcut",
                                                Kbd { "{sc}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Footer with navigation legend
                div { class: "sd-command-palette-footer",
                    for (keys, desc) in FOOTER_HINTS {
                        div { class: "sd-command-palette-footer-item",
                            for k in *keys {
                                Kbd { "{k}" }
                            }
                            span { "{desc}" }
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

    fn sample_actions() -> Vec<CommandAction> {
        vec![
            CommandAction::new("home", "Go to Home").with_keywords(["dashboard"]),
            CommandAction::new("save", "Save Document"),
            CommandAction::new("theme", "Toggle Theme"),
            CommandAction::new("copy", "Copy Link").with_keywords(["share", "clipboard"]),
        ]
    }

    /// Mirrors the resolution performed at key-press time inside the spawned
    /// keyboard loop (see the `spawn` in the global key-listener effect):
    /// filter with the live query, clamp the active index to the filtered
    /// length, then fetch. Composes the two pure helpers used there so the
    /// tests track any change to them (issue #87 staleness class).
    #[must_use]
    fn resolve_at_keypress(
        actions: &[CommandAction],
        query: &str,
        active: usize,
    ) -> Option<CommandAction> {
        let filtered = filter_command_actions(actions, query);
        let idx = clamp_active_index(active, filtered.len());
        filtered.get(idx).cloned()
    }

    /// Issue #87: after typing a filter, Enter must resolve against the
    /// filtered list at key-press time, not a snapshot frozen when the
    /// keyboard effect last ran.
    #[test]
    fn resolve_after_filter_uses_filtered_list() {
        let actions = sample_actions();

        // Without a filter, index 1 is the second action of the full list.
        let unfiltered_id = resolve_at_keypress(&actions, "", 1).map(|a| a.id);
        assert_eq!(unfiltered_id.as_deref(), Some("save"));

        // With the filter "copy" only one action matches: index 0 resolves
        // to it, and a stale index past the filtered list is clamped to the
        // last match instead of indexing the original list.
        let filtered_id = resolve_at_keypress(&actions, "copy", 0).map(|a| a.id);
        assert_eq!(filtered_id.as_deref(), Some("copy"));

        let stale_id = resolve_at_keypress(&actions, "copy", 3).map(|a| a.id);
        assert_eq!(stale_id.as_deref(), Some("copy"));

        // The filtered resolution must never return a non-matching action.
        assert_ne!(filtered_id, unfiltered_id);
    }

    #[test]
    fn resolve_with_no_matches_is_none() {
        let actions = sample_actions();
        assert!(resolve_at_keypress(&actions, "zzz-no-match", 2).is_none());
    }

    #[test]
    fn resolve_filter_is_trimmed_and_case_insensitive() {
        let actions = sample_actions();
        let hit = resolve_at_keypress(&actions, "  SHARE ", 0).map(|a| a.id);
        assert_eq!(hit.as_deref(), Some("copy"));
    }
}
