//! README에 붙이는 마크다운 이미지 스니펫이다.
//! 배지를 누르면 tokenfire 저장소로 이동한다.

const REPO_URL: &str = "https://github.com/keemtj/tokenfire";

/// 선택한 테마의 라이트·다크 이미지를 각각 한 줄에 담는다.
pub fn pair_snippet(login: &str, gist_id: &str, alt: &str, slug: &str) -> String {
    let base = format!("https://gist.githubusercontent.com/{login}/{gist_id}/raw");
    let alt = escape_alt(alt);
    format!(
        "[![{alt}]({base}/{slug}-light.svg#gh-light-mode-only)]({REPO_URL})\n\
         [![{alt}]({base}/{slug}-dark.svg#gh-dark-mode-only)]({REPO_URL})\n"
    )
}

/// 선택한 테마의 다이나믹 이미지를 한 줄에 담는다.
pub fn dynamic_snippet(login: &str, gist_id: &str, alt: &str, slug: &str) -> String {
    let alt = escape_alt(alt);
    format!(
        "[![{alt}](https://gist.githubusercontent.com/{login}/{gist_id}/raw/{slug}-dynamic.svg)]({REPO_URL})\n"
    )
}

fn escape_alt(alt: &str) -> String {
    let mut escaped = String::with_capacity(alt.len());
    for ch in alt.chars() {
        if matches!(ch, '\\' | '[' | ']') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

/// README에 저장되므로 터미널 언어와 관계없이 같은 대체 텍스트를 쓴다.
pub fn alt_text(level: u8, stage_name: &str, total: &str) -> String {
    format!("tokenfire: Lv.{level} {stage_name}, {total} tokens burned")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_snippet_format() {
        let s = pair_snippet("me", "abc", "alt", "scene-card");
        assert_eq!(
            s,
            "[![alt](https://gist.githubusercontent.com/me/abc/raw/scene-card-light.svg#gh-light-mode-only)](https://github.com/keemtj/tokenfire)\n\
             [![alt](https://gist.githubusercontent.com/me/abc/raw/scene-card-dark.svg#gh-dark-mode-only)](https://github.com/keemtj/tokenfire)\n"
        );
    }

    #[test]
    fn dynamic_snippet_format() {
        assert_eq!(
            dynamic_snippet("me", "abc", "alt", "compact"),
            "[![alt](https://gist.githubusercontent.com/me/abc/raw/compact-dynamic.svg)](https://github.com/keemtj/tokenfire)\n"
        );
    }

    #[test]
    fn alt_is_escaped() {
        let alt = r"a [b] \c";
        let escaped = r"[![a \[b\] \\c](";
        let pair = pair_snippet("me", "abc", alt, "compact");
        assert!(pair.lines().all(|line| line.starts_with(escaped)));
        assert!(dynamic_snippet("me", "abc", alt, "compact").starts_with(escaped));
    }
}
