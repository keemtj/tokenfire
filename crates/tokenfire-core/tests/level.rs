use tokenfire_core::level::{level_for, LEVEL_THRESHOLDS};

#[test]
fn level_boundaries() {
    assert_eq!(level_for(0), 0);
    assert_eq!(level_for(1), 1);
    assert_eq!(level_for(99_999_999), 1);
    assert_eq!(level_for(100_000_000), 2);
    assert_eq!(level_for(85_677_191_711), 6);
    assert_eq!(level_for(1_234_567_890_123), 9);
    assert_eq!(level_for(999_999_999_999_999), 10);
    assert_eq!(level_for(u64::MAX), 10);
}

#[test]
fn every_threshold_reaches_its_own_level() {
    for (i, t) in LEVEL_THRESHOLDS.iter().enumerate() {
        assert_eq!(level_for(*t) as usize, i);
    }
}
