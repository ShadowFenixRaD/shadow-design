let mut otp_code = use_signal(String::new);

PinInput {
    value: otp_code,
    length: 6,
    numeric_only: true,
    mask: false,
    size: ControlSize::Md,
    auto_focus: true,
    on_complete: move |code: String| {
        println!("OTP code completed: {}", code);
    },
}
