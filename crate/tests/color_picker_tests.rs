#![cfg(feature = "color_picker")]
use shadow_design::color_picker::{parse_color, parse_hsl};

#[test]
fn test_parse_hsl_percent_alpha_is_divided_by_100() {
    let percent_alpha =
        parse_hsl("hsla(0, 100%, 50%, 50%)").expect("valid hsla with percent alpha");
    assert!(
        (percent_alpha.a - 0.5).abs() < 0.001,
        "50% alpha must become 0.5, got {}",
        percent_alpha.a
    );

    let fraction_alpha =
        parse_hsl("hsla(0, 100%, 50%, 0.5)").expect("valid hsla with fraction alpha");
    assert!(
        (fraction_alpha.a - 0.5).abs() < 0.001,
        "0.5 alpha stays 0.5, got {}",
        fraction_alpha.a
    );

    let no_alpha = parse_hsl("hsl(0, 100%, 50%)").expect("hsl without alpha");
    assert_eq!(no_alpha.a, 1.0, "missing alpha defaults to 1.0");

    let full_percent = parse_hsl("hsla(0, 100%, 50%, 100%)").expect("100% alpha");
    assert!(
        (full_percent.a - 1.0).abs() < 0.001,
        "100% alpha must become 1.0, got {}",
        full_percent.a
    );
}

#[test]
fn test_parse_color_reports_invalid_input_as_none() {
    // Invalid input must not silently fall back to the default color.
    assert!(parse_color("").is_none(), "empty input is not a color");
    assert!(
        parse_color("not-a-color").is_none(),
        "garbage input is not a color"
    );
    assert!(
        parse_color("#12345").is_none(),
        "5-digit hex is not a color"
    );

    // Valid inputs across all supported formats.
    assert!(
        parse_color("hsl(270, 60%, 50%)").is_some(),
        "hsl must parse"
    );
    assert!(parse_color("#a855f7").is_some(), "hex must parse");
    assert!(parse_color("rgb(1, 2, 3)").is_some(), "rgb must parse");
}
