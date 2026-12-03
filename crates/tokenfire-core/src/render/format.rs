const UNITS: [(&str, u128); 4] = [
    ("K", 1_000),
    ("M", 1_000_000),
    ("B", 1_000_000_000),
    ("T", 1_000_000_000_000),
];

/// 토큰 수를 `1.0K`, `12.4M`처럼 소수 한 자리 단위 표기로 바꾼다.
/// 반올림한 값이 1000.0에 이르면 다음 단위로 올린다.
pub fn format_compact(n: u64) -> String {
    if n < 1_000 {
        return n.to_string();
    }
    let n = n as u128;
    let mut index = UNITS.iter().rposition(|(_, div)| n >= *div).unwrap_or(0);
    loop {
        let (suffix, div) = UNITS[index];
        let tenths = (n * 10 + div / 2) / div;
        if tenths >= 10_000 && index + 1 < UNITS.len() {
            index += 1;
            continue;
        }
        return format!("{}.{}{}", tenths / 10, tenths % 10, suffix);
    }
}

/// 천 단위마다 쉼표를 넣는다. `85677191711` → `85,677,191,711`.
pub fn format_commas(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// 소수점 없이 내림한 단위 표기이다. `85677191711` → `85B`, 1000 미만은 그대로 쓴다.
pub fn format_short(n: u64) -> String {
    for (suffix, unit) in [
        ("T", 1_000_000_000_000u64),
        ("B", 1_000_000_000),
        ("M", 1_000_000),
        ("K", 1_000),
    ] {
        if n >= unit {
            return format!("{}{}", format_commas(n / unit), suffix);
        }
    }
    n.to_string()
}
