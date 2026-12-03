use std::collections::HashMap;
use std::fmt::{Display, Write};
use std::sync::OnceLock;

use serde::Deserialize;

pub(super) struct Element {
    tag: &'static str,
    attrs: Vec<(&'static str, String)>,
    children: Vec<Self>,
    text: String,
}

impl Element {
    pub(super) fn new<const N: usize>(tag: &'static str, attrs: [(&'static str, &str); N]) -> Self {
        Self {
            tag,
            attrs: attrs
                .into_iter()
                .map(|(key, value)| (key, value.into()))
                .collect(),
            children: Vec::new(),
            text: String::new(),
        }
    }

    pub(super) fn node<const N: usize>(
        &mut self,
        tag: &'static str,
        attrs: [(&'static str, &str); N],
    ) -> &mut Self {
        self.children.push(Self::new(tag, attrs));
        self.children.last_mut().unwrap()
    }

    pub(super) fn add_attr(&mut self, key: &'static str, value: &str) {
        self.attrs.push((key, value.into()));
    }

    pub(super) fn push(&mut self, child: Self) {
        self.children.push(child);
    }

    pub(super) fn set_text(&mut self, value: String) {
        self.text = value;
    }

    fn write(&self, svg: &mut String) {
        write!(svg, "<{}", self.tag).unwrap();
        for (key, value) in &self.attrs {
            write!(svg, " {key}=\"").unwrap();
            escape(svg, value, true);
            svg.push('"');
        }
        if self.children.is_empty() && self.text.is_empty() {
            svg.push_str(" />");
            return;
        }
        svg.push('>');
        escape(svg, &self.text, false);
        for child in &self.children {
            child.write(svg);
        }
        write!(svg, "</{}>", self.tag).unwrap();
    }

    pub(super) fn document(&self) -> String {
        let mut svg = String::from("<?xml version='1.0' encoding='utf-8'?>\n");
        self.write(&mut svg);
        svg
    }
}

fn escape(svg: &mut String, value: &str, attribute: bool) {
    for ch in value.chars() {
        match ch {
            '&' => svg.push_str("&amp;"),
            '<' => svg.push_str("&lt;"),
            '>' => svg.push_str("&gt;"),
            '"' if attribute => svg.push_str("&quot;"),
            '\n' if attribute => svg.push_str("&#10;"),
            '\r' if attribute => svg.push_str("&#13;"),
            '\t' if attribute => svg.push_str("&#09;"),
            _ => svg.push(ch),
        }
    }
}

pub(super) fn group(
    parent: &mut Element,
    x: impl Display,
    y: impl Display,
    scale: i32,
) -> &mut Element {
    parent.node(
        "g",
        [("transform", &format!("translate({x} {y}) scale({scale})"))],
    )
}

pub(super) fn rect<'a>(
    parent: &'a mut Element,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    fill: &str,
    rx: i32,
) -> &'a mut Element {
    let rect = parent.node(
        "rect",
        [
            ("x", &x.to_string()),
            ("y", &y.to_string()),
            ("width", &w.to_string()),
            ("height", &h.to_string()),
            ("fill", fill),
        ],
    );
    if rx != 0 {
        rect.add_attr("rx", &rx.to_string());
    }
    rect
}

pub(super) fn box_path(commands: &mut String, x: i32, y: i32, w: i32, h: i32) {
    write!(commands, "M{x} {y}h{w}v{h}h-{w}z").unwrap();
}

pub(super) fn path(parent: &mut Element, commands: &str, color: &str) {
    parent.node("path", [("d", commands), ("fill", color)]);
}

struct Run {
    ink: char,
    left: i32,
    width: i32,
    top: i32,
}

fn row_runs(row: &str, y: i32, palette: &HashMap<char, impl AsRef<str>>) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut pixels = row.chars().peekable();
    let mut left = 0;
    while let Some(ink) = pixels.next() {
        let mut width = 1;
        while pixels.next_if_eq(&ink).is_some() {
            width += 1;
        }
        if palette.contains_key(&ink) {
            runs.push(Run {
                ink,
                left,
                width,
                top: y,
            });
        }
        left += width;
    }
    runs
}

