use tokenfire_core::model::{family_of, Family, TokenCounts};

#[test]
fn total_counts_all_four_fields() {
    let c = TokenCounts {
        input: 100,
        output: 50,
        cache_write: 20,
        cache_read: 1_000,
    };
    assert_eq!(c.total(), 1_170);
}
#[test]
fn total_saturates() {
    let c = TokenCounts {
        input: u64::MAX,
        output: 1,
        cache_write: 1,
        cache_read: 1,
    };
    assert_eq!(c.total(), u64::MAX);
}
#[test]
fn family_from_model_name() {
    assert_eq!(family_of("claude-opus-5-5"), Family::Claude);
    assert_eq!(family_of("gpt-6.2-sol"), Family::Gpt);
    assert_eq!(family_of("o4-mini"), Family::Gpt);
    assert_eq!(family_of("<synthetic>"), Family::Other);
}
#[test]
fn max_fields_takes_each_field_max() {
    let a = TokenCounts {
        input: 5,
        output: 1,
        cache_write: 0,
        cache_read: 9,
    };
    let b = TokenCounts {
        input: 3,
        output: 4,
        cache_write: 2,
        cache_read: 1,
    };
    assert_eq!(
        a.max_fields(&b),
        TokenCounts {
            input: 5,
            output: 4,
            cache_write: 2,
            cache_read: 9
        }
    );
}
