use dioxus::prelude::*;

use shadow_icons::{Icon, IconKind};

/// Responsive column configuration for the Masonry grid.
///
/// The values are published by [`MasonryGrid`] and [`ImageList`] as the CSS
/// custom properties `--sd-masonry-cols-base|sm|md|lg|xl` on the grid element.
/// The library SCSS (`_masonry.scss`) applies them — base column count plus
/// per-breakpoint overrides at the same breakpoints as the responsive utility
/// classes (sm ≥ 640px, md ≥ 768px, lg ≥ 1024px, xl ≥ 1280px) — so the column
/// count adapts to the viewport.
///
/// `ResponsiveCols::fixed` (or five equal fields) keeps a constant column
/// count at every breakpoint, exactly like the previous base-only behavior.
/// Note: the column count itself is applied by the library SCSS (the inline
/// style only carries the custom properties), so consumers must ship
/// `_masonry.scss` for the grid to have columns at all.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResponsiveCols {
    pub base: u8,
    pub sm: u8,
    pub md: u8,
    pub lg: u8,
    pub xl: u8,
}

impl Default for ResponsiveCols {
    fn default() -> Self {
        Self {
            base: 1,
            sm: 2,
            md: 3,
            lg: 4,
            xl: 4,
        }
    }
}

impl ResponsiveCols {
    #[must_use]
    pub fn fixed(cols: u8) -> Self {
        Self {
            base: cols,
            sm: cols,
            md: cols,
            lg: cols,
            xl: cols,
        }
    }

    #[must_use]
    pub fn responsive(base: u8, sm: u8, md: u8, lg: u8, xl: u8) -> Self {
        Self {
            base,
            sm,
            md,
            lg,
            xl,
        }
    }

    /// Inline CSS custom properties consumed by the `sd-masonry` media
    /// queries in `_masonry.scss` (see [`ResponsiveCols`] docs).
    #[must_use]
    pub(crate) fn style_vars(&self) -> String {
        format!(
            "--sd-masonry-cols-base: {}; --sd-masonry-cols-sm: {}; \
             --sd-masonry-cols-md: {}; --sd-masonry-cols-lg: {}; \
             --sd-masonry-cols-xl: {};",
            self.base, self.sm, self.md, self.lg, self.xl
        )
    }
}

/// Tokenized spacing between grid items.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ComponentSpacing {
    None,
    Xs,
    #[default]
    Sm,
    Md,
    Lg,
    Xl,
}

impl ComponentSpacing {
    #[must_use]
    pub fn to_px(&self) -> u32 {
        match self {
            Self::None => 0,
            Self::Xs => 4,
            Self::Sm => 8,
            Self::Md => 16,
            Self::Lg => 24,
            Self::Xl => 32,
        }
    }
}

/// Singolo elemento multimediale per la galleria `ImageList`.
#[derive(Clone, PartialEq, Debug)]
pub struct MasonryItem {
    pub id: String,
    pub src: String,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub aspect_ratio: Option<f64>,
}

impl MasonryItem {
    #[must_use]
    pub fn new(id: impl Into<String>, src: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            src: src.into(),
            title: None,
            subtitle: None,
            aspect_ratio: None,
        }
    }

    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn with_subtitle(mut self, sub: impl Into<String>) -> Self {
        self.subtitle = Some(sub.into());
        self
    }

    #[must_use]
    pub fn with_aspect_ratio(mut self, ratio: f64) -> Self {
        self.aspect_ratio = Some(ratio);
        self
    }
}

/// Builds the inline style for a Masonry gallery `img` from an optional item
/// aspect ratio. `None` yields an empty style so the class list keeps the
/// historical `h-auto` flow (zero-config behavior unchanged); `Some(r)` pins
/// the rendered box to `r` (width:height) via CSS `aspect-ratio`.
#[must_use]
fn masonry_img_style(aspect_ratio: Option<f64>) -> String {
    match aspect_ratio {
        Some(r) if r.is_finite() && r > 0.0 => format!("aspect-ratio: {r};"),
        _ => String::new(),
    }
}

/// Pinterest-style waterfall grid distributing heterogeneous heights smoothly.
#[component]
pub fn MasonryGrid(
    #[props(default)] cols: ResponsiveCols,
    #[props(default)] gap: ComponentSpacing,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let gap_px = gap.to_px();

    rsx! {
        div {
            class: "sd-masonry w-full {class}",
            style: "{cols.style_vars()} column-gap: {gap_px}px;",
            {children}
        }
    }
}

