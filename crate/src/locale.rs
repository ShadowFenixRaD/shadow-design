use dioxus::prelude::*;

/// Centralized strings and labels used by shadow-design components.
/// English is the default language, and custom or localized strings can be provided
/// globally via [`LocaleProvider`] or overridden per-component via props.
#[derive(Clone, PartialEq, Debug)]
pub struct Locale {
    pub select_placeholder: String,
    pub multiselect_placeholder: String,
    pub combobox_placeholder: String,
    pub search_placeholder: String,
    pub nothing_found: String,
    pub create_label_prefix: String,
    pub add_label_prefix: String,
    pub remove: String,
    pub clear_selection: String,
    pub clear_text: String,
    pub loading: String,
    pub close: String,
    pub info: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    // Rich text editor
    pub rte_placeholder: String,
    pub rte_mode_visual: String,
    pub rte_mode_markdown: String,
    pub rte_mode_split: String,
    pub rte_link_prompt: String,
    pub rte_image_prompt: String,
    pub rte_table_header_1: String,
    pub rte_table_header_2: String,
    pub rte_table_cell_1: String,
    pub rte_table_cell_2: String,
    /// Accessible name for the WYSIWYG contenteditable region (#155).
    pub rte_editor_label: String,
    // Shared UI strings
    pub navbar_landmark: String,
    pub navbar_open_menu: String,
    pub navbar_close_menu: String,
    pub confirm: String,
    pub cancel: String,
    pub show_more: String,
    pub show_less: String,
    pub search_commands: String,
    pub no_results: String,
    pub select_date: String,
    pub select_range: String,
    pub copied: String,
    pub copy_to_clipboard: String,
    pub delete: String,
    pub write_comment: String,
    pub close_guide: String,
    pub show_full_path: String,
    pub search_items: String,
    pub no_available_items: String,
    pub no_assigned_items: String,
}

impl Default for Locale {
    fn default() -> Self {
        Self::english()
    }
}

impl Locale {
    /// English default strings for shadow-design.
    #[must_use]
    pub fn english() -> Self {
        Self {
            select_placeholder: "Select an option...".to_string(),
            multiselect_placeholder: "Select options...".to_string(),
            combobox_placeholder: "Type or select...".to_string(),
            search_placeholder: "Search options...".to_string(),
            nothing_found: "No options found".to_string(),
            create_label_prefix: "+ Create".to_string(),
            add_label_prefix: "+ Add".to_string(),
            remove: "Remove".to_string(),
            clear_selection: "Clear selection".to_string(),
            clear_text: "Clear text".to_string(),
            loading: "Loading...".to_string(),
            close: "Close".to_string(),
            info: "Info".to_string(),
            success: "Success".to_string(),
            warning: "Warning".to_string(),
            error: "Error".to_string(),
            rte_placeholder: "Write content here...".to_string(),
            rte_mode_visual: "Visual".to_string(),
            rte_mode_markdown: "Markdown".to_string(),
            rte_mode_split: "Split".to_string(),
            rte_link_prompt: "Enter link URL:".to_string(),
            rte_image_prompt: "Enter image URL:".to_string(),
            rte_table_header_1: "Header 1".to_string(),
            rte_table_header_2: "Header 2".to_string(),
            rte_table_cell_1: "Cell 1".to_string(),
            rte_table_cell_2: "Cell 2".to_string(),
            rte_editor_label: "Rich text editor".to_string(),
            navbar_landmark: "Main navigation".to_string(),
            navbar_open_menu: "Open navigation menu".to_string(),
            navbar_close_menu: "Close navigation menu".to_string(),
            confirm: "Confirm".to_string(),
            cancel: "Cancel".to_string(),
            show_more: "Show more".to_string(),
            show_less: "Show less".to_string(),
            search_commands: "Search commands...".to_string(),
            no_results: "No results found".to_string(),
            select_date: "Select date".to_string(),
            select_range: "Select date range".to_string(),
            copied: "Copied".to_string(),
            copy_to_clipboard: "Copy to clipboard".to_string(),
            delete: "Delete".to_string(),
            write_comment: "Write a comment...".to_string(),
            close_guide: "Close guide".to_string(),
            show_full_path: "Show full path".to_string(),
            search_items: "Search items...".to_string(),
            no_available_items: "No available items".to_string(),
            no_assigned_items: "No assigned items".to_string(),
        }
    }

