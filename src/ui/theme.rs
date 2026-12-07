use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect,
    Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use crate::art::ArtCache;
use crate::engine::types::{CardDef, CardKind, Color, ComputedCardStats, EnhancementId, Keyword};

pub const BG_HEARTH: Color32 = Color32::from_rgb(0x1a, 0x0f, 0x09);
pub const BG_PANEL: Color32 = Color32::from_rgb(0x16, 0x0d, 0x09);
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x28, 0x18, 0x11);
pub const NAV_BG: Color32 = Color32::from_rgb(0x2f, 0x1a, 0x10);
pub const NAV_BORDER: Color32 = Color32::from_rgb(0x6d, 0x49, 0x2e);
pub const DIALOG_BG: Color32 = Color32::from_rgb(0x35, 0x21, 0x1a);
pub const DIALOG_BORDER: Color32 = Color32::from_rgb(0xac, 0x77, 0x40);
pub const INK_PARCHMENT: Color32 = Color32::from_rgb(0xf9, 0xec, 0xd2);
pub const INK_MUTED: Color32 = Color32::from_rgb(0xc8, 0xb5, 0x99);
pub const GOLD: Color32 = Color32::from_rgb(0xff, 0xd9, 0x7a);
pub const BRASS: Color32 = Color32::from_rgb(0xc9, 0x9a, 0x55);
pub const PIXEL_INK: Color32 = Color32::from_rgb(0x17, 0x08, 0x0a);
pub const ERROR_PINK: Color32 = Color32::from_rgb(0xff, 0xbe, 0xba);

pub const READY_GREEN: Color32 = Color32::from_rgb(0x92, 0xff, 0x5c);
pub const INSTANT_BLUE: Color32 = Color32::from_rgb(0x8a, 0xe8, 0xff);
pub const AIM_GOLD: Color32 = Color32::from_rgb(0xff, 0xe6, 0x5a);
pub const THREAT_RED: Color32 = Color32::from_rgb(0xff, 0x7a, 0x5a);

pub const PAIR_COLORS: [Color32; 5] = [
    Color32::from_rgb(0x12, 0xa8, 0xc0),
    Color32::from_rgb(0xd8, 0x26, 0xa8),
    Color32::from_rgb(0x6c, 0xac, 0x10),
    Color32::from_rgb(0xe0, 0x78, 0x08),
    Color32::from_rgb(0x68, 0x44, 0xe0),
];

pub fn font_num(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("pixel_num".into()))
}

pub fn font_label(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("pixel_label".into()))
}

pub fn font_body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn install_fonts_and_style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "jersey15".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/Jersey15-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "pressstart2p".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/PressStart2P-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "silkscreen".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/Silkscreen-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "silkscreen_bold".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/Silkscreen-Bold.ttf"
        ))),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "jersey15".to_owned());
    fonts
        .families
        .entry(FontFamily::Name("pixel_num".into()))
        .or_default()
        .extend(["pressstart2p".to_owned(), "jersey15".to_owned()]);
    fonts
        .families
        .entry(FontFamily::Name("pixel_label".into()))
        .or_default()
        .extend([
            "silkscreen_bold".to_owned(),
            "silkscreen".to_owned(),
            "jersey15".to_owned(),
        ]);

    ctx.set_fonts(fonts);

    let mut style = (*ctx.global_style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG_HEARTH;
    style.visuals.window_fill = DIALOG_BG;
    style.visuals.window_stroke = Stroke::new(2.0, DIALOG_BORDER);
    style.visuals.window_corner_radius = CornerRadius::same(6);
    style.visuals.override_text_color = Some(INK_PARCHMENT);
    style.visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, NAV_BORDER);
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x46, 0x2a, 0x1b);
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.5, BRASS);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x5a, 0x37, 0x22);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(2.0, GOLD);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(0x6e, 0x42, 0x26);
    style.visuals.widgets.active.bg_stroke = Stroke::new(2.0, GOLD);
    style.visuals.selection.bg_fill = Color32::from_rgb(0x88, 0x56, 0x28);
    style.visuals.selection.stroke = Stroke::new(1.5, GOLD);
    style.spacing.item_spacing = Vec2::new(6.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    ctx.set_global_style(style);
}

