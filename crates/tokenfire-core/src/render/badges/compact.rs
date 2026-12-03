use super::scene_card::{daily_bins, landscape, total_label, Landscape, PortraitShape};
use super::svg::{lettering, login_signature, rect, text_width, Element};
use super::{
    coal_strip, colors, latest_bins, level_label, paper_coal, BadgeData, Look, Mascot, Theme,
};

pub(super) fn compact(
    defs: &mut Element,
    card: &mut Element,
    look: Look,
    data: &BadgeData,
    mascot: &Mascot,
    level: u8,
) {
    let colors = colors(look.mode);
    let (w, h) = Theme::Compact.size();
    rect(card, 0, 0, w, h, colors.paper, 0);
    landscape(
        defs,
        card,
        look,
        data,
        mascot,
        level,
        Landscape {
            origin: (0, 0),
            size: (66, h),
            scale: 1,
            crop: (0, 8),
            actor: Some((2, 8, 2)),
            full: false,
            shape: PortraitShape::Compact,
        },
    );
    rect(card, 66, 0, 2, h, colors.rule, 0);
    let identity = format!("{} · {}", mascot.name(), level_label(level));
    lettering(card, 78, 11, &identity, colors.accent, 1);
    let stage = &mascot.stage(level).name;
    lettering(card, 325 - text_width(stage, 1), 11, stage, colors.sub, 1);
    total_label(card, (77, 27), data.total, colors.ink, 248, 2);
    lettering(card, 78, 48, "TOKENS BURNED", colors.sub, 1);
    coal_strip(
        defs,
        card,
        "week",
        &latest_bins(&daily_bins(&data.daily), 7),
        (285, 49),
        (6, 4),
        paper_coal(look.mode, &colors),
    );
    login_signature(card, data.login.as_deref(), (325, 61), 1, 16, colors.sub);
}
