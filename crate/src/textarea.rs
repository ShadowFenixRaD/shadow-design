use crate::close_button::{CloseButton, CloseButtonSize, CloseButtonVariant};
use crate::locale::use_locale;
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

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
    /// Helper text or secondary instruction below the field.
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
    let resolved = crate::util::resolve_component_theme(
        "textarea",
        crate::a11y::ControlSize::Md,
        glow,
        &class,
        "sd-textarea--glow",
    );
    let base_override = resolved.base_override;
    let class_modifiers = resolved.class_modifiers;
    let radius_class = resolved.radius_class;
    let glow_class = resolved.glow_class;

    let text_val = value();
    let locale = use_locale();
    let textarea_id = crate::a11y::use_unique_id("textarea", None);
    let err_id = if error.is_some() {
        Some(format!("{}-err", textarea_id))
    } else {
        None
    };
    let help_id = if error.is_none() && help_text.is_some() {
        Some(format!("{}-help", textarea_id))
    } else {
        None
    };
    let described_by = err_id.as_ref().or(help_id.as_ref());
    let char_count = text_val.chars().count();

    // Calcolo righe dinamiche per autosize
    let rows_to_display = if autosize {
        let lines = if text_val.is_empty() {
            1
        } else {
            text_val.lines().count().max(1)
        };
        let mut r = lines.max(min_rows);
        if let Some(max_r) = max_rows {
            r = r.min(max_r);
        }
        r
    } else {
        min_rows
    };

    let resize_style = match (resize_width, resize_height) {
        (true, true) => "resize: both;",
        (true, false) => "resize: horizontal;",
        (false, true) => "resize: vertical;",
        (false, false) => "resize: none;",
    };

    let has_clear_btn = clearable && !text_val.is_empty() && !disabled && !readonly;

    let autosize_class = if autosize { "sd-textarea--autosize" } else { "" };
    let error_class = if error.is_some() { "sd-textarea--error" } else { "" };
    let disabled_class = if disabled { "sd-textarea--disabled" } else { "" };
    let clear_padding_class = if has_clear_btn { "sd-textarea--has-clear" } else { "" };

    let is_at_limit = if let Some(max) = max_length {
        char_count >= max
    } else {
        false
    };

    rsx! {
        div {
            class: "sd-textarea-wrapper {class_modifiers} {class}",
            if let Some(lbl) = label {
                label { r#for: "{textarea_id}", class: "sd-textarea-label", "{lbl}" }
            }
            div {
                class: "sd-textarea-container",
                textarea {
                    id: "{textarea_id}",
                    "aria-invalid": if error.is_some() { "true" } else { "false" },
                    "aria-describedby": described_by.map(|s| s.as_str()),
                    class: "sd-textarea {autosize_class} {error_class} {disabled_class} {clear_padding_class} {base_override} {radius_class} {glow_class}",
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

            if error.is_some() || help_text.is_some() || show_count {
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
                    } else if let Some(help) = help_text {
                        span { id: help_id.as_deref(), class: "sd-textarea-help", "{help}" }
                    } else {
                        span {}
                    }

                    if show_count {
                        span {
                            class: if is_at_limit { "sd-textarea-counter sd-textarea-counter--limit" } else { "sd-textarea-counter" },
                            if let Some(max) = max_length {
                                "{char_count} / {max}"
                            } else {
                                "{char_count} characters"
                            }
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
    /// Helper text or secondary instruction below the field.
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
