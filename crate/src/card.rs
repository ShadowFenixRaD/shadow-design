use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum CardShadow {
    None,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl CardShadow {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            CardShadow::None => "sd-card--shadow-none",
            CardShadow::Sm => "sd-card--shadow-sm",
            CardShadow::Md => "sd-card--shadow-md",
            CardShadow::Lg => "sd-card--shadow-lg",
            CardShadow::Xl => "sd-card--shadow-xl",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum CardVariant {
    #[default]
    Default,
    Elevated,
    Interactive,
    Metric,
}

impl CardVariant {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            CardVariant::Default => "",
            CardVariant::Elevated => "sd-card--elevated",
            CardVariant::Interactive => "sd-card--interactive",
            CardVariant::Metric => "sd-card--metric",
        }
    }
}

/// Computes the header layout modifier class based on avatar and title/subtitle presence.
#[must_use]
fn card_header_layout_class(has_avatar: bool, has_title_or_sub: bool) -> &'static str {
    if has_avatar && has_title_or_sub {
        "sd-card__header--with-avatar"
    } else if has_avatar {
        "sd-card__header--avatar-only"
    } else if has_title_or_sub {
        "sd-card__header--title-only"
    } else {
        ""
    }
}

/// Builds the CSS class string for `Card`.
#[must_use]
fn build_card_classes(
    variant: CardVariant,
    shadow: CardShadow,
    is_actionable: bool,
    hover_glow: bool,
    glow: Option<bool>,
    overflow_hidden: bool,
    class: &str,
) -> String {
    let actionable_class = if is_actionable {
        "sd-card--actionable"
    } else {
        ""
    };
    let overflow_class = if overflow_hidden {
        "sd-card--overflow-hidden"
    } else {
        ""
    };

    let resolved = crate::util::resolve_component_theme(
        "card",
        crate::a11y::ControlSize::Md,
        glow,
        class,
        "sd-card--glow",
    );
    let hover_glow_class = if glow.is_none() && (hover_glow || variant == CardVariant::Interactive)
    {
        "sd-card--hover-glow"
    } else {
        ""
    };

    [
        "sd-card",
        resolved.base_override.as_str(),
        variant.scss_class(),
        actionable_class,
        shadow.scss_class(),
        resolved.radius_class.as_str(),
        resolved.glow_class.as_str(),
        hover_glow_class,
        overflow_class,
        resolved.class_modifiers.as_str(),
        class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Card component with support for multiple visual variants, elevations, media, and interactive models.
///
/// ### Accessibility & Interactive Behavior
/// When using `CardVariant::Interactive`, provide either `onclick` or `href`:
/// - When `href` is specified, the title renders as an accessible link (`<a>`) with a stretched link
///   overlay so the entire card is clickable while maintaining valid document outline.
/// - When `onclick` is specified, the card root gains `role="button"`, `tabindex="0"`, and activates
///   on both `Enter` and `Space`.
/// - Note: Interactive child controls (buttons, dropdown triggers, links) nested inside an interactive
///   card should call `evt.stop_propagation()` to prevent triggering the card's parent action.
#[component]
pub fn Card(
    #[props(default)] id: Option<String>,
    #[props(default)] title: Option<String>,
    #[props(default)] subtitle: Option<String>,
    /// Semantic heading level for the title (1-6, clamped). Default: 3.
    #[props(default)]
    heading_level: Option<u8>,
    #[props(default)] avatar: Option<Element>,
    #[props(default)] variant: CardVariant,
    #[props(default)] shadow: CardShadow,
    #[props(default)] hover_glow: bool,
    #[props(default)] glow: Option<bool>,
    #[props(default = false)] overflow_hidden: bool,
    #[props(default)] class: String,
    #[props(default)] progress: Option<f32>,
    #[props(default)] buttons: Option<Element>,
    #[props(default)] image: Option<String>,
    #[props(default)] image_alt: Option<String>,
    #[props(default)] image_height: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)] href: Option<String>,
    #[props(default)] footer: Option<Element>,
    #[props(default)] children: Element,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let card_id = crate::a11y::use_unique_id("card", id);
    let title_id = format!("{card_id}-title");

    let effective_onclick = onclick.or(on_click);
    let is_link = href.is_some();
    let is_button = !is_link && effective_onclick.is_some();
    let is_actionable = is_link || is_button;

    let has_avatar = avatar.is_some();
    let has_title_or_sub = title.is_some() || subtitle.is_some();
    let header_layout_class = card_header_layout_class(has_avatar, has_title_or_sub);

    // A11Y-21: configurable heading level (clamped 1-6, explicit if/else).
    let heading_level = heading_level.unwrap_or(3);
    let title_heading_level: u8 = heading_level.clamp(1, 6);

    let alt_str = image_alt.as_deref().unwrap_or_default();
    let img_style = image_height
        .as_deref()
        .map(|h| format!("height: {h};"))
        .unwrap_or_default();

    let progress_element = if let Some(prog_val) = progress {
        rsx! {
            div {
                class: "sd-card__progress",
                crate::progress::ProgressBar {
                    value: prog_val,
                    size: crate::progress::ProgressSize::Sm,
                }
            }
        }
    } else {
        rsx! {}
    };

    let card_class = build_card_classes(
        variant,
        shadow,
        is_actionable,
        hover_glow,
        glow,
        overflow_hidden,
        &class,
    );

    let card_id_kd = card_id.clone();
    let handle_keydown = move |evt: KeyboardEvent| {
        if is_button && (evt.key() == Key::Enter || evt.key() == Key::Character(" ".to_string())) {
            evt.prevent_default();
            let script = format!(
                "document.getElementById({})?.click();",
                crate::a11y::js_string(&card_id_kd)
            );
            let _ = document::eval(&script);
        }
    };

    rsx! {
        div {
            id: "{card_id}",
            class: "{card_class}",
            role: if is_button { Some("button") } else { None },
            tabindex: if is_button { Some("0") } else { None },
            "aria-labelledby": if is_button && title.is_some() { Some(title_id.as_str()) } else { None },
            onclick: move |evt| {
                if let Some(h) = &effective_onclick {
                    h.call(evt);
                }
            },
            onkeydown: handle_keydown,
            ..attributes,

            // Intestazione con Avatar, Titolo e Sottotitolo
            if has_avatar || has_title_or_sub {
                div {
                    class: "sd-card__header {header_layout_class}",
                    if let Some(av) = avatar {
                        div { class: "sd-card__avatar", {av} }
                    }
                    if has_title_or_sub {
                        div {
                            class: "sd-card__header-text",
                            if let Some(t) = &title {
                                h3 {
                                    id: "{title_id}",
                                    class: "sd-card__title",
                                    role: "heading",
                                    "aria-level": "{title_heading_level}",
                                    "data-sd-heading-level": "{title_heading_level}",
                                    if let Some(url) = &href {
                                        a {
                                            href: "{url}",
                                            class: "sd-card__link",
                                            "{t}"
                                        }
                                    } else {
                                        "{t}"
                                    }
                                }
                            }
                            if let Some(s) = &subtitle {
                                p { class: "sd-card__subtitle", "{s}" }
                            }
                        }
                    }
                }
            } else if let Some(url) = &href {
                a {
                    href: "{url}",
                    class: "sd-card__link",
                    "aria-label": "Card link",
                }
            }

            // Main card body
            div {
                class: "sd-card__body",
                {children}
            }

            // Progress bar section
            {progress_element}

            // Bottom buttons / actions section
            if let Some(btns) = buttons {
                div {
                    class: "sd-card__buttons",
                    {btns}
                }
            }

            // Bottom image section (fills the bottom edge following borders)
            if let Some(img_url) = image {
                div {
                    class: "sd-card__image-container",
                    img {
                        src: "{img_url}",
                        alt: "{alt_str}",
                        class: "sd-card__image",
                        style: "{img_style}",
                    }
                }
            }

            // Card footer
            if let Some(f) = footer {
                div {
                    class: "sd-card__footer",
                    {f}
                }
            }
        }
    }
}
