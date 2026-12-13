use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// Split and resize direction for panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResizableDirection {
    /// Horizontal layout (panels placed side by side from left to right).
    #[default]
    Horizontal,
    /// Vertical layout (panels stacked from top to bottom).
    Vertical,
}

impl ResizableDirection {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            Self::Horizontal => "sd-resizable-group--horizontal",
            Self::Vertical => "sd-resizable-group--vertical",
        }
    }
}

#[must_use]
fn resizable_group_class(direction: ResizableDirection, extra_class: &str) -> String {
    format!("sd-resizable-group {} {extra_class}", direction.scss_class())
        .trim()
        .to_string()
}

#[must_use]
fn clamp_panel_size(default_size: f64, min_size: f64, max_size: f64) -> f64 {
    let (lo, hi) = if min_size <= max_size {
        (min_size, max_size)
    } else {
        (max_size, min_size)
    };
    default_size.clamp(lo, hi)
}

#[must_use]
fn format_panel_size_attr(size_clamped: f64) -> String {
    format!("{size_clamped:.2}")
}

#[must_use]
fn format_panel_style(size_clamped: f64) -> String {
    format!("flex: 0 1 {size_clamped:.2}%; min-width: 0; min-height: 0; overflow: auto;")
}

#[must_use]
fn resizable_panel_class(extra_class: &str) -> String {
    format!("sd-resizable-panel {extra_class}").trim().to_string()
}

