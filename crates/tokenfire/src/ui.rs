//! 명령줄 출력과 터미널 판정이다.

use std::env;
use std::io::{self, IsTerminal, Write};

use terminal_size::{terminal_size_of, Height, Width};
use unicode_width::UnicodeWidthStr;

use crate::i18n::Lang;

const DEFAULT_WIDTH: usize = 80;

enum Stream {
    Stdout,
    Stderr,
}

/// 출력 스트림과 터미널의 표시 특성이다.
pub struct Ui {
    stream: Stream,
    pub style: bool,
    pub truecolor: bool,
    width: usize,
    lang: Lang,
}

pub fn should_style(is_tty: bool, no_color: Option<&str>, term: Option<&str>) -> bool {
    is_tty && no_color.is_none_or(str::is_empty) && term != Some("dumb")
}

impl Ui {
    pub fn stdout() -> Ui {
        let stdout = io::stdout();
        Self::detect(
            Stream::Stdout,
            stdout.is_terminal(),
            terminal_size_of(stdout),
        )
    }

    pub fn stderr() -> Ui {
        let stderr = io::stderr();
        Self::detect(
            Stream::Stderr,
            stderr.is_terminal(),
            terminal_size_of(stderr),
        )
    }

    pub fn plain(width: usize) -> Ui {
        Ui {
            stream: Stream::Stdout,
            style: false,
            truecolor: false,
            width,
            lang: Lang::default(),
        }
    }

    pub fn with_lang(mut self, lang: Lang) -> Ui {
        self.lang = lang;
        self
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// 출력 스트림과 폭을 유지한 채 평문을 사용한다.
    pub fn without_style(mut self) -> Ui {
        self.style = false;
        self.truecolor = false;
        self
    }

    fn detect(stream: Stream, is_tty: bool, size: Option<(Width, Height)>) -> Ui {
        let no_color = env::var_os("NO_COLOR");
        let no_color = no_color.as_ref().map(|value| value.to_string_lossy());
        let term = env::var("TERM");
        let style = should_style(is_tty, no_color.as_deref(), term.as_deref().ok());
        let truecolor =
            style && matches!(env::var("COLORTERM").as_deref(), Ok("truecolor" | "24bit"));
        let width = size.map_or(DEFAULT_WIDTH, |(Width(width), _)| usize::from(width));
        Ui {
            stream,
            style,
            truecolor,
            width,
            lang: Lang::default(),
        }
    }

    pub fn line(&self, text: &str) {
        self.write(&format!("{text}\n"));
    }

    pub fn step(&self, text: &str) {
        self.line(text);
    }

    pub fn ok(&self, text: &str) {
        self.line(text);
    }

    pub fn warn(&self, text: &str) {
        self.line(text);
    }

    pub fn error(&self, text: &str) {
        self.line(text);
    }

    pub fn notice(&self, paragraphs: &[&str]) {
        for paragraph in paragraphs {
            for line in wrap(paragraph, self.width) {
                self.line(&line);
            }
        }
    }

    pub fn snippet(&self, text: &str) {
        self.write(text);
    }

    pub fn prompt_yes_no(&self, text: &str) -> bool {
        self.write(&format!("{text} [y/N] "));
        let _ = match self.stream {
            Stream::Stdout => io::stdout().flush(),
            Stream::Stderr => io::stderr().flush(),
        };
        let mut answer = String::new();
        io::stdin().read_line(&mut answer).is_ok()
            && matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
    }

    fn write(&self, text: &str) {
        // 경로나 외부 오류 메시지에도 이스케이프 문자가 들어올 수 있다.
        let plain;
        let text = if text.contains('\x1b') {
            plain = text.replace('\x1b', "");
            plain.as_str()
        } else {
            text
        };
        match self.stream {
            Stream::Stdout => print!("{text}"),
            Stream::Stderr => eprint!("{text}"),
        }
    }
}

/// 표시 폭에 맞춰 공백에서 줄을 바꾼다. 긴 단어는 그대로 한 줄에 둔다.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut line_width = 0;
    for word in text.split_whitespace() {
        let word_width = word.width();
        if !line.is_empty() {
            if line_width + 1 + word_width > width {
                lines.push(std::mem::take(&mut line));
                line_width = 0;
            } else {
                line.push(' ');
                line_width += 1;
            }
        }
        line.push_str(word);
        line_width += word_width;
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::{should_style, wrap};

    #[test]
    fn should_style_cases() {
        let term = Some("xterm-256color");
        assert!(should_style(true, None, term));
        assert!(!should_style(false, None, term));
        assert!(!should_style(true, Some("1"), term));
        assert!(should_style(true, Some(""), term));
        assert!(!should_style(true, None, Some("dumb")));
        assert!(should_style(true, None, None));
    }

    #[test]
    fn wrap_handles_narrow_width() {
        assert_eq!(
            wrap("가나다라 마바사 abc", 4),
            ["가나다라", "마바사", "abc"]
        );
        assert_eq!(wrap("가나 다 라 abc", 5), ["가나", "다 라", "abc"]);
        assert_eq!(wrap("가 나", 0), ["가", "나"]);
        assert_eq!(
            wrap("https://example.test 다른 말", 8),
            ["https://example.test", "다른 말"]
        );
    }
}
