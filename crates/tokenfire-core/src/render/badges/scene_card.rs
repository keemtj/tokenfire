use std::collections::HashMap;
use std::sync::OnceLock;

use chrono::{Datelike, Duration, NaiveDate};
use serde::Deserialize;

use super::super::{
    format_commas, format_short,
    mascot::{Mascot, Stage},
    Look, Mode, Sky,
};
use super::svg::{animate, group, lettering, login_signature, raster, rect, text_width, Element};
use super::{colors, level_label, BadgeData, MAX_LEVEL};

pub(super) const MONTHS: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];
#[derive(Deserialize)]
struct Scene<'a> {
    scale: i32,
    width: i32,
    height: i32,
    palettes: HashMap<String, HashMap<char, String>>,
    #[serde(borrow)]
    light_calendar_tray: CalendarTray<'a>,
    layers: Layers,
    anchors: Anchors,
}

#[derive(Clone, Copy, Deserialize)]
struct CalendarTray<'a> {
    background: &'a str,
    border: &'a str,
    label: &'a str,
    more: &'a str,
    embers: [&'a str; 5],
}

#[derive(Deserialize)]
struct Layers {
    sky: Vec<String>,
    decor: Vec<String>,
    fg: Vec<String>,
}

#[derive(Deserialize)]
struct Anchors {
    flame: Anchor,
}

#[derive(Deserialize)]
struct Anchor {
    x: i32,
    y: i32,
}

fn scene() -> &'static Scene<'static> {
    static SCENE: OnceLock<Scene<'static>> = OnceLock::new();
    SCENE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/scene.json"))
            .expect("배경 에셋 형식이 올바르지 않다")
    })
}

// The inset from either side and the corresponding roof height.
pub(super) const SHOULDERS: [(i32, i32); 6] = [(0, 16), (3, 11), (7, 7), (11, 4), (16, 2), (22, 0)];

#[derive(Clone, Copy)]
pub(super) enum PortraitShape {
    Rectangle,
    Compact,
    Arch,
}

pub(super) fn fit_mascot(
    stage: &Stage,
    (x, y, scale): (i32, i32, i32),
    (w, h): (i32, i32),
    shape: PortraitShape,
) -> (f64, f64, i32, i32) {
    let mut spans = Vec::new();
    for col in 0..32 {
        let mut occupied = stage
            .frames
            .iter()
            .chain([&stage.blink])
            .flat_map(|frame| frame.iter().enumerate())
            .filter_map(|(row, pixels)| {
                (pixels.as_bytes()[col as usize] != b'.').then_some(row as i32)
            });
        if let Some(first) = occupied.next() {
            let (top, bottom) =
                occupied.fold((first, first), |(lo, hi), row| (lo.min(row), hi.max(row)));
            spans.push((col, top, bottom + 1));
        }
    }

    let left = spans.first().unwrap().0;
    let right = spans.last().unwrap().0 + 1;
    let top = spans.iter().map(|span| span.1).min().unwrap();
    let bottom = spans.iter().map(|span| span.2).max().unwrap();
    let amplitude = stage.motion.amplitude_px;
    let drift = if matches!(stage.motion.kind.as_str(), "sway" | "wiggle") {
        amplitude
    } else {
        0.0
    };
    let rise = if drift == 0.0 { amplitude } else { 0.0 };
    for size in (1..=scale).rev() {
        let xmin = f64::from(1 - left * size) + drift;
        let xmax = f64::from(w - 1 - right * size) - drift;
        if xmin > xmax {
            continue;
        }

        let px = f64::from(x + (scale - size) * 16).clamp(xmin, xmax);
        let mut ymin = f64::from(1 - top * size) + rise;
        let mut ymax = f64::from(h - 1 - bottom * size);
        for &(col, lo, hi) in &spans {
            let side = px + f64::from(col * size) - drift;
            match shape {
                PortraitShape::Arch => {
                    let side = side.min(f64::from(w - (col + 1) * size) - px - drift);
                    let (_, roof) = SHOULDERS
                        .iter()
                        .rev()
                        .find(|(inset, _)| side >= f64::from(*inset))
                        .expect("마스코트가 화로 밖에 있다");
                    ymin = ymin.max(f64::from(roof + 1 - lo * size) + rise);
                }
                PortraitShape::Compact if side < 10.0 => {
                    ymin = ymin.max(f64::from(10 - lo * size) + rise);
                    ymax = ymax.min(f64::from(h - 10 - hi * size));
                }
                _ => {}
            }
        }
        if ymin <= ymax {
            let py = f64::from(y + (scale - size) * bottom).clamp(ymin, ymax);
            return (px, py, size, top);
        }
    }
    panic!("마스코트가 창에 들어가지 않는다");
}

