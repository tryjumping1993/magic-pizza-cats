use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Order, Pos2, Rect,
    RichText, ScrollArea, Sense, Slider, Stroke, StrokeKind, Ui, Vec2,
};

use crate::art::ArtCache;
use crate::engine::cards::{card_def, card_stats};
use crate::engine::combat::mana_pips;
use crate::engine::types::{CardInst, CardKind, EnhancementId, MANA_COLORS, StaticRule};
use crate::ui::theme::{
    AIM_GOLD, BG_HEARTH, BG_PANEL, BG_SURFACE, BRASS, DIALOG_BG, DIALOG_BORDER, GOLD, INK_MUTED,
    INK_PARCHMENT, INSTANT_BLUE, NAV_BORDER, PIXEL_INK, color_dark, color_glow, color_hex,
    color_label, font_body, font_label, font_num, kw_glyph_name, paint_mana_pip, pixel_button,
};
use crate::updater::manager::UpdateState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeAction {
    None,
    GoAdventure,
    GoDuel,
    GoDecks,
    GoHelp,
    InstallUpdate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    None,
    CheckUpdate,
    InstallUpdate,
    Close,
}

#[derive(Debug, Clone)]
pub struct InspectTarget {
    pub card_id: String,
    pub enhancements: Vec<EnhancementId>,
    pub in_duel: bool,
}

pub fn show_home(
    ui: &mut Ui,
    art: &mut ArtCache,
    beat: u8,
    update_state: Option<&UpdateState>,
) -> HomeAction {
    let mut action = HomeAction::None;

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let avail = ui.available_size();
            let content_w = avail.x.min(540.0).max(260.0);

            ui.vertical_centered(|ui| {
                ui.set_max_width(content_w);
                ui.add_space((avail.y * 0.04).clamp(10.0, 36.0));

                // Chef cat pixel emblem
                let emblem_side = if avail.x < 420.0 { 92.0 } else { 112.0 };
                let (emblem_rect, _) =
                    ui.allocate_exact_size(Vec2::splat(emblem_side), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(
                    emblem_rect.translate(Vec2::new(3.0, 3.0)),
                    8.0,
                    Color32::from_black_alpha(130),
                );
                painter.rect_filled(emblem_rect, 8.0, BG_SURFACE);
                painter.rect_stroke(
                    emblem_rect,
                    8.0,
                    Stroke::new(2.5, DIALOG_BORDER),
                    StrokeKind::Inside,
                );
                let art_rect = emblem_rect.shrink(6.0);
                painter.rect_filled(art_rect.expand(1.0), 4.0, PIXEL_INK);
                art.paint_art(ui.ctx(), painter, art_rect, "hero:chef", beat, Color32::WHITE);
                painter.rect_stroke(
                    art_rect.expand(1.0),
                    4.0,
                    Stroke::new(1.5, GOLD.gamma_multiply(0.75)),
                    StrokeKind::Outside,
                );

                ui.add_space(14.0);

                // Pixel title
                let title_size = if avail.x < 420.0 { 18.0 } else { 24.0 };
                ui.label(
                    RichText::new("Magic Pizza Cats")
                        .font(font_num(title_size))
                        .color(GOLD),
                );

                ui.add_space(20.0);

                // 2x2 mode tiles
                let gap = 12.0;
                let tile_w = ((content_w - gap) * 0.5).clamp(124.0, 248.0);
                let tile_h = if avail.x < 420.0 { 86.0 } else { 104.0 };
                let tile_size = Vec2::new(tile_w, tile_h);

                let tiles = [
                    (
                        "Adventure",
                        "5-Act Pizza Quest",
                        Color32::from_rgb(0xb7, 0x56, 0x37),
                        HomeAction::GoAdventure,
                    ),
                    (
                        "Duel",
                        "Online 1v1 Match",
                        Color32::from_rgb(0x77, 0x64, 0xba),
                        HomeAction::GoDuel,
                    ),
                    (
                        "Decks",
                        "Build 16-Card Lists",
                        Color32::from_rgb(0x46, 0x73, 0x4e),
                        HomeAction::GoDecks,
                    ),
                    (
                        "Help",
                        "Rules & Keywords",
                        Color32::from_rgb(0x88, 0x67, 0x3b),
                        HomeAction::GoHelp,
                    ),
                ];

                for row in tiles.chunks_exact(2) {
                    ui.horizontal(|ui| {
                        let row_w = tile_w * 2.0 + gap;
                        let side_pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                        if side_pad > 0.0 {
                            ui.add_space(side_pad);
                        }
                        for (idx, (label, subtitle, fill, act)) in row.iter().enumerate() {
                            if idx > 0 {
                                ui.add_space(gap);
                            }
                            if mode_tile(ui, label, subtitle, *fill, tile_size).clicked() {
                                action = *act;
                            }
                        }
                    });
                    ui.add_space(gap);
                }

                // Conditional update install button
                if let Some(state) = update_state.filter(|s| s.has_update()) {
                    if let Some(ver) = state.available.as_deref() {
                        ui.add_space(10.0);
                        let label = format!("Install v{ver}");
                        if pixel_button(ui, &label, Color32::from_rgb(0x4a, 0x33, 0x22), true)
                            .clicked()
                        {
                            action = HomeAction::InstallUpdate;
                        }
                    }
                }

                ui.add_space(20.0);
            });
        });

    action
}

