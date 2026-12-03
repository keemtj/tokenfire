//! README에 붙이는 `<picture>` 스니펫이다.

use tokenfire_core::render::badges::Theme;

/// 라이트·다크 카드를 모두 담은 스니펫이다. `alt`의 `"`는 `&quot;`로 바꾼다.
pub fn picture_snippet(login: &str, gist_id: &str, alt: &str) -> String {
    snippet_for(login, gist_id, alt, "card")
}

/// 한 줄짜리 작은 배지 스니펫이다.
pub fn badge_snippet(login: &str, gist_id: &str, alt: &str) -> String {
    snippet_for(login, gist_id, alt, "badge")
}

/// 선택한 테마의 라이트·다크 배지를 담은 스니펫이다.
pub fn theme_snippet(login: &str, gist_id: &str, alt: &str, theme: Theme) -> String {
    snippet_for(login, gist_id, alt, theme.slug())
}

fn snippet_for(login: &str, gist_id: &str, alt: &str, prefix: &str) -> String {
    let base = format!("https://gist.githubusercontent.com/{login}/{gist_id}/raw");
    let alt = alt.replace('"', "&quot;");
    format!(
        "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"{base}/{prefix}-dark.svg\">\n  <img alt=\"{alt}\" src=\"{base}/{prefix}-light.svg\">\n</picture>\n"
    )
}

/// 배지의 현재 레벨과 누적 토큰을 담은 대체 텍스트다.
pub fn alt_text(level: u8, stage_name: &str, total: &str) -> String {
    format!("tokenfire: Lv.{level} {stage_name}, {total} tokens burned")
}
