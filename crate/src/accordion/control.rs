use shadow_icons::{Icon, IconKind};
use dioxus::prelude::*;

use super::{AccordionContext, AccordionItemContext, AccordionVariant};

/// Interactive header / toggle control for an [`super::AccordionItem`].
///
/// Clicking this button expands or collapses the associated [`super::AccordionPanel`].
/// Supports an optional leading icon, custom or default rotating chevron indicator,
/// and complete WAI-ARIA accordion header keyboard accessibility.
///
/// Outside an [`super::AccordionItem`]/[`super::Accordion`] subtree, the control
/// renders in a degraded standalone state instead of panicking.
#[component]
pub fn AccordionControl(
    /// Optional leading icon displayed before the header label.
    #[props(default)]
    icon: Option<IconKind>,
    /// Custom chevron element overriding the default animated chevron down icon.
    #[props(default)]
    chevron: Option<Element>,
    /// Disables interaction specifically on this control button.
    #[props(default)]
    disabled: bool,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Content of the control header label.
    children: Element,
) -> Element {
    let fallback_multiple = use_signal(|| false);
    let fallback_value = use_signal(Vec::<String>::new);
    let fallback_base_id = crate::a11y::use_unique_id("accordion-control", None);
    let owned_acc_ctx = AccordionContext {
        multiple: fallback_multiple,
        value: fallback_value,
        variant: AccordionVariant::Default,
        base_id: fallback_base_id.clone(),
    };
    let acc_ctx = try_use_context::<AccordionContext>().unwrap_or(owned_acc_ctx);

    let owned_item_ctx = AccordionItemContext {
        value: String::new(),
        disabled: false,
        is_expanded: false,
        control_id: format!("{fallback_base_id}-control"),
        panel_id: format!("{fallback_base_id}-panel"),
    };
    let item_ctx = try_use_context::<AccordionItemContext>().unwrap_or(owned_item_ctx);

    let is_disabled = disabled || item_ctx.disabled;
    let is_expanded = acc_ctx.is_expanded(&item_ctx.value);
    let value = item_ctx.value.clone();

    let mut acc_ctx_click = acc_ctx.clone();
    let toggle_val = value.clone();
    let on_click = move |e: MouseEvent| {
        e.stop_propagation();
        if !is_disabled {
            acc_ctx_click.toggle(&toggle_val);
        }
    };

    let on_keydown = move |e: KeyboardEvent| {
        if is_disabled {
            return;
        }
        let navigate = |dir: &'static str| {
            let script = format!(
                r#"
                const btn = document.activeElement;
                const root = btn ? btn.closest('.sd-accordion') : null;
                if (root) {{
                    const btns = Array.from(root.querySelectorAll('.sd-accordion__control:not([disabled])'));
                    const idx = btns.indexOf(btn);
                    if (btns.length > 0) {{
                        let target = null;
                        if ('{dir}' === 'next' && idx >= 0) target = btns[(idx + 1) % btns.length];
                        else if ('{dir}' === 'prev' && idx >= 0) target = btns[(idx - 1 + btns.length) % btns.length];
                        else if ('{dir}' === 'home') target = btns[0];
                        else if ('{dir}' === 'end') target = btns[btns.length - 1];
                        if (target) target.focus();
                    }}
                }}
            "#
            );
            let _ = document::eval(&script);
        };

        match e.key() {
            Key::ArrowDown => {
                e.prevent_default();
                navigate("next");
            }
            Key::ArrowUp => {
                e.prevent_default();
                navigate("prev");
            }
            Key::Home => {
                e.prevent_default();
                navigate("home");
            }
            Key::End => {
                e.prevent_default();
                navigate("end");
            }
            _ => {}
        }
    };

    let expanded_class = if is_expanded {
        "sd-accordion__control--expanded"
    } else {
        ""
    };
    let disabled_class = if is_disabled {
        "sd-accordion__control--disabled"
    } else {
        ""
    };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("accordion-control", &class);


    rsx! {
        button {
            r#type: "button",
            id: "{item_ctx.control_id}",
            "aria-expanded": "{is_expanded}",
            "aria-controls": "{item_ctx.panel_id}",
            "aria-disabled": if is_disabled { "true" } else { "false" },
            disabled: is_disabled,
            class: "sd-accordion__control {expanded_class} {disabled_class} {base_override} {class_modifiers} {class}",
            onclick: on_click,
            onkeydown: on_keydown,

            if let Some(leading_icon) = icon {
                span { class: "sd-accordion__control-icon",
                    Icon { kind: leading_icon, size: 18 }
                }
            }

            span { class: "sd-accordion__control-label",
                {children}
            }

            span {
                class: format!(
                    "sd-accordion__chevron {}",
                    if is_expanded { "sd-accordion__chevron--expanded" } else { "" }
                ),
                if let Some(custom_chevron) = chevron {
                    {custom_chevron}
                } else {
                    Icon { kind: IconKind::ChevronDown, size: 16 }
                }
            }
        }
    }
}
