use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

pub type CheckboxSize = crate::a11y::ControlSize;

pub trait CheckboxSizeExt {
    fn scss_class(&self) -> &'static str;
    fn icon_size(&self) -> u32;
}

impl CheckboxSizeExt for CheckboxSize {
    fn scss_class(&self) -> &'static str {
        match self {
            CheckboxSize::Sm => "sd-checkbox__box--sm",
            CheckboxSize::Md => "sd-checkbox__box--md",
            CheckboxSize::Lg => "sd-checkbox__box--lg",
        }
    }
    fn icon_size(&self) -> u32 {
        match self {
            CheckboxSize::Sm => 11,
            CheckboxSize::Md => 13,
            CheckboxSize::Lg => 16,
        }
    }
}

/// Combines optional description and error IDs for `aria-describedby`.
#[must_use]
fn build_described_by(desc_id: Option<&str>, err_id: Option<&str>) -> Option<String> {
    match (desc_id, err_id) {
        (Some(d), Some(e)) => Some(format!("{d} {e}")),
        (Some(d), None) => Some(d.to_string()),
        (None, Some(e)) => Some(e.to_string()),
        (None, None) => None,
    }
}

/// Builds the CSS class string for the `Checkbox` root `<label>` element.
#[must_use]
fn build_checkbox_root_classes(disabled: bool, class: &str) -> String {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("checkbox", class);
    let disabled_class = if disabled {
        "sd-checkbox--disabled"
    } else {
        ""
    };
    [
        "sd-checkbox",
        base_override.as_str(),
        disabled_class,
        class_modifiers.as_str(),
        class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Builds the CSS class string for the visual `Checkbox` box indicator.
#[must_use]
fn build_checkbox_box_classes(
    size: CheckboxSize,
    is_checked: bool,
    indeterminate: bool,
    has_error: bool,
    glow: Option<bool>,
    class: &str,
) -> String {
    let is_active = is_checked || indeterminate;
    let effective_glow = if is_active {
        Some(glow.unwrap_or(true))
    } else {
        glow
    };
    let resolved = crate::util::resolve_component_theme(
        "checkbox",
        size,
        effective_glow,
        class,
        "sd-checkbox__box--glow",
    );
    let checked_class = if is_active {
        "sd-checkbox__box--checked"
    } else {
        ""
    };
    let error_class = if has_error {
        "sd-checkbox__box--error"
    } else {
        ""
    };
    [
        "sd-checkbox__box",
        size.scss_class(),
        checked_class,
        resolved.glow_class.as_str(),
        error_class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

#[component]
pub fn Checkbox(
    #[props(optional)] checked: Option<Signal<bool>>,
    #[props(default)] label: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] error: Option<String>,
    #[props(default)] indeterminate: bool,
    #[props(default)] size: CheckboxSize,
    #[props(default)] glow: Option<bool>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] on_change: Option<EventHandler<bool>>,
    /// Extra native/global attributes (aria-*, data-*, style, ...) spread onto the focusable hidden `<input>`.
    /// Custom CSS classes should be passed via the `class` prop instead.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut checked = crate::util::use_controllable_signal(checked, || false);
    let is_checked = *checked.read();
    let input_id = crate::a11y::use_unique_id("sd-checkbox", id);
    let desc_id = description.as_ref().map(|_| format!("{input_id}-desc"));
    let err_id = error.as_ref().map(|_| format!("{input_id}-err"));
    let described_by = build_described_by(desc_id.as_deref(), err_id.as_deref());

    let root_class = build_checkbox_root_classes(disabled, &class);
    let box_class = build_checkbox_box_classes(
        size,
        is_checked,
        indeterminate,
        error.is_some(),
        glow,
        &class,
    );

    let eval_id = input_id.clone();
    use_effect(move || {
        let escaped_id = eval_id.replace('\\', "\\\\").replace('\'', "\\'");
        let js = format!(
            "var e=document.getElementById('{escaped_id}');if(e)e.indeterminate={};",
            if indeterminate { "true" } else { "false" }
        );
        let _ = document::eval(&js);
    });

    rsx! {
        label {
            class: "{root_class}",
            r#for: "{input_id}",
            input {
                r#type: "checkbox",
                class: "sd-visually-hidden",
                id: "{input_id}",
                checked: is_checked,
                disabled: disabled,
                "aria-checked": if indeterminate { "mixed" } else if is_checked { "true" } else { "false" },
                "aria-invalid": if error.is_some() { "true" } else { "false" },
                "aria-describedby": described_by.as_deref(),
                onchange: move |e| {
                    if !disabled {
                        let next = if indeterminate { true } else { e.checked() };
                        *checked.write() = next;
                        if let Some(handler) = on_change.as_ref() {
                            handler.call(next);
                        }
                    }
                },
                ..attributes,
            }
            span {
                class: "{box_class}",
                "aria-hidden": "true",
                if indeterminate {
                    span { class: "sd-checkbox__indeterminate" }
                } else if is_checked {
                    Icon { kind: IconKind::Check, size: size.icon_size() }
                }
            }
            if label.is_some() || description.is_some() || error.is_some() {
                span { class: "sd-checkbox__label",
                    if let Some(lbl) = label.as_ref() {
                        span { class: "sd-checkbox__title", "{lbl}" }
                    }
                    if let Some(desc) = description.as_ref() {
                        span {
                            id: desc_id.as_deref(),
                            class: "sd-checkbox__description",
                            "{desc}"
                        }
                    }
                    if let Some(err) = error.as_ref() {
                        span {
                            id: err_id.as_deref().unwrap_or(""),
                            class: "sd-checkbox__error-text",
                            role: "alert",
                            Icon { kind: IconKind::AlertCircle, size: 14 }
                            span { "{err}" }
                        }
                    }
                }
            }
        }
    }
}