    /// Italian preset strings for compatibility and localized showcases.
    #[must_use]
    pub fn italian() -> Self {
        Self {
            select_placeholder: "Seleziona un'opzione...".to_string(),
            multiselect_placeholder: "Seleziona opzioni...".to_string(),
            combobox_placeholder: "Digita o seleziona...".to_string(),
            search_placeholder: "Cerca opzioni...".to_string(),
            nothing_found: "Nessuna opzione trovata".to_string(),
            create_label_prefix: "+ Crea".to_string(),
            add_label_prefix: "+ Aggiungi".to_string(),
            remove: "Rimuovi".to_string(),
            clear_selection: "Svuota selezioni".to_string(),
            clear_text: "Cancella testo".to_string(),
            loading: "Caricamento...".to_string(),
            close: "Chiudi".to_string(),
            info: "Informazione".to_string(),
            success: "Successo".to_string(),
            warning: "Attenzione".to_string(),
            error: "Errore".to_string(),
            rte_placeholder: "Scrivi qui il contenuto...".to_string(),
            rte_mode_visual: "Visuale".to_string(),
            rte_mode_markdown: "Markdown".to_string(),
            rte_mode_split: "Split".to_string(),
            rte_link_prompt: "Inserisci URL link:".to_string(),
            rte_image_prompt: "Inserisci URL immagine:".to_string(),
            rte_table_header_1: "Intestazione 1".to_string(),
            rte_table_header_2: "Intestazione 2".to_string(),
            rte_table_cell_1: "Cella 1".to_string(),
            rte_table_cell_2: "Cella 2".to_string(),
            rte_editor_label: "Editor di testo".to_string(),
            navbar_landmark: "Navigazione principale".to_string(),
            navbar_open_menu: "Apri menu di navigazione".to_string(),
            navbar_close_menu: "Chiudi menu di navigazione".to_string(),
            confirm: "Conferma".to_string(),
            cancel: "Annulla".to_string(),
            show_more: "Mostra di più".to_string(),
            show_less: "Mostra meno".to_string(),
            search_commands: "Cerca comandi...".to_string(),
            no_results: "Nessun risultato trovato".to_string(),
            select_date: "Seleziona data".to_string(),
            select_range: "Seleziona intervallo di date".to_string(),
            copied: "Copiato".to_string(),
            copy_to_clipboard: "Copia negli appunti".to_string(),
            delete: "Elimina".to_string(),
            write_comment: "Scrivi un commento...".to_string(),
            close_guide: "Chiudi guida".to_string(),
            show_full_path: "Mostra percorso completo".to_string(),
            search_items: "Cerca elementi...".to_string(),
            no_available_items: "Nessun elemento disponibile".to_string(),
            no_assigned_items: "Nessun elemento assegnato".to_string(),
        }
    }

    #[must_use]
    pub fn format_create(&self, val: &str) -> String {
        format!("{} \"{}\"", self.create_label_prefix, val)
    }

    #[must_use]
    pub fn format_add(&self, val: &str) -> String {
        format!("{} \"{}\"", self.add_label_prefix, val)
    }
}

/// Bridges the editor-facing subset of [`Locale`] into the extracted
/// `shadow-richtext` crate (issue #163), which cannot depend on shadow-design
/// and therefore reads `shadow_richtext::RteLocale` from Dioxus context.
#[cfg(feature = "rich_text")]
impl From<&Locale> for shadow_richtext::RteLocale {
    fn from(locale: &Locale) -> Self {
        Self {
            rte_placeholder: locale.rte_placeholder.clone(),
            rte_mode_visual: locale.rte_mode_visual.clone(),
            rte_mode_markdown: locale.rte_mode_markdown.clone(),
            rte_mode_split: locale.rte_mode_split.clone(),
            rte_link_prompt: locale.rte_link_prompt.clone(),
            rte_image_prompt: locale.rte_image_prompt.clone(),
            rte_table_header_1: locale.rte_table_header_1.clone(),
            rte_table_header_2: locale.rte_table_header_2.clone(),
            rte_table_cell_1: locale.rte_table_cell_1.clone(),
            rte_table_cell_2: locale.rte_table_cell_2.clone(),
            rte_editor_label: locale.rte_editor_label.clone(),
        }
    }
}

/// Provides a global [`Locale`] configuration to the Dioxus component tree.
#[component]
pub fn LocaleProvider(
    #[props(default)] locale: Option<Signal<Locale>>,
    children: Element,
) -> Element {
    let owned = use_signal(Locale::default);
    let active = locale.unwrap_or(owned);
    use_context_provider(|| active);
    #[cfg(feature = "rich_text")]
    {
        // Bridge the central locale into the extracted `shadow-richtext` crate
        // (issue #163). The editor reads `Signal<shadow_richtext::RteLocale>`
        // from context; the effect keeps the bridge in sync so localized RTE
        // strings update on locale changes exactly as when the editor read the
        // central `Locale` directly. `peek()` in the initializer avoids
        // subscribing the provider itself (its previous behavior).
        let mut rte_locale =
            use_signal(move || shadow_richtext::RteLocale::from(&*active.peek()));
        use_effect(move || {
            let snapshot = active.read();
            rte_locale.set(shadow_richtext::RteLocale::from(&*snapshot));
        });
        use_context_provider(|| rte_locale);
    }
    rsx! { {children} }
}

/// Hook to read the active [`Locale`], falling back to English defaults if no provider is present.
#[must_use]
pub fn use_locale() -> Locale {
    match try_use_context::<Signal<Locale>>() {
        Some(sig) => sig.read().clone(),
        None => Locale::default(),
    }
}
