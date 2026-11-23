use shadow_icons::{Icon, IconKind};
#[cfg(feature = "theme")]
use crate::theme::use_theme;
use crate::typography::Kbd;
use dioxus::prelude::*;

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
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            category: None,
            shortcut: None,
            icon: None,
            keywords: Vec::new(),
        }
    }

    /// Sets the secondary description.
    #[must_use]
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Sets the grouping category.
    #[must_use]
    pub fn with_category(mut self, cat: impl Into<String>) -> Self {
        self.category = Some(cat.into());
        self
    }

    /// Sets the keyboard shortcut.
    #[must_use]
    pub fn with_shortcut(mut self, sc: impl Into<String>) -> Self {
        self.shortcut = Some(sc.into());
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
    pub fn with_keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords.extend(keywords.into_iter().map(Into::into));
        self
    }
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

    // early return moved below hooks

    let query_val = search_query.read().trim().to_lowercase();

    // Filter actions based on the query
    let filtered_actions: Vec<CommandAction> = actions
        .iter()
        .filter(|action| {
            if query_val.is_empty() {
                return true;
            }
            if action.title.to_lowercase().contains(&query_val) {
                return true;
            }
            if let Some(desc) = &action.description {
                if desc.to_lowercase().contains(&query_val) {
                    return true;
                }
            }
            if let Some(cat) = &action.category {
                if cat.to_lowercase().contains(&query_val) {
                    return true;
                }
            }
            action
                .keywords
                .iter()
                .any(|kw| kw.to_lowercase().contains(&query_val))
        })
        .cloned()
        .collect();

    let count = filtered_actions.len();

    // Normalize active_index to prevent overflow without mutating in the body
    let current_idx = if count == 0 {
        0
    } else {
        (*active_index.read()).min(count - 1)
    };

    use_effect(move || {
        let is_open = *opened.read();
        if is_open {
            let _ = document::eval(
                r#"
                setTimeout(() => {
                    const input = document.getElementById("sd-command-palette-input");
                    if (input) {
                        input.focus();
                        input.select();
                    }
                }, 25);
                "#
            );
        }
    });

    use_effect(move || {
        let idx = *active_index.read();
        let _ = document::eval(&format!(
            r#"
            setTimeout(() => {{
                const el = document.getElementById("sd-command-palette-item-{idx}");
                if (el) {{
                    el.scrollIntoView({{ block: "nearest", behavior: "smooth" }});
                }}
            }}, 15);
            "#
        ));
    });

    let on_select_clone = on_select;

    let handle_select = move |action: CommandAction| {
        if let Some(ref handler) = on_select_clone {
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
        let is_open = *opened.read();
        if !is_open {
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
            "#
        );

        let filtered_len = filtered_actions_for_keys.len();
        let current_acts = filtered_actions_for_keys.clone();
        let handle_sel = handle_select;

        spawn(async move {
            while let Ok(msg) = eval.recv::<String>().await {
                match msg.as_str() {
                    "down" => {
                        if filtered_len > 0 {
                            let cur = *active_index.read();
                            active_index.set((cur + 1) % filtered_len);
                        }
                    }
                    "up" => {
                        if filtered_len > 0 {
                            let cur = *active_index.read();
                            active_index.set(if cur == 0 { filtered_len - 1 } else { cur - 1 });
                        }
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
            "#
        );
    });

    #[cfg(feature = "theme")]
    let _theme = use_theme();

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
                class: "sd-command-palette-dialog {class}",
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
                    if filtered_actions.is_empty() {
                        div { class: "sd-command-palette-empty",
                            Icon { kind: IconKind::AlertCircle, size: 24 }
                            span { "{locale.no_results}: \"{search_query()}\"" }
                        }
                    } else {
                        {
                            let mut last_category: Option<String> = None;
                            rsx! {
                                for (i, action) in filtered_actions.iter().enumerate() {
                                    {
                                        let is_new_category = action.category != last_category;
                                        if is_new_category {
                                            last_category = action.category.clone();
                                        }
                                        let is_active = i == current_idx;
                                        let act_copy = action.clone();
                                        let item_class = if is_active { "sd-command-palette-item sd-command-palette-item--active" } else { "sd-command-palette-item" };

                                        rsx! {
                                            if is_new_category {
                                                if let Some(cat) = &action.category {
                                                    div { class: "sd-command-palette-group-title", "{cat}" }
                                                }
                                            }
                                            div {
                                                id: "sd-command-palette-item-{i}",
                                                class: "{item_class}",
                                                onclick: {
                                                    let act = act_copy.clone();
                                                    move |_| handle_select(act.clone())
                                                },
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