pub fn color_hex(c: Color) -> Color32 {
    match c {
        Color::Marinara => Color32::from_rgb(0xe0, 0x4f, 0x3e),
        Color::Mozzarella => Color32::from_rgb(0xea, 0xb3, 0x08),
        Color::Basil => Color32::from_rgb(0x22, 0xc5, 0x5e),
        Color::Truffle => Color32::from_rgb(0xa8, 0x55, 0xf7),
        Color::Oven => Color32::from_rgb(0x38, 0xbd, 0xf8),
        Color::Iron => Color32::from_rgb(0x94, 0xa3, 0xb8),
        Color::Curse => Color32::from_rgb(0x7c, 0x6a, 0x8c),
    }
}

pub fn color_dark(c: Color) -> Color32 {
    match c {
        Color::Marinara => Color32::from_rgb(0x54, 0x18, 0x12),
        Color::Mozzarella => Color32::from_rgb(0x4a, 0x37, 0x10),
        Color::Basil => Color32::from_rgb(0x11, 0x3c, 0x23),
        Color::Truffle => Color32::from_rgb(0x2d, 0x15, 0x48),
        Color::Oven => Color32::from_rgb(0x0f, 0x2c, 0x47),
        Color::Iron => Color32::from_rgb(0x1e, 0x25, 0x30),
        Color::Curse => Color32::from_rgb(0x1c, 0x12, 0x26),
    }
}

pub fn color_glow(c: Color) -> Color32 {
    match c {
        Color::Marinara => Color32::from_rgb(0xff, 0x78, 0x4f),
        Color::Mozzarella => Color32::from_rgb(0xfd, 0xe0, 0x47),
        Color::Basil => Color32::from_rgb(0x86, 0xef, 0xac),
        Color::Truffle => Color32::from_rgb(0xd8, 0xb4, 0xfe),
        Color::Oven => Color32::from_rgb(0x7d, 0xd3, 0xfc),
        Color::Iron => Color32::from_rgb(0xe2, 0xe8, 0xf0),
        Color::Curse => Color32::from_rgb(0xb4, 0x8c, 0xd4),
    }
}

pub fn color_label(c: Color) -> &'static str {
    match c {
        Color::Marinara => "Marinara",
        Color::Mozzarella => "Mozzarella",
        Color::Basil => "Basil",
        Color::Truffle => "Truffle",
        Color::Oven => "Oven Frost",
        Color::Iron => "Cast Iron",
        Color::Curse => "Curse",
    }
}