#[derive(Clone, Copy)]
enum Particle {
    Spark,
    Ember,
}

const PARTICLES: [(i32, i32, Particle, &str); 8] = [
    (10, 15, Particle::Spark, "-1.1s"),
    (17, 9, Particle::Ember, "0s"),
    (22, 16, Particle::Spark, "-2.1s"),
    (7, 18, Particle::Ember, "-0.5s"),
    (19, 7, Particle::Spark, "-1.8s"),
    (25, 19, Particle::Ember, "-1.3s"),
    (4, 16, Particle::Spark, "-0.8s"),
    (28, 13, Particle::Spark, "-2.4s"),
];

pub(super) fn draw_mascot(
    parent: &mut Element,
    mascot: &Mascot,
    mode: Mode,
    level: u8,
    placement: (i32, i32, i32),
    viewport: (i32, i32),
    shape: PortraitShape,
) -> (f64, f64) {
    let stage = mascot.stage(level);
    let palette = match mode {
        Mode::Light => &mascot.palettes.light,
        Mode::Dark => &mascot.palettes.dark,
    };
    let (x, y, scale, top) = fit_mascot(stage, placement, viewport, shape);
    let local = group(parent, x, y, scale);
    let strength = stage.aura.glow;
    if strength != 0 {
        let opacity = f64::from(5 + 5 * strength) / 100.0;
        let glow = local.node("g", [("opacity", &format!("{opacity:.2}"))]);
        let radius = 8 + 2 * strength as i32;
        let disk = (0..=2 * radius).map(|row| {
            (0..=2 * radius)
                .map(|col| {
                    if (col - radius).pow(2) + (row - radius).pow(2) <= radius.pow(2) {
                        'g'
                    } else {
                        '.'
                    }
                })
                .collect::<String>()
        });
        let glow_ink = if level < 6 { 'h' } else { 'g' };
        raster(
            group(glow, 16 - radius, 21 - radius, 1),
            disk,
            &HashMap::from([('g', palette[&glow_ink].as_str())]),
        );
    }

    let moving = parent.node("g", []);
    let amplitude = stage.motion.amplitude_px;
    let negative = 0.0 - amplitude;
    let (values, times) = match stage.motion.kind.as_str() {
        "bob" => (format!("0 0;0 {negative};0 0"), "0;0.4;0.8"),
        "hop" => (format!("0 0;0 {negative};0 0"), "0;0.55;0.75"),
        "sway" => (
            format!("0 0;{negative} 0;0 0;{amplitude} 0"),
            "0;0.25;0.5;0.75",
        ),
        "wiggle" => (
            format!("0 0;{negative} 0;{amplitude} 0;0 0"),
            "0;0.45;0.55;0.65",
        ),
        kind => panic!("알 수 없는 마스코트 동작: {kind}"),
    };
    animate(
        moving,
        "transform",
        &values,
        times,
        &format!("{}s", stage.motion.period_s),
        "0s",
    );

    let bob = group(moving, x, y, scale);
    let awake = bob.node("g", []);
    animate(
        awake,
        "display",
        "inline;none;inline",
        "0;0.9375;0.975",
        "4.8s",
        "0s",
    );
    let states = [
        "visible;hidden;visible;hidden",
        "hidden;visible;hidden;hidden",
        "hidden;hidden;hidden;visible",
    ];
    for (i, (rows, states)) in stage.frames.iter().zip(states).enumerate() {
        let visibility = if i == 0 { "visible" } else { "hidden" };
        let frame = awake.node("g", [("visibility", visibility)]);
        animate(
            frame,
            "visibility",
            states,
            "0;0.25;0.5;0.75",
            "960ms",
            "0s",
        );
        raster(frame, rows, palette);
    }
    let blink = bob.node("g", [("visibility", "hidden")]);
    animate(
        blink,
        "visibility",
        "hidden;visible;hidden",
        "0;0.9375;0.975",
        "4.8s",
        "0s",
    );
    raster(blink, &stage.blink, palette);

    let particles = group(parent, x, y, scale);
    for (dx, dy, particle, phase) in PARTICLES.into_iter().take(stage.aura.embers as usize) {
        let origin = group(particles, dx, dy, 1);
        let fleck = origin.node("g", [("opacity", "0")]);
        animate(
            fleck,
            "transform",
            "0 0;0 -2;1 -4;1 -6;2 -8;2 -10",
            "0;0.17;0.34;0.51;0.68;0.85",
            "2.8s",
            phase,
        );
        animate(
            fleck,
            "opacity",
            "0;1;0.6;0",
            "0;0.17;0.68;0.85",
            "2.8s",
            phase,
        );
        let rows = match particle {
            Particle::Spark => &mascot.particles.spark,
            Particle::Ember => &mascot.particles.ember,
        };
        raster(fleck, rows, palette);
    }
    (x + f64::from(16 * scale), y + f64::from(top * scale))
}

