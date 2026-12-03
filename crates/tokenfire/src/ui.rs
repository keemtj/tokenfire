//! 명령줄 출력과 터미널 판정이다.

use std::env;
use std::io::{self, IsTerminal, Write};

use terminal_size::{terminal_size_of, Height, Width};
use unicode_width::UnicodeWidthStr;

use tokenfire_core::render::mascot::MascotKind;

use crate::i18n::{self, Lang};
use crate::ui_header::{
    clip, mascot_icon, render_header, render_unsynced_header, style_text, wrap_to_fit, HeaderInfo,
    ACCENT, RAIL,
};

const DEFAULT_WIDTH: usize = 80;
const SUCCESS: [u8; 3] = [97, 217, 163];
const WARNING: [u8; 3] = [247, 197, 104];
const ERROR: [u8; 3] = [255, 115, 123];
const SNIPPET_INK: [u8; 3] = [134, 216, 240];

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
        let width = size
            .map(|(Width(width), _)| usize::from(width))
            .filter(|&width| width > 0)
            .unwrap_or(DEFAULT_WIDTH);
        Ui {
            stream,
            style,
            truecolor,
            width,
            lang: Lang::default(),
        }
    }

    pub fn line(&self, text: &str) {
        self.write_raw(&format!("{}\n", text.replace('\x1b', "")));
    }

    pub fn text(&self, text: &str) {
        if !self.style {
            self.line(text);
            return;
        }
        let inset = self.inset();
        for paragraph in text.lines() {
            for line in wrap_to_fit(paragraph, self.width - inset.len()) {
                self.line(&format!("{inset}{line}"));
            }
        }
    }

    pub fn header(&self, info: &HeaderInfo) {
        for line in self.header_lines(info) {
            self.styled_line(&line);
        }
    }

    fn header_lines(&self, info: &HeaderInfo) -> Vec<String> {
        if self.style {
            render_header(info, self.width, self.truecolor)
        } else {
            Vec::new()
        }
    }

    pub fn unsynced_header(&self, mascot: MascotKind) {
        let message = i18n::welcome_empty(self.lang);
        if self.style {
            for line in render_unsynced_header(mascot, message, self.width, self.truecolor) {
                self.styled_line(&line);
            }
        } else {
            self.line(message);
        }
    }

    pub fn mascot_icon(&self, mascot: MascotKind, level: u8) {
        if self.style && self.width >= 14 {
            for line in mascot_icon(mascot, level, self.truecolor) {
                self.styled_line(&format!("{}{line}", self.inset()));
            }
            self.line("");
        }
    }

    pub fn preview(&self, info: &HeaderInfo) {
        let label = i18n::preview_label(self.lang);
        let heading = if self.style {
            format!("🔥 {label}: ")
        } else {
            format!("{label}: ")
        };
        let room = self.width.saturating_sub(heading.width());
        if room == 0 {
            self.line(&clip(heading.trim_end(), self.width));
            return;
        }
        let summary = info.preview(room);
        if self.style {
            self.styled_line(&format!("{} {label}: {summary}", self.paint("🔥", ACCENT)));
        } else {
            self.line(&format!("{heading}{summary}"));
        }
    }

    pub fn status_rows(&self, rows: &[(&str, String)]) {
        let labels = rows
            .iter()
            .map(|(label, _)| label.width())
            .max()
            .unwrap_or(0);
        let inset = self.inset();
        let value_column = inset.len() + labels + 2;
        let room = self.width.saturating_sub(value_column);
        for (label, value) in rows {
            if !self.style || room < 12 {
                self.text(&format!("{label}: {value}"));
                continue;
            }
            let value = value.replace('\x1b', "");
            let lines = wrap_to_fit(&value, room);
            let first = lines.first().map_or("", String::as_str);
            let bold = style_text(label, None, true, self.truecolor);
            let padding = " ".repeat(labels + 2 - label.width());
            self.styled_line(&format!("{inset}{bold}{padding}{first}"));
            for line in lines.iter().skip(1) {
                self.line(&format!("{}{line}", " ".repeat(value_column)));
            }
        }
    }

    pub fn step(&self, text: &str) {
        self.marked("✓", SUCCESS, text);
    }

    pub fn ok(&self, text: &str) {
        self.step(text);
    }

    pub fn warn(&self, text: &str) {
        self.marked("›", WARNING, text);
    }

    pub fn hint(&self, text: &str) {
        self.marked("›", ACCENT, text);
    }

    pub fn already(&self, text: &str) {
        self.marked("●", ACCENT, text);
    }

    pub fn clock(&self, text: &str) {
        self.marked("◷", RAIL, text);
    }

    pub fn error(&self, text: &str) {
        if self.style && self.width >= 8 {
            self.marked("✗", ERROR, text);
        } else {
            self.text(&i18n::error(self.lang, text));
        }
    }

    pub fn notice(&self, title: &str, paragraphs: &[&str]) {
        let inset = self.inset();
        let width = (self.width - inset.len()).min(76);
        if !self.style {
            self.line(title);
            for paragraph in paragraphs {
                for line in wrap(paragraph, self.width) {
                    self.line(&line);
                }
            }
            return;
        }
        if width < 14 {
            self.text(title);
            for paragraph in paragraphs {
                self.text(paragraph);
            }
            return;
        }
        let title = clip(title, width - 5);
        let tail = "─".repeat(width - title.width() - 5);
        self.styled_line(&format!(
            "{inset}{}{}{}",
            self.paint("┌─ ", RAIL),
            style_text(&title, None, true, self.truecolor),
            self.paint(&format!(" {tail}┐"), RAIL),
        ));
        let rail = self.paint("│", RAIL);
        let inner = width - 4;
        let row = |line: &str| {
            self.styled_line(&format!(
                "{inset}{rail} {line}{} {rail}",
                " ".repeat(inner - line.width())
            ));
        };
        for (index, paragraph) in paragraphs.iter().enumerate() {
            if index > 0 {
                row("");
            }
            for line in wrap_to_fit(&paragraph.replace('\x1b', ""), inner) {
                row(&line);
            }
        }
        let bottom = self.paint(&format!("└{}┘", "─".repeat(width - 2)), RAIL);
        self.styled_line(&format!("{inset}{bottom}"));
    }

    pub fn snippet(&self, text: &str) {
        let text = text.replace('\x1b', "");
        if !self.style {
            self.write_raw(&text);
            return;
        }
        let rule = self.paint(&"─".repeat(self.width), RAIL);
        if self.width < 7 {
            self.styled_line(&rule);
        } else {
            let title = clip(i18n::snippet_title(self.lang), self.width - 6);
            let tail = "─".repeat(self.width - title.width() - 4);
            self.styled_line(&format!(
                "{}{}{}",
                self.paint("── ", RAIL),
                style_text(&title, None, true, self.truecolor),
                self.paint(&format!(" {tail}"), RAIL)
            ));
        }
        for line in text.lines() {
            self.styled_line(&self.paint(line, SNIPPET_INK));
        }
        self.styled_line(&rule);
        self.styled_line(&self.paint(i18n::snippet_copy_hint(self.lang), RAIL));
    }

    pub fn prompt_yes_no(&self, text: &str) -> bool {
        let question = format!("{text} [y/N]");
        self.write_raw(&format!(
            "{} ",
            self.marked_lines("›", WARNING, &question).join("\n")
        ));
        let _ = match self.stream {
            Stream::Stdout => io::stdout().flush(),
            Stream::Stderr => io::stderr().flush(),
        };
        let mut answer = String::new();
        io::stdin().read_line(&mut answer).is_ok()
            && matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
    }

    fn marked(&self, symbol: &str, color: [u8; 3], text: &str) {
        for line in self.marked_lines(symbol, color, text) {
            self.styled_line(&line);
        }
    }

    fn marked_lines(&self, symbol: &str, color: [u8; 3], text: &str) -> Vec<String> {
        let text = text.replace('\x1b', "");
        if !self.style {
            return vec![text];
        }
        let inset = self.inset();
        if self.width < 8 {
            return wrap_to_fit(&text, self.width);
        }
        let prefix = inset.len() + symbol.width() + 1;
        let mut lines = wrap_to_fit(&text, self.width - prefix);
        if let Some(first) = lines.first_mut() {
            *first = format!("{inset}{} {first}", self.paint(symbol, color));
        }
        for line in lines.iter_mut().skip(1) {
            line.insert_str(0, &" ".repeat(prefix));
        }
        lines
    }

    fn inset(&self) -> &'static str {
        if self.style && self.width >= 12 {
            "  "
        } else {
            ""
        }
    }

    fn paint(&self, value: &str, color: [u8; 3]) -> String {
        style_text(value, Some(color), false, self.truecolor)
    }

    fn styled_line(&self, text: &str) {
        self.write_raw(&format!("{text}\n"));
    }

    fn write_raw(&self, text: &str) {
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
    use super::{should_style, wrap, HeaderInfo, MascotKind, Ui};

    #[test]
    fn plain_ui_header_is_empty() {
        let ui = Ui::plain(80);
        let header = HeaderInfo::new(MascotKind::Tochi, 34_567_890_123, None);
        assert!(ui.header_lines(&header).is_empty());
    }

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