pub fn kw_glyph_name(kw: Keyword) -> &'static str {
    match kw {
        Keyword::Haste => "kw-haste",
        Keyword::Flying => "kw-flying",
        Keyword::Defender => "kw-defender",
        Keyword::FirstStrike => "kw-first-strike",
        Keyword::Deathtouch => "kw-deathtouch",
        Keyword::Lifelink => "kw-lifelink",
        Keyword::Trample => "kw-trample",
        Keyword::Reach => "kw-reach",
        Keyword::Flash => "kw-flash",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AirKind {
    Ember,
    Firefly,
    Spore,
    Snow,
    Bubble,
    Star,
}

#[derive(Debug, Clone, Copy)]
pub struct BoardTheme {
    pub wood: Color32,
    pub field: Color32,
    pub frame: Color32,
    pub accent: Color32,
    pub gem: Color32,
    pub air: AirKind,
}

pub fn board_theme_for(act_index: usize, boss_sprite: Option<&str>) -> BoardTheme {
    let key = match boss_sprite {
        Some("frostbite_franny" | "frost") => "frost",
        Some("greasy_gus") => "grease",
        Some("wacky_wendell" | "mothership") => "space",
        Some("mr_margin") => "uptown",
        Some("nonna_nera" | "ganondough_avatar" | "phantom") => "shadow",
        Some("kraken" | "anchovy") => "sea",
        Some("vesuvioli" | "wyrm" | "scoville") => "forge",
        Some("ratking" | "ratula") => "cellar",
        _ => match act_index {
            0 => "alley",
            1 => "harbor",
            2 => "arcade",
            3 => "uptown",
            _ => "shadow",
        },
    };
    match key {
        "frost" => BoardTheme {
            wood: Color32::from_rgb(0x16, 0x25, 0x36),
            field: Color32::from_rgb(0x1e, 0x34, 0x4b),
            frame: Color32::from_rgb(0x64, 0x9b, 0xc2),
            accent: Color32::from_rgb(0x88, 0xd8, 0xff),
            gem: Color32::from_rgb(0x38, 0xbd, 0xf8),
            air: AirKind::Snow,
        },
        "grease" => BoardTheme {
            wood: Color32::from_rgb(0x2c, 0x1b, 0x10),
            field: Color32::from_rgb(0x3b, 0x25, 0x15),
            frame: Color32::from_rgb(0xb8, 0x76, 0x38),
            accent: Color32::from_rgb(0xff, 0xb5, 0x47),
            gem: Color32::from_rgb(0xe0, 0x4f, 0x3e),
            air: AirKind::Ember,
        },
        "space" => BoardTheme {
            wood: Color32::from_rgb(0x14, 0x11, 0x28),
            field: Color32::from_rgb(0x1f, 0x18, 0x3d),
            frame: Color32::from_rgb(0x7c, 0x62, 0xc4),
            accent: Color32::from_rgb(0xb8, 0x98, 0xff),
            gem: Color32::from_rgb(0xa8, 0x55, 0xf7),
            air: AirKind::Star,
        },
        "sea" | "harbor" => BoardTheme {
            wood: Color32::from_rgb(0x14, 0x26, 0x2c),
            field: Color32::from_rgb(0x1c, 0x37, 0x40),
            frame: Color32::from_rgb(0x52, 0x96, 0x9c),
            accent: Color32::from_rgb(0x72, 0xe0, 0xd8),
            gem: Color32::from_rgb(0x38, 0xbd, 0xf8),
            air: AirKind::Bubble,
        },
        "forge" => BoardTheme {
            wood: Color32::from_rgb(0x2a, 0x12, 0x0e),
            field: Color32::from_rgb(0x3c, 0x18, 0x12),
            frame: Color32::from_rgb(0xc8, 0x5c, 0x32),
            accent: Color32::from_rgb(0xff, 0x86, 0x42),
            gem: Color32::from_rgb(0xe0, 0x4f, 0x3e),
            air: AirKind::Ember,
        },
        "cellar" => BoardTheme {
            wood: Color32::from_rgb(0x1c, 0x1a, 0x16),
            field: Color32::from_rgb(0x2a, 0x27, 0x20),
            frame: Color32::from_rgb(0x6e, 0x7a, 0x54),
            accent: Color32::from_rgb(0x98, 0xc8, 0x68),
            gem: Color32::from_rgb(0x22, 0xc5, 0x5e),
            air: AirKind::Spore,
        },
        "uptown" => BoardTheme {
            wood: Color32::from_rgb(0x25, 0x1b, 0x18),
            field: Color32::from_rgb(0x34, 0x26, 0x21),
            frame: Color32::from_rgb(0xc8, 0xa2, 0x5c),
            accent: Color32::from_rgb(0xff, 0xd9, 0x7a),
            gem: Color32::from_rgb(0xea, 0xb3, 0x08),
            air: AirKind::Firefly,
        },
        "shadow" => BoardTheme {
            wood: Color32::from_rgb(0x18, 0x0e, 0x1e),
            field: Color32::from_rgb(0x25, 0x15, 0x30),
            frame: Color32::from_rgb(0x88, 0x4a, 0xa8),
            accent: Color32::from_rgb(0xd4, 0x88, 0xff),
            gem: Color32::from_rgb(0xa8, 0x55, 0xf7),
            air: AirKind::Spore,
        },
        "arcade" => BoardTheme {
            wood: Color32::from_rgb(0x1c, 0x14, 0x2a),
            field: Color32::from_rgb(0x29, 0x1d, 0x3e),
            frame: Color32::from_rgb(0x8a, 0x68, 0xc8),
            accent: Color32::from_rgb(0xf4, 0xa0, 0xff),
            gem: Color32::from_rgb(0x38, 0xbd, 0xf8),
            air: AirKind::Star,
        },
        _ => BoardTheme {
            wood: Color32::from_rgb(0x28, 0x18, 0x10),
            field: Color32::from_rgb(0x36, 0x22, 0x16),
            frame: Color32::from_rgb(0xa8, 0x72, 0x42),
            accent: Color32::from_rgb(0xff, 0xc8, 0x68),
            gem: Color32::from_rgb(0xe0, 0x4f, 0x3e),
            air: AirKind::Ember,
        },
    }
}

pub fn paint_board_backdrop(painter: &egui::Painter, rect: Rect, theme: BoardTheme) {
    painter.rect_filled(rect, 0.0, theme.wood);

    // Horizontal hearth wood plank seams
    let plank_h = 26.0;
    let mut y = rect.top() + plank_h;
    while y < rect.bottom() {
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(1.0, Color32::from_black_alpha(55)),
        );
        y += plank_h;
    }

    // Framed stone playfield inset
    let inset = rect.shrink2(Vec2::new(8.0, 6.0));
    if inset.width() > 40.0 && inset.height() > 40.0 {
        painter.rect_filled(inset, 6.0, theme.field);
        painter.rect_stroke(
            inset,
            6.0,
            Stroke::new(2.0, theme.frame),
            StrokeKind::Inside,
        );
        painter.rect_stroke(
            inset.shrink(3.0),
            4.0,
            Stroke::new(1.0, Color32::from_black_alpha(90)),
            StrokeKind::Inside,
        );

        // Center divider line
        let mid_y = inset.center().y;
        painter.line_segment(
            [
                Pos2::new(inset.left() + 18.0, mid_y),
                Pos2::new(inset.right() - 18.0, mid_y),
            ],
            Stroke::new(1.5, theme.frame.gamma_multiply(0.45)),
        );

        // Corner brass rivets + faction gem
        for corner in [
            inset.left_top() + Vec2::new(9.0, 9.0),
            inset.right_top() + Vec2::new(-9.0, 9.0),
            inset.left_bottom() + Vec2::new(9.0, -9.0),
            inset.right_bottom() + Vec2::new(-9.0, -9.0),
        ] {
            painter.circle_filled(corner, 4.0, PIXEL_INK);
            painter.circle_filled(corner, 2.5, theme.gem);
        }
    }
}