fn sun(parent: &mut Element, x: i32, y: i32, palette: &HashMap<char, &str>) {
    raster(
        group(parent, x, y, 1),
        [
            "....SSS....",
            "..SSCCCSS..",
            ".SCCCCCCCS.",
            ".SCCCCCCCS.",
            "SCCCCCCCCCS",
            "SCCCCCCCCCS",
            "SCCCCCCCCCS",
            ".SCCCCCCCS.",
            ".SCCCCCCCS.",
            "..SSCCCSS..",
            "....SSS....",
        ],
        &HashMap::from([('S', palette[&'S']), ('C', palette[&'C'])]),
    );
}

fn clouds(parent: &mut Element, palette: &HashMap<char, &str>) {
    for (x, y) in [(5, 18), (72, 28), (42, 7)] {
        let drift = group(parent, x, y, 1).node("g", []);
        animate(
            drift,
            "transform",
            "0 0;1 0;2 0;3 0;2 0;1 0",
            "0;0.18;0.36;0.54;0.72;0.9",
            "16s",
            "0s",
        );
        raster(
            drift,
            [
                "....aaa......",
                "..aaaaaaa....",
                "aaaaaaaaaaaaa",
                "..bbbbbbbbb..",
            ],
            &HashMap::from([('a', palette[&'B']), ('b', palette[&'A'])]),
        );
    }
}

fn gain_popup(parent: &mut Element, label: &str, x: f64, y: f64, scale: i32, bright_sky: bool) {
    let popup = group(parent, x, y, scale).node("g", [("opacity", "0")]);
    animate(
        popup,
        "opacity",
        "0;0.55;1;0.55;0",
        "0;0.42;0.45;0.60;0.64",
        "8s",
        "0s",
    );
    animate(
        popup,
        "transform",
        "0 0;0 -1;0 -2;0 -3",
        "0;0.45;0.55;0.60",
        "8s",
        "0s",
    );
    let (fill, ink) = if bright_sky {
        ("#fff0cd", "#5c413c")
    } else {
        ("#292339", "#ffd794")
    };
    rect(popup, -3, -2, text_width(label, 1) + 6, 11, fill, 2);
    lettering(popup, 0, 0, label, ink, 1);
}

pub(super) struct Landscape {
    pub(super) origin: (i32, i32),
    pub(super) size: (i32, i32),
    pub(super) scale: i32,
    pub(super) crop: (i32, i32),
    pub(super) actor: Option<(i32, i32, i32)>,
    pub(super) full: bool,
    pub(super) shape: PortraitShape,
}

