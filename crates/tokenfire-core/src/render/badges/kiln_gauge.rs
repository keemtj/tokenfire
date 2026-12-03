use std::fmt::Write;

use super::scene_card::{daily_bins, landscape, Landscape, PortraitShape, SHOULDERS};
use super::svg::{lettering, login_signature, path, rect, text_width, Element};
use super::{
    coal_strip, colors, format_commas, latest_bins, level_label, BadgeData, Look, Mascot, Mode,
    Theme, LEVEL_THRESHOLDS, MAX_LEVEL,
};

struct KilnColors {
    body: &'static str,
    metal: &'static str,
    edge: &'static str,
    shadow: &'static str,
    ink: &'static str,
    copper: &'static str,
}

fn kiln_colors(mode: Mode) -> KilnColors {
    match mode {
        Mode::Light => KilnColors {
            body: "#e7d9ad",
            metal: "#495b51",
            edge: "#9b9879",
            shadow: "#3c4643",
            ink: "#353a36",
            copper: "#8e4133",
        },
        Mode::Dark => KilnColors {
            body: "#1d3637",
            metal: "#a8bbaa",
            edge: "#627f76",
            shadow: "#111f25",
            ink: "#ffe3ad",
            copper: "#f8a86a",
        },
    }
}

pub(super) fn rim_color(mode: Mode) -> &'static str {
    kiln_colors(mode).edge
}

fn arch(x: i32, y: i32, w: i32, h: i32) -> String {
    let mut left = vec![(0, h), SHOULDERS[0]];
    for pair in SHOULDERS.windows(2) {
        let (_, top) = pair[0];
        let (next_offset, next_top) = pair[1];
        left.extend([(next_offset, top), (next_offset, next_top)]);
    }
    let right = left
        .iter()
        .rev()
        .map(|&(inset, height)| (w - inset, height));
    let points = left.iter().copied().chain(right);
    let mut commands = String::new();
    for (i, (inset, height)) in points.enumerate() {
        let prefix = if i == 0 { 'M' } else { ' ' };
        write!(commands, "{prefix}{} {}", x + inset, y + height).unwrap();
    }
    commands.push('z');
    commands
}

fn tick_label(value: u64) -> String {
    for (divisor, unit) in [
        (1_000_000_000_000, 'T'),
        (1_000_000_000, 'B'),
        (1_000_000, 'M'),
        (1_000, 'K'),
    ] {
        if value >= divisor && value.is_multiple_of(divisor) {
            return format!("{}{unit}", format_commas(value / divisor));
        }
    }
    format_commas(value)
}

pub(super) fn kiln_gauge(
    defs: &mut Element,
    card: &mut Element,
    look: Look,
    data: &BadgeData,
    mascot: &Mascot,
    level: u8,
) {
    let colors = colors(look.mode);
    let kiln = kiln_colors(look.mode);
    let (w, h) = Theme::KilnGauge.size();
    rect(card, 0, 0, w, h, kiln.body, 0);
    for x in [7, 437] {
        for y in [7, 135] {
            rect(card, x, y, 4, 4, kiln.edge, 0);
            rect(card, x + 1, y + 1, 2, 1, kiln.shadow, 0);
        }
    }
    path(card, &arch(16, 12, 108, 98), kiln.shadow);
    path(card, &arch(18, 12, 104, 94), kiln.edge);
    path(card, &arch(21, 15, 98, 87), kiln.metal);
    let clip = defs.node("clipPath", [("id", "port")]);
    path(clip, &arch(24, 19, 92, 75), "white");
    let port = card.node("g", [("clip-path", "url(#port)")]);
    landscape(
        defs,
        port,
        look,
        data,
        mascot,
        level,
        Landscape {
            origin: (24, 19),
            size: (92, 75),
            scale: 1,
            crop: (0, 0),
            actor: Some((13, 8, 2)),
            full: false,
            shape: PortraitShape::Arch,
        },
    );
    rect(card, 21, 96, 98, 14, kiln.shadow, 2);
    coal_strip(
        defs,
        card,
        "intake",
        &latest_bins(&daily_bins(&data.daily), 14),
        (24, 100),
        (7, 5),
        &colors.coal,
    );
    let name = mascot.name();
    lettering(card, 70 - text_width(name, 1) / 2, 117, name, kiln.ink, 1);
    let stage = &mascot.stage(level).name;
    lettering(
        card,
        70 - text_width(stage, 1) / 2,
        129,
        stage,
        kiln.metal,
        1,
    );
    rect(card, 135, 14, 1, 117, kiln.edge, 0);
    lettering(card, 150, 16, "KILN GAUGE", kiln.metal, 1);

    let low = LEVEL_THRESHOLDS[usize::from(level)];
    let next = LEVEL_THRESHOLDS.get(usize::from(level) + 1).copied();
    let (used, span) = match next {
        Some(high) => (data.total - low, high - low),
        None => (1, 1),
    };
    let percent = if level == MAX_LEVEL {
        "MAX".into()
    } else {
        format!("{}%", 100 * used / span)
    };
    lettering(card, 149, 32, &percent, kiln.ink, 4);
    let level_text = level_label(level);
    lettering(
        card,
        427 - text_width(&level_text, 1),
        16,
        &level_text,
        kiln.metal,
        1,
    );
    let status = if level == MAX_LEVEL {
        "FINAL LEVEL".into()
    } else {
        format!("TO LEVEL {}", level + 1)
    };
    lettering(
        card,
        427 - text_width(&status, 2),
        42,
        &status,
        kiln.copper,
        2,
    );

    rect(card, 148, 69, 280, 26, kiln.edge, 4);
    rect(card, 150, 71, 276, 22, kiln.shadow, 3);
    let count = (24 * used / span) as i32;
    for segment in 0..24 {
        let x = 155 + segment * 11;
        let lit = segment < count;
        let color = if lit {
            colors.coal[(1 + segment * 4 / count) as usize]
        } else {
            "#566063"
        };
        rect(card, x, 75, 8, 14, color, 0);
        if lit {
            rect(card, x + 1, 76, 6, 2, "#ffd39a", 0);
        }
    }
    for tick in 0..13 {
        let height = if tick % 3 == 0 { 4 } else { 2 };
        rect(card, 155 + tick * 22, 96, 1, height, kiln.metal, 0);
    }
    lettering(card, 151, 104, &tick_label(low), kiln.metal, 1);
    if let Some(high) = next {
        if span % 2 == 0 {
            let label = tick_label(low + span / 2);
            lettering(
                card,
                282 - text_width(&label, 1) / 2,
                104,
                &label,
                kiln.metal,
                1,
            );
        }
        let label = tick_label(high);
        lettering(
            card,
            420 - text_width(&label, 1),
            104,
            &label,
            kiln.metal,
            1,
        );
    }
    let total = format!("{} BURNED", format_commas(data.total));
    lettering(card, 150, 122, &total, kiln.ink, 1);
    login_signature(card, data.login.as_deref(), (427, 140), 1, 40, kiln.metal);
}