/// Galleria di immagini Masonry con anteprima ad alto contrasto e Lightbox modale interattivo.
#[component]
pub fn ImageList(
    items: Vec<MasonryItem>,
    #[props(default)] cols: ResponsiveCols,
    #[props(default)] gap: ComponentSpacing,
    #[props(default = true)] with_lightbox: bool,
    #[props(default)] class: String,
) -> Element {
    let mut selected_index = use_signal(|| None::<usize>);
    // Localized accessible labels for the lightbox controls (issue #91).
    let locale = crate::locale::use_locale();

    // Focus management for the lightbox (issue #116): when it opens, DOM focus
    // moves onto the dialog container via `onmounted` below (modal.rs pattern),
    // so Escape/arrows work immediately. The triggering element is remembered
    // in the same `window.__sdFocusRestore` slot used by a11y::use_focus_restore
    // and refocused when the lightbox closes. A single transition-keyed effect
    // replaces the helper's open/close effect pair here: the helper re-snapshots
    // activeElement on the close pass before restoring, which would clobber the
    // opener whenever focus was inside the dialog; and arrow navigation between
    // items must not overwrite the remembered opener either.
    let lightbox_id = crate::a11y::use_unique_id("sd-masonry-lightbox", None);
    let opener_slot = format!("masonry-lightbox-{lightbox_id}");
    use_effect(move || {
        let key_js = crate::a11y::js_string(&opener_slot);
        if selected_index().is_some() {
            // Remember the triggering element once per open session.
            let _ = document::eval(&format!(
                r#"
                window.__sdFocusRestore = window.__sdFocusRestore || {{}};
                if (!window.__sdFocusRestore[{key_js}]) {{
                    window.__sdFocusRestore[{key_js}] = document.activeElement || null;
                }}
                "#
            ));
        } else {
            // Return focus to the triggering element when the lightbox closes.
            let _ = document::eval(&format!(
                r#"
                const map = window.__sdFocusRestore;
                if (map) {{
                    const el = map[{key_js}];
                    if (el && el.focus) el.focus();
                    delete map[{key_js}];
                }}
                "#
            ));
        }
    });

    let total = items.len();
    let gap_px = gap.to_px();

    rsx! {
        div { class: "w-full relative {class}",
            div {
                class: "sd-masonry w-full",
                style: "{cols.style_vars()} column-gap: {gap_px}px;",

                for (idx, item) in items.iter().enumerate() {
                    {
                        let src = item.src.clone();
                        let title = item.title.clone();
                        let sub = item.subtitle.clone();
                        // Apply the per-item aspect ratio when set: drop the
                        // fixed `h-auto` flow class so `aspect-ratio` wins.
                        let img_style = masonry_img_style(item.aspect_ratio);
                        let img_class = if img_style.is_empty() {
                            "w-full h-auto object-cover group-hover:scale-105 transition-transform duration-300 block"
                        } else {
                            "w-full object-cover group-hover:scale-105 transition-transform duration-300 block"
                        };

                        rsx! {
                            div {
                                key: "{item.id}",
                                class: "sd-masonry__item break-inside-avoid group relative overflow-hidden cursor-pointer transition-all",
                                style: "margin-bottom: {gap_px}px;",
                                role: with_lightbox.then_some("button"),
                                tabindex: with_lightbox.then_some(0),
                                onclick: move |_| {
                                    if with_lightbox {
                                        selected_index.set(Some(idx));
                                    }
                                },
                                onkeydown: move |e| {
                                    if with_lightbox {
                                        match e.key() {
                                            Key::Enter => {
                                                e.prevent_default();
                                                selected_index.set(Some(idx));
                                            }
                                            Key::Character(ref c) if c == " " => {
                                                e.prevent_default();
                                                selected_index.set(Some(idx));
                                            }
                                            _ => {}
                                        }
                                    }
                                },

                                img {
                                    src: "{src}",
                                    alt: "{title.clone().unwrap_or_default()}",
                                    class: "{img_class}",
                                    style: "{img_style}",
                                    loading: "lazy",
                                }

                                if title.is_some() || sub.is_some() {
                                    div { class: "absolute inset-x-0 bottom-0 p-3 bg-gradient-to-t from-black/90 via-black/50 to-transparent opacity-0 group-hover:opacity-100 transition-opacity flex flex-col justify-end",
                                        if let Some(t) = &title {
                                            span { class: "sd-masonry__title text-sm font-semibold truncate", "{t}" }
                                        }
                                        if let Some(s) = &sub {
                                            span { class: "sd-masonry__subtitle text-xs truncate", "{s}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Lightbox Modal
            if let Some(idx) = selected_index() {
                if let Some(item) = items.get(idx) {
                    {
                        let cur_src = item.src.clone();
                        let cur_title = item.title.clone();
                        let cur_sub = item.subtitle.clone();

                        rsx! {
                            div {
                                id: "{lightbox_id}",
                                class: "fixed inset-0 z-layer-modal bg-black/95 backdrop-blur-xl flex flex-col items-center justify-center p-4 select-none",
                                role: "dialog",
                                aria_modal: "true",
                                tabindex: -1,
                                onmounted: move |m| {
                                    let data = m.data();
                                    spawn(async move {
                                        let _ = data.set_focus(true).await;
                                    });
                                },
                                onclick: move |_| selected_index.set(None),
                                onkeydown: move |e| match e.key() {
                                    Key::Escape => {
                                        e.stop_propagation();
                                        selected_index.set(None);
                                    }
                                    Key::ArrowLeft => {
                                        e.stop_propagation();
                                        if let Some(i) = selected_index() {
                                            if i > 0 {
                                                selected_index.set(Some(i - 1));
                                            } else if total > 0 {
                                                selected_index.set(Some(total - 1));
                                            }
                                        }
                                    }
                                    Key::ArrowRight => {
                                        e.stop_propagation();
                                        if let Some(i) = selected_index() {
                                            if i + 1 < total {
                                                selected_index.set(Some(i + 1));
                                            } else {
                                                selected_index.set(Some(0));
                                            }
                                        }
                                    }
                                    _ => {}
                                },

                                // Barra superiore
                                div {
                                    class: "sd-masonry__lightbox-bar absolute top-4 inset-x-4 flex items-center justify-between z-10",
                                    onclick: move |e| e.stop_propagation(),

                                    div { class: "flex items-center gap-2",
                                        span { class: "font-mono text-xs px-2.5 py-1 rounded bg-white/10",
                                            "{idx + 1} / {total}"
                                        }
                                        if let Some(t) = &cur_title {
                                            span { class: "text-sm font-semibold text-white", "{t}" }
                                        }
                                    }

                                    button {
                                        r#type: "button",
                                        "aria-label": "{locale.masonry_lightbox_close}",
                                        class: "p-2 rounded-lg bg-white/10 hover:bg-white/20 text-white transition-colors cursor-pointer",
                                        onclick: move |_| selected_index.set(None),
                                        Icon { kind: IconKind::X, size: 20 }
                                    }
                                }

                                // Navigation buttons
                                button {
                                    r#type: "button",
                                    "aria-label": "{locale.masonry_lightbox_previous}",
                                    class: "sd-masonry__lightbox-nav absolute left-4 top-1/2 -translate-y-1/2 p-3 rounded-full transition-all cursor-pointer z-10",
                                    onclick: move |e| {
                                        e.stop_propagation();
                                        if let Some(i) = selected_index() {
                                            if i > 0 {
                                                selected_index.set(Some(i - 1));
                                            } else if total > 0 {
                                                selected_index.set(Some(total - 1));
                                            }
                                        }
                                    },
                                    Icon { kind: IconKind::ChevronLeft, size: 24 }
                                }

                                button {
                                    r#type: "button",
                                    "aria-label": "{locale.masonry_lightbox_next}",
                                    class: "sd-masonry__lightbox-nav absolute right-4 top-1/2 -translate-y-1/2 p-3 rounded-full transition-all cursor-pointer z-10",
                                    onclick: move |e| {
                                        e.stop_propagation();
                                        if let Some(i) = selected_index() {
                                            if i + 1 < total {
                                                selected_index.set(Some(i + 1));
                                            } else {
                                                selected_index.set(Some(0));
                                            }
                                        }
                                    },
                                    Icon { kind: IconKind::ChevronRight, size: 24 }
                                }

                                // Immagine principale
                                div {
                                    class: "sd-masonry__lightbox-frame max-w-5xl max-h-[80vh] flex flex-col items-center justify-center overflow-hidden",
                                    onclick: move |e| e.stop_propagation(),

                                    img {
                                        src: "{cur_src}",
                                        alt: "{cur_title.clone().unwrap_or_default()}",
                                        class: "max-w-full max-h-[75vh] object-contain",
                                    }

                                    if let Some(sub_text) = cur_sub {
                                        div { class: "sd-masonry__lightbox-caption w-full p-3 text-center text-xs",
                                            "{sub_text}"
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
    fn masonry_img_style_zero_config_is_empty() {
        // No aspect ratio (or an invalid one) keeps the historical empty
        // style so the `h-auto` class flow is untouched (issue #115).
        assert_eq!(masonry_img_style(None), "");
        assert_eq!(masonry_img_style(Some(0.0)), "");
        assert_eq!(masonry_img_style(Some(-1.5)), "");
        assert_eq!(masonry_img_style(Some(f64::NAN)), "");
        assert_eq!(masonry_img_style(Some(f64::INFINITY)), "");
    }

    #[test]
    fn masonry_img_style_applies_valid_ratio() {
        assert_eq!(masonry_img_style(Some(1.0)), "aspect-ratio: 1;");
        assert_eq!(masonry_img_style(Some(0.5)), "aspect-ratio: 0.5;");
        let r = 16.0 / 9.0;
        assert_eq!(masonry_img_style(Some(r)), format!("aspect-ratio: {r};"));
    }
}