pub(super) fn landscape(
    defs: &mut Element,
    parent: &mut Element,
    look: Look,
    data: &BadgeData,
    mascot: &Mascot,
    level: u8,
    view: Landscape,
) {
    let scene = scene();
    let (x, y) = view.origin;
    let (w, h) = view.size;
    let (crop_x, crop_y) = view.crop;
    let scale = view.scale;
    let viewport = group(parent, x, y, 1);
    let clip = defs.node("clipPath", [("id", "landscape")]);
    rect(clip, 0, 0, w, h, "white", 0);
    let window = viewport.node("g", [("clip-path", "url(#landscape)")]);
    let world = group(window, -crop_x * scale, -crop_y * scale, scale);
    let palette: HashMap<_, _> = scene.palettes[look.sky.name()]
        .iter()
        .map(|(&ink, color)| (ink, color.as_str()))
        .collect();

    let layers = &scene.layers;
    let period = if layers
        .sky
        .iter()
        .all(|row| row[4..] == row[..row.len() - 4])
    {
        4
    } else {
        scene.width as usize
    };
    let pattern = defs.node(
        "pattern",
        [
            ("id", "sky"),
            ("width", &period.to_string()),
            ("height", &scene.height.to_string()),
            ("patternUnits", "userSpaceOnUse"),
        ],
    );
    raster(
        pattern,
        layers.sky.iter().map(|row| &row[..period]),
        &palette,
    );
    rect(world, 0, 0, scene.width, scene.height, "url(#sky)", 0);
    let right = crop_x + w / scale;
    match look.sky {
        Sky::Day => {
            let sun_y = crop_y + if view.full { 4 } else { 8 };
            sun(world, right - 23, sun_y, &palette);
            clouds(world, &palette);
        }
        Sky::Dawn => sun(
            world,
            if view.full { 58 } else { right - 13 },
            crop_y + 34,
            &palette,
        ),
        Sky::Night => raster(world, &layers.decor, &HashMap::from([('M', palette[&'M'])])),
        Sky::Dusk => {}
    }
    if matches!(look.sky, Sky::Dawn | Sky::Dusk) {
        for (x, y) in [(6, 47), (76, 54), (179, 57)] {
            let haze = group(world, x, y, 1).node("g", [("opacity", "0.42")]);
            raster(
                haze,
                [
                    ".........SSSSSSSS........",
                    "....SSSSSSSSSSSSSSSSS....",
                    "SSSSSSSSSSSSSSSSSSSSSSSSS",
                ],
                &HashMap::from([('S', palette[&'S'])]),
            );
        }
    }
    let stars = [('A', "0s"), ('B', "-1.6s"), ('C', "-3.2s")];
    let visible_stars = match look.sky {
        Sky::Night => &stars[..],
        Sky::Dusk => &stars[1..],
        Sky::Dawn | Sky::Day => &[],
    };
    for &(ink, phase) in visible_stars {
        let stars = world.node("g", []);
        animate(
            stars,
            "opacity",
            "1;0.42;0.72;1",
            "0;0.25;0.55;0.8",
            "4.8s",
            phase,
        );
        raster(stars, &layers.decor, &HashMap::from([(ink, palette[&ink])]));
    }
    if look.sky == Sky::Night {
        let meteor = world.node("g", [("opacity", "0")]);
        animate(
            meteor,
            "opacity",
            "0;0.5;1;0.5;0",
            "0;0.86;0.87;0.88;0.90",
            "12s",
            "0s",
        );
        animate(
            meteor,
            "transform",
            "0 0;0 0;-2 1;-5 2;-8 4",
            "0;0.86;0.87;0.88;0.90",
            "12s",
            "0s",
        );
        raster(
            meteor,
            &layers.decor,
            &HashMap::from([('S', palette[&'C'])]),
        );
    }
    raster(world, &layers.fg, &palette);

    let anchor = &scene.anchors.flame;
    let (fx, fy, fs) = view.actor.unwrap_or((anchor.x, anchor.y, 1));
    let placement = ((fx - crop_x) * scale, (fy - crop_y) * scale, fs * scale);
    let (center, top) = draw_mascot(
        window,
        mascot,
        look.mode,
        level,
        placement,
        (w, h),
        view.shape,
    );
    if let Some(&gain) = data.daily.last().filter(|&&value| value > 0) {
        let label = format!("+{}", format_short(gain));
        let gain_scale = if view.full { 2 } else { 1 };
        let gain_width = text_width(&label, gain_scale);
        let gain_x = (center - f64::from(gain_width / 2))
            .min(f64::from(w - gain_width - 4))
            .max(4.0);
        gain_popup(
            window,
            &label,
            gain_x,
            (top - 12.0).max(9.0),
            gain_scale,
            matches!(look.sky, Sky::Dawn | Sky::Day),
        );
    }
}

