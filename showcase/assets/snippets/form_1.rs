let mut form = use_form(
    UserModel { username: "".to_string(), email: "".to_string() },
    Some(|values: &UserModel| {
        let mut errs = HashMap::new();
        if values.username.is_empty() {
            errs.insert("username".to_string(), "Required field".to_string());
        }
        errs
    }),
);

// Inside the submit button
Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| {
        form.submit(|data| {
            println!("Valid form: {:?}", data);
        });
    },
    "Submit Form"
}