// End spans in row order and emit each color in the order its first span ends.
pub(super) fn raster(
    parent: &mut Element,
    rows: impl IntoIterator<Item = impl AsRef<str>>,
    palette: &HashMap<char, impl AsRef<str>>,
) {
    let mut paths: Vec<(char, String)> = Vec::new();
    let mut finish = |run: Run, y| {
        let index = paths
            .iter()
            .position(|(ink, _)| *ink == run.ink)
            .unwrap_or_else(|| {
                paths.push((run.ink, String::new()));
                paths.len() - 1
            });
        box_path(
            &mut paths[index].1,
            run.left,
            run.top,
            run.width,
            y - run.top,
        );
    };

    let mut active: Vec<Run> = Vec::new();
    let mut y = 0;
    for row in rows {
        let mut current = row_runs(row.as_ref(), y, palette);
        let mut previous = active.into_iter().peekable();
        for run in &mut current {
            while let Some(ended) = previous.next_if(|span| span.left < run.left) {
                finish(ended, y);
            }
            if let Some(span) = previous.next_if(|span| span.left == run.left) {
                if span.ink == run.ink && span.width == run.width {
                    run.top = span.top;
                } else {
                    finish(span, y);
                }
            }
        }
        for ended in previous {
            finish(ended, y);
        }
        active = current;
        y += 1;
    }
    for ended in active {
        finish(ended, y);
    }
    for (ink, commands) in paths {
        path(parent, &commands, palette[&ink].as_ref());
    }
}

#[derive(Deserialize)]
struct Font {
    cell: [i32; 2],
    spacing: i32,
    glyphs: HashMap<char, Vec<String>>,
}

fn font() -> &'static Font {
    static FONT: OnceLock<Font> = OnceLock::new();
    FONT.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/font.json"))
            .expect("도트 글꼴 에셋 형식이 올바르지 않다")
    })
}

pub(super) fn lettering(parent: &mut Element, x: i32, y: i32, text: &str, color: &str, scale: i32) {
    draw_lettering(parent, x, y, &text.to_uppercase(), color, scale);
}

fn draw_lettering(parent: &mut Element, x: i32, y: i32, text: &str, color: &str, scale: i32) {
    let font = font();
    let descender = text.contains(',');
    let blank = "0".repeat(font.cell[0] as usize);
    let spacer = "0".repeat(font.spacing as usize);
    let glyphs: Vec<_> = text
        .chars()
        .map(|ch| (ch, &font.glyphs[&ch]))
        .collect();
    let rows = (0..font.cell[1] as usize + usize::from(descender)).map(|row| {
        let mut line = String::new();
        for (index, (ch, glyph)) in glyphs.iter().enumerate() {
            if index != 0 {
                line.push_str(&spacer);
            }
            let pixels = if *ch == ',' {
                row.checked_sub(1).and_then(|row| glyph.get(row))
            } else {
                glyph.get(row)
            };
            line.push_str(pixels.unwrap_or(&blank));
        }
        line
    });
    raster(
        group(parent, x, y, scale),
        rows,
        &HashMap::from([('1', color)]),
    );
}

pub(super) fn text_width(text: &str, scale: i32) -> i32 {
    let font = font();
    ((font.cell[0] + font.spacing) * text.chars().count() as i32 - font.spacing) * scale
}

pub(super) fn login_signature(
    parent: &mut Element,
    login: Option<&str>,
    (right, baseline): (i32, i32),
    scale: i32,
    limit: usize,
    color: &str,
) {
    let Some(login) = login else { return };
    let login_chars = login
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-');
    let mut label: String = std::iter::once('@')
        .chain(login_chars)
        .take(limit + 1)
        .collect();
    if label.len() > limit {
        label.truncate(limit - 1);
        label.push('…');
    }
    let signature = parent.node("g", [("id", "signature")]);
    let x = right - text_width(&label, scale);
    let y = baseline - font().cell[1] * scale;
    draw_lettering(signature, x, y, &label, color, scale);
}

pub(super) fn animate(
    parent: &mut Element,
    attribute: &str,
    values: &str,
    times: &str,
    duration: &str,
    begin: &str,
) {
    let attrs = [
        ("attributeName", attribute),
        ("values", values),
        ("keyTimes", times),
        ("dur", duration),
        ("begin", begin),
        ("repeatCount", "indefinite"),
        ("calcMode", "discrete"),
    ];
    if attribute == "transform" {
        let transform = parent.node("animateTransform", [("type", "translate")]);
        for (key, value) in attrs {
            transform.add_attr(key, value);
        }
    } else {
        parent.node("animate", attrs);
    }
}

pub(super) fn reveal<'a>(
    defs: &mut Element,
    parent: &'a mut Element,
    name: &str,
    (x, y, width, height): (i32, i32, i32, i32),
    pitch: usize,
) -> &'a mut Element {
    let clip = defs.node(
        "clipPath",
        [("id", name), ("clipPathUnits", "userSpaceOnUse")],
    );
    let mask = rect(clip, x, y, width, height, "#fff", 0);
    let values = (0..width)
        .step_by(pitch)
        .chain([width])
        .map(|step| step.to_string())
        .collect::<Vec<_>>()
        .join(";");
    mask.node(
        "animate",
        [
            ("attributeName", "width"),
            ("values", &values),
            ("calcMode", "discrete"),
            ("begin", "0s"),
            ("dur", "960ms"),
            ("fill", "freeze"),
        ],
    );
    parent.node("g", [("clip-path", &format!("url(#{name})"))])
}
