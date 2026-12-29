use dioxus::prelude::*;

/// Window scroll controller returned by [`use_window_scroll`].
#[derive(Clone, Copy)]
pub struct UseWindowScroll {
    /// Current window scroll coordinates (x, y) in pixels.
    pub position: Signal<(f64, f64)>,
}

impl UseWindowScroll {
    /// Smoothly or instantly scrolls the window to the given (x, y) coordinates.
    pub fn scroll_to(&self, x: f64, y: f64, smooth: bool) {
        let behavior = if smooth { "smooth" } else { "auto" };
        spawn(async move {
            let eval = document::eval(&format!(
                "window.scrollTo({{left:{x},top:{y},behavior:'{behavior}'}});"
            ));
            let _ = eval.await;
        });
    }

    /// Scrolls to top of the page.
    pub fn scroll_to_top(&self) {
        self.scroll_to(0.0, 0.0, true);
    }
}

/// Tracks window scroll coordinates `(x, y)` reactively and provides smooth programmatic scrolling.
#[must_use]
pub fn use_window_scroll() -> UseWindowScroll {
    let mut position = use_signal(|| (0.0, 0.0));
    let listener_key = crate::a11y::use_unique_id("sd-scroll", None);
    // Track the recv task so an effect re-run cancels the stale loop instead
    // of leaking a task blocked on eval.recv() forever (#99).
    let recv_task = crate::listener_task::RecvTaskSlot::new();

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        // Cancel the previous run's recv task before re-installing (#99).
        recv_task.cancel_stale();
        let key_js = crate::a11y::js_string(&key_for_effect);
        let js = format!(
            "(function(){{const k={key_js};window._sd_scroll=window._sd_scroll||{{}};if(window._sd_scroll[k])window.removeEventListener(\"scroll\",window._sd_scroll[k]);let tk=false,ly=-1,lx=-1;function up(){{const y=Math.round(window.scrollY||window.pageYOffset||0),x=Math.round(window.scrollX||window.pageXOffset||0);if(Math.abs(y-ly)>=2||Math.abs(x-lx)>=2){{ly=y;lx=x;dioxus.send([x,y]);}}}}function os(){{if(!tk){{window.requestAnimationFrame(()=>{{up();tk=false;}});tk=true;}}}}window._sd_scroll[k]=os;window.addEventListener(\"scroll\",os,{{passive:true}});up();}})();"
        );

        let task = spawn(async move {
            let mut eval = document::eval(&js);
            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(arr) = msg.as_array() {
                    let x = arr.first().and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let y = arr.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
                    position.set((x, y));
                }
            }
        });
        recv_task.set(task);
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let key_js = crate::a11y::js_string(&key_for_drop);
        let _ = document::eval(&format!(
            "if(window._sd_scroll&&window._sd_scroll[{key_js}]){{window.removeEventListener(\"scroll\",window._sd_scroll[{key_js}]);delete window._sd_scroll[{key_js}];}}"
        ));
    });

    UseWindowScroll { position }
}
