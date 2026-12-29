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
    format!(
        "sd-resizable-group {} {extra_class}",
        direction.scss_class()
    )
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
    format!("sd-resizable-panel {extra_class}")
        .trim()
        .to_string()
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
        "(function(){{let a=0;function ap(p,s,h,ov){{const t=p.style;t.flex=\"0 1 \"+s;t.minWidth=\"0px\";t.minHeight=\"0px\";if(ov)t.overflow=\"auto\";t.width=h?s:\"100%\";t.height=h?\"100%\":s;}}function ti(){{const g=document.getElementById(\"{group_id}\");if(!g){{if(a++<30)setTimeout(ti,40);return;}}const h={is_horiz};g.setAttribute(\"data-direction\",h?\"true\":\"false\");g.querySelectorAll(\".sd-resizable-panel\").forEach(function(p){{const d=p.getAttribute(\"data-default-size\");ap(p,d?parseFloat(d).toFixed(2)+\"%\":\"50.00%\",h,0);}});g.querySelectorAll(\"[data-resizable-handle]\").forEach(function(hd2){{const ppd=hd2.previousElementSibling;if(ppd){{const dd=ppd.getAttribute(\"data-default-size\");if(dd)hd2.setAttribute(\"aria-valuenow\",parseFloat(dd).toFixed(0));}}}});if(g._hasResizableInit)return;g._hasResizableInit=true;g.addEventListener(\"pointerdown\",function(e){{const hd=e.target.closest(\"[data-resizable-handle]\");if(!hd||hd.classList.contains(\"sd-resizable-handle--disabled\"))return;const pp=hd.previousElementSibling,np=hd.nextElementSibling;if(!pp||!np)return;e.preventDefault();e.stopPropagation();if(hd.setPointerCapture){{try{{hd.setPointerCapture(e.pointerId);}}catch(_){{}}}}hd.classList.add(\"sd-resizable-handle--active\");document.body.style.userSelect=\"none\";const ch=g.classList.contains(\"sd-resizable-group--horizontal\")||g.getAttribute(\"data-direction\")===\"true\";document.body.style.cursor=ch?\"col-resize\":\"row-resize\";const pMin=parseFloat(pp.getAttribute(\"data-min-size\")||\"10\"),pMax=parseFloat(pp.getAttribute(\"data-max-size\")||\"90\"),nMin=parseFloat(np.getAttribute(\"data-min-size\")||\"10\"),nMax=parseFloat(np.getAttribute(\"data-max-size\")||\"90\");const gr=g.getBoundingClientRect(),gs=ch?gr.width:gr.height;if(gs<=0)return;const pr=pp.getBoundingClientRect(),nr=np.getBoundingClientRect(),ps=ch?pr.width+nr.width:pr.height+nr.height,ppct=ps/gs*100,poff=(ch?pr.left-gr.left:pr.top-gr.top)/gs*100,eMin=Math.max(pMin,ppct-nMax),eMax=Math.min(pMax,ppct-nMin);function om(ev){{const cp=(ch?ev.clientX-gr.left:ev.clientY-gr.top)/gs*100;let pv=cp-poff;if(pv<eMin)pv=eMin;if(pv>eMax)pv=eMax;let nv=ppct-pv;if(nv<0)nv=0;ap(pp,pv.toFixed(2)+\"%\",ch,1);ap(np,nv.toFixed(2)+\"%\",ch,1);hd.setAttribute(\"aria-valuenow\",pv.toFixed(0));try{{dioxus.send(pv);}}catch(_){{}}}}function ou(ev){{if(hd.releasePointerCapture&&ev&&ev.pointerId){{try{{hd.releasePointerCapture(ev.pointerId);}}catch(_){{}}}}hd.classList.remove(\"sd-resizable-handle--active\");document.body.style.userSelect=\"\";document.body.style.cursor=\"\";window.removeEventListener(\"pointermove\",om);window.removeEventListener(\"pointerup\",ou);window.removeEventListener(\"pointercancel\",ou);hd.removeEventListener(\"lostpointercapture\",ou);}}window.addEventListener(\"pointermove\",om);window.addEventListener(\"pointerup\",ou);window.addEventListener(\"pointercancel\",ou);hd.addEventListener(\"lostpointercapture\",ou);}});}}ti();}})();"
    )
}

