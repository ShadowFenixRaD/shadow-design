let mut password = use_signal(|| "secret".to_string());
let mut show_password = use_signal(|| false);

TextInput {
    value: password,
    label: "Password".to_string(),
    input_type: if show_password() { "text".to_string() } else { "password".to_string() },
    right_icon: Some(if show_password() { IconKind::EyeOff.into() } else { IconKind::Eye.into() }),
    on_right_icon_click: move |_| show_password.set(!show_password()),
}
