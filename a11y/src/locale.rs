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
    // Coachmark navigation (#92)
    /// Step indicator template; supports `{step}` and `{total}` placeholders.
    pub step_of: String,
    pub back: String,
    pub next: String,
    pub previous: String,
    pub finish: String,
    // Dropdown default trigger label (#92)
    pub menu: String,
    // Carousel accessibility labels (#92)
    pub carousel_label: String,
    pub previous_slide: String,
    pub next_slide: String,
    /// Slide dot label template; supports the `{slide}` placeholder.
    pub go_to_slide: String,
    // Calendar localization (#92)
    /// Twelve month names, January first.
    pub month_names: Vec<String>,
    /// Seven short weekday names, Monday first.
    pub weekday_short: Vec<String>,
    // Card actions (#92)
    pub download: String,
    pub share: String,
    // Dropzone (#92)
    pub drop_files_title: String,
    pub accepted_formats: String,
    // Affix / back-to-top (#92)
    pub back_to_top: String,
    // Avatar presence labels (#92)
    pub presence_online: String,
    pub presence_offline: String,
    pub presence_busy: String,
    pub presence_direct_p2p: String,
    // Chat delivery status labels (#92)
    pub delivery_sending: String,
    pub delivery_sent: String,
    pub delivery_delivered: String,
    pub delivery_failed: String,
    // Select (#92)
    pub toggle_suggestions: String,
    // Transfer list center buttons (#92)
    pub move_all_right: String,
    pub move_selected_right: String,
    pub move_selected_left: String,
    pub move_all_left: String,
    // Breadcrumbs (#92)
    pub collapse_path: String,
    // Notifications container landmark (#92)
    pub notifications: String,
    // Masonry lightbox accessible labels (issue #91)
    pub masonry_lightbox_close: String,
    pub masonry_lightbox_previous: String,
    pub masonry_lightbox_next: String,
    // Chart tooltip labels (#114)
    /// Pie/donut percentage row label.
    pub chart_percentage: String,
    /// Scatter point title template; supports the `{index}` placeholder
    /// (1-based).
    pub chart_point: String,
    /// Scatter bubble z/weight row label.
    pub chart_z_weight: String,
    /// Heatmap cell title template; supports the `{x}` and `{y}` placeholders.
    pub chart_cell: String,
    /// Generic value row label (heatmap).
    pub chart_value: String,
    // Textarea character counter (#114)
    /// Character count template; supports the `{count}` placeholder. Only
    /// used when no `max_length` is set (the bounded form stays numeric).
    pub char_count: String,
    // Slider accessibility labels (#114)
    /// Fallback aria-label for a bare slider without a visible label.
    pub slider: String,
    /// Fallback aria-label for the low bound of a range slider.
    pub minimum: String,
    /// Fallback aria-label for the high bound of a range slider.
    pub maximum: String,
    /// Range-slider low-bound aria-label template; supports `{label}`.
    pub slider_min_label: String,
    /// Range-slider high-bound aria-label template; supports `{label}`.
    pub slider_max_label: String,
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
            step_of: "Step {step} of {total}".to_string(),
            back: "Back".to_string(),
            next: "Next".to_string(),
            previous: "Previous".to_string(),
            finish: "Finish".to_string(),
            menu: "Menu".to_string(),
            carousel_label: "Content carousel".to_string(),
            previous_slide: "Previous slide".to_string(),
            next_slide: "Next slide".to_string(),
            go_to_slide: "Go to slide {slide}".to_string(),
            month_names: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
            weekday_short: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            download: "Download".to_string(),
            share: "Share".to_string(),
            drop_files_title: "Drop files here or click to browse".to_string(),
            accepted_formats: "Accepted formats:".to_string(),
            back_to_top: "Back to top".to_string(),
            presence_online: "Online".to_string(),
            presence_offline: "Offline".to_string(),
            presence_busy: "Busy".to_string(),
            presence_direct_p2p: "Direct P2P / Mesh".to_string(),
            delivery_sending: "Sending...".to_string(),
            delivery_sent: "Sent".to_string(),
            delivery_delivered: "Delivered".to_string(),
            delivery_failed: "Sending failed".to_string(),
            toggle_suggestions: "Toggle suggestions".to_string(),
            move_all_right: "Move all right".to_string(),
            move_selected_right: "Move selected right".to_string(),
            move_selected_left: "Move selected left".to_string(),
            move_all_left: "Move all left".to_string(),
            collapse_path: "Collapse path".to_string(),
            notifications: "Notifications".to_string(),
            masonry_lightbox_close: "Close image preview".to_string(),
            masonry_lightbox_previous: "Previous image".to_string(),
            masonry_lightbox_next: "Next image".to_string(),
            chart_percentage: "Percentage".to_string(),
            chart_point: "Point #{index}".to_string(),
            chart_z_weight: "Z / Weight".to_string(),
            chart_cell: "Cell ({x}, {y})".to_string(),
            chart_value: "Value".to_string(),
            char_count: "{count} characters".to_string(),
            slider: "Slider".to_string(),
            minimum: "Minimum".to_string(),
            maximum: "Maximum".to_string(),
            slider_min_label: "{label} (Min)".to_string(),
            slider_max_label: "{label} (Max)".to_string(),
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
            step_of: "Passo {step} di {total}".to_string(),
            back: "Indietro".to_string(),
            next: "Avanti".to_string(),
            previous: "Precedente".to_string(),
            finish: "Completa".to_string(),
            menu: "Menu".to_string(),
            carousel_label: "Carosello di contenuti".to_string(),
            previous_slide: "Slide precedente".to_string(),
            next_slide: "Slide successiva".to_string(),
            go_to_slide: "Vai alla slide {slide}".to_string(),
            month_names: [
                "Gennaio",
                "Febbraio",
                "Marzo",
                "Aprile",
                "Maggio",
                "Giugno",
                "Luglio",
                "Agosto",
                "Settembre",
                "Ottobre",
                "Novembre",
                "Dicembre",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
            weekday_short: ["Lu", "Ma", "Me", "Gi", "Ve", "Sa", "Do"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            download: "Scarica".to_string(),
            share: "Condividi".to_string(),
            drop_files_title: "Trascina i file qui o clicca per sfogliare".to_string(),
            accepted_formats: "Formati accettati:".to_string(),
            back_to_top: "Torna in cima".to_string(),
            presence_online: "Online".to_string(),
            presence_offline: "Offline".to_string(),
            presence_busy: "Occupato".to_string(),
            presence_direct_p2p: "Direct P2P / Mesh".to_string(),
            delivery_sending: "In invio...".to_string(),
            delivery_sent: "Inviato".to_string(),
            delivery_delivered: "Consegnato".to_string(),
            delivery_failed: "Invio non riuscito".to_string(),
            toggle_suggestions: "Attiva o nascondi suggerimenti".to_string(),
            move_all_right: "Sposta tutto a destra".to_string(),
            move_selected_right: "Sposta la selezione a destra".to_string(),
            move_selected_left: "Sposta la selezione a sinistra".to_string(),
            move_all_left: "Sposta tutto a sinistra".to_string(),
            collapse_path: "Comprimi percorso".to_string(),
            notifications: "Notifiche".to_string(),
            masonry_lightbox_close: "Chiudi anteprima immagine".to_string(),
            masonry_lightbox_previous: "Immagine precedente".to_string(),
            masonry_lightbox_next: "Immagine successiva".to_string(),
            chart_percentage: "Percentuale".to_string(),
            chart_point: "Punto #{index}".to_string(),
            chart_z_weight: "Z / Peso".to_string(),
            chart_cell: "Cella ({x}, {y})".to_string(),
            chart_value: "Valore".to_string(),
            char_count: "{count} caratteri".to_string(),
            slider: "Cursore".to_string(),
            minimum: "Minimo".to_string(),
            maximum: "Massimo".to_string(),
            slider_min_label: "{label} (min)".to_string(),
            slider_max_label: "{label} (max)".to_string(),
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

    /// Fills the `{step}` and `{total}` placeholders of [`Locale::step_of`].
    #[must_use]
    pub fn format_step_of(&self, step: usize, total: usize) -> String {
        self.step_of
            .replace("{step}", &step.to_string())
            .replace("{total}", &total.to_string())
    }

    /// Fills the `{slide}` placeholder of [`Locale::go_to_slide`].
    #[must_use]
    pub fn format_go_to_slide(&self, slide: usize) -> String {
        self.go_to_slide.replace("{slide}", &slide.to_string())
    }

    /// Fills the `{index}` placeholder of [`Locale::chart_point`] (1-based
    /// point ordinal, as used by scatter tooltips).
    #[must_use]
    pub fn format_chart_point(&self, index: usize) -> String {
        self.chart_point.replace("{index}", &index.to_string())
    }

    /// Fills the `{x}` and `{y}` placeholders of [`Locale::chart_cell`].
    #[must_use]
    pub fn format_chart_cell(&self, x: usize, y: usize) -> String {
        self.chart_cell
            .replace("{x}", &x.to_string())
            .replace("{y}", &y.to_string())
    }

    /// Fills the `{count}` placeholder of [`Locale::char_count`].
    #[must_use]
    pub fn format_char_count(&self, count: usize) -> String {
        self.char_count.replace("{count}", &count.to_string())
    }

    /// Builds the aria-label for a range-slider bound (#114).
    ///
    /// When the slider has a visible `label`, it is interpolated into the
    /// [`Locale::slider_min_label`] / [`Locale::slider_max_label`] template;
    /// otherwise the standalone [`Locale::minimum`] / [`Locale::maximum`]
    /// fallback is used.
    #[must_use]
    pub fn format_slider_bound(&self, label: Option<&str>, is_max: bool) -> String {
        match label {
            Some(l) => {
                let template = if is_max {
                    &self.slider_max_label
                } else {
                    &self.slider_min_label
                };
                template.replace("{label}", l)
            }
            None => {
                if is_max {
                    self.maximum.clone()
                } else {
                    self.minimum.clone()
                }
            }
        }
    }
}

/// Bridges the editor-facing subset of [`Locale`] into the extracted
/// `shadow-editor` crate (issue #163), which cannot depend on shadow-design
/// and therefore reads `shadow_editor::RteLocale` from Dioxus context.
#[cfg(feature = "rich_text")]
impl From<&Locale> for shadow_editor::RteLocale {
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
        // Bridge the central locale into the extracted `shadow-editor` crate
        // (issue #163). The editor reads `Signal<shadow_editor::RteLocale>`
        // from context; the effect keeps the bridge in sync so localized RTE
        // strings update on locale changes exactly as when the editor read the
        // central `Locale` directly. `peek()` in the initializer avoids
        // subscribing the provider itself (its previous behavior).
        let mut rte_locale = use_signal(move || shadow_editor::RteLocale::from(&*active.peek()));
        use_effect(move || {
            let snapshot = active.read();
            rte_locale.set(shadow_editor::RteLocale::from(&*snapshot));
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