fn mode_tile(
    ui: &mut Ui,
    title: &str,
    subtitle: &str,
    base_fill: Color32,
    size: Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let hovered = response.hovered();
        let active = response.is_pointer_button_down_on();
        let press_offset = if active { Vec2::new(1.5, 1.5) } else { Vec2::ZERO };
        let tile_rect = rect.translate(press_offset);

        let fill = if active {
            base_fill.gamma_multiply(0.88)
        } else if hovered {
            Color32::WHITE.lerp_to_gamma(base_fill, 0.88)
        } else {
            base_fill
        };
        let border_col = if hovered || active { GOLD } else { BRASS };
        let border_w = if hovered || active { 2.5 } else { 2.0 };

        // Drop shadow
        painter.rect_filled(
            rect.translate(Vec2::new(3.0, 4.0)),
            8.0,
            Color32::from_black_alpha(145),
        );
        // Tile body
        painter.rect_filled(tile_rect, 7.0, fill);
        // Top highlight strip
        let gloss = Rect::from_min_size(
            tile_rect.min + Vec2::new(3.0, 3.0),
            Vec2::new(tile_rect.width() - 6.0, (tile_rect.height() * 0.24).max(8.0)),
        );
        painter.rect_filled(gloss, 4.0, Color32::from_white_alpha(32));
        // Bottom bevel shade
        let shade = Rect::from_min_max(
            Pos2::new(tile_rect.left() + 3.0, tile_rect.bottom() - 10.0),
            Pos2::new(tile_rect.right() - 3.0, tile_rect.bottom() - 3.0),
        );
        painter.rect_filled(shade, 4.0, Color32::from_black_alpha(48));
        // Outer & inner frames
        painter.rect_stroke(
            tile_rect,
            7.0,
            Stroke::new(border_w, border_col),
            StrokeKind::Inside,
        );
        painter.rect_stroke(
            tile_rect.shrink(3.5),
            5.0,
            Stroke::new(1.0, Color32::from_black_alpha(80)),
            StrokeKind::Inside,
        );

        // Text with subtle pixel drop shadow
        let title_pos = tile_rect.center() - Vec2::new(0.0, 9.0);
        painter.text(
            title_pos + Vec2::new(1.5, 1.5),
            Align2::CENTER_CENTER,
            title,
            font_label(16.0),
            PIXEL_INK,
        );
        painter.text(
            title_pos,
            Align2::CENTER_CENTER,
            title,
            font_label(16.0),
            INK_PARCHMENT,
        );

        let sub_pos = tile_rect.center() + Vec2::new(0.0, 14.0);
        painter.text(
            sub_pos,
            Align2::CENTER_CENTER,
            subtitle,
            font_body(13.0),
            Color32::from_rgba_unmultiplied(0xf9, 0xec, 0xd2, 220),
        );
    }
    response
}