/// JS script that enables keyboard resizing for the divider handles of the
/// group with id `group_id` (issue #91).
///
/// Arrow Left/Up shrinks the leading panel by 2%, Arrow Right/Down grows it,
/// Home/End jump to the computed min/max bounds. Each adjustment reuses the
/// pointer-drag math of [`resizable_init_script`] (same bounds and panel
/// sizing helpers), updates the handle `aria-valuenow`, and sends the new
/// leading-panel percentage back over this script's eval channel so the
/// group-level `on_resize` handler fires exactly as during pointer drags.
/// Listeners are registered once per group (`_hasResizableKeys` guard) and
/// are scoped to the group element, so they only react to events originating
/// inside this group.
fn resizable_key_script(group_id: &str) -> String {
    format!(
        "(function(){{let a=0;function ap(p,s,h){{const t=p.style;t.flex=\"0 1 \"+s;t.minWidth=\"0px\";t.minHeight=\"0px\";t.overflow=\"auto\";t.width=h?s:\"100%\";t.height=h?\"100%\":s;}}function ti(){{const g=document.getElementById(\"{group_id}\");if(!g){{if(a++<30)setTimeout(ti,40);return;}}if(g._hasResizableKeys)return;g._hasResizableKeys=true;g.addEventListener(\"keydown\",function(e){{const hd=e.target&&e.target.closest?e.target.closest(\"[data-resizable-handle]\"):null;if(!hd||hd.classList.contains(\"sd-resizable-handle--disabled\"))return;const k=e.key;if(k!==\"ArrowLeft\"&&k!==\"ArrowUp\"&&k!==\"ArrowRight\"&&k!==\"ArrowDown\"&&k!==\"Home\"&&k!==\"End\")return;const pp=hd.previousElementSibling,np=hd.nextElementSibling;if(!pp||!np)return;const ch=g.classList.contains(\"sd-resizable-group--horizontal\")||g.getAttribute(\"data-direction\")===\"true\";const gr=g.getBoundingClientRect(),gs=ch?gr.width:gr.height;if(gs<=0)return;e.preventDefault();e.stopPropagation();const pr=pp.getBoundingClientRect(),nr=np.getBoundingClientRect();const pMin=parseFloat(pp.getAttribute(\"data-min-size\")||\"10\"),pMax=parseFloat(pp.getAttribute(\"data-max-size\")||\"90\"),nMin=parseFloat(np.getAttribute(\"data-min-size\")||\"10\"),nMax=parseFloat(np.getAttribute(\"data-max-size\")||\"90\");const combined=(ch?pr.width+nr.width:pr.height+nr.height)/gs*100;const cur=parseFloat(hd.getAttribute(\"aria-valuenow\"));const curPct=isFinite(cur)?cur:(ch?pr.width:pr.height)/gs*100;const eMin=Math.max(pMin,combined-nMax),eMax=Math.min(pMax,combined-nMin);let pv;if(k===\"Home\")pv=eMin;else if(k===\"End\")pv=eMax;else{{const dir=(k===\"ArrowRight\"||k===\"ArrowDown\")?1:-1;pv=curPct+dir*2;}}if(pv<eMin)pv=eMin;if(pv>eMax)pv=eMax;let nv=combined-pv;if(nv<0)nv=0;ap(pp,pv.toFixed(2)+\"%\",ch);ap(np,nv.toFixed(2)+\"%\",ch);hd.setAttribute(\"aria-valuenow\",pv.toFixed(0));try{{dioxus.send(pv);}}catch(_){{}}}});}}ti();}})();"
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

    // Own copy of the callback for the keyboard-resize effect below so both
    // eval channels can forward their percentages to `on_resize`.
    let on_resize_keys = on_resize;
    let gid_for_keys = group_id.clone();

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

    // Keyboard resizing (issue #91): Arrow/Home/End keys on the separator
    // handles resize the panels and report through `on_resize`, mirroring
    // the pointer-drag behavior.
    use_effect(move || {
        let js = resizable_key_script(&gid_for_keys);
        let mut eval = document::eval(&js);
        spawn(async move {
            while let Ok(pct) = eval.recv::<f64>().await {
                if let Some(ref handler) = on_resize_keys {
                    handler.call(pct);
                }
            }
        });
    });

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

/// Builds the small per-handle script that reports drag deltas to Dioxus.
///
/// Installed only for handles that actually receive an `on_drag` callback
/// (zero-config handles get no script at all). The group-level resize script
/// keeps owning the actual resizing; this listener only observes the same
/// pointer interaction and sends the signed delta in percentage points of the
/// group's main axis (positive = towards the end of the axis). The handle id
/// comes from `use_unique_id` and only contains safe identifier characters.
fn resizable_handle_drag_script(handle_id: &str) -> String {
    format!(
        "(function(){{var hd=document.querySelector('[data-resizable-handle-id=\"{handle_id}\"]');if(!hd||hd._sdDragInit)return;hd._sdDragInit=true;hd.addEventListener(\"pointerdown\",function(e){{if(hd.classList.contains(\"sd-resizable-handle--disabled\"))return;var g=hd.closest(\".sd-resizable-group\");if(!g)return;var ch=g.classList.contains(\"sd-resizable-group--horizontal\")||g.getAttribute(\"data-direction\")==\"true\";var gr=g.getBoundingClientRect(),gs=ch?gr.width:gr.height;if(gs<=0)return;var st=ch?e.clientX:e.clientY;function mv(ev){{var cu=ch?ev.clientX:ev.clientY;try{{dioxus.send((cu-st)/gs*100);}}catch(_){{}}}}function ou(){{window.removeEventListener(\"pointermove\",mv);window.removeEventListener(\"pointerup\",ou);window.removeEventListener(\"pointercancel\",ou);}}window.addEventListener(\"pointermove\",mv);window.addEventListener(\"pointerup\",ou);window.addEventListener(\"pointercancel\",ou);}});}})();"
    )
}

/// Interactive draggable divider handle placed between two [`ResizablePanel`].
#[component]
pub fn ResizableHandle(
    /// Whether to show the center icon with a tactile grip indicator. Defaults to true.
    #[props(default = true)]
    with_handle: bool,
    /// Whether to disable handle resizing. Defaults to false.
    #[props(default = false)]
    disabled: bool,
    /// Callback invoked during dragging with the signed drag delta in
    /// percentage points of the group's main-axis size (positive = towards
    /// the end of the axis). Complements the group-level `on_resize`, which
    /// reports the resulting absolute first-panel percentage. Only installed
    /// when this callback is provided.
    #[props(default)]
    on_drag: Option<EventHandler<f64>>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let handle_class = resizable_handle_class(disabled, &class);
    let handle_id = crate::a11y::use_unique_id("res-handle", None);

    // Unconditional hook to preserve Dioxus hook ordering; the effect body
    // returns immediately when no `on_drag` callback is provided, so
    // zero-config handles install no script and spawn no task.
    use_effect({
        let hid = handle_id.clone();
        let handler = on_drag;
        move || {
            let Some(handler) = handler else {
                return;
            };
            let js = resizable_handle_drag_script(&hid);
            let mut eval = document::eval(&js);
            spawn(async move {
                while let Ok(delta) = eval.recv::<f64>().await {
                    handler.call(delta);
                }
            });
        }
    });

    rsx! {
        div {
            role: "separator",
            tabindex: if disabled { "-1" } else { "0" },
            aria_valuenow: "50",
            aria_valuemin: "0",
            aria_valuemax: "100",
            class: "{handle_class}",
            "data-resizable-handle": "true",
            "data-resizable-handle-id": "{handle_id}",
            if with_handle {
                div { class: "sd-resizable-handle-grip",
                    Icon { kind: IconKind::GripVertical, size: 14 }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_drag_script_targets_unique_safe_id() {
        let js = resizable_handle_drag_script("sd-res-handle-7");
        assert!(js.contains("sd-res-handle-7"));
        assert!(js.contains("dioxus.send"));
        // The group resize script remains the single source of resizing;
        // this observer must never mutate panel styles itself.
        assert!(!js.contains(".style"));
    }
}
