use chrono::{Datelike, Duration};

use super::scene_card::{
    daily_bins, landscape, lit_week, record_end, Landscape, PortraitShape, MONTHS,
};
use super::svg::{lettering, login_signature, path, rect, text_width, Element};
use super::{
    colors, format_commas, latest_bins, level_label, paper_coal, BadgeData, Look, Mascot, Mode,
    Theme,
};

const MILESTONES: [u32; 10] = [1, 3, 7, 14, 21, 30, 60, 90, 180, 365];

pub(super) fn achievement_card(
    defs: &mut Element,
    card: &mut Element,
    look: Look,
    data: &BadgeData,
    mascot: &Mascot,
    level: u8,
) {
    let mode = look.mode;
    let (paper, bar, ink, muted, foil) = match mode {
        Mode::Light => ("#f8e6d1", "#603f48", "#4a303e", "#76505a", "#ad604b"),
        Mode::Dark => ("#251f32", "#3d3247", "#ffedda", "#c9afc7", "#ffb07c"),
    };
    let (w, h) = Theme::AchievementCard.size();
    rect(card, 0, 0, w, h, paper, 0);
    rect(card, 0, 0, w, 26, bar, 0);
    for (i, color) in ["#d48b79", "#e7bd8f", "#acb9a5"].into_iter().enumerate() {
        rect(card, 15 + 10 * i as i32, 10, 5, 5, color, 2);
    }
    lettering(card, 56, 9, "EMBER JOURNAL", "#fff0da", 1);
    let end = record_end(data);
    let stamp = end.to_string();
    lettering(card, 489 - text_width(&stamp, 1), 9, &stamp, "#ebd7c7", 1);

    rect(card, 17, 37, 113, 100, foil, 0);
    for x in (21..126).step_by(8) {
        rect(card, x, 37, 3, 3, paper, 0);
        rect(card, x, 134, 3, 3, paper, 0);
    }
    for y in (43..131).step_by(8) {
        rect(card, 17, y, 3, 3, paper, 0);
        rect(card, 127, y, 3, 3, paper, 0);
    }
    landscape(
        defs,
        card,
        look,
        data,
        mascot,
        level,
        Landscape {
            origin: (23, 44),
            size: (101, 71),
            scale: 1,
            crop: (0, 4),
            actor: Some((15, 8, 2)),
            full: false,
            shape: PortraitShape::Rectangle,
        },
    );
    let signature = format!("{} {}", mascot.name(), level_label(level));
    lettering(
        card,
        73 - text_width(&signature, 1) / 2,
        121,
        &signature,
        "#302433",
        1,
    );

    let earned = MILESTONES
        .into_iter()
        .rev()
        .find(|&days| days <= data.streak)
        .unwrap_or(0);
    let (seal, since, words) = if earned == 0 {
        (
            "FIRST SEAL PENDING",
            "NO ACTIVE STREAK".into(),
            "'ONE SPARK WILL DO.'",
        )
    } else {
        let skip_today = i64::from(data.daily.last() == Some(&0));
        let first = end - Duration::days(i64::from(data.streak - 1) + skip_today);
        let month = MONTHS[first.month0() as usize];
        let since = format!("SINCE {month} {:02}", first.day());
        ("STREAK SEAL", since, "'A LITTLE LIGHT, KEPT DAILY.'")
    };
    lettering(card, 152, 42, seal, muted, 1);
    lettering(card, 150, 59, &format!("{earned} DAYS"), ink, 4);
    lettering(card, 152, 102, &since, muted, 1);
    let total = format!("{} TOKENS", format_commas(data.total));
    lettering(card, 152, 119, &total, muted, 1);
    rect(card, 409, 40, 1, 90, foil, 0);
    lettering(card, 425, 43, "LAST 21D", muted, 1);
    let recent = &data.daily[data.daily.len().saturating_sub(21)..];
    let bins = latest_bins(&daily_bins(recent), 21);
    let colors = colors(mode);
    let ramp = paper_coal(mode, &colors);
    for (week, days) in bins.as_chunks::<7>().0.iter().enumerate() {
        let week = week as i32;
        let column = lit_week(card, 435 + 10 * week, 59, week, 3);
        for (day, &grade) in days.iter().enumerate() {
            let y = 10 * day as i32;
            rect(column, 0, y, 7, 7, ramp[grade], 0);
            if grade >= 3 {
                rect(column, 1, y + 1, 3, 1, "#ffe6b1", 0);
            }
        }
    }
    rect(card, 14, 146, 476, 1, foil, 0);
    path(card, "M18 153h3v2h2v2h2v2h-2v2h-2v2h-3v-3h2v-4h-2z", foil);
    lettering(card, 34, 155, words, ink, 1);
    login_signature(card, data.login.as_deref(), (489, 162), 1, 40, muted);
}
