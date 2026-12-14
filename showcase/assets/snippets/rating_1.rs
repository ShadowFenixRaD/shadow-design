let mut score = use_signal(|| 4.0);
let mut half_score = use_signal(|| 3.5);

// Standard Whole Stars
Rating {
    value: score,
    count: 5,
    fractions: 1,
}

// Half Stars (0.5 Precision)
Rating {
    value: half_score,
    count: 5,
    fractions: 2,
}

// Custom Icon (Flame)
Rating {
    value: score,
    icon: Some(IconKind::Flame),
    size: 24,
}
