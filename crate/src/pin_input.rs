use crate::a11y::{use_unique_id, ControlSize};
use dioxus::prelude::*;

/// Visual size of individual PIN/OTP input cells.
pub type PinInputSize = ControlSize;

/// Mode for input characters accepted by [`PinInput`].
///
/// Preferred over the legacy [`PinInputProps::numeric_only`] boolean: pass it
/// via [`PinInputProps::input_type`]. When `input_type` is set it takes
/// precedence; when it is `None` the legacy `numeric_only` flag keeps
/// working exactly as before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PinInputType {
    /// Accepts all alphanumeric characters (letters and numbers).
    #[default]
    Alphanumeric,
    /// Accepts numeric characters only ('0'..='9').
    Numeric,
}

impl PinInputType {
    /// Whether this type restricts input to ASCII digits only.
    #[must_use]
    pub const fn is_numeric(self) -> bool {
        matches!(self, Self::Numeric)
    }
}

/// Resolves the effective numeric-only constraint for a [`PinInput`].
///
/// `input_type` wins when present; otherwise the legacy `numeric_only`
/// boolean is used unchanged (backward-compatible default).
#[must_use]
pub(crate) fn resolve_pin_numeric(input_type: Option<PinInputType>, numeric_only: bool) -> bool {
    input_type.map_or(numeric_only, PinInputType::is_numeric)
}

/// Properties for configuring the [`PinInput`] / OTP component.
#[derive(Props, Clone, PartialEq)]
pub struct PinInputProps {
    /// Reactive string signal binding the full PIN value.
    #[props(optional)]
    pub value: Option<Signal<String>>,
    /// Number of individual digit or character cells to display (typically 4 or 6).
    #[props(default = 4)]
    pub length: usize,
    /// Whether to obscure the entered characters with a mask dot (password style).
    #[props(default = false)]
    pub mask: bool,
    /// Character mode for the cells ([`PinInputType::Numeric`] restricts to
    /// digits, [`PinInputType::Alphanumeric`] allows letters and numbers).
    /// Takes precedence over the legacy [`Self::numeric_only`] flag when set.
    #[props(default)]
    pub input_type: Option<PinInputType>,
    /// Legacy flag: whether only numeric digits (0-9) are allowed.
    /// Prefer [`Self::input_type`]; kept for backward compatibility and used
    /// whenever `input_type` is `None`.
    #[props(default = false)]
    pub numeric_only: bool,
    /// Whether the inputs are disabled and non-interactive.
    #[props(default = false)]
    pub disabled: bool,
    /// Whether the component is in an error state.
    #[props(default = false)]
    pub error: bool,
    /// Visual size of the input boxes (Sm, Md, Lg).
    #[props(default = ControlSize::Md)]
    pub size: ControlSize,
    /// Custom placeholder character or symbol for empty cells (e.g. "○" or "•").
    #[props(default)]
    pub placeholder: Option<String>,
    /// Optional custom gap override between input cells.
    #[props(default)]
    pub gap: Option<String>,
    /// Whether to automatically focus the first cell on mount.
    #[props(default = false)]
    pub auto_focus: bool,
    /// Accessibility label for the group of inputs.
    #[props(default)]
    pub aria_label: Option<String>,
    /// Optional additional CSS classes applied to the root container.
    #[props(default)]
    pub class: Option<String>,
    /// Callback triggered when all `length` digits/characters are filled.
    #[props(default)]
    pub on_complete: Option<EventHandler<String>>,
    /// Callback triggered whenever the combined PIN value changes.
    #[props(default)]
    pub on_change: Option<EventHandler<String>>,
}

/// Helper function to sanitize and fit a raw string to the PinInput constraints.
#[must_use]
pub fn sanitize_pin_value(raw: &str, length: usize, numeric_only: bool) -> String {
    let filtered: String = if numeric_only {
        raw.chars().filter(|c| c.is_ascii_digit()).collect()
    } else {
        raw.chars().filter(|c| c.is_alphanumeric()).collect()
    };
    filtered.chars().take(length).collect()
}

