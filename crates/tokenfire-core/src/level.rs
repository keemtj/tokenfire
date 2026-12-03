//! 전체 토큰 합계에서 불꽃 단계(레벨)를 정한다.

/// 열한 단계(0~10)의 경계값이다. `LEVEL_THRESHOLDS[i]` 이상이면 레벨 `i`에 도달한다.
pub const LEVEL_THRESHOLDS: [u64; 11] = [
    0,
    1,
    100_000_000,
    1_000_000_000,
    5_000_000_000,
    20_000_000_000,
    50_000_000_000,
    150_000_000_000,
    400_000_000_000,
    1_000_000_000_000,
    3_000_000_000_000,
];

/// 전체 토큰 합계에 해당하는 레벨(0~10)을 돌려준다.
pub fn level_for(total: u64) -> u8 {
    (LEVEL_THRESHOLDS.partition_point(|&threshold| threshold <= total) - 1) as u8
}

/// 현재 레벨에서 다음 레벨까지의 진행률이다. 최고 레벨에는 다음 구간이 없다.
pub fn progress(total: u64) -> Option<f64> {
    let level = usize::from(level_for(total));
    let low = LEVEL_THRESHOLDS[level];
    let high = *LEVEL_THRESHOLDS.get(level + 1)?;
    Some((total - low) as f64 / (high - low) as f64)
}

#[cfg(test)]
mod tests {
    use super::{progress, LEVEL_THRESHOLDS};

    #[test]
    fn progress_cases() {
        assert_eq!(progress(0), Some(0.0));
        assert_eq!(progress(20_000_000_000), Some(0.0));
        assert_eq!(progress(35_000_000_000), Some(0.5));
        let max = *LEVEL_THRESHOLDS.last().unwrap();
        assert!(progress(max - 1).unwrap() < 1.0);
        assert_eq!(progress(max), None);
        assert_eq!(progress(u64::MAX), None);
    }
}
