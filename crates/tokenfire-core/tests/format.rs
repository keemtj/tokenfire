use tokenfire_core::render::{format_commas, format_compact, format_short};

#[test]
fn commas() {
    assert_eq!(format_commas(0), "0");
    assert_eq!(format_commas(999), "999");
    assert_eq!(format_commas(85_677_191_711), "85,677,191,711");
}

#[test]
fn short_matches_python_short_tokens() {
    // generate.py short_tokens 결과를 그대로 옮겼다.
    assert_eq!(format_short(0), "0");
    assert_eq!(format_short(999), "999");
    assert_eq!(format_short(1_000), "1K");
    assert_eq!(format_short(1_500), "1K");
    assert_eq!(format_short(12_345_678), "12M");
    assert_eq!(format_short(85_677_191_711), "85B");
    assert_eq!(format_short(1_234_567_890_123), "1T");
    assert_eq!(format_short(999_999_999_999_999), "999T");
}

#[test]
fn compact_number_format() {
    for (n, s) in [
        (0, "0"),
        (999, "999"),
        (1_000, "1.0K"),
        (12_400_000, "12.4M"),
        (1_649_000_000, "1.6B"),
        (999_950, "1.0M"),
        (2_500_000_000_000, "2.5T"),
    ] {
        assert_eq!(format_compact(n), s);
    }
}