/// Builds the CSS class string for the `PinInput` container.
#[must_use]
fn build_pin_container_classes(
    size: ControlSize,
    error: bool,
    disabled: bool,
    extra_class: Option<&str>,
) -> String {
    let size_modifier = match size {
        ControlSize::Sm => "sd-pin-input--sm",
        ControlSize::Md => "sd-pin-input--md",
        ControlSize::Lg => "sd-pin-input--lg",
    };
    let error_modifier = if error { "sd-pin-input--error" } else { "" };
    let disabled_modifier = if disabled {
        "sd-pin-input--disabled"
    } else {
        ""
    };
    [
        "sd-pin-input",
        size_modifier,
        error_modifier,
        disabled_modifier,
        extra_class.unwrap_or(""),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Returns the CSS class string for an individual PIN cell.
#[must_use]
fn build_pin_cell_classes(is_filled: bool) -> &'static str {
    if is_filled {
        "sd-pin-input__cell sd-pin-input__cell--filled"
    } else {
        "sd-pin-input__cell"
    }
}

/// Applies sanitized input at `index`, returning `(next_value, optional_focus_cell_index)`.
///
/// The stored value is always gap-free: characters are packed left-to-right. Typing into
/// a cell before earlier cells are filled appends at the end of the value instead of
/// introducing `' '` placeholder gaps, which `sanitize_pin_value` would later collapse,
/// desynchronizing cell positions and focus.
#[must_use]
fn apply_pin_input(
    chars: &[char],
    index: usize,
    filtered: &str,
    length: usize,
) -> (String, Option<usize>) {
    if filtered.is_empty() {
        let mut new_chars = chars.to_vec();
        if index < new_chars.len() {
            new_chars.remove(index);
        }
        return (new_chars.into_iter().collect(), None);
    }

    let in_chars: Vec<char> = filtered.chars().collect();
    let mut new_chars = chars.to_vec();
    // Clamp the insertion point to the current value length: gaps are never stored.
    let start = index.min(new_chars.len()).min(length);
    if in_chars.len() == 1 {
        if start < new_chars.len() {
            new_chars[start] = in_chars[0];
        } else if start < length {
            new_chars.push(in_chars[0]);
        }
        let next_focus = if start + 1 < length {
            Some(start + 1)
        } else {
            None
        };
        (new_chars.into_iter().take(length).collect(), next_focus)
    } else {
        for (offset, ch) in in_chars.iter().copied().enumerate() {
            let target = start + offset;
            if target >= length {
                break;
            }
            if target < new_chars.len() {
                new_chars[target] = ch;
            } else {
                new_chars.push(ch);
            }
        }
        let target_focus = (start + in_chars.len()).min(length.saturating_sub(1));
        (
            new_chars.into_iter().take(length).collect(),
            Some(target_focus),
        )
    }
}

/// Extracts the newly inserted characters from a cell's raw input event.
///
/// Each cell holds at most one character (`maxlength="1"`), so when the cell already
/// contains a character that is re-sent unchanged as the first character of the raw
/// value, it is not treated as new text (delta-only, prevents character duplication).
/// A changed or replaced first character means the whole filtered value is new text.
#[must_use]
fn pin_inserted_chars(prev_char: Option<char>, filtered: &str) -> String {
    match prev_char {
        Some(c) => {
            let mut iter = filtered.chars();
            if iter.next() == Some(c) {
                iter.collect()
            } else {
                filtered.to_string()
            }
        }
        None => filtered.to_string(),
    }
}

/// Removes the character at `index` from `chars` and returns the updated string.
#[must_use]
fn remove_pin_char_at(chars: &[char], index: usize) -> String {
    let mut new_chars = chars.to_vec();
    if index < new_chars.len() {
        new_chars.remove(index);
    }
    new_chars.into_iter().collect()
}

/// Builds a JS snippet to focus and optionally select a cell element by ID.
#[must_use]
fn focus_cell_script(cell_id: &str, select: bool) -> String {
    if select {
        format!(
            "const el = document.getElementById(\"{cell_id}\"); if (el) {{ el.focus(); el.select(); }}"
        )
    } else {
        format!("const el = document.getElementById(\"{cell_id}\"); if (el) {{ el.focus(); }}")
    }
}

/// Tactile, segmented PIN and OTP code input component.
///
/// Supports automatic next-cell focus advance, backspace navigation,
/// full-string paste distribution, numeric-only constraint, and password masking.
#[component]
pub fn PinInput(props: PinInputProps) -> Element {
    let value = crate::util::use_controllable_signal(props.value, String::new);
    let group_id = use_unique_id("pin-input", None);

    let container_class = build_pin_container_classes(
        props.size,
        props.error,
        props.disabled,
        props.class.as_deref(),
    );
    let aria_label = props
        .aria_label
        .clone()
        .unwrap_or_else(|| "PIN code input".to_string());
    let default_ph = props.placeholder.clone().unwrap_or_else(|| "○".to_string());

    let auto_focus = props.auto_focus;
    let disabled = props.disabled;
    let gid_clone = group_id.clone();
    use_effect(move || {
        if auto_focus && !disabled {
            let first_cell = format!("{gid_clone}-cell-0");
            let _ = document::eval(&focus_cell_script(&first_cell, false));
        }
    });

    let numeric = resolve_pin_numeric(props.input_type, props.numeric_only);
    let current_val = value.read().clone();
    let sanitized = sanitize_pin_value(&current_val, props.length, numeric);
    let chars: Vec<char> = sanitized.chars().collect();

    rsx! {
        div {
            class: "{container_class}",
            role: "group",
            aria_label: "{aria_label}",
            aria_disabled: if props.disabled { "true" } else { "false" },
            style: props.gap.as_ref().map(|g| format!("gap: {g};")),

            for i in 0..props.length {
                {
                    let cell_id = format!("{group_id}-cell-{i}");
                    let cell_char = chars.get(i).copied();
                    let cell_value = cell_char.map(|c| c.to_string()).unwrap_or_default();
                    let cell_class = build_pin_cell_classes(cell_char.is_some());

                    let cell_type = if props.mask { "password" } else { "text" };
                    let input_mode = if numeric { "numeric" } else { "text" };
                    let pattern = if numeric { "[0-9]*" } else { "[a-zA-Z0-9]*" };

                    let cell_id_click = cell_id.clone();
                    let gid_input = group_id.clone();
                    let chars_input = chars.clone();
                    let on_change_prop = props.on_change;
                    let on_complete_prop = props.on_complete;
                    let gid_keydown = group_id.clone();
                    let chars_keydown = chars.clone();
                    let mut val_input = value;
                    let mut val_keydown = value;

                    rsx! {
                        input {
                            key: "{cell_id}",
                            id: "{cell_id}",
                            r#type: "{cell_type}",
                            class: "{cell_class}",
                            value: "{cell_value}",
                            placeholder: "{default_ph}",
                            disabled: props.disabled,
                            inputmode: "{input_mode}",
                            pattern: "{pattern}",
                            maxlength: "1",
                            autocomplete: "one-time-code",
                            aria_label: format!("Digit {} of {}", i + 1, props.length),
                            aria_invalid: if props.error { "true" } else { "false" },

                            onclick: move |_| {
                                let cid = cell_id_click.clone();
                                let _ = document::eval(&format!(
                                    "const el = document.getElementById(\"{cid}\"); if (el) {{ el.select(); }}"
                                ));
                            },

                            oninput: move |evt: FormEvent| {
                                let raw = evt.value();
                                let filtered = sanitize_pin_value(&raw, props.length, numeric);
                                let inserted = pin_inserted_chars(chars_input.get(i).copied(), &filtered);
                                let (new_val, focus_idx) = apply_pin_input(&chars_input, i, &inserted, props.length);
                                let is_complete = !inserted.is_empty() && new_val.chars().count() == props.length;

                                val_input.set(new_val.clone());
                                if let Some(handler) = on_change_prop.as_ref() {
                                    handler.call(new_val.clone());
                                }
                                if is_complete {
                                    if let Some(complete) = on_complete_prop.as_ref() {
                                        complete.call(new_val);
                                    }
                                }
                                if let Some(target) = focus_idx {
                                    let target_id = format!("{gid_input}-cell-{target}");
                                    let _ = document::eval(&focus_cell_script(&target_id, true));
                                }
                            },

                            onkeydown: move |evt: KeyboardEvent| {
                                match evt.key() {
                                    Key::Backspace => {
                                        if cell_value.is_empty() && i > 0 {
                                            evt.prevent_default();
                                            if i - 1 < chars_keydown.len() {
                                                let new_val = remove_pin_char_at(&chars_keydown, i - 1);
                                                val_keydown.set(new_val.clone());
                                                if let Some(handler) = on_change_prop.as_ref() {
                                                    handler.call(new_val);
                                                }
                                            }
                                            let prev_id = format!("{gid_keydown}-cell-{}", i - 1);
                                            let _ = document::eval(&focus_cell_script(&prev_id, true));
                                        } else if !cell_value.is_empty() && i < chars_keydown.len() {
                                            let new_val = remove_pin_char_at(&chars_keydown, i);
                                            val_keydown.set(new_val.clone());
                                            if let Some(handler) = on_change_prop.as_ref() {
                                                handler.call(new_val);
                                            }
                                        }
                                    }
                                    Key::ArrowLeft if i > 0 => {
                                        let prev_id = format!("{gid_keydown}-cell-{}", i - 1);
                                        let _ = document::eval(&focus_cell_script(&prev_id, true));
                                    }
                                    Key::ArrowRight if i + 1 < props.length => {
                                        let next_id = format!("{gid_keydown}-cell-{}", i + 1);
                                        let _ = document::eval(&focus_cell_script(&next_id, true));
                                    }
                                    _ => {}
                                }
                            },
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
    fn test_sanitize_pin_value_numeric() {
        assert_eq!(sanitize_pin_value("12a3#4", 4, true), "1234");
        assert_eq!(sanitize_pin_value("987654321", 6, true), "987654");
        assert_eq!(sanitize_pin_value("no-digits", 4, true), "");
        assert_eq!(sanitize_pin_value("4 2", 4, true), "42");
    }

    #[test]
    fn test_sanitize_pin_value_alphanumeric() {
        assert_eq!(sanitize_pin_value("aB-12#c", 5, false), "aB12c");
        assert_eq!(sanitize_pin_value("HELLO", 4, false), "HELL");
        assert_eq!(sanitize_pin_value("!@#$%^", 4, false), "");
    }

    #[test]
    fn test_pin_inserted_chars_delta() {
        // Empty cell: everything is new text.
        assert_eq!(pin_inserted_chars(None, "5"), "5");
        // Existing char re-sent unchanged: no new text (no duplication).
        assert_eq!(pin_inserted_chars(Some('3'), "3"), "");
        // Replacement after select-all: whole value is new text.
        assert_eq!(pin_inserted_chars(Some('3'), "5"), "5");
        // Cell cleared: nothing inserted.
        assert_eq!(pin_inserted_chars(Some('3'), ""), "");
    }

    #[test]
    fn test_apply_pin_input_no_space_gaps() {
        // Typing into an empty later cell appends instead of padding with spaces.
        assert_eq!(apply_pin_input(&[], 2, "1", 4), ("1".to_string(), Some(1)));
        // Single char replaces in place and advances focus.
        assert_eq!(apply_pin_input(&[], 0, "2", 4), ("2".to_string(), Some(1)));
        // Typing into an occupied middle cell replaces in place and advances focus
        // (OTP convention). Issue #102 never demands shift-insertion: each cell is a
        // fixed position holding at most one char, so overwriting the focused cell's
        // char keeps positions stable and gaps-free.
        assert_eq!(
            apply_pin_input(&['1', '3'], 1, "2", 4),
            ("12".to_string(), Some(2))
        );
        // Empty insertion at an occupied index removes that char.
        assert_eq!(
            apply_pin_input(&['1', '2'], 0, "", 4),
            ("2".to_string(), None)
        );
        // Oversized paste is truncated to the cell count.
        assert_eq!(
            apply_pin_input(&[], 0, "12345", 4),
            ("1234".to_string(), Some(3))
        );
    }

    #[test]
    fn test_pin_input_type_default() {
        let default_type = PinInputType::default();
        assert_eq!(default_type, PinInputType::Alphanumeric);
        assert!(!default_type.is_numeric());
        assert!(PinInputType::Numeric.is_numeric());
    }

    #[test]
    fn test_resolve_pin_numeric_precedence() {
        // No input_type: legacy flag decides (zero-config behavior preserved).
        assert!(!resolve_pin_numeric(None, false));
        assert!(resolve_pin_numeric(None, true));
        // input_type set: it wins over the legacy flag.
        assert!(!resolve_pin_numeric(Some(PinInputType::Alphanumeric), true));
        assert!(resolve_pin_numeric(Some(PinInputType::Numeric), false));
    }

    #[test]
    fn test_control_size_class_modifiers() {
        assert_eq!(ControlSize::Sm.class_modifier(), "--sm");
        assert_eq!(ControlSize::Md.class_modifier(), "--md");
        assert_eq!(ControlSize::Lg.class_modifier(), "--lg");
    }
}
