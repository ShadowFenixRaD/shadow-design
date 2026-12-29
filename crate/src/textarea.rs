use crate::close_button::{CloseButton, CloseButtonSize, CloseButtonVariant};
use crate::locale::use_locale;
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// Computes the visible row count for `Textarea` given autosize and bounds.
#[must_use]
pub fn compute_textarea_rows(
    text: &str,
    autosize: bool,
    min_rows: usize,
    max_rows: Option<usize>,
) -> usize {
    if !autosize {
        return min_rows;
    }
    let lines = if text.is_empty() {
        1
    } else {
        text.lines().count().max(1)
    };
    let rows = lines.max(min_rows);
    match max_rows {
        Some(max_r) => rows.min(max_r),
        None => rows,
    }
}

/// Returns the CSS `resize` property string for `Textarea`.
#[must_use]
fn textarea_resize_style(resize_width: bool, resize_height: bool) -> &'static str {
    match (resize_width, resize_height) {
        (true, true) => "resize: both;",
        (true, false) => "resize: horizontal;",
        (false, true) => "resize: vertical;",
        (false, false) => "resize: none;",
    }
}

/// Formats the character counter label for `Textarea`.
///
/// The unbounded form is localized through [`Locale::format_char_count`]
/// (issue #114); the bounded `{count} / {max}` form stays numeric and
/// language-neutral.
#[must_use]
fn format_textarea_counter(
    char_count: usize,
    max_length: Option<usize>,
    locale: &crate::locale::Locale,
) -> String {
    if let Some(max) = max_length {
        format!("{char_count} / {max}")
    } else {
        locale.format_char_count(char_count)
    }
}