pub(super) fn daily_bins(values: &[u64]) -> Vec<usize> {
    let mut positive: Vec<_> = values.iter().copied().filter(|&value| value > 0).collect();
    if positive.is_empty() {
        return vec![0; values.len()];
    }
    positive.sort_unstable();
    let cuts = [1, 2, 3].map(|q| positive[(positive.len() * q - 1) / 4]);
    values
        .iter()
        .map(|&value| {
            if value == 0 {
                0
            } else {
                1 + cuts.iter().filter(|&&cut| value > cut).count()
            }
        })
        .collect()
}

pub(super) fn record_end(data: &BadgeData) -> NaiveDate {
    data.start + Duration::days(data.daily.len().saturating_sub(1) as i64)
}

const EMBER_MARKS: [&[&str]; 5] = [
    &["..000...", "...0...."],
    &["...11...", ".11111..", "1111111.", "..111..."],
    &["...22...", "..22221.", ".2232211", "1122211.", "..111..."],
    &[
        "....3...", "...32...", "..3232..", ".233322.", "22343221", ".222211.", "..111...",
    ],
    &[
        "....4...", "...34...", ".3.43...", ".33433..", "..34432.", ".2344322", "12233221",
        "..2221..",
    ],
];

fn ember(parent: &mut Element, x: i32, y: i32, grade: usize, palette: &HashMap<char, &str>) {
    let rows = EMBER_MARKS[grade];
    raster(
        group(parent, x, y + 8 - rows.len() as i32, 1),
        rows,
        palette,
    );
}

pub(super) fn lit_week(
    parent: &mut Element,
    x: i32,
    y: i32,
    week: i32,
    weeks: i32,
) -> &mut Element {
    let column = group(parent, x, y, 1);
    column.node(
        "animate",
        [
            ("attributeName", "opacity"),
            ("values", "0.82;1"),
            ("begin", "0s"),
            ("dur", &format!("{}ms", 240 + 720 * (week + 1) / weeks)),
            ("fill", "freeze"),
        ],
    );
    column
}

fn calendar(
    parent: &mut Element,
    data: &BadgeData,
    (x, y): (i32, i32),
    step: i32,
    size: i32,
    tray: &CalendarTray<'_>,
) {
    const WEEKS: i32 = 52;
    const DAYS: i32 = WEEKS * 7;
    let end = record_end(data);
    let padding = 6 - i64::from(end.weekday().num_days_from_monday());
    // The snapshot ends on Sunday. Columns are whole Monday–Sunday weeks.
    let monday = end + Duration::days(padding - i64::from(DAYS - 1));
    let offset = (monday - data.start).num_days();
    let values: Vec<_> = (offset..offset + i64::from(DAYS))
        .map(|i| {
            usize::try_from(i)
                .ok()
                .and_then(|i| data.daily.get(i))
                .copied()
                .unwrap_or(0)
        })
        .collect();

    for col in 0..WEEKS {
        let day = monday + Duration::days(i64::from(col * 7));
        if col == 0 || (day.day() <= 7 && (3..51).contains(&col)) {
            lettering(
                parent,
                x + col * step,
                y - 14,
                MONTHS[day.month0() as usize],
                tray.label,
                1,
            );
        }
    }
    for (i, name) in ["MON", "WED", "FRI"].into_iter().enumerate() {
        lettering(
            parent,
            x - 25,
            y + i as i32 * 2 * step + (size - 7).div_euclid(2),
            name,
            tray.label,
            1,
        );
    }
    let palette = "01234".chars().zip(tray.embers).collect();
    for (week, grades) in daily_bins(&values).as_chunks::<7>().0.iter().enumerate() {
        let column = lit_week(parent, x + week as i32 * step, y, week as i32, WEEKS);
        for (weekday, &grade) in grades.iter().enumerate() {
            ember(column, 0, weekday as i32 * step, grade, &palette);
        }
    }
    let bottom = y + 6 * step + size + 8;
    lettering(parent, x, bottom, "DAILY BURN", tray.label, 1);
    let right = x + 51 * step + size;
    lettering(parent, right - 111, bottom, "LESS", tray.label, 1);
    for grade in 0..tray.embers.len() {
        ember(
            parent,
            right - 80 + 10 * grade as i32,
            bottom - 1,
            grade,
            &palette,
        );
    }
    lettering(parent, right - 23, bottom, "MORE", tray.more, 1);
}

