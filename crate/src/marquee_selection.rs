use dioxus::prelude::*;

/// Bounding rectangle for active marquee selection.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MarqueeRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Drag-to-select rectangular lasso container for selecting multiple items or cards.
#[component]
pub fn MarqueeSelection(
    /// Whether marquee lasso dragging is enabled. Defaults to true.
    #[props(default = true)]
    enabled: bool,
    /// Selection change callback receiving coordinates when dragging ends or updates.
    #[props(default)]
    on_change: Option<EventHandler<MarqueeRect>>,
    /// Callback receiving indices of children marked with `data-marquee-item` that intersect with the marquee.
    #[props(default)]
    on_select_indices: Option<EventHandler<Vec<usize>>>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Selectable children inside the container.
    children: Element,
) -> Element {
    let container_id = crate::a11y::use_unique_id("marquee", None);

    let box_id = format!("{container_id}-box");

    // Interactive pointer capture and collision detection engine
    use_effect(use_reactive((&enabled, &container_id, &box_id), move |(enabled, cid, bid)| {
        if !enabled {
            return;
        }

        let js = format!(
            "(function(){{const c=document.getElementById(\"{cid}\"),bx=document.getElementById(\"{bid}\");if(!c||!bx)return;let d=false,sx=0,sy=0,cr={{x:0,y:0,width:0,height:0}};function sb(x,y,w,h,dp){{const s=bx.style;s.left=x+\"px\";s.top=y+\"px\";s.width=w+\"px\";s.height=h+\"px\";s.display=dp;}}function gi(r){{const cr2=c.getBoundingClientRect(),L=cr2.left+r.x,T=cr2.top+r.y,R=L+r.width,B=T+r.height,idx=[];c.querySelectorAll(\"[data-marquee-item]\").forEach(it=>{{const i=parseInt(it.getAttribute(\"data-marquee-item\"),10),b=it.getBoundingClientRect(),ov=!(b.right<L||b.left>R||b.bottom<T||b.top>B);if(ov&&!isNaN(i)){{idx.push(i);it.classList.add(\"sd-marquee-item--selected\");}}else it.classList.remove(\"sd-marquee-item--selected\");}});return idx;}}c.addEventListener(\"pointerdown\",e=>{{if(e.button!==0)return;const r=c.getBoundingClientRect();sx=e.clientX-r.left;sy=e.clientY-r.top;d=true;try{{c.setPointerCapture(e.pointerId);}}catch(_){{}}cr={{x:sx,y:sy,width:0,height:0}};sb(sx,sy,0,0,\"none\");}});c.addEventListener(\"pointermove\",e=>{{if(!d)return;const r=c.getBoundingClientRect(),cx=e.clientX-r.left,cy=e.clientY-r.top,x=Math.min(sx,cx),y=Math.min(sy,cy),w=Math.abs(cx-sx),h=Math.abs(cy-sy);cr={{x,y,width:w,height:h}};if(w>3||h>3){{sb(x,y,w,h,\"block\");gi(cr);}}}});function up(e){{if(!d)return;d=false;try{{c.releasePointerCapture(e.pointerId);}}catch(_){{}}const m=cr.width>3||cr.height>3;bx.style.display=\"none\";if(m)dioxus.send({{x:cr.x,y:cr.y,width:cr.width,height:cr.height,indices:gi(cr)}});}}c.addEventListener(\"pointerup\",up);c.addEventListener(\"pointercancel\",up);}})();"
        );

        spawn(async move {
            let mut eval = document::eval(&js);
            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(obj) = msg.as_object() {
                    let x = obj.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let y = obj.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let width = obj.get("width").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let height = obj.get("height").and_then(|v| v.as_f64()).unwrap_or(0.0);

                    let rect = MarqueeRect { x, y, width, height };

                    if let Some(h) = on_change {
                        h.call(rect);
                    }

                    if let Some(h) = on_select_indices {
                        if let Some(arr) = obj.get("indices").and_then(|v| v.as_array()) {
                            let indices: Vec<usize> = arr
                                .iter()
                                .filter_map(|v| v.as_u64().map(|n| n as usize))
                                .collect();
                            h.call(indices);
                        }
                    }
                }
            }
        });
    }));

    rsx! {
        div {
            id: "{container_id}",
            class: "sd-marquee-container {class}",
            {children}
            div {
                id: "{box_id}",
                class: "sd-marquee-box",
                style: "display: none;",
            }
        }
    }
}