pub fn show_help(ui: &mut Ui) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let max_w = ui.available_width().min(680.0);
            ui.vertical_centered(|ui| {
                ui.set_max_width(max_w);
                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                    ui.add_space(6.0);
                    ui.label(RichText::new("Help").font(font_num(18.0)).color(GOLD));
                    ui.add_space(10.0);

                    help_section(ui, "Heat and mana", true, |ui| {
                        help_para(
                            ui,
                            "Heat is the total you can spend. A colored card costs the number printed on it, including one mana of its color. Cast Iron cards and activated abilities can use any Heat. Your first Heat each turn is wild.",
                        );
                        help_para(
                            ui,
                            "Stock a Pantry card to add one permanent Heat of its color for the fight. Heat refills on your turn. Stocking Pantry and playing cards that raise maximum Heat share a limit of one boost per turn. Some cards raise that limit.",
                        );
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for c in MANA_COLORS {
                                let info = c.info();
                                mana_legend_chip(
                                    ui,
                                    &format!("{} {}", info.icon, info.name),
                                    color_hex(c),
                                );
                            }
                            mana_legend_chip(ui, "✦ Wild", GOLD);
                        });
                    });

                    help_section(ui, "Deck builder", false, |ui| {
                        help_para(
                            ui,
                            "Save a deck with 16 cards, including 6 to 10 Pantry cards. Each ordinary card can appear up to three times and each legendary card once. Pantry cards may repeat freely. Match the Pantry colors to your cards.",
                        );
                        help_para(
                            ui,
                            "Start a new Adventure or pick a Duel deck to use a saved deck. Editing the deck later leaves runs in progress intact.",
                        );
                    });

                    help_section(ui, "Turns and combat", false, |ui| {
                        help_para(
                            ui,
                            "Play Pantry cards, then spend Heat to summon cats and cast spells. Cats normally wait a turn before attacking. Select attackers and press Attack. The defending side can assign one blocker per attacker. Unblocked cats hit the rival chef or their selected Walker.",
                        );
                        help_para(
                            ui,
                            "Regular cats heal at the end of a turn. Walkers keep lost Loyalty and leave play at zero. Use a Walker's abilities during your own main phase.",
                        );
                        help_para(
                            ui,
                            "Instants and Flash cards can respond during priority. In Duel, passing twice resolves the top spell or combat damage. In Adventure, the Stops setting controls when the game pauses during the rival's turn.",
                        );
                    });

                    help_section(ui, "Keywords", false, |ui| {
                        let rows = [
                            ("Haste", "Can attack as soon as the cat arrives."),
                            ("Flying / Reach", "Only Flying or Reach cats can block Flying."),
                            ("First Strike", "Deals combat damage before cats without First Strike."),
                            ("Deathtouch", "Any positive combat damage defeats a cat."),
                            ("Lifelink", "Damage dealt restores your chef's health."),
                            ("Trample", "Excess combat damage goes through the blocker."),
                            (
                                "Defender",
                                "Protects the chef from direct cat attacks in Adventure. In Duel you choose your blockers.",
                            ),
                            ("Flash", "Can be played when you have priority to respond."),
                        ];
                        for (term, desc) in rows {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(format!("{term}:"))
                                        .font(font_label(12.5))
                                        .color(GOLD),
                                );
                                ui.label(
                                    RichText::new(desc)
                                        .font(font_body(15.0))
                                        .color(INK_PARCHMENT),
                                );
                            });
                            ui.add_space(3.0);
                        }
                    });

                    help_section(ui, "Hosting and joining", false, |ui| {
                        help_para(
                            ui,
                            "In Duel, select a deck and host a game. Share the room code with one player. They select a deck, enter the code and join. Keep the host's game open until the match ends. An interrupted connection returns the match to the lobby. If a room times out, try a network that allows WebRTC.",
                        );
                        help_para(
                            ui,
                            "Duel uses an internet connection to find your rival, and the match runs between the two devices. You can spend 3 Dough Coins to draw a card once per turn. In Duel, failing to draw from an empty deck loses the match.",
                        );
                    });

                    ui.add_space(16.0);
                });
            });
        });
}

fn help_section(ui: &mut Ui, title: &str, open: bool, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(BG_SURFACE)
        .stroke(Stroke::new(1.5, NAV_BORDER))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::CollapsingHeader::new(RichText::new(title).font(font_label(14.0)).color(GOLD))
                .default_open(open)
                .show(ui, |ui| {
                    ui.add_space(4.0);
                    body(ui);
                });
        });
    ui.add_space(8.0);
}

fn help_para(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(font_body(15.5)).color(INK_PARCHMENT));
    ui.add_space(4.0);
}

fn mana_legend_chip(ui: &mut Ui, label: &str, accent: Color32) {
    Frame::new()
        .fill(BG_PANEL)
        .stroke(Stroke::new(1.2, accent.gamma_multiply(0.85)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(label).font(font_body(14.5)).color(INK_PARCHMENT));
        });
}