#[must_use]
fn resizable_handle_class(disabled: bool, extra_class: &str) -> String {
    let disabled_class = if disabled {
        "sd-resizable-handle--disabled"
    } else {
        ""
    };
    format!("sd-resizable-handle {disabled_class} {extra_class}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn resizable_init_script(group_id: &str, is_horiz: bool) -> String {
    format!(
        r#"
        (function() {{
            let attempts = 0;
            function tryInit() {{
                const group = document.getElementById("{group_id}");
                if (!group) {{
                    if (attempts++ < 30) setTimeout(tryInit, 40);
                    return;
                }}

                const isH = {is_horiz};
                group.setAttribute("data-direction", isH ? "true" : "false");

                // Reset panel sizes when direction changes
                const panels = group.querySelectorAll(".sd-resizable-panel");
                panels.forEach(function(p) {{
                    const def = p.getAttribute("data-default-size");
                    const pctStr = def ? parseFloat(def).toFixed(2) + "%" : "50.00%";
                    p.style.flex = "0 1 " + pctStr;
                    p.style.minWidth = "0px";
                    p.style.minHeight = "0px";
                    if (isH) {{
                        p.style.width = pctStr;
                        p.style.height = "100%";
                    }} else {{
                        p.style.width = "100%";
                        p.style.height = pctStr;
                    }}
                }});

                if (group._hasResizableInit) return;
                group._hasResizableInit = true;

                group.addEventListener("pointerdown", function(e) {{
                    const handle = e.target.closest("[data-resizable-handle]");
                    if (!handle || handle.classList.contains("sd-resizable-handle--disabled")) return;

                    const prevPanel = handle.previousElementSibling;
                    const nextPanel = handle.nextElementSibling;
                    if (!prevPanel || !nextPanel) return;

                    e.preventDefault();
                    e.stopPropagation();

                    if (handle.setPointerCapture) {{
                        try {{
                            handle.setPointerCapture(e.pointerId);
                        }} catch (_) {{}}
                    }}

                    handle.classList.add("sd-resizable-handle--active");
                    document.body.style.userSelect = "none";

                    const currentIsHoriz = group.classList.contains("sd-resizable-group--horizontal") || group.getAttribute("data-direction") === "true";
                    document.body.style.cursor = currentIsHoriz ? "col-resize" : "row-resize";

                    const prevMin = parseFloat(prevPanel.getAttribute("data-min-size") || "10");
                    const prevMax = parseFloat(prevPanel.getAttribute("data-max-size") || "90");
                    const nextMin = parseFloat(nextPanel.getAttribute("data-min-size") || "10");
                    const nextMax = parseFloat(nextPanel.getAttribute("data-max-size") || "90");

                    const groupRect = group.getBoundingClientRect();
                    const groupSize = currentIsHoriz ? groupRect.width : groupRect.height;
                    if (groupSize <= 0) return;

                    const prevRect = prevPanel.getBoundingClientRect();
                    const nextRect = nextPanel.getBoundingClientRect();
                    const pairSize = currentIsHoriz ? (prevRect.width + nextRect.width) : (prevRect.height + nextRect.height);
                    const pairPct = (pairSize / groupSize) * 100;
                    const prevOffsetPct = currentIsHoriz
                        ? ((prevRect.left - groupRect.left) / groupSize) * 100
                        : ((prevRect.top - groupRect.top) / groupSize) * 100;

                    const effectiveMin = Math.max(prevMin, pairPct - nextMax);
                    const effectiveMax = Math.min(prevMax, pairPct - nextMin);

                    function onMove(ev) {{
                        const currentPosPct = currentIsHoriz
                            ? ((ev.clientX - groupRect.left) / groupSize) * 100
                            : ((ev.clientY - groupRect.top) / groupSize) * 100;

                        let prevPct = currentPosPct - prevOffsetPct;
                        if (prevPct < effectiveMin) prevPct = effectiveMin;
                        if (prevPct > effectiveMax) prevPct = effectiveMax;

                        let nextPct = pairPct - prevPct;
                        if (nextPct < 0) nextPct = 0;

                        const prevPctStr = prevPct.toFixed(2) + "%";
                        const nextPctStr = nextPct.toFixed(2) + "%";

                        prevPanel.style.flex = "0 1 " + prevPctStr;
                        prevPanel.style.minWidth = "0px";
                        prevPanel.style.minHeight = "0px";
                        prevPanel.style.overflow = "auto";

                        nextPanel.style.flex = "0 1 " + nextPctStr;
                        nextPanel.style.minWidth = "0px";
                        nextPanel.style.minHeight = "0px";
                        nextPanel.style.overflow = "auto";

                        if (currentIsHoriz) {{
                            prevPanel.style.width = prevPctStr;
                            prevPanel.style.height = "100%";
                            nextPanel.style.width = nextPctStr;
                            nextPanel.style.height = "100%";
                        }} else {{
                            prevPanel.style.width = "100%";
                            prevPanel.style.height = prevPctStr;
                            nextPanel.style.width = "100%";
                            nextPanel.style.height = nextPctStr;
                        }}

                        try {{
                            dioxus.send(prevPct);
                        }} catch (_) {{}}
                    }}

                    function onUp(ev) {{
                        if (handle.releasePointerCapture && ev && ev.pointerId) {{
                            try {{
                                handle.releasePointerCapture(ev.pointerId);
                            }} catch (_) {{}}
                        }}
                        handle.classList.remove("sd-resizable-handle--active");
                        document.body.style.userSelect = "";
                        document.body.style.cursor = "";
                        window.removeEventListener("pointermove", onMove);
                        window.removeEventListener("pointerup", onUp);
                        window.removeEventListener("pointercancel", onUp);
                        handle.removeEventListener("lostpointercapture", onUp);
                    }}

                    window.addEventListener("pointermove", onMove);
                    window.addEventListener("pointerup", onUp);
                    window.addEventListener("pointercancel", onUp);
                    handle.addEventListener("lostpointercapture", onUp);
                }});
            }}
            tryInit();
        }})();
        "#
    )
}

/// Container for resizable panels with draggable divider handles.
#[component]
pub fn ResizablePanelGroup(
    /// Panel split direction. Defaults to `Horizontal`.
    #[props(default)]
    direction: ResizableDirection,
    /// Callback invoked in real time during resizing with the first panel's percentage.
    #[props(default)]
    on_resize: Option<EventHandler<f64>>,
    /// Child elements ([`ResizablePanel`] panels and [`ResizableHandle`] handles).
    children: Element,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let group_id = crate::a11y::use_unique_id("res-group", None);
    let dir_is_horiz = direction == ResizableDirection::Horizontal;
    let group_class = resizable_group_class(direction, &class);

    let gid_clone = group_id.clone();
    use_effect(use_reactive(&direction, move |current_dir| {
        let js = resizable_init_script(&gid_clone, current_dir == ResizableDirection::Horizontal);
        let mut eval = document::eval(&js);
        spawn(async move {
            while let Ok(pct) = eval.recv::<f64>().await {
                if let Some(ref handler) = on_resize {
                    handler.call(pct);
                }
            }
        });
    }));

    rsx! {
        div {
            id: "{group_id}",
            class: "{group_class}",
            "data-direction": "{dir_is_horiz}",
            {children}
        }
    }
}

/// Single panel inside a [`ResizablePanelGroup`] with percentage size and min/max constraints.
#[component]
pub fn ResizablePanel(
    /// Initial or current percentage size (0.0..=100.0). Defaults to 50.0.
    #[props(default = 50.0)]
    default_size: f64,
    /// Minimum allowed percentage size. Defaults to 10.0.
    #[props(default = 10.0)]
    min_size: f64,
    /// Maximum allowed percentage size. Defaults to 90.0.
    #[props(default = 90.0)]
    max_size: f64,
    /// Inner content of the panel.
    children: Element,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let size_clamped = clamp_panel_size(default_size, min_size, max_size);
    let size_attr = format_panel_size_attr(size_clamped);
    let panel_style = format_panel_style(size_clamped);
    let panel_class = resizable_panel_class(&class);

    rsx! {
        div {
            class: "{panel_class}",
            "data-default-size": "{size_attr}",
            "data-min-size": "{min_size}",
            "data-max-size": "{max_size}",
            style: "{panel_style}",
            {children}
        }
    }
}

/// Interactive draggable divider handle placed between two [`ResizablePanel`]s.
#[component]
pub fn ResizableHandle(
    /// Whether to show the center icon with a tactile grip indicator. Defaults to true.
    #[props(default = true)]
    with_handle: bool,
    /// Whether to disable handle resizing. Defaults to false.
    #[props(default = false)]
    disabled: bool,
    /// Callback invoked during dragging with the pixel or percentage delta.
    #[props(default)]
    on_drag: Option<EventHandler<f64>>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let handle_class = resizable_handle_class(disabled, &class);

    rsx! {
        div {
            role: "separator",
            tabindex: if disabled { "-1" } else { "0" },
            aria_valuenow: "50",
            aria_valuemin: "0",
            aria_valuemax: "100",
            class: "{handle_class}",
            "data-resizable-handle": "true",
            if with_handle {
                div { class: "sd-resizable-handle-grip",
                    Icon { kind: IconKind::GripVertical, size: 14 }
                }
            }
        }
    }
}