pub(super) fn total_label(
    parent: &mut Element,
    (x, y): (i32, i32),
    total: u64,
    ink: &str,
    max_width: i32,
    scale: i32,
) {
    let mut amount = format_commas(total);
    if text_width(&amount, scale) > max_width {
        amount = format_short(total);
    }
    lettering(parent, x, y, &amount, ink, scale);
}

pub(super) fn level_mark(parent: &mut Element, x: i32, y: i32, level: u8, bg: &str, fg: &str) {
    rect(parent, x, y, 59, 16, bg, 2);
    let label = level_label(level);
    let label_x = x + (59 - text_width(&label, 1)).div_euclid(2);
    lettering(parent, label_x, y + 4, &label, fg, 1);
}

pub(super) fn scene_card(
    defs: &mut Element,
    card: &mut Element,
    look: Look,
    data: &BadgeData,
    mascot: &Mascot,
    level: u8,
) {
    let p = colors(look.mode);
    let (ink, label, accent) = match look.mode {
        Mode::Light => (p.ink, p.sub, p.accent),
        Mode::Dark => (p.chalk, p.key, p.coal[4]),
    };
    landscape(
        defs,
        card,
        look,
        data,
        mascot,
        level,
        Landscape {
            origin: (0, 0),
            size: super::Theme::SceneCard.size(),
            scale: scene().scale,
            crop: (0, 0),
            actor: None,
            full: true,
            shape: PortraitShape::Rectangle,
        },
    );
    lettering(card, 22, 20, mascot.name(), accent, 1);
    lettering(card, 21, 34, &mascot.stage(level).name, ink, 2);

    // A ten-notch enamel plate sits below the logs.
    rect(card, 18, 204, 128, 16, p.tray, 3);
    level_mark(card, 18, 204, level, p.coal[4], "#382a38");
    for notch in 0..MAX_LEVEL {
        let fill = if notch < level { p.coal[4] } else { p.coal[0] };
        rect(card, 82 + 6 * i32::from(notch), 210, 4, 4, fill, 0);
    }
    lettering(card, 245, 23, "TOKENS BURNED", label, 2);
    total_label(card, (243, 45), data.total, ink, 456, 4);
    rect(card, 711, 25, 2, 48, p.coal[0], 0);
    lettering(card, 720, 25, "STREAK", label, 1);
    let streak = format!("{} DAYS", format_commas(u64::from(data.streak)));
    lettering(card, 719, 52, &streak, accent, 2);
    let tray = match look.mode {
        Mode::Light => scene().light_calendar_tray,
        Mode::Dark => CalendarTray {
            background: p.tray,
            border: p.coal[0],
            label: p.key,
            more: p.chalk,
            embers: p.coal,
        },
    };
    rect(card, 218, 91, 604, 122, tray.border, 6);
    rect(card, 219, 92, 602, 120, tray.background, 5);
    calendar(card, data, (270, 120), 10, 8, &tray);
    login_signature(card, data.login.as_deref(), (822, 221), 1, 40, p.key);
}