fn modal_backdrop(ctx: &egui::Context, id_salt: &str) -> bool {
    let screen = ctx.content_rect();
    let mut clicked = false;
    egui::Area::new(Id::new(id_salt))
        .order(Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(180));
            if resp.clicked() {
                clicked = true;
            }
        });
    clicked
}

pub fn show_settings_modal(
    ctx: &egui::Context,
    sound_enabled: &mut bool,
    volume: &mut f32,
    updater_enabled: bool,
    update_state: &UpdateState,
) -> (SettingsAction, bool) {
    let mut action = SettingsAction::None;
    let mut changed = false;

    if modal_backdrop(ctx, "mpc_settings_backdrop")
        || ctx.input(|i| i.key_pressed(Key::Escape))
    {
        action = SettingsAction::Close;
    }

    let max_w = (ctx.content_rect().width() - 32.0).clamp(240.0, 380.0);

    egui::Window::new("Game settings")
        .id(Id::new("mpc_settings_modal"))
        .order(Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(max_w, 0.0))
        .frame(
            Frame::new()
                .fill(DIALOG_BG)
                .stroke(Stroke::new(2.0, DIALOG_BORDER))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Game settings")
                    .font(font_label(16.0))
                    .color(GOLD),
            );
            ui.add_space(10.0);

            if ui
                .checkbox(
                    sound_enabled,
                    RichText::new("Sound effects")
                        .font(font_body(16.0))
                        .color(INK_PARCHMENT),
                )
                .changed()
            {
                changed = true;
            }

            ui.add_space(6.0);
            ui.label(RichText::new("Volume").font(font_body(15.0)).color(INK_MUTED));
            let mut vol_pct = (*volume * 100.0).round().clamp(0.0, 100.0) as i32;
            let slider = Slider::new(&mut vol_pct, 0..=100).suffix("%");
            if ui.add_sized([ui.available_width(), 24.0], slider).changed() {
                *volume = (vol_pct as f32 / 100.0).clamp(0.0, 1.0);
                changed = true;
            }

            if updater_enabled {
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(
                    RichText::new("App updates")
                        .font(font_label(13.5))
                        .color(GOLD),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(update_state.status_text())
                        .font(font_body(14.5))
                        .color(INK_PARCHMENT),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if pixel_button(
                        ui,
                        "Check now",
                        Color32::from_rgb(0x46, 0x2a, 0x1b),
                        !update_state.is_busy(),
                    )
                    .clicked()
                    {
                        action = SettingsAction::CheckUpdate;
                    }
                    if update_state.has_update()
                        && pixel_button(
                            ui,
                            "Install update",
                            Color32::from_rgb(0x46, 0x73, 0x4e),
                            true,
                        )
                        .clicked()
                    {
                        action = SettingsAction::InstallUpdate;
                    }
                });
            }

            ui.add_space(14.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pixel_button(ui, "Done", Color32::from_rgb(0xb7, 0x56, 0x37), true).clicked() {
                    action = SettingsAction::Close;
                }
            });
        });

    (action, changed)
}

