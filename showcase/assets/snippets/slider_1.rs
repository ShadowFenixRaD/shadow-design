let mut volume = use_signal(|| 45.0);
let mut price_range = use_signal(|| (20.0, 75.0));

// Cursore Singolo con tacche
Slider {
    label: "Volume Audio".to_string(),
    value: volume,
    min: 0.0,
    max: 100.0,
    step: 5.0,
    marks: vec![
        SliderMark::new(0.0, "Mute"),
        SliderMark::new(50.0, "50%"),
        SliderMark::new(100.0, "Max"),
    ],
}

// Cursore Doppio Range (Min..Max)
RangeSlider {
    label: "Filtro Prezzo (€)".to_string(),
    value: price_range,
    min: 0.0,
    max: 100.0,
    step: 1.0,
}