pub fn pixel_button(ui: &mut Ui, label: &str, fill: Color32, enabled: bool) -> Response {
    let text_col = if enabled { INK_PARCHMENT } else { INK_MUTED };
    let actual_fill = if enabled {
        fill
    } else {
        Color32::from_rgb(0x2a, 0x20, 0x1c)
    };
    let stroke_col = if enabled {
        GOLD.gamma_multiply(0.8)
    } else {
        Color32::from_rgb(0x52, 0x42, 0x38)
    };
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .font(font_label(12.5))
            .color(text_col),
    )
    .fill(actual_fill)
    .stroke(Stroke::new(1.5, stroke_col))
    .corner_radius(CornerRadius::same(4));
    ui.add_enabled(enabled, btn)
}

pub fn paint_mana_pip(painter: &egui::Painter, center: Pos2, radius: f32, col: Color32, filled: bool) {
    painter.circle_filled(center, radius + 1.2, PIXEL_INK);
    if filled {
        painter.circle_filled(center, radius, col);
        painter.circle_filled(
            center - Vec2::new(radius * 0.28, radius * 0.28),
            radius * 0.35,
            Color32::from_white_alpha(150),
        );
    } else {
        painter.circle_filled(center, radius, Color32::from_rgb(0x26, 0x1a, 0x16));
        painter.circle_stroke(center, radius, Stroke::new(1.0, col.gamma_multiply(0.55)));
    }
}

