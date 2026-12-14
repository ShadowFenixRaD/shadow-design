Alert {
    title: "Aggiornamento Disponibile".to_string(),
    variant: AlertVariant::Info,
    on_close: move |_| println!("Alert chiuso!"),
    "Dioxus version 0.7.1 is now supported."
}
