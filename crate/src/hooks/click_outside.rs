use dioxus::prelude::*;

/// Listens for click or pointerdown events occurring outside of the element identified by `element_id`.
pub fn use_click_outside(
    element_id: impl Into<String>,
    mut on_click_outside: impl FnMut() + 'static,
) {
    let cb = use_callback(move |()| on_click_outside());
    use_click_outside_inner(&element_id.into(), cb);
}

fn use_click_outside_inner(element_id: &str, on_click_outside: Callback<()>) {
    let el_id = element_id.to_string();
    let listener_key = crate::a11y::use_unique_id("sd-click-outside", None);

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        let js = format!(
            "(function(){{const k=\"{key_for_effect}\";window._sd_co=window._sd_co||{{}};if(window._sd_co[k])document.removeEventListener(\"pointerdown\",window._sd_co[k],true);window._sd_co[k]=function(e){{const el=document.getElementById(\"{el_id}\");if(el&&!el.contains(e.target))dioxus.send(true);}};document.addEventListener(\"pointerdown\",window._sd_co[k],true);}})();"
        );

        spawn(async move {
            let mut eval = document::eval(&js);
            while eval.recv::<serde_json::Value>().await.is_ok() {
                on_click_outside.call(());
            }
        });
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let _ = document::eval(&format!(
            "if(window._sd_co&&window._sd_co[\"{key_for_drop}\"]){{document.removeEventListener(\"pointerdown\",window._sd_co[\"{key_for_drop}\"],true);delete window._sd_co[\"{key_for_drop}\"];}}"
        ));
    });
}