pub fn paint_hp_bar(
    painter: &egui::Painter,
    rect: Rect,
    hp: i32,
    max_hp: i32,
    fill: Color32,
    text: Option<&str>,
) {
    painter.rect_filled(rect, 3.0, PIXEL_INK);
    let inner = rect.shrink(1.5);
    painter.rect_filled(inner, 2.0, Color32::from_rgb(0x2c, 0x15, 0x12));
    let frac = if max_hp > 0 {
        (hp.max(0) as f32 / max_hp as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    if frac > 0.0 {
        let bar = Rect::from_min_size(inner.min, Vec2::new(inner.width() * frac, inner.height()));
        painter.rect_filled(bar, 2.0, fill);
        let top_gloss = Rect::from_min_size(bar.min, Vec2::new(bar.width(), (bar.height() * 0.35).max(1.5)));
        painter.rect_filled(top_gloss, 1.0, Color32::from_white_alpha(45));
    }
    if let Some(lbl) = text {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            lbl,
            font_num(10.0),
            INK_PARCHMENT,
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardHighlight {
    None,
    Playable,
    Instant,
    Selected,
    Target,
    Dimmed,
}

#[allow(clippy::too_many_arguments)]
pub fn card_face_widget(
    ui: &mut Ui,
    art: &mut ArtCache,
    beat: u8,
    def: &CardDef,
    stats: Option<&ComputedCardStats>,
    enhs: &[EnhancementId],
    size: Vec2,
    highlight: CardHighlight,
    compact: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = ui.painter();
    let base_col = color_hex(def.color);
    let dark_col = color_dark(def.color);
    let glow_col = color_glow(def.color);

    let (border_col, border_w) = match highlight {
        CardHighlight::Playable => (READY_GREEN, 2.5),
        CardHighlight::Instant => (INSTANT_BLUE, 2.5),
        CardHighlight::Selected => (AIM_GOLD, 3.0),
        CardHighlight::Target => (THREAT_RED, 3.0),
        CardHighlight::Dimmed => (Color32::from_rgb(0x4c, 0x3b, 0x32), 1.2),
        CardHighlight::None => {
            if response.hovered() {
                (GOLD, 2.2)
            } else {
                (base_col.gamma_multiply(0.85), 1.8)
            }
        }
    };

    let tint = if highlight == CardHighlight::Dimmed {
        Color32::from_gray(150)
    } else {
        Color32::WHITE
    };

    // Outer pixel shadow & card stone body
    painter.rect_filled(rect.translate(Vec2::new(2.0, 2.0)), 6.0, Color32::from_black_alpha(120));
    painter.rect_filled(rect, 5.0, dark_col);
    painter.rect_stroke(rect, 5.0, Stroke::new(border_w, border_col), StrokeKind::Inside);

    // Subtle colored top header strip
    let header_h = if compact { 18.0 } else { 22.0 };
    let header_rect = Rect::from_min_size(rect.min + Vec2::new(2.0, 2.0), Vec2::new(rect.width() - 4.0, header_h));
    painter.rect_filled(header_rect, 3.0, base_col.gamma_multiply(0.32));

    // Art window
    let art_pad = 5.0;
    let art_top = header_rect.bottom() + 2.0;
    let art_side = (rect.width() - art_pad * 2.0).min(if compact { rect.height() * 0.48 } else { rect.height() * 0.44 });
    let art_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, art_top + art_side * 0.5),
        Vec2::splat(art_side.max(24.0)),
    );
    painter.rect_filled(art_rect.expand(1.5), 3.0, PIXEL_INK);
    let art_key = format!("card:{}", def.id);
    art.paint_art(ui.ctx(), painter, art_rect, &art_key, beat, tint);
    painter.rect_stroke(art_rect.expand(1.5), 3.0, Stroke::new(1.2, glow_col.gamma_multiply(0.7)), StrokeKind::Outside);

    // Cost gem (top-left)
    let cost_val = stats.and_then(|s| s.cost).or(def.cost);
    if let Some(cost) = cost_val {
        let gem_center = rect.left_top() + Vec2::new(12.0, 12.0);
        painter.circle_filled(gem_center, 10.5, PIXEL_INK);
        painter.circle_filled(gem_center, 8.8, base_col);
        painter.text(
            gem_center + Vec2::new(0.0, 0.5),
            Align2::CENTER_CENTER,
            format!("{cost}"),
            font_num(9.0),
            INK_PARCHMENT,
        );
    }

    // Enhancement badge (top-right)
    if !enhs.is_empty() {
        let badge_pos = rect.right_top() + Vec2::new(-11.0, 11.0);
        let enh_col = match enhs[0] {
            EnhancementId::Holo => Color32::from_rgb(0xe8, 0x6a, 0xff),
            EnhancementId::Golden => GOLD,
            EnhancementId::Spicy => Color32::from_rgb(0xff, 0x5e, 0x36),
            _ => glow_col,
        };
        painter.circle_filled(badge_pos, 7.5, PIXEL_INK);
        painter.circle_filled(badge_pos, 5.8, enh_col);
        painter.text(
            badge_pos,
            Align2::CENTER_CENTER,
            "★",
            font_body(9.5),
            PIXEL_INK,
        );
    }

    // Card name
    let name_left = rect.left() + if cost_val.is_some() { 24.0 } else { 5.0 };
    let name_right = rect.right() - if !enhs.is_empty() { 20.0 } else { 4.0 };
    let name_rect = Rect::from_min_max(
        Pos2::new(name_left, rect.top() + 2.0),
        Pos2::new(name_right.max(name_left + 10.0), header_rect.bottom()),
    );
    let mut name_text = def.name.to_string();
    let max_chars = ((name_rect.width() / 6.2) as usize).max(6);
    if name_text.chars().count() > max_chars {
        name_text = name_text.chars().take(max_chars.saturating_sub(1)).collect::<String>() + "…";
    }
    painter.text(
        Pos2::new(name_rect.left(), name_rect.center().y),
        Align2::LEFT_CENTER,
        name_text,
        font_body(if compact { 12.0 } else { 13.5 }),
        if highlight == CardHighlight::Dimmed { INK_MUTED } else { INK_PARCHMENT },
    );

    // Kind + Keywords + Rule text below art
    let text_top = art_rect.bottom() + 3.0;
    let footer_h = if def.kind == CardKind::Creature || def.kind == CardKind::Walker {
        20.0
    } else {
        6.0
    };
    let body_bottom = rect.bottom() - footer_h;

    if !compact && body_bottom > text_top + 10.0 {
        let mut cursor_y = text_top;
        // Keywords row
        let kws: Vec<Keyword> = stats
            .map(|s| s.kw.clone())
            .unwrap_or_else(|| def.kw.to_vec());
        if !kws.is_empty() {
            let mut kx = rect.left() + 6.0;
            for kw in kws.iter().take(4) {
                let icon_rect = Rect::from_min_size(Pos2::new(kx, cursor_y), Vec2::splat(13.0));
                let tex = art.ui_icon(ui.ctx(), kw_glyph_name(*kw));
                painter.image(
                    tex.id(),
                    icon_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    tint,
                );
                kx += 15.0;
            }
            cursor_y += 14.0;
        }

        // Wrapped rule snippet
        if cursor_y < body_bottom - 8.0 {
            let rule_str = if !def.rule.is_empty() {
                def.rule
            } else {
                def.text
            };
            let galley = painter.layout(
                rule_str.to_string(),
                font_body(11.5),
                if highlight == CardHighlight::Dimmed {
                    INK_MUTED
                } else {
                    Color32::from_rgb(0xef, 0xdf, 0xc4)
                },
                (rect.width() - 10.0).max(20.0),
            );
            let clip = Rect::from_min_max(
                Pos2::new(rect.left() + 4.0, cursor_y),
                Pos2::new(rect.right() - 4.0, body_bottom),
            );
            painter.with_clip_rect(clip).galley(
                Pos2::new(rect.left() + 5.0, cursor_y),
                galley,
                INK_PARCHMENT,
            );
        }
    }

    // Bottom P/T or Loyalty plate
    if def.kind == CardKind::Creature {
        let atk = stats.map(|s| s.atk).unwrap_or(def.atk.unwrap_or(0));
        let hp = stats.map(|s| s.hp).unwrap_or(def.hp.unwrap_or(0));
        let plate = Rect::from_min_max(
            Pos2::new(rect.right() - 46.0, rect.bottom() - 20.0),
            Pos2::new(rect.right() - 3.0, rect.bottom() - 3.0),
        );
        painter.rect_filled(plate, 3.0, PIXEL_INK);
        painter.rect_stroke(plate, 3.0, Stroke::new(1.0, BRASS), StrokeKind::Inside);
        painter.text(
            plate.center(),
            Align2::CENTER_CENTER,
            format!("{atk}/{hp}"),
            font_num(8.5),
            GOLD,
        );
    } else if def.kind == CardKind::Walker {
        let loy = def.loyalty.unwrap_or(0);
        let plate = Rect::from_min_max(
            Pos2::new(rect.right() - 42.0, rect.bottom() - 20.0),
            Pos2::new(rect.right() - 3.0, rect.bottom() - 3.0),
        );
        painter.rect_filled(plate, 3.0, PIXEL_INK);
        painter.rect_stroke(plate, 3.0, Stroke::new(1.0, AIM_GOLD), StrokeKind::Inside);
        painter.text(
            plate.center(),
            Align2::CENTER_CENTER,
            format!("L:{loy}"),
            font_num(8.0),
            AIM_GOLD,
        );
    } else if def.instant {
        let tag = Rect::from_min_max(
            Pos2::new(rect.right() - 46.0, rect.bottom() - 16.0),
            Pos2::new(rect.right() - 3.0, rect.bottom() - 3.0),
        );
        painter.rect_filled(tag, 2.0, Color32::from_rgb(0x12, 0x35, 0x52));
        painter.text(
            tag.center(),
            Align2::CENTER_CENTER,
            "INST",
            font_label(8.0),
            INSTANT_BLUE,
        );
    } else if def.kind == CardKind::Mana {
        let tag = Rect::from_min_max(
            Pos2::new(rect.left() + 4.0, rect.bottom() - 16.0),
            Pos2::new(rect.right() - 4.0, rect.bottom() - 3.0),
        );
        painter.text(
            tag.center(),
            Align2::CENTER_CENTER,
            "+1 HEAT",
            font_label(8.5),
            glow_col,
        );
    }

    response
}