pub fn show_inspect_modal(
    ctx: &egui::Context,
    art: &mut ArtCache,
    beat: u8,
    target: &InspectTarget,
) -> bool {
    let Some(def) = card_def(&target.card_id) else {
        return true;
    };

    let mut closed = modal_backdrop(ctx, "mpc_inspect_backdrop")
        || ctx.input(|i| i.key_pressed(Key::Escape));

    let temp_inst = CardInst {
        uid: String::new(),
        id: def.id.to_string(),
        enhancements: target.enhancements.clone(),
        discount: 0,
        extra_kw: Vec::new(),
    };
    let stats = card_stats(&temp_inst, None);

    let screen = ctx.content_rect();
    let max_w = (screen.width() - 32.0).clamp(260.0, 420.0);
    let max_h = (screen.height() - 48.0).clamp(240.0, 620.0);

    let base_col = color_hex(def.color);
    let glow_col = color_glow(def.color);

    egui::Window::new("Card inspect")
        .id(Id::new("mpc_inspect_modal"))
        .order(Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .max_width(max_w)
        .max_height(max_h)
        .frame(
            Frame::new()
                .fill(DIALOG_BG)
                .stroke(Stroke::new(2.5, base_col))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.set_max_width(max_w - 32.0);
            ScrollArea::vertical()
                .max_height((max_h - 80.0).max(160.0))
                .show(ui, |ui| {
                    // Large 120x120 2-frame pixel art with faction border
                    ui.vertical_centered(|ui| {
                        let art_box = Vec2::splat(120.0);
                        let (rect, _) = ui.allocate_exact_size(art_box, Sense::hover());
                        let painter = ui.painter();
                        painter.rect_filled(rect.expand(4.0), 6.0, color_dark(def.color));
                        painter.rect_filled(rect.expand(1.5), 4.0, PIXEL_INK);
                        art.paint_art(
                            ui.ctx(),
                            painter,
                            rect,
                            &format!("card:{}", def.id),
                            beat,
                            Color32::WHITE,
                        );
                        painter.rect_stroke(
                            rect.expand(4.0),
                            6.0,
                            Stroke::new(2.5, base_col),
                            StrokeKind::Inside,
                        );
                        painter.rect_stroke(
                            rect.expand(1.5),
                            4.0,
                            Stroke::new(1.2, glow_col.gamma_multiply(0.8)),
                            StrokeKind::Outside,
                        );

                        ui.add_space(10.0);
                        ui.label(RichText::new(def.name).font(font_label(17.0)).color(GOLD));
                    });

                    ui.add_space(6.0);

                    // Color + Cost + Kind + ATK/HP or Loyalty
                    ui.horizontal_wrapped(|ui| {
                        let cinfo = def.color.info();
                        let (pip_r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                        paint_mana_pip(ui.painter(), pip_r.center(), 4.5, base_col, true);
                        ui.label(
                            RichText::new(format!("{} {}", cinfo.icon, color_label(def.color)))
                                .font(font_body(15.0))
                                .color(glow_col),
                        );

                        ui.label(RichText::new("·").color(INK_MUTED));

                        if def.kind == CardKind::Mana {
                            ui.label(
                                RichText::new(format!("+1 {} Heat", color_label(def.color)))
                                    .font(font_label(11.5))
                                    .color(glow_col),
                            );
                        } else if let Some(cost) = stats.cost {
                            let pips = mana_pips(def, cost);
                            let cost_txt = if pips > 0 {
                                format!("{cost}🔥 (1 {})", color_label(def.color))
                            } else {
                                format!("{cost}🔥")
                            };
                            ui.label(RichText::new(cost_txt).font(font_label(11.5)).color(GOLD));
                        }

                        ui.label(RichText::new("·").color(INK_MUTED));
                        ui.label(
                            RichText::new(card_kind_label(def.kind))
                                .font(font_body(15.0))
                                .color(INK_PARCHMENT),
                        );

                        if def.instant {
                            ui.label(
                                RichText::new("INSTANT")
                                    .font(font_label(10.5))
                                    .color(INSTANT_BLUE),
                            );
                        }
                        if def.legendary {
                            ui.label(
                                RichText::new("LEGENDARY")
                                    .font(font_label(10.5))
                                    .color(AIM_GOLD),
                            );
                        }

                        if def.kind == CardKind::Creature {
                            ui.label(RichText::new("·").color(INK_MUTED));
                            ui.label(
                                RichText::new(format!("{}/{}", stats.atk, stats.hp))
                                    .font(font_num(11.0))
                                    .color(GOLD),
                            );
                        } else if let Some(loy) = def.loyalty {
                            ui.label(RichText::new("·").color(INK_MUTED));
                            ui.label(
                                RichText::new(format!("Loyalty {loy}"))
                                    .font(font_num(10.5))
                                    .color(AIM_GOLD),
                            );
                        }
                    });

                    // Enhancements
                    if !target.enhancements.is_empty() {
                        ui.add_space(8.0);
                        Frame::new()
                            .fill(BG_HEARTH)
                            .stroke(Stroke::new(1.2, GOLD.gamma_multiply(0.75)))
                            .corner_radius(CornerRadius::same(5))
                            .inner_margin(Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new("Enhancements")
                                        .font(font_label(11.5))
                                        .color(GOLD),
                                );
                                for enh in &target.enhancements {
                                    let info = enh.info();
                                    let desc = adapt_duel_text(info.desc, target.in_duel);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} {} ({})",
                                                info.icon, info.name, info.badge
                                            ))
                                            .font(font_label(11.5))
                                            .color(AIM_GOLD),
                                        );
                                        ui.label(
                                            RichText::new(desc)
                                                .font(font_body(14.0))
                                                .color(INK_PARCHMENT),
                                        );
                                    });
                                }
                            });
                    }

                    // Keywords with tips
                    if !stats.kw.is_empty() {
                        ui.add_space(8.0);
                        Frame::new()
                            .fill(BG_PANEL)
                            .stroke(Stroke::new(1.0, NAV_BORDER))
                            .corner_radius(CornerRadius::same(5))
                            .inner_margin(Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                for kw in &stats.kw {
                                    let kinfo = kw.info();
                                    let tip = adapt_duel_text(kinfo.tip, target.in_duel);
                                    ui.horizontal_wrapped(|ui| {
                                        let tex = art.ui_icon(ui.ctx(), kw_glyph_name(*kw));
                                        ui.image((tex.id(), Vec2::splat(14.0)));
                                        ui.label(
                                            RichText::new(kinfo.label)
                                                .font(font_label(11.5))
                                                .color(GOLD),
                                        );
                                        ui.label(
                                            RichText::new(format!("— {tip}"))
                                                .font(font_body(14.0))
                                                .color(INK_MUTED),
                                        );
                                    });
                                }
                            });
                    }

                    // Rule / description text
                    let raw_details = if !def.text.is_empty() {
                        def.text
                    } else {
                        def.rule
                    };
                    if !raw_details.is_empty() {
                        ui.add_space(8.0);
                        let details = adapt_duel_text(raw_details, target.in_duel);
                        ui.label(
                            RichText::new(details)
                                .font(font_body(15.5))
                                .color(INK_PARCHMENT),
                        );
                    }

                    // Walker passive & static rules
                    if !def.static_rules.is_empty() {
                        ui.add_space(8.0);
                        for rule in def.static_rules {
                            let passive_txt = match *rule {
                                StaticRule::SpellDiscount(v) => {
                                    format!("Passive: First spell each turn costs {v} less Heat.")
                                }
                                StaticRule::TeamAtk(v) => {
                                    format!("Passive: Your cats get +{v}/+0.")
                                }
                                StaticRule::WalkerExtra(v) => {
                                    format!("Passive: Activate Walker abilities +{v} extra time per turn.")
                                }
                                StaticRule::SpellPower(v) => {
                                    format!("Passive: Your spells deal +{v} damage.")
                                }
                                StaticRule::ExtraPantry(v) => {
                                    format!("Passive: +{v} extra Pantry or Heat boost per turn.")
                                }
                            };
                            ui.label(
                                RichText::new(passive_txt)
                                    .font(font_label(11.5))
                                    .color(INSTANT_BLUE),
                            );
                        }
                    }

                    // Walker loyalty abilities
                    if !def.loyalty_abilities.is_empty() {
                        ui.add_space(8.0);
                        Frame::new()
                            .fill(BG_SURFACE)
                            .stroke(Stroke::new(1.2, AIM_GOLD.gamma_multiply(0.75)))
                            .corner_radius(CornerRadius::same(5))
                            .inner_margin(Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                for ab in def.loyalty_abilities {
                                    let delta_str = if ab.delta > 0 {
                                        format!("+{}", ab.delta)
                                    } else {
                                        format!("{}", ab.delta)
                                    };
                                    let rule_txt = adapt_duel_text(ab.rule, target.in_duel);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!("[{delta_str}] {}", ab.name))
                                                .font(font_label(12.0))
                                                .color(AIM_GOLD),
                                        );
                                        ui.label(
                                            RichText::new(rule_txt)
                                                .font(font_body(14.5))
                                                .color(INK_PARCHMENT),
                                        );
                                    });
                                    ui.add_space(3.0);
                                }
                            });
                    }
                });

            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pixel_button(ui, "Done", Color32::from_rgb(0xb7, 0x56, 0x37), true).clicked() {
                    closed = true;
                }
            });
        });

    closed
}

fn card_kind_label(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Creature => "Cat",
        CardKind::Spell => "Spell",
        CardKind::Aura => "Aura",
        CardKind::Mana => "Pantry",
        CardKind::Enchant => "Enchantment",
        CardKind::Walker => "Walker",
        CardKind::Curse => "Curse",
    }
}

pub(crate) fn adapt_duel_text(text: &str, in_duel: bool) -> String {
    if !in_duel || !text.contains("Boss") {
        return text.to_string();
    }
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < bytes.len() {
        if text[i..].starts_with("Boss") {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            let end = i + 4;
            let next_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
            if prev_ok && next_ok {
                out.push_str("rival chef");
                i = end;
                continue;
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}
