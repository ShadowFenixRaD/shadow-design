use crate::typography::Kbd;
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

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
    format!("sd-command-palette-dialog {extra_class}").trim().to_string()
}

#[must_use]
fn command_palette_item_class(is_active: bool) -> &'static str {
    if is_active {
        "sd-command-palette-item sd-command-palette-item--active"
    } else {
        "sd-command-palette-item"
    }
}

fn scroll_item_script(idx: usize) -> String {
    format!(
        r#"
        setTimeout(() => {{
            const el = document.getElementById("sd-command-palette-item-{idx}");
            if (el) {{
                el.scrollIntoView({{ block: "nearest", behavior: "smooth" }});
            }}
        }}, 15);
        "#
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
        let _ = document::eval(&scroll_item_script(idx));
    });

    let handle_select = move |action: CommandAction| {
        if let Some(ref handler) = on_select {
            handler.call(action);
        }
        if close_on_select {
            let mut op = opened;
            let mut sq = search_query;
            op.set(false);
            sq.set(String::new());
        }
    };

    // Native / global keyboard event handler when the palette is open
    let filtered_actions_for_keys = filtered_actions.clone();
    use_effect(move || {
        if !*opened.read() {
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

        let filtered_len = filtered_actions_for_keys.len();
        let current_acts = filtered_actions_for_keys.clone();
        let handle_sel = handle_select;

        spawn(async move {
            while let Ok(msg) = eval.recv::<String>().await {
                match msg.as_str() {
                    "down" if filtered_len > 0 => {
                        let cur = *active_index.read();
                        active_index.set((cur + 1) % filtered_len);
                    }
                    "up" if filtered_len > 0 => {
                        let cur = *active_index.read();
                        active_index.set(if cur == 0 { filtered_len - 1 } else { cur - 1 });
                    }
                    "enter" => {
                        let cur = *active_index.read();
                        if let Some(act) = current_acts.get(cur) {
                            handle_sel(act.clone());
                        }
                    }
                    "escape" => {
                        let mut op = opened;
                        let mut sq = search_query;
                        op.set(false);
                        sq.set(String::new());
                    }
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

    rsx! {
        div {
            class: "sd-command-palette-backdrop",
            onclick: move |_| {
                let mut op = opened;
                let mut sq = search_query;
                op.set(false);
                sq.set(String::new());
            },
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
                            Icon { kind: IconKind::AlertCircle, size: 24 }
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
                    div { class: "sd-command-palette-footer-item",
                        Kbd { "↑" }
                        Kbd { "↓" }
                        span { "to navigate" }
                    }
                    div { class: "sd-command-palette-footer-item",
                        Kbd { "↵" }
                        span { "to select" }
                    }
                    div { class: "sd-command-palette-footer-item",
                        Kbd { "Esc" }
                        span { "to close" }
                    }
                }
            }
        }
    }
}