/// Builds the CSS class string for the `Textarea` wrapper element.
#[must_use]
fn build_textarea_wrapper_classes(class: &str) -> String {
    let (_, class_modifiers) = crate::util::resolve_component_base_and_modifiers("textarea", class);
    ["sd-textarea-wrapper", class_modifiers.as_str(), class]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds the CSS class string for the `<textarea>` element.
#[must_use]
fn build_textarea_classes(
    autosize: bool,
    has_error: bool,
    disabled: bool,
    has_clear_btn: bool,
    glow: Option<bool>,
    class: &str,
) -> String {
    let resolved = crate::util::resolve_component_theme(
        "textarea",
        crate::a11y::ControlSize::Md,
        glow,
        class,
        "sd-textarea--glow",
    );
    let autosize_class = if autosize {
        "sd-textarea--autosize"
    } else {
        ""
    };
    let error_class = if has_error { "sd-textarea--error" } else { "" };
    let disabled_class = if disabled {
        "sd-textarea--disabled"
    } else {
        ""
    };
    let clear_padding_class = if has_clear_btn {
        "sd-textarea--has-clear"
    } else {
        ""
    };
    [
        "sd-textarea",
        autosize_class,
        error_class,
        disabled_class,
        clear_padding_class,
        resolved.base_override.as_str(),
        resolved.radius_class.as_str(),
        resolved.glow_class.as_str(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Multiline `Textarea` component with reactive autosize, character count,
/// quick clear (clearable), and Shadow theme integration.
#[component]
pub fn Textarea(
    /// Reactive signal for the multiline text content.
    #[props(optional)]
    value: Option<Signal<String>>,
    /// Descriptive label positioned above the field.
    #[props(default)]
    label: Option<String>,
    /// Informative placeholder text shown when the field is empty.
    #[props(default)]
    placeholder: Option<String>,
    /// Helper text or secondary instruction below the field (canonical name: `description`).
    #[props(default)]
    description: Option<String>,
    /// Legacy alias for `description`; ignored when `description` is set.
    #[props(default)]
    help_text: Option<String>,
    /// Error message that highlights the border in crimson/error and shows the message.
    #[props(default)]
    error: Option<String>,
    /// Disables the field, preventing interaction.
    #[props(default)]
    disabled: bool,
    /// Makes the field read-only.
    #[props(default)]
    readonly: bool,
    /// Minimum number of visible rows (default: 3).
    #[props(default = 3)]
    min_rows: usize,
    /// Maximum number of rows for autosize expansion (default: None, unlimited).
    #[props(default)]
    max_rows: Option<usize>,
    /// Enables automatic vertical expansion proportional to typed lines.
    #[props(default)]
    autosize: bool,
    /// Shows the character count in the bottom right.
    #[props(default)]
    show_count: bool,
    /// Maximum number of characters allowed.
    #[props(default)]
    max_length: Option<usize>,
    /// Shows a quick (X) button to clear the content.
    #[props(default)]
    clearable: bool,
    /// Allows manually resizing the width at the bottom right (horizontal or both resize).
    #[props(default)]
    resize_width: bool,
    /// Allows manually resizing the height at the bottom right (vertical or both resize).
    #[props(default)]
    resize_height: bool,
    /// Perimeter optical glow coordinated with the active theme.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Callback invoked on every text change.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, String::new);
    let description = description.or(help_text);
    let text_val = value();
    let locale = use_locale();
    let textarea_id = crate::a11y::use_unique_id("textarea", None);
    let err_id = error.as_ref().map(|_| format!("{textarea_id}-err"));
    let help_id = if error.is_none() && description.is_some() {
        Some(format!("{textarea_id}-help"))
    } else {
        None
    };
    let described_by = err_id.as_ref().or(help_id.as_ref());
    let char_count = text_val.chars().count();

    let rows_to_display = compute_textarea_rows(&text_val, autosize, min_rows, max_rows);
    let resize_style = textarea_resize_style(resize_width, resize_height);
    let has_clear_btn = clearable && !text_val.is_empty() && !disabled && !readonly;
    let wrapper_class = build_textarea_wrapper_classes(&class);
    let textarea_class = build_textarea_classes(
        autosize,
        error.is_some(),
        disabled,
        has_clear_btn,
        glow,
        &class,
    );
    let is_at_limit = max_length.is_some_and(|max| char_count >= max);
    let counter_text = format_textarea_counter(char_count, max_length, &locale);

    rsx! {
        div {
            class: "{wrapper_class}",
            if let Some(lbl) = label {
                label { r#for: "{textarea_id}", class: "sd-textarea-label", "{lbl}" }
            }
            div {
                class: "sd-textarea-container",
                textarea {
                    id: "{textarea_id}",
                    "aria-invalid": if error.is_some() { "true" } else { "false" },
                    "aria-describedby": described_by.map(|s| s.as_str()),
                    class: "{textarea_class}",
                    style: "{resize_style}",
                    placeholder: placeholder.unwrap_or_default(),
                    disabled,
                    readonly,
                    rows: "{rows_to_display}",
                    maxlength: max_length.map(|m| m.to_string()),
                    value: "{text_val}",
                    oninput: move |e| {
                        let new_val = e.value();
                        *value.write() = new_val.clone();
                        if let Some(h) = &on_change {
                            h.call(new_val);
                        }
                    },
                }

                if has_clear_btn {
                    CloseButton {
                        size: CloseButtonSize::Sm,
                        variant: CloseButtonVariant::Subtle,
                        aria_label: locale.clear_text.clone(),
                        class: "sd-textarea-clear",
                        onclick: move |e: MouseEvent| {
                            e.stop_propagation();
                            *value.write() = String::new();
                            if let Some(h) = &on_change {
                                h.call(String::new());
                            }
                        },
                    }
                }
            }

            if error.is_some() || description.is_some() || show_count {
                div {
                    class: "sd-textarea-footer",
                    if let Some(ref err) = error {
                        span {
                            id: err_id.as_deref(),
                            class: "sd-textarea-error",
                            role: "alert",
                            Icon { kind: IconKind::AlertCircle, size: 14 }
                            span { "{err}" }
                        }
                    } else if let Some(help) = description {
                        span { id: help_id.as_deref(), class: "sd-textarea-help", "{help}" }
                    } else {
                        span {}
                    }

                    if show_count {
                        span {
                            class: if is_at_limit { "sd-textarea-counter sd-textarea-counter--limit" } else { "sd-textarea-counter" },
                            "{counter_text}"
                        }
                    }
                }
            }
        }
    }
}

/// Variant with dynamic vertical expansion proportional to content enabled by default.
#[component]
pub fn AutoResizeTextarea(
    /// Reactive signal for the multiline text content.
    #[props(optional)]
    value: Option<Signal<String>>,
    /// Upper descriptive label.
    #[props(default)]
    label: Option<String>,
    /// Informative placeholder text shown when the field is empty.
    #[props(default)]
    placeholder: Option<String>,
    /// Helper text or secondary instruction below the field (canonical name: `description`).
    #[props(default)]
    description: Option<String>,
    /// Legacy alias for `description`; ignored when `description` is set.
    #[props(default)]
    help_text: Option<String>,
    /// Error message.
    #[props(default)]
    error: Option<String>,
    /// Disables the field.
    #[props(default)]
    disabled: bool,
    /// Makes the field read-only.
    #[props(default)]
    readonly: bool,
    /// Minimum number of visible rows (default: 2).
    #[props(default = 2)]
    min_rows: usize,
    /// Maximum number of rows for autosize expansion (default: None).
    #[props(default)]
    max_rows: Option<usize>,
    /// Shows the character count in the bottom right.
    #[props(default)]
    show_count: bool,
    /// Maximum number of characters allowed.
    #[props(default)]
    max_length: Option<usize>,
    /// Shows a quick button to clear the text.
    #[props(default)]
    clearable: bool,
    /// Allows manually resizing the width at the bottom right (horizontal or both resize).
    #[props(default)]
    resize_width: bool,
    /// Allows manually resizing the height at the bottom right (vertical or both resize).
    #[props(default)]
    resize_height: bool,
    /// Perimeter optical glow coordinated with the active theme.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Callback invoked on every text change.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
) -> Element {
    let value = crate::util::use_controllable_signal(value, String::new);
    rsx! {
        Textarea {
            value,
            label,
            placeholder,
            description,
            help_text,
            error,
            disabled,
            readonly,
            min_rows,
            max_rows,
            autosize: true,
            show_count,
            max_length,
            clearable,
            resize_width,
            resize_height,
            glow,
            class,
            on_change,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_autosize_row_calculation() {
        let text = "riga 1\nriga 2\nriga 3\nriga 4\n";
        // lines() esclude l'eventuale newline finale vuoto per evitare spazio morto
        let lines = text.lines().count().max(1);
        assert_eq!(lines, 4);

        let min_rows = 2;
        let max_rows = 3;
        let calculated = lines.max(min_rows).min(max_rows);
        assert_eq!(calculated, 3);
    }

    #[test]
    fn test_char_count() {
        let text = "ombra fenice";
        assert_eq!(text.chars().count(), 12);
    }
}
