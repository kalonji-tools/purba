use purba_config::Seconds;

#[test]
fn a_time_is_a_whole_number_above_zero_with_its_unit() {
    for (text, seconds) in [
        ("60 s", 60),
        ("60s", 60),
        ("1 s", 1),
        ("4294967295s", u32::MAX),
    ] {
        assert_eq!(
            Seconds::read(text).map(Seconds::get),
            Some(seconds),
            "{text:?} is a time"
        );
    }
    for text in [
        "",
        "s",
        " s",
        "60",
        "0s",
        "0 s",
        "-1s",
        "+1s",
        "1.5s",
        "1_000s",
        "60  s",
        " 60s",
        "60s ",
        "60 S",
        "1m",
        "1 min",
        "60 sec",
        "4294967296s",
        "\u{664}s",
    ] {
        assert_eq!(Seconds::read(text), None, "{text:?} is no time");
    }
}

#[test]
fn a_refusal_proposes_the_number_that_lacks_its_unit_or_else_60_seconds() {
    for (text, meant) in [
        ("90", "90 s"),
        ("0", "60 s"),
        ("1.5", "60 s"),
        ("5 min", "60 s"),
        ("", "60 s"),
    ] {
        assert_eq!(Seconds::meant(text).to_string(), meant, "for {text:?}");
    }
}
