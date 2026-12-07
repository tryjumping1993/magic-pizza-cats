use std::collections::{HashMap, HashSet};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Frame, Id, Layout, Margin, Pos2, Rect, RichText,
    ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, Window,
};

use crate::art::ArtCache;
use crate::audio::{AudioEngine, Sfx};
use crate::engine::{
    ACTS, AbilityHolder, CardInst, Color, CombatForecast, CombatKind, DeckPickKind,
    DeckPickSource, EVENTS, EnhancementId, FLOORS, Keyword, LANES, MANA_COLORS, MAX_BOARD,
    MAX_RELICS, MIN_DECK, MapNode, OpenPackState, REST_HEAL, Rarity, RelicDef, RunPhase, RunState,
    STARTER_DECKS, SacrificeKind, SavedDeck, StopMode, StopType, SubPhase, SystemRng, TargetKind,
    TargetRef, Unit, WalkerUnit, ability_of_enchant, ability_of_unit, ability_problem, act_def,
    activate_ability, activate_loyalty, apply_deck_action, assign_blocker, auto_assign_blockers,
    available_nodes, buy_shop_card, buy_shop_relic, buy_slice_heal, can_block_attacker, card_def,
    card_stats, choose_event, clear_blocks, commit_attackers_rng, create_run,
    create_run_from_deck, declare_all_attackers, decorate_deck, effective_creature_damage,
    end_player_turn, event_def, forecast_combat, is_curse, is_pantry, is_ready_attacker,
    leave_stop, loyalty_problem, mulligan_hand, open_shop_pack, pass_priority,
    pick_recipe_enhancement, pick_topping_choice, play_card, playability, relic_def, reroll_shop,
    resolve_attack_damage, resolve_blocks_and_start_player_turn, rest_nap, rest_season, rest_toss,
    sell_relic, set_attack_target, set_stop_mode, start_shop_work, stop_info, take_reward_card,
    take_reward_relic, toggle_declared_attacker, travel_to, walker_def_from_unit,
};
use crate::ui::home::InspectTarget;
use crate::ui::motion::{MotionState, paint_combat_arrow};
use crate::ui::theme::{
    AIM_GOLD, BG_HEARTH, BG_PANEL, BG_SURFACE, BRASS, CardHighlight, DIALOG_BG, DIALOG_BORDER,
    ERROR_PINK, GOLD, INK_MUTED, INK_PARCHMENT, INSTANT_BLUE, NAV_BG, NAV_BORDER, PAIR_COLORS,
    PIXEL_INK, READY_GREEN, THREAT_RED, board_theme_for, card_face_widget, color_dark, color_glow,
    color_hex, font_body, font_label, font_num, kw_glyph_name, paint_board_backdrop, paint_hp_bar,
    paint_mana_pip, pixel_button,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdventureOutputAction {
    None,
    GoHome,
    OpenSettings,
}

pub struct AdventureUi {
    pub run: Option<RunState>,
    pub paused_at_map: bool,
    pub show_deck_drawer: bool,
    pub walker_sheet_uid: Option<String>,
    pub selected_hand_uid: Option<String>,
    pub selected_ability: Option<(String, Option<usize>)>,
    pub selected_blocker_uid: Option<String>,
    pub selected_attacker_uid: Option<String>,
    pub stop_mode: StopMode,
    pub confirm_abandon: bool,
    pub status_flash: String,
    pub motion: MotionState,
    pub dirty_save: bool,
    status_flash_until: f64,
    show_boss_preview: bool,
}

impl AdventureUi {
    pub fn new(saved_run: Option<RunState>, stop_mode: StopMode) -> Self {
        let mut run = saved_run;
        if let Some(r) = run.as_mut() {
            r.stop_mode = stop_mode;
        }
        Self {
            run,
            paused_at_map: false,
            show_deck_drawer: false,
            walker_sheet_uid: None,
            selected_hand_uid: None,
            selected_ability: None,
            selected_blocker_uid: None,
            selected_attacker_uid: None,
            stop_mode,
            confirm_abandon: false,
            status_flash: String::new(),
            motion: MotionState::new(),
            dirty_save: false,
            status_flash_until: 0.0,
            show_boss_preview: false,
        }
    }

    pub fn clear_picks(&mut self) {
        self.selected_hand_uid = None;
        self.selected_ability = None;
        self.selected_blocker_uid = None;
        self.selected_attacker_uid = None;
        self.walker_sheet_uid = None;
    }

    pub fn handle_back(&mut self) -> bool {
        if self.confirm_abandon {
            self.confirm_abandon = false;
            return true;
        }
        if self.walker_sheet_uid.is_some() {
            self.walker_sheet_uid = None;
            return true;
        }
        if self.show_deck_drawer {
            self.show_deck_drawer = false;
            if let Some(r) = self.run.as_mut() {
                if r.pick.is_some() {
                    r.pick = None;
                    self.dirty_save = true;
                }
            }
            return true;
        }
        if let Some(r) = self.run.as_mut() {
            if r.pick.is_some() {
                r.pick = None;
                self.dirty_save = true;
                return true;
            }
        }
        if self.selected_hand_uid.is_some()
            || self.selected_ability.is_some()
            || self.selected_blocker_uid.is_some()
            || self.selected_attacker_uid.is_some()
        {
            self.clear_picks();
            return true;
        }
        if self.run.as_ref().is_some_and(|r| r.phase == RunPhase::Map) && !self.paused_at_map {
            self.paused_at_map = true;
            return true;
        }
        false
    }

    pub fn take_save_dirty(&mut self) -> bool {
        std::mem::replace(&mut self.dirty_save, false)
    }

    fn flash(&mut self, msg: impl Into<String>, now: f64) {
        self.status_flash = msg.into();
        self.status_flash_until = now + 2.8;
    }

    fn active_flash(&mut self, now: f64) -> Option<&str> {
        if !self.status_flash.is_empty() && now > self.status_flash_until {
            self.status_flash.clear();
        }
        if self.status_flash.is_empty() {
            None
        } else {
            Some(&self.status_flash)
        }
    }

    fn leave_screen(&mut self) {
        self.clear_picks();
        self.show_deck_drawer = false;
        self.show_boss_preview = false;
        self.status_flash.clear();
    }

    fn check_phase_sfx(&self, audio: &AudioEngine, sound_enabled: bool, volume: f32) {
        let Some(run) = self.run.as_ref() else {
            return;
        };
        match run.phase {
            RunPhase::Reward | RunPhase::Victory => audio.play(Sfx::Win, sound_enabled, volume),
            RunPhase::Defeat => audio.play(Sfx::Lose, sound_enabled, volume),
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
        saved_decks: &[SavedDeck],
        inspect_out: &mut Option<InspectTarget>,
    ) -> AdventureOutputAction {
        let _ = self.active_flash(now);

        // 1. Top Adventure Header Bar
        let out_action = self.show_top_header(ui, audio, sound_enabled, volume);

        // 2. Main Adventure Body
        let phase = self.run.as_ref().map(|r| r.phase);
        if self.run.is_none() {
            self.show_deck_pick(ui, art, audio, sound_enabled, volume, beat, saved_decks);
        } else if self.paused_at_map {
            self.show_pause_screen(ui, art, audio, sound_enabled, volume, beat);
        } else {
            match phase {
                Some(RunPhase::Map) => {
                    self.show_map_screen(ui, art, audio, sound_enabled, volume, beat, now);
                }
                Some(RunPhase::Combat) => {
                    self.show_combat_screen(
                        ui,
                        art,
                        audio,
                        sound_enabled,
                        volume,
                        beat,
                        now,
                        inspect_out,
                    );
                }
                Some(RunPhase::Reward) => {
                    self.show_reward_screen(
                        ui,
                        art,
                        audio,
                        sound_enabled,
                        volume,
                        beat,
                        now,
                        inspect_out,
                    );
                }
                Some(RunPhase::Shop) => {
                    self.show_shop_screen(
                        ui,
                        art,
                        audio,
                        sound_enabled,
                        volume,
                        beat,
                        now,
                        inspect_out,
                    );
                }
                Some(RunPhase::Rest) => {
                    self.show_rest_screen(ui, art, audio, sound_enabled, volume, beat, now);
                }
                Some(RunPhase::Event) => {
                    self.show_event_screen(ui, art, audio, sound_enabled, volume, beat, now);
                }
                Some(RunPhase::Treasure) => {
                    self.show_treasure_screen(ui, art, audio, sound_enabled, volume, beat, now);
                }
                Some(RunPhase::Victory | RunPhase::Defeat) => {
                    self.show_end_screen(ui, art, audio, sound_enabled, volume, beat, now);
                }
                None => {}
            }
        }

        // 3. Modals: Deck Drawer / Picker, Boss Preview, Abandon Confirm
        let open_deck_modal =
            self.show_deck_drawer || self.run.as_ref().is_some_and(|r| r.pick.is_some());
        if open_deck_modal && self.run.is_some() && !self.paused_at_map {
            self.show_deck_modal(
                ui,
                art,
                audio,
                sound_enabled,
                volume,
                beat,
                now,
                inspect_out,
            );
        }

        if self.show_boss_preview {
            self.show_boss_preview_modal(ui, art, beat);
        }

        if self.confirm_abandon {
            self.show_abandon_modal(ui, audio, sound_enabled, volume);
        }

        out_action
    }

    // -------------------------------------------------------------------------
    // 1. Top Adventure Header Bar
    // -------------------------------------------------------------------------

    fn show_top_header(
        &mut self,
        ui: &mut Ui,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
    ) -> AdventureOutputAction {
        let mut out = AdventureOutputAction::None;
        Frame::new()
            .fill(NAV_BG)
            .stroke(Stroke::new(1.5, NAV_BORDER))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if pixel_button(ui, "← Home", Color32::from_rgb(0x4a, 0x2c, 0x1a), true)
                        .clicked()
                    {
                        audio.play(Sfx::Play, sound_enabled, volume);
                        out = AdventureOutputAction::GoHome;
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Adventure")
                            .font(font_num(14.0))
                            .color(GOLD),
                    );
                    ui.add_space(10.0);

                    if let Some(run) = self.run.as_ref() {
                        if !self.paused_at_map {
                            let act = run.act_index + 1;
                            let stage = match run.phase {
                                RunPhase::Victory => "🏆 Champion!".to_string(),
                                RunPhase::Defeat => format!("💀 Fell in Act {act}"),
                                _ if run.node_id.as_deref() == Some("boss") => {
                                    format!("👑 Act {act} · Rival")
                                }
                                _ => {
                                    let stop_txt = if run.path.is_empty() {
                                        "Start".to_string()
                                    } else {
                                        format!("Stop {}/{}", run.path.len(), FLOORS)
                                    };
                                    format!("Act {act}/{} · {stop_txt}", ACTS.len())
                                }
                            };
                            status_chip(ui, &stage, Color32::from_rgb(0x3a, 0x24, 0x18), INK_PARCHMENT);
                            status_chip(
                                ui,
                                &format!("♥ {}/{}", run.player_hp, run.player_max_hp),
                                Color32::from_rgb(0x4c, 0x1b, 0x18),
                                Color32::from_rgb(0xff, 0xc2, 0xb8),
                            );
                            status_chip(
                                ui,
                                &format!("🪙 {}", run.coins),
                                Color32::from_rgb(0x46, 0x35, 0x14),
                                GOLD,
                            );
                            if run.free_rerolls > 0 {
                                status_chip(
                                    ui,
                                    &format!("🎲 {}", run.free_rerolls),
                                    Color32::from_rgb(0x1f, 0x34, 0x46),
                                    INSTANT_BLUE,
                                );
                            }
                        } else {
                            status_chip(
                                ui,
                                "Run Paused",
                                Color32::from_rgb(0x36, 0x24, 0x1c),
                                INK_MUTED,
                            );
                        }
                    } else {
                        status_chip(
                            ui,
                            "Choose Deck",
                            Color32::from_rgb(0x36, 0x24, 0x1c),
                            INK_MUTED,
                        );
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pixel_button(ui, "⚙", Color32::from_rgb(0x46, 0x2a, 0x1b), true)
                            .on_hover_text("Settings")
                            .clicked()
                        {
                            audio.play(Sfx::Play, sound_enabled, volume);
                            out = AdventureOutputAction::OpenSettings;
                        }
                    });
                });
            });
        out
    }

    // -------------------------------------------------------------------------
    // 2. Title / Deck Pick
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_deck_pick(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        saved_decks: &[SavedDeck],
    ) {
        enum PickedDeck {
            Starter(&'static str),
            Custom {
                id: String,
                name: String,
                cards: Vec<String>,
            },
        }

        let mut picked: Option<PickedDeck> = None;

        ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("Magic Pizza Cats")
                        .font(font_num(20.0))
                        .color(GOLD),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Choose a starter kitchen or custom deck to begin your 5-Act run")
                        .font(font_body(15.0))
                        .color(INK_MUTED),
                );
            });
            ui.add_space(14.0);

            struct DeckEntry {
                name: String,
                desc: String,
                colors: Vec<Color>,
                preview: Vec<String>,
                is_custom: bool,
                starter_id: Option<&'static str>,
                custom: Option<(String, Vec<String>)>,
            }

            let mut entries: Vec<DeckEntry> = STARTER_DECKS
                .iter()
                .map(|s| DeckEntry {
                    name: s.name.to_string(),
                    desc: s.desc.to_string(),
                    colors: s.colors.to_vec(),
                    preview: s.preview.iter().map(|p| (*p).to_string()).collect(),
                    is_custom: false,
                    starter_id: Some(s.id),
                    custom: None,
                })
                .collect();

            for sd in saved_decks {
                let dec = decorate_deck(sd);
                entries.push(DeckEntry {
                    name: dec.name,
                    desc: format!("Custom deck · {} cards", dec.cards.len()),
                    colors: dec.colors,
                    preview: dec.preview,
                    is_custom: true,
                    starter_id: None,
                    custom: Some((dec.id, dec.cards)),
                });
            }

            let avail_w = ui.available_width().max(320.0);
            let cols = ((avail_w / 260.0).floor() as usize).clamp(1, 4);
            let tile_w = ((avail_w - 24.0 - (cols as f32 - 1.0) * 12.0) / cols as f32).clamp(210.0, 320.0);

            ui.horizontal(|ui| {
                ui.add_space(12.0);
                egui::Grid::new("adventure_deck_grid")
                    .num_columns(cols)
                    .spacing(Vec2::new(12.0, 12.0))
                    .show(ui, |ui| {
                        for (idx, entry) in entries.iter().enumerate() {
                            let primary = entry.colors.first().copied().unwrap_or(Color::Marinara);
                            let border = color_hex(primary);
                            let bg = color_dark(primary);

                            Frame::new()
                                .fill(bg)
                                .stroke(Stroke::new(2.0, border.gamma_multiply(0.9)))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_width(tile_w - 22.0);
                                    ui.vertical_centered(|ui| {
                                        // 3-card art preview fan
                                        let fan_size = Vec2::new((tile_w - 30.0).min(210.0), 96.0);
                                        let (fan_rect, _) =
                                            ui.allocate_exact_size(fan_size, Sense::hover());
                                        let p = ui.painter();
                                        let order = [0usize, 2, 1];
                                        for &i in &order {
                                            if let Some(cid) = entry.preview.get(i) {
                                                let dx = match i {
                                                    0 => -52.0,
                                                    2 => 52.0,
                                                    _ => 0.0,
                                                };
                                                let dy = if i == 1 { -4.0 } else { 6.0 };
                                                let side = if i == 1 { 72.0 } else { 62.0 };
                                                let card_r = Rect::from_center_size(
                                                    fan_rect.center() + Vec2::new(dx, dy),
                                                    Vec2::splat(side),
                                                );
                                                let c_col = card_def(cid)
                                                    .map(|d| color_hex(d.color))
                                                    .unwrap_or(BRASS);
                                                p.rect_filled(
                                                    card_r.expand(2.5),
                                                    4.0,
                                                    PIXEL_INK,
                                                );
                                                art.paint_art(
                                                    ui.ctx(),
                                                    p,
                                                    card_r,
                                                    &format!("card:{cid}"),
                                                    beat,
                                                    Color32::WHITE,
                                                );
                                                p.rect_stroke(
                                                    card_r.expand(2.0),
                                                    4.0,
                                                    Stroke::new(1.5, c_col),
                                                    StrokeKind::Outside,
                                                );
                                            }
                                        }

                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new(&entry.name)
                                                .font(font_label(13.5))
                                                .color(GOLD),
                                        );

                                        // Color pips
                                        ui.horizontal(|ui| {
                                            let pip_w = entry.colors.len() as f32 * 22.0;
                                            let pad = ((ui.available_width() - pip_w) * 0.5).max(0.0);
                                            ui.add_space(pad);
                                            for &col in &entry.colors {
                                                let (r, resp) = ui.allocate_exact_size(
                                                    Vec2::splat(16.0),
                                                    Sense::hover(),
                                                );
                                                paint_mana_pip(
                                                    ui.painter(),
                                                    r.center(),
                                                    6.0,
                                                    color_hex(col),
                                                    true,
                                                );
                                                resp.on_hover_text(col.info().name);
                                            }
                                        });

                                        ui.add_space(4.0);
                                        ui.add_sized(
                                            Vec2::new(tile_w - 30.0, 38.0),
                                            egui::Label::new(
                                                RichText::new(&entry.desc)
                                                    .font(font_body(13.0))
                                                    .color(if entry.is_custom {
                                                        INSTANT_BLUE
                                                    } else {
                                                        INK_PARCHMENT
                                                    }),
                                            )
                                            .wrap(),
                                        );

                                        ui.add_space(6.0);
                                        if pixel_button(
                                            ui,
                                            "▶ Play",
                                            border.gamma_multiply(0.55),
                                            true,
                                        )
                                        .clicked()
                                        {
                                            if let Some(sid) = entry.starter_id {
                                                picked = Some(PickedDeck::Starter(sid));
                                            } else if let Some((id, cards)) = &entry.custom {
                                                picked = Some(PickedDeck::Custom {
                                                    id: id.clone(),
                                                    name: entry.name.clone(),
                                                    cards: cards.clone(),
                                                });
                                            }
                                        }
                                    });
                                });

                            if (idx + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
            ui.add_space(16.0);
        });

        if let Some(pick) = picked {
            let mut rng = SystemRng;
            let mut new_run = match pick {
                PickedDeck::Starter(sid) => create_run(sid, &mut rng),
                PickedDeck::Custom { id, name, cards } => {
                    create_run_from_deck(&id, &name, &cards, &mut rng)
                }
            };
            new_run.stop_mode = self.stop_mode;
            self.run = Some(new_run);
            self.paused_at_map = false;
            self.leave_screen();
            self.motion.clear();
            self.dirty_save = true;
            audio.play(Sfx::Play, sound_enabled, volume);
        }
    }

    // -------------------------------------------------------------------------
    // 3. Pause Screen
    // -------------------------------------------------------------------------

    fn show_pause_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
    ) {
        let info_line = self.run.as_ref().map(|r| {
            format!(
                "Act {} · {} · ♥ {}/{} · 🪙 {}",
                r.act_index + 1,
                r.deck_name,
                r.player_hp,
                r.player_max_hp,
                r.coins
            )
        });

        ui.vertical_centered(|ui| {
            ui.add_space(48.0);
            Frame::new()
                .fill(DIALOG_BG)
                .stroke(Stroke::new(2.5, DIALOG_BORDER))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(28))
                .show(ui, |ui| {
                    ui.set_max_width(400.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("Magic Pizza Cats")
                                .font(font_num(20.0))
                                .color(GOLD),
                        );
                        ui.add_space(14.0);

                        let (art_r, _) = ui.allocate_exact_size(Vec2::splat(112.0), Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(art_r.expand(4.0), 8.0, PIXEL_INK);
                        art.paint_art(ui.ctx(), p, art_r, "hero:chef", beat, Color32::WHITE);
                        p.rect_stroke(
                            art_r.expand(4.0),
                            8.0,
                            Stroke::new(2.5, GOLD),
                            StrokeKind::Outside,
                        );

                        ui.add_space(12.0);
                        if let Some(line) = info_line {
                            ui.label(RichText::new(line).font(font_body(14.5)).color(INK_MUTED));
                        }
                        ui.add_space(16.0);

                        if pixel_button(
                            ui,
                            "▶ Resume Run",
                            Color32::from_rgb(0x2e, 0x6b, 0x36),
                            true,
                        )
                        .clicked()
                        {
                            self.paused_at_map = false;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                        ui.add_space(8.0);
                        if pixel_button(
                            ui,
                            "↺ Abandon Run",
                            Color32::from_rgb(0x5c, 0x22, 0x1e),
                            true,
                        )
                        .clicked()
                        {
                            self.confirm_abandon = true;
                        }
                    });
                });
        });
    }

    // -------------------------------------------------------------------------
    // 4. Shared Run HUD Strip
    // -------------------------------------------------------------------------

    fn show_run_hud(
        &mut self,
        ui: &mut Ui,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        extra_right_btn: Option<(&str, bool)>,
    ) -> bool {
        let mut extra_clicked = false;
        let mut sell_id: Option<String> = None;
        let mut toggle_deck = false;
        let mut ask_abandon = false;

        if let Some(run) = self.run.as_ref() {
            let sellable = matches!(run.phase, RunPhase::Shop | RunPhase::Reward);
            Frame::new()
                .fill(BG_SURFACE)
                .stroke(Stroke::new(1.5, NAV_BORDER))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        // Relics row (up to MAX_RELICS = 10 slots, minimum 5 shown)
                        let slot_count = MAX_RELICS.min(run.relics.len().max(5));
                        for i in 0..slot_count {
                            if let Some(rid) = run.relics.get(i) {
                                if let Some(rdef) = relic_def(rid) {
                                    let r_col = rarity_color(rdef.rarity);
                                    Frame::new()
                                        .fill(Color32::from_rgb(0x22, 0x15, 0x10))
                                        .stroke(Stroke::new(1.5, r_col))
                                        .corner_radius(CornerRadius::same(5))
                                        .inner_margin(Margin::symmetric(6, 3))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let lbl = ui
                                                    .label(
                                                        RichText::new(format!(
                                                            "{} {}",
                                                            rdef.icon, rdef.name
                                                        ))
                                                        .font(font_body(12.5))
                                                        .color(INK_PARCHMENT),
                                                    )
                                                    .on_hover_text(format!(
                                                        "{} ({:?})\n{}",
                                                        rdef.name, rdef.rarity, rdef.desc
                                                    ));
                                                let _ = lbl;
                                                if sellable {
                                                    let refund = (rdef.cost / 2).max(2);
                                                    if ui
                                                        .small_button(
                                                            RichText::new(format!(
                                                                "Sell (+{refund}c)"
                                                            ))
                                                            .font(font_label(9.0))
                                                            .color(GOLD),
                                                        )
                                                        .on_hover_text(format!(
                                                            "Sell {} for {refund} Dough Coins",
                                                            rdef.name
                                                        ))
                                                        .clicked()
                                                    {
                                                        sell_id = Some(rid.clone());
                                                    }
                                                }
                                            });
                                        });
                                }
                            } else {
                                let (slot_r, resp) =
                                    ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::hover());
                                let p = ui.painter();
                                p.rect_filled(slot_r, 4.0, Color32::from_rgb(0x1b, 0x11, 0x0c));
                                p.rect_stroke(
                                    slot_r,
                                    4.0,
                                    Stroke::new(1.0, NAV_BORDER.gamma_multiply(0.6)),
                                    StrokeKind::Inside,
                                );
                                resp.on_hover_text("Empty Chef Joker slot");
                            }
                        }

                        ui.add_space(8.0);

                        // HP bar
                        let (hp_rect, _) =
                            ui.allocate_exact_size(Vec2::new(112.0, 22.0), Sense::hover());
                        paint_hp_bar(
                            ui.painter(),
                            hp_rect,
                            run.player_hp,
                            run.player_max_hp,
                            Color32::from_rgb(0xc8, 0x3b, 0x32),
                            Some(&format!("{}/{}", run.player_hp, run.player_max_hp)),
                        );

                        // Coins
                        status_chip(
                            ui,
                            &format!("🪙 {}", run.coins),
                            Color32::from_rgb(0x46, 0x35, 0x14),
                            GOLD,
                        );

                        if pixel_button(
                            ui,
                            &format!("Deck ({})", run.deck.len()),
                            Color32::from_rgb(0x3a, 0x26, 0x1b),
                            true,
                        )
                        .clicked()
                        {
                            toggle_deck = true;
                        }

                        if pixel_button(
                            ui,
                            "↺ Abandon",
                            Color32::from_rgb(0x52, 0x20, 0x1c),
                            true,
                        )
                        .on_hover_text("Abandon this run and choose a new deck")
                        .clicked()
                        {
                            ask_abandon = true;
                        }

                        if let Some((lbl, enabled)) = extra_right_btn {
                            if pixel_button(
                                ui,
                                lbl,
                                Color32::from_rgb(0x2d, 0x62, 0x36),
                                enabled,
                            )
                            .clicked()
                            {
                                extra_clicked = true;
                            }
                        }
                    });
                });
        }

        if let Some(rid) = sell_id {
            if let Some(run) = self.run.as_mut() {
                if sell_relic(run, &rid) {
                    self.dirty_save = true;
                    audio.play(Sfx::Coin, sound_enabled, volume);
                }
            }
        }
        if toggle_deck {
            self.show_deck_drawer = !self.show_deck_drawer;
            audio.play(Sfx::Play, sound_enabled, volume);
        }
        if ask_abandon {
            self.confirm_abandon = true;
        }
        extra_clicked
    }

    // -------------------------------------------------------------------------
    // 5. Road Map (RunPhase::Map)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_map_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
    ) {
        self.show_run_hud(ui, audio, sound_enabled, volume, None);
        ui.add_space(6.0);

        let mut travel_target: Option<String> = None;
        let mut clicked_rival = false;

        if let Some(run) = self.run.as_ref() {
            let act = act_def(run.act_index);
            let open = available_nodes(run);

            ScrollArea::vertical().show(ui, |ui| {
                // Act Header
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.5, NAV_BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Act {}: {}",
                                        run.act_index + 1,
                                        act.name
                                    ))
                                    .font(font_num(15.0))
                                    .color(GOLD),
                                );
                                ui.label(
                                    RichText::new(act.blurb)
                                        .font(font_body(14.0))
                                        .color(INK_MUTED),
                                );
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let boss_shop = act.boss.shop.unwrap_or("Rival Pizzeria");
                                let (chip_r, chip_resp) = ui.allocate_exact_size(
                                    Vec2::new(235.0, 48.0),
                                    Sense::click(),
                                );
                                let p = ui.painter();
                                p.rect_filled(
                                    chip_r,
                                    6.0,
                                    if chip_resp.hovered() {
                                        Color32::from_rgb(0x4a, 0x20, 0x1a)
                                    } else {
                                        Color32::from_rgb(0x36, 0x16, 0x14)
                                    },
                                );
                                p.rect_stroke(
                                    chip_r,
                                    6.0,
                                    Stroke::new(
                                        1.8,
                                        if chip_resp.hovered() { GOLD } else { THREAT_RED },
                                    ),
                                    StrokeKind::Inside,
                                );
                                let port_r = Rect::from_min_size(
                                    chip_r.min + Vec2::new(5.0, 4.0),
                                    Vec2::splat(40.0),
                                );
                                art.paint_art(
                                    ui.ctx(),
                                    p,
                                    port_r,
                                    &format!("foe:{}", act.boss.sprite),
                                    beat,
                                    Color32::WHITE,
                                );
                                p.text(
                                    Pos2::new(port_r.right() + 8.0, chip_r.top() + 15.0),
                                    Align2::LEFT_CENTER,
                                    format!("👑 {}", act.boss.name),
                                    font_label(11.0),
                                    GOLD,
                                );
                                p.text(
                                    Pos2::new(port_r.right() + 8.0, chip_r.top() + 33.0),
                                    Align2::LEFT_CENTER,
                                    boss_shop,
                                    font_body(12.5),
                                    INK_MUTED,
                                );
                                if chip_resp
                                    .on_hover_text(format!(
                                        "{} ({boss_shop})\nPassive: {}",
                                        act.boss.name, act.boss.passive
                                    ))
                                    .clicked()
                                {
                                    clicked_rival = true;
                                }
                            });
                        });
                    });

                if !self.status_flash.is_empty() {
                    ui.add_space(4.0);
                    flash_banner(ui, &self.status_flash);
                }

                ui.add_space(6.0);

                // Interactive Map Board
                if let Some(map) = run.map.as_ref() {
                    let board_w = (ui.available_width() - 8.0).max(520.0);
                    let board_h = (ui.available_height() - 56.0).clamp(320.0, 460.0);
                    let (board_rect, _) =
                        ui.allocate_exact_size(Vec2::new(board_w, board_h), Sense::hover());

                    let p = ui.painter();
                    // Warm vellum parchment map panel
                    p.rect_filled(board_rect, 8.0, Color32::from_rgb(0x3a, 0x2a, 0x1c));
                    p.rect_filled(
                        board_rect.shrink(4.0),
                        6.0,
                        Color32::from_rgb(0x49, 0x35, 0x22),
                    );
                    p.rect_stroke(
                        board_rect,
                        8.0,
                        Stroke::new(2.5, BRASS),
                        StrokeKind::Inside,
                    );

                    // Subtle grid floor markers
                    for fl in 0..=FLOORS {
                        let x = board_rect.left()
                            + 34.0
                            + ((fl as f32 + 0.5) / (FLOORS as f32 + 1.0))
                                * (board_rect.width() - 68.0).max(10.0);
                        p.line_segment(
                            [
                                Pos2::new(x, board_rect.top() + 10.0),
                                Pos2::new(x, board_rect.bottom() - 10.0),
                            ],
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xff, 0xe8, 0xb8, 16)),
                        );
                    }

                    let mut all_nodes: Vec<&MapNode> = map.nodes.iter().collect();
                    all_nodes.push(&map.boss);
                    let by_id: HashMap<&str, &MapNode> =
                        all_nodes.iter().map(|n| (n.id.as_str(), *n)).collect();
                    let walked: HashSet<&str> = run.path.iter().map(String::as_str).collect();
                    let open_set: HashSet<&str> = open.iter().map(String::as_str).collect();

                    let mut ahead: HashSet<&str> = HashSet::new();
                    let mut queue: Vec<&str> = open.iter().map(String::as_str).collect();
                    while let Some(id) = queue.pop() {
                        if !ahead.insert(id) {
                            continue;
                        }
                        if let Some(n) = by_id.get(id) {
                            for nxt in &n.next {
                                queue.push(nxt.as_str());
                            }
                        }
                    }

                    let pos_map: HashMap<&str, Pos2> = all_nodes
                        .iter()
                        .map(|n| (n.id.as_str(), map_node_pos(n, board_rect)))
                        .collect();

                    // Build & sort edges (lost -> idle -> walked -> open)
                    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
                    enum EdgeKind {
                        Lost = 0,
                        Idle = 1,
                        Walked = 2,
                        Open = 3,
                    }
                    let mut edges: Vec<(Pos2, Pos2, EdgeKind)> = Vec::new();
                    for node in &all_nodes {
                        let a = pos_map[node.id.as_str()];
                        for to in &node.next {
                            let Some(&b) = pos_map.get(to.as_str()) else {
                                continue;
                            };
                            let path_pos = run.path.iter().position(|id| id == &node.id);
                            let is_walked = path_pos.is_some_and(|i| {
                                run.path.get(i + 1).is_some_and(|nxt| nxt == to)
                            });
                            let is_open_edge = run.node_id.as_deref() == Some(node.id.as_str())
                                && open_set.contains(to.as_str());
                            let is_idle = ahead.contains(to.as_str())
                                && (ahead.contains(node.id.as_str())
                                    || run.node_id.as_deref() == Some(node.id.as_str()));
                            let kind = if is_walked {
                                EdgeKind::Walked
                            } else if is_open_edge {
                                EdgeKind::Open
                            } else if is_idle {
                                EdgeKind::Idle
                            } else {
                                EdgeKind::Lost
                            };
                            edges.push((a, b, kind));
                        }
                    }
                    edges.sort_by_key(|e| e.2);

                    let pulse = ((now * 4.0).sin() * 0.5 + 0.5) as f32;
                    for (a, b, kind) in edges {
                        match kind {
                            EdgeKind::Lost => {
                                p.line_segment(
                                    [a, b],
                                    Stroke::new(
                                        2.0,
                                        Color32::from_rgba_unmultiplied(0x90, 0x80, 0x70, 55),
                                    ),
                                );
                            }
                            EdgeKind::Idle => {
                                p.line_segment([a, b], Stroke::new(3.5, PIXEL_INK));
                                p.line_segment(
                                    [a, b],
                                    Stroke::new(2.0, Color32::from_rgb(0xb8, 0x98, 0x6e)),
                                );
                            }
                            EdgeKind::Walked => {
                                p.line_segment([a, b], Stroke::new(5.0, PIXEL_INK));
                                p.line_segment([a, b], Stroke::new(3.0, GOLD));
                            }
                            EdgeKind::Open => {
                                let glow_a = (130.0 + pulse * 120.0) as u8;
                                p.line_segment(
                                    [a, b],
                                    Stroke::new(
                                        7.5,
                                        Color32::from_rgba_unmultiplied(0xff, 0xd9, 0x60, glow_a / 2),
                                    ),
                                );
                                p.line_segment([a, b], Stroke::new(3.5, AIM_GOLD));
                            }
                        }
                    }

                    // Draw & interact with nodes
                    for node in &all_nodes {
                        let center = pos_map[node.id.as_str()];
                        let is_here = run.node_id.as_deref() == Some(node.id.as_str());
                        let is_open = open_set.contains(node.id.as_str());
                        let is_visited = walked.contains(node.id.as_str());
                        let is_ahead = ahead.contains(node.id.as_str());
                        let is_boss = node.node_type == StopType::Boss;

                        let radius = if is_boss { 24.0 } else { 17.5 };
                        let node_rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
                        let resp = ui.interact(
                            node_rect,
                            Id::new(("map_node", &node.id)),
                            if is_open {
                                Sense::click()
                            } else {
                                Sense::hover()
                            },
                        );

                        if is_open {
                            let halo_r = radius + 4.0 + pulse * 4.5;
                            let halo_a = (140.0 + pulse * 105.0) as u8;
                            p.circle_stroke(
                                center,
                                halo_r,
                                Stroke::new(
                                    2.5,
                                    Color32::from_rgba_unmultiplied(0xff, 0xe6, 0x5a, halo_a),
                                ),
                            );
                        }

                        let (bg_col, ring_col, tint) = if is_here {
                            (
                                Color32::from_rgb(0x64, 0x42, 0x16),
                                GOLD,
                                Color32::WHITE,
                            )
                        } else if is_open {
                            (
                                if resp.hovered() {
                                    Color32::from_rgb(0x78, 0x4c, 0x1c)
                                } else {
                                    Color32::from_rgb(0x52, 0x33, 0x18)
                                },
                                AIM_GOLD,
                                Color32::WHITE,
                            )
                        } else if is_visited {
                            (
                                Color32::from_rgb(0x3a, 0x2c, 0x1e),
                                BRASS,
                                Color32::from_gray(190),
                            )
                        } else if is_ahead {
                            (
                                Color32::from_rgb(0x2f, 0x21, 0x16),
                                Color32::from_rgb(0x9a, 0x7c, 0x54),
                                Color32::from_gray(225),
                            )
                        } else {
                            (
                                Color32::from_rgb(0x22, 0x19, 0x13),
                                Color32::from_rgb(0x55, 0x47, 0x3a),
                                Color32::from_gray(115),
                            )
                        };

                        p.circle_filled(center, radius + 2.0, PIXEL_INK);
                        p.circle_filled(center, radius, bg_col);
                        p.circle_stroke(center, radius, Stroke::new(2.0, ring_col));

                        let icon_rect =
                            Rect::from_center_size(center, Vec2::splat(radius * 1.35));
                        if is_boss {
                            art.paint_art(
                                ui.ctx(),
                                p,
                                icon_rect,
                                &format!("foe:{}", act.boss.sprite),
                                beat,
                                tint,
                            );
                        } else {
                            let tex = art.ui_icon(ui.ctx(), stop_glyph(node.node_type));
                            p.image(
                                tex.id(),
                                icon_rect,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                tint,
                            );
                        }

                        if is_here {
                            let badge = Rect::from_center_size(
                                Pos2::new(center.x, center.y + radius + 9.0),
                                Vec2::new(34.0, 14.0),
                            );
                            p.rect_filled(badge, 3.0, PIXEL_INK);
                            p.rect_stroke(
                                badge,
                                3.0,
                                Stroke::new(1.2, GOLD),
                                StrokeKind::Inside,
                            );
                            p.text(
                                badge.center(),
                                Align2::CENTER_CENTER,
                                "You",
                                font_label(8.5),
                                GOLD,
                            );
                        }

                        let info = stop_info(node.node_type);
                        let title = if is_boss {
                            format!("{} ({})", act.boss.name, act.boss.shop.unwrap_or("Boss"))
                        } else {
                            info.name.to_string()
                        };
                        let state_txt = if is_here {
                            "You are here"
                        } else if is_open {
                            "Click to travel here"
                        } else if is_visited {
                            "Visited"
                        } else if is_ahead {
                            "Further along the road"
                        } else {
                            "No road leads here"
                        };
                        let resp = resp.on_hover_text(format!("{title}\n{state_txt}\n{}", info.tip));
                        if is_open && resp.clicked() {
                            travel_target = Some(node.id.clone());
                        }
                    }
                }

                ui.add_space(6.0);

                // Stop Legend
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0, NAV_BORDER))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for st in [
                                StopType::Fight,
                                StopType::Elite,
                                StopType::Event,
                                StopType::Shop,
                                StopType::Rest,
                                StopType::Treasure,
                            ] {
                                let info = stop_info(st);
                                let tex = art.ui_icon(ui.ctx(), stop_glyph(st));
                                let (r, resp) =
                                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                ui.painter().image(
                                    tex.id(),
                                    r,
                                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                                ui.label(
                                    RichText::new(info.name)
                                        .font(font_body(13.0))
                                        .color(INK_MUTED),
                                )
                                .on_hover_text(info.tip);
                                let _ = resp.on_hover_text(info.tip);
                                ui.add_space(10.0);
                            }
                        });
                    });
            });
        }

        if clicked_rival {
            self.show_boss_preview = true;
            audio.play(Sfx::Play, sound_enabled, volume);
        }

        if let Some(node_id) = travel_target {
            let mut rng = SystemRng;
            let mut entered_combat_banner: Option<(String, String, String)> = None;
            let mut travel_err: Option<String> = None;
            if let Some(run) = self.run.as_mut() {
                let res = travel_to(run, &node_id, &mut rng);
                if res.ok {
                    self.dirty_save = true;
                    if run.phase == RunPhase::Combat {
                        if let Some(c) = run.combat.as_ref() {
                            entered_combat_banner = Some((
                                format!("VS {}", c.boss_name),
                                if c.boss_passive.is_empty() {
                                    c.boss_tag.clone()
                                } else {
                                    c.boss_passive.clone()
                                },
                                format!("foe:{}", c.boss_sprite),
                            ));
                        }
                    }
                } else {
                    travel_err = res.reason;
                }
            }
            if let Some(err) = travel_err {
                self.flash(err, now);
            } else {
                self.leave_screen();
                audio.play(Sfx::Play, sound_enabled, volume);
                if let Some((title, sub, art_key)) = entered_combat_banner {
                    self.motion.clear();
                    self.motion.push_banner(title, sub, Some(art_key), now);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // 6. Full 5-Row HD-2D Combat Board (RunPhase::Combat)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_combat_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
        inspect_out: &mut Option<InspectTarget>,
    ) {
        enum CombatAction {
            TapBoss,
            TapEnemy(String),
            TapAlly(String),
            TapHand(String),
            TapWalker(String),
            ActivateAbility(String),
            ActivateLoyalty(String, usize),
            Mulligan,
            AttackAll,
            ClearAttackers,
            CommitAttack,
            EndTurn,
            ResolveAttack,
            AutoBlock,
            ClearBlocks,
            ConfirmBlocks,
            PassPriority,
            CycleStops,
            ToggleDeck,
            Abandon,
        }

        // Drain FX & motion events before painting
        if let Some(run) = self.run.as_mut() {
            if let Some(c) = run.combat.as_mut() {
                let (fx, motions) = c.drain_fx();
                let cues = self.motion.ingest(fx, motions, now);
                for cue in cues {
                    let sfx = match cue.as_str() {
                        "hit" | "dmg" => Sfx::Hit,
                        "coin" => Sfx::Coin,
                        "win" => Sfx::Win,
                        "lose" | "phase2" => Sfx::Lose,
                        _ => Sfx::Play,
                    };
                    audio.play(sfx, sound_enabled, volume);
                }
            }
        }

        // Validate active selections against current combat state
        let mut stale_hand = false;
        let mut stale_ability = false;
        let mut stale_blocker = false;
        let mut stale_attacker = false;
        let mut stale_walker = false;
        if let Some(run) = self.run.as_ref() {
            if let Some(c) = run.combat.as_ref() {
                if let Some(uid) = self.selected_hand_uid.as_deref() {
                    if !c.hand.iter().any(|h| h.uid == uid) {
                        stale_hand = true;
                    }
                }
                if let Some((uid, loy)) = self.selected_ability.as_ref() {
                    let valid = match loy {
                        Some(idx) => c
                            .walkers
                            .iter()
                            .find(|w| w.uid == *uid)
                            .is_some_and(|w| loyalty_problem(run, w, *idx).is_none()),
                        None => {
                            if let Some(u) = c.player_board.iter().find(|u| u.uid == *uid) {
                                ability_problem(run, AbilityHolder::Unit(u)).is_none()
                            } else if let Some(e) = c.enchants.iter().find(|e| e.uid == *uid) {
                                ability_problem(run, AbilityHolder::Enchant(e)).is_none()
                            } else {
                                false
                            }
                        }
                    };
                    if !valid {
                        stale_ability = true;
                    }
                }
                if c.sub_phase != SubPhase::Block
                    || self
                        .selected_blocker_uid
                        .as_deref()
                        .is_some_and(|uid| !c.player_board.iter().any(|u| u.uid == uid))
                {
                    stale_blocker = true;
                }
                if c.sub_phase != SubPhase::Block
                    || self
                        .selected_attacker_uid
                        .as_deref()
                        .is_some_and(|uid| !c.boss_board.iter().any(|u| u.uid == uid))
                {
                    stale_attacker = true;
                }
                if let Some(uid) = self.walker_sheet_uid.as_deref() {
                    if !c.walkers.iter().any(|w| w.uid == uid) {
                        stale_walker = true;
                    }
                }
            }
        }
        if stale_hand {
            self.selected_hand_uid = None;
        }
        if stale_ability {
            self.selected_ability = None;
        }
        if stale_blocker {
            self.selected_blocker_uid = None;
        }
        if stale_attacker {
            self.selected_attacker_uid = None;
        }
        if stale_walker {
            self.walker_sheet_uid = None;
        }

        // Right-click anywhere cancels active picks
        let had_pick = self.selected_hand_uid.is_some()
            || self.selected_ability.is_some()
            || self.selected_blocker_uid.is_some()
            || self.selected_attacker_uid.is_some();
        if had_pick && ui.input(|i| i.pointer.secondary_clicked()) {
            self.clear_picks();
        }

        self.motion.begin_frame();
        let board_rect = ui.available_rect_before_wrap();
        let mut pending: Option<CombatAction> = None;

        if let Some(run) = self.run.as_ref() {
            if let Some(c) = run.combat.as_ref() {
                let theme = board_theme_for(run.act_index, Some(&c.boss_sprite));
                paint_board_backdrop(ui.painter(), board_rect, theme);
                self.motion
                    .paint_ambient(ui.painter(), board_rect, theme, now);

                let in_main = c.sub_phase == SubPhase::Player;
                let in_react = c.sub_phase == SubPhase::React;
                let in_block = c.sub_phase == SubPhase::Block;
                let in_boss = c.sub_phase == SubPhase::Boss;
                let in_instant = in_react || in_block || in_boss;

                let forecast: Option<CombatForecast> = forecast_combat(run);

                // Compute clash numbers (1..N)
                let mut clash_num: HashMap<&str, usize> = HashMap::new();
                let mut clashes = 0usize;
                if in_react {
                    for p in &c.attack_pairings {
                        if let Some(b) = p.blocker_uid.as_deref() {
                            clashes += 1;
                            clash_num.insert(p.attacker_uid.as_str(), clashes);
                            clash_num.insert(b, clashes);
                        }
                    }
                } else if in_block || (in_boss && !c.incoming_attackers.is_empty()) {
                    for inc in &c.incoming_attackers {
                        if let Some(b) = inc.blocker_uid.as_deref() {
                            clashes += 1;
                            clash_num.insert(inc.attacker_uid.as_str(), clashes);
                            clash_num.insert(b, clashes);
                        }
                    }
                }

                // Determine active aim target
                let mut aim_target: Option<TargetKind> = None;
                let mut aim_name: Option<String> = None;
                if let Some(huid) = self.selected_hand_uid.as_deref() {
                    if let Some(inst) = c.hand.iter().find(|h| h.uid == huid) {
                        let st = card_stats(inst, Some(run));
                        aim_target = Some(st.def.target);
                        aim_name = Some(st.def.name.to_string());
                    }
                } else if let Some((auid, loy)) = self.selected_ability.as_ref() {
                    if let Some(idx) = loy {
                        if let Some(w) = c.walkers.iter().find(|w| w.uid == *auid) {
                            if let Some(def) = walker_def_from_unit(w) {
                                if let Some(ab) = def.loyalty_abilities.get(*idx) {
                                    aim_target = Some(ab.target);
                                    aim_name = Some(format!("{}: {}", w.name, ab.name));
                                }
                            }
                        }
                    } else if let Some(u) = c.player_board.iter().find(|u| u.uid == *auid) {
                        if let Some(ab) = ability_of_unit(u) {
                            aim_target = Some(if ab.sacrifice == SacrificeKind::Target {
                                TargetKind::FriendlyCreature
                            } else {
                                ab.target
                            });
                            aim_name = Some(format!("{}: {}", u.name, ab.name));
                        }
                    } else if let Some(e) = c.enchants.iter().find(|e| e.uid == *auid) {
                        if let Some(ab) = ability_of_enchant(&e.card_id) {
                            aim_target = Some(if ab.sacrifice == SacrificeKind::Target {
                                TargetKind::FriendlyCreature
                            } else {
                                ab.target
                            });
                            aim_name = Some(format!("{}: {}", e.name, ab.name));
                        }
                    }
                }
                let aiming = aim_target.is_some();

                let boss_targetable = aim_target == Some(TargetKind::AnyEnemy)
                    || (in_main && !aiming && !c.declared_attackers.is_empty());

                // Main 5-row vertical stack inside inset
                Frame::new()
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_min_size(board_rect.size() - Vec2::new(24.0, 16.0));

                        // === ROW 1: BOSS BAR ===
                        Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(0x18, 0x0d, 0x09, 215))
                            .stroke(Stroke::new(1.5, theme.frame.gamma_multiply(0.8)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // Compact relics strip
                                    for rid in run.relics.iter().take(MAX_RELICS) {
                                        if let Some(rdef) = relic_def(rid) {
                                            let (rr, resp) = ui.allocate_exact_size(
                                                Vec2::splat(26.0),
                                                Sense::hover(),
                                            );
                                            let p = ui.painter();
                                            p.rect_filled(rr, 4.0, BG_SURFACE);
                                            p.rect_stroke(
                                                rr,
                                                4.0,
                                                Stroke::new(1.2, rarity_color(rdef.rarity)),
                                                StrokeKind::Inside,
                                            );
                                            p.text(
                                                rr.center(),
                                                Align2::CENTER_CENTER,
                                                rdef.icon,
                                                font_body(14.0),
                                                INK_PARCHMENT,
                                            );
                                            resp.on_hover_text(format!(
                                                "{}\n{}",
                                                rdef.name, rdef.desc
                                            ));
                                        }
                                    }

                                    ui.add_space(6.0);

                                    // Boss portrait (anchor: "boss")
                                    let (boss_r, boss_resp) = ui.allocate_exact_size(
                                        Vec2::splat(58.0),
                                        Sense::click(),
                                    );
                                    self.motion.register_anchor("boss", boss_r);
                                    let p = ui.painter();
                                    let b_ring = if boss_targetable {
                                        AIM_GOLD
                                    } else if c.phase2 {
                                        THREAT_RED
                                    } else {
                                        theme.frame
                                    };
                                    p.rect_filled(boss_r.expand(2.0), 6.0, PIXEL_INK);
                                    art.paint_art(
                                        ui.ctx(),
                                        p,
                                        boss_r,
                                        &format!("foe:{}", c.boss_sprite),
                                        beat,
                                        Color32::WHITE,
                                    );
                                    p.rect_stroke(
                                        boss_r.expand(2.0),
                                        6.0,
                                        Stroke::new(if boss_targetable { 3.0 } else { 1.8 }, b_ring),
                                        StrokeKind::Outside,
                                    );

                                    if let Some(f) = forecast.as_ref() {
                                        paint_omen_badge(
                                            p,
                                            Pos2::new(boss_r.right() - 2.0, boss_r.top() + 8.0),
                                            f.boss_damage,
                                            f.boss_heal,
                                            f.lethal,
                                        );
                                    }
                                    if boss_targetable {
                                        let tag = if self.selected_hand_uid.is_some()
                                            || self.selected_ability.is_some()
                                        {
                                            "🎯 TARGET"
                                        } else {
                                            "⚔ ATTACK"
                                        };
                                        let tr = Rect::from_center_size(
                                            Pos2::new(boss_r.center().x, boss_r.bottom() - 6.0),
                                            Vec2::new(56.0, 14.0),
                                        );
                                        p.rect_filled(tr, 3.0, PIXEL_INK);
                                        p.text(
                                            tr.center(),
                                            Align2::CENTER_CENTER,
                                            tag,
                                            font_label(7.5),
                                            AIM_GOLD,
                                        );
                                    }
                                    if boss_resp
                                        .on_hover_text(format!(
                                            "{} ({}/{})\n{}",
                                            c.boss_name, c.boss_hp, c.boss_max_hp, c.boss_passive
                                        ))
                                        .clicked()
                                    {
                                        pending = Some(CombatAction::TapBoss);
                                    }

                                    ui.add_space(6.0);

                                    // Boss info & stepped HP bar
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            if c.kind != CombatKind::Fight {
                                                status_chip(
                                                    ui,
                                                    &c.boss_tag,
                                                    Color32::from_rgb(0x4c, 0x1a, 0x16),
                                                    THREAT_RED,
                                                );
                                            }
                                            ui.label(
                                                RichText::new(&c.boss_name)
                                                    .font(font_num(12.5))
                                                    .color(GOLD),
                                            );
                                            if c.boss_shield > 0 {
                                                status_chip(
                                                    ui,
                                                    &format!("🛡 {}", c.boss_shield),
                                                    Color32::from_rgb(0x1d, 0x33, 0x48),
                                                    INSTANT_BLUE,
                                                );
                                            }
                                        });
                                        if !c.boss_passive.is_empty() {
                                            ui.label(
                                                RichText::new(&c.boss_passive)
                                                    .font(font_body(12.5))
                                                    .color(INK_MUTED),
                                            );
                                        }
                                        let bar_w = (ui.available_width() - 48.0).clamp(140.0, 340.0);
                                        let (bar_r, _) = ui.allocate_exact_size(
                                            Vec2::new(bar_w, 18.0),
                                            Sense::hover(),
                                        );
                                        paint_hp_bar(
                                            ui.painter(),
                                            bar_r,
                                            c.boss_hp,
                                            c.boss_max_hp,
                                            if c.phase2 {
                                                Color32::from_rgb(0xb4, 0x26, 0x5c)
                                            } else {
                                                Color32::from_rgb(0xd4, 0x38, 0x2e)
                                            },
                                            Some(&format!("{} / {}", c.boss_hp, c.boss_max_hp)),
                                        );
                                    });

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if pixel_button(
                                            ui,
                                            "↺",
                                            Color32::from_rgb(0x50, 0x1f, 0x1a),
                                            true,
                                        )
                                        .on_hover_text("Abandon run")
                                        .clicked()
                                        {
                                            pending = Some(CombatAction::Abandon);
                                        }
                                    });
                                });
                            });

                        ui.add_space(6.0);

                        // === ROW 2: ENEMY LANE ===
                        ui.allocate_ui_with_layout(
                            Vec2::new(ui.available_width(), 126.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                let enemy_count = c.boss_board.len().min(MAX_BOARD);
                                let row_w = enemy_count as f32 * 114.0;
                                let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                                ui.add_space(pad);

                                if enemy_count == 0 {
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            RichText::new("No enemy minions on the skillet")
                                                .font(font_body(13.0))
                                                .color(INK_MUTED.gamma_multiply(0.7)),
                                        );
                                    });
                                } else {
                                    for u in c.boss_board.iter().take(MAX_BOARD) {
                                        let inc = c
                                            .incoming_attackers
                                            .iter()
                                            .find(|e| e.attacker_uid == u.uid);
                                        let can_spell = matches!(
                                            aim_target,
                                            Some(TargetKind::AnyEnemy | TargetKind::EnemyCreature)
                                        );
                                        let blocker = self
                                            .selected_blocker_uid
                                            .as_deref()
                                            .and_then(|buid| {
                                                c.player_board.iter().find(|b| b.uid == buid)
                                            });
                                        let can_blk_target = in_block
                                            && !aiming
                                            && inc.is_some()
                                            && blocker.is_some_and(|b| can_block_attacker(u, b));
                                        let dark_target = u.dark.is_some()
                                            && in_main
                                            && !aiming
                                            && !c.declared_attackers.is_empty();
                                        let highlight = can_spell || can_blk_target || dark_target;
                                        let is_sel = self.selected_attacker_uid.as_deref()
                                            == Some(u.uid.as_str());
                                        let doomed = forecast
                                            .as_ref()
                                            .is_some_and(|f| f.dies.contains(&u.uid));
                                        let pair = clash_num.get(u.uid.as_str()).copied();
                                        let blk_pairing = in_react
                                            && c.attack_pairings
                                                .iter()
                                                .any(|p| p.blocker_uid.as_deref() == Some(u.uid.as_str()));
                                        let role = if blk_pairing {
                                            Some("BLOCK")
                                        } else if let Some(inc_row) = inc {
                                            if inc_row.blocker_uid.is_some() {
                                                Some("BLOCKED")
                                            } else {
                                                Some("ATTACK")
                                            }
                                        } else {
                                            None
                                        };
                                        let hunters = if in_react {
                                            c.attack_pairings
                                                .iter()
                                                .filter(|p| p.target_uid.as_deref() == Some(u.uid.as_str()))
                                                .count()
                                        } else {
                                            c.declared_attackers
                                                .iter()
                                                .filter(|a| {
                                                    c.declared_targets
                                                        .get(*a)
                                                        .is_some_and(|t| t == &u.uid)
                                                })
                                                .count()
                                        };
                                        let aims_walker = inc
                                            .and_then(|e| e.walker_uid.as_deref())
                                            .and_then(|wuid| {
                                                c.walkers.iter().find(|w| w.uid == wuid)
                                            })
                                            .map(|w| w.name.as_str());

                                        let (rect, resp) = paint_unit_card(
                                            ui,
                                            art,
                                            beat,
                                            u,
                                            u.atk,
                                            false,
                                            highlight,
                                            is_sel,
                                            false,
                                            doomed,
                                            pair,
                                            role,
                                            hunters,
                                            aims_walker,
                                            None,
                                        );
                                        self.motion.register_anchor(&u.uid, rect);

                                        let mut tip = if let Some(ds) = u.dark_spec.as_ref() {
                                            format!(
                                                "{} (Dark Walker · Loyalty {}/{})\n+1 {}: {}\n-{} {}: {}",
                                                u.name,
                                                u.hp,
                                                ds.ult.cost,
                                                ds.plus.name,
                                                ds.plus.rule,
                                                ds.ult.cost,
                                                ds.ult.name,
                                                ds.ult.rule
                                            )
                                        } else {
                                            format!(
                                                "{} ({}/{} HP)",
                                                u.name, u.atk, u.hp
                                            )
                                        };
                                        if !u.kw.is_empty() {
                                            let kws: Vec<&str> =
                                                u.kw.iter().map(|k| k.info().label).collect();
                                            tip.push_str(&format!("\n{}", kws.join(", ")));
                                        }
                                        let resp = resp.on_hover_text(tip);
                                        if resp.clicked() {
                                            pending = Some(CombatAction::TapEnemy(u.uid.clone()));
                                        } else if !had_pick && resp.secondary_clicked() {
                                            if let Some(cid) = u.card_id.as_ref() {
                                                *inspect_out = Some(InspectTarget {
                                                    card_id: cid.clone(),
                                                    enhancements: u.enhancements.clone(),
                                                    in_duel: false,
                                                });
                                            }
                                        }
                                    }
                                }
                            },
                        );

                        ui.add_space(4.0);

                        // === ROW 3: MID STRIP (Status, Stack, Action Buttons) ===
                        Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(0x1c, 0x10, 0x0b, 220))
                            .stroke(Stroke::new(1.5, theme.frame.gamma_multiply(0.75)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    // Contextual status prompt
                                    let status = if !self.status_flash.is_empty() {
                                        self.status_flash.clone()
                                    } else if let Some(nm) = aim_name.as_ref() {
                                        format!("🎯 Aiming {nm} — click a target (right-click cancels)")
                                    } else if in_boss {
                                        if let Some(top) = c.stack.last() {
                                            format!("⚡ On the stack: {} — respond or let it resolve", top.name)
                                        } else {
                                            c.stop
                                                .map(|s| s.text().to_string())
                                                .unwrap_or_else(|| "Your priority — play an Instant or pass".to_string())
                                        }
                                    } else if in_react {
                                        "⚔ Damage step — play Instants or Deal Damage".to_string()
                                    } else if in_block {
                                        if self.selected_blocker_uid.is_some() {
                                            "🛡 Click an attacking foe to block it".to_string()
                                        } else if self.selected_attacker_uid.is_some() {
                                            "🛡 Click a friendly cat to assign as blocker".to_string()
                                        } else {
                                            "🛡 Declare Blockers — pair cats with attackers or Suggest".to_string()
                                        }
                                    } else if !c.declared_attackers.is_empty() {
                                        format!(
                                            "⚔ {} attacker(s) ready — click Attack or tap Boss / Dark Walker",
                                            c.declared_attackers.len()
                                        )
                                    } else {
                                        format!("Turn {} — Play cards or tap cats to attack", c.turn)
                                    };

                                    ui.label(
                                        RichText::new(status)
                                            .font(font_body(14.0))
                                            .color(if !self.status_flash.is_empty() {
                                                ERROR_PINK
                                            } else if aiming {
                                                AIM_GOLD
                                            } else {
                                                INK_PARCHMENT
                                            }),
                                    );

                                    // Stack overlay chips if stack is non-empty
                                    if !c.stack.is_empty() {
                                        ui.add_space(6.0);
                                        for item in c.stack.iter().rev() {
                                            Frame::new()
                                                .fill(Color32::from_rgb(0x28, 0x16, 0x3a))
                                                .stroke(Stroke::new(1.5, INSTANT_BLUE))
                                                .corner_radius(CornerRadius::same(4))
                                                .inner_margin(Margin::symmetric(6, 2))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "⚡ {}: {}",
                                                            item.name, item.text
                                                        ))
                                                        .font(font_body(12.5))
                                                        .color(INSTANT_BLUE),
                                                    );
                                                });
                                        }
                                    }

                                    // Right-aligned combat buttons
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if in_boss {
                                            let lbl = if c.stack.is_empty() {
                                                "Pass Priority"
                                            } else {
                                                "Let It Resolve"
                                            };
                                            if pixel_button(
                                                ui,
                                                lbl,
                                                Color32::from_rgb(0x8a, 0x42, 0x18),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                pending = Some(CombatAction::PassPriority);
                                            }
                                        } else if in_react {
                                            if pixel_button(
                                                ui,
                                                "⚔ Deal Damage",
                                                Color32::from_rgb(0x9a, 0x2c, 0x22),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                pending = Some(CombatAction::ResolveAttack);
                                            }
                                        } else if in_block {
                                            let blk_lbl = if clashes > 0 {
                                                format!("🛡 Block ({clashes})")
                                            } else {
                                                "No Blocks".to_string()
                                            };
                                            if pixel_button(
                                                ui,
                                                &blk_lbl,
                                                Color32::from_rgb(0x20, 0x5c, 0x7a),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                pending = Some(CombatAction::ConfirmBlocks);
                                            }
                                            if clashes > 0
                                                && pixel_button(
                                                    ui,
                                                    "Clear",
                                                    Color32::from_rgb(0x46, 0x2a, 0x1b),
                                                    true,
                                                )
                                                .clicked()
                                            {
                                                pending = Some(CombatAction::ClearBlocks);
                                            }
                                            if pixel_button(
                                                ui,
                                                "Suggest",
                                                Color32::from_rgb(0x3a, 0x46, 0x22),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                pending = Some(CombatAction::AutoBlock);
                                            }
                                        } else {
                                            // Main phase
                                            let declared_n = c.declared_attackers.len();
                                            let has_ready =
                                                c.player_board.iter().any(is_ready_attacker);
                                            let all_declared = has_ready
                                                && c.player_board
                                                    .iter()
                                                    .filter(|u| is_ready_attacker(u))
                                                    .all(|u| c.declared_attackers.contains(&u.uid));
                                            let any_playable = c
                                                .hand
                                                .iter()
                                                .any(|inst| playability(run, inst).is_none());
                                            let idle = !has_ready
                                                && !any_playable
                                                && declared_n == 0
                                                && c.stack.is_empty();
                                            let can_mulligan = c.turn == 1
                                                && !c.mulligan_used
                                                && c.cards_played_this_turn == 0
                                                && !c.pantry_dropped
                                                && declared_n == 0;

                                            if declared_n > 0 {
                                                if pixel_button(
                                                    ui,
                                                    &format!("⚔ Attack ({declared_n})"),
                                                    Color32::from_rgb(0x9a, 0x2c, 0x22),
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    pending = Some(CombatAction::CommitAttack);
                                                }
                                                if pixel_button(
                                                    ui,
                                                    "Cancel",
                                                    Color32::from_rgb(0x46, 0x2a, 0x1b),
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    pending = Some(CombatAction::ClearAttackers);
                                                }
                                            } else {
                                                let end_fill = if idle {
                                                    Color32::from_rgb(0x2d, 0x72, 0x36)
                                                } else {
                                                    Color32::from_rgb(0x52, 0x34, 0x1e)
                                                };
                                                if pixel_button(ui, "End Turn ⏭", end_fill, true)
                                                    .clicked()
                                                {
                                                    pending = Some(CombatAction::EndTurn);
                                                }
                                            }

                                            if has_ready && !all_declared {
                                                if pixel_button(
                                                    ui,
                                                    "All Attack",
                                                    Color32::from_rgb(0x6e, 0x38, 0x1c),
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    pending = Some(CombatAction::AttackAll);
                                                }
                                            }

                                            if can_mulligan {
                                                if pixel_button(
                                                    ui,
                                                    "Mulligan",
                                                    Color32::from_rgb(0x3a, 0x2e, 0x48),
                                                    true,
                                                )
                                                .on_hover_text("Shuffle hand back and draw a fresh opening hand (once)")
                                                .clicked()
                                                {
                                                    pending = Some(CombatAction::Mulligan);
                                                }
                                            }
                                        }
                                    });
                                });
                            });

                        ui.add_space(4.0);

                        // === ROW 4: ALLY LANE (Enchants + Walkers + Ally Cats) ===
                        ui.allocate_ui_with_layout(
                            Vec2::new(ui.available_width(), 134.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                // Enchantments shelf (up to 4 compact tiles)
                                if !c.enchants.is_empty() {
                                    ui.vertical(|ui| {
                                        for e in c.enchants.iter().take(4) {
                                            let ab = ability_of_enchant(&e.card_id);
                                            let usable = ab.is_some()
                                                && ability_problem(run, AbilityHolder::Enchant(e))
                                                    .is_none();
                                            let picked = self.selected_ability.as_ref().is_some_and(
                                                |(uid, loy)| uid == &e.uid && loy.is_none(),
                                            );
                                            let (er, eresp) = ui.allocate_exact_size(
                                                Vec2::new(56.0, 30.0),
                                                Sense::click(),
                                            );
                                            self.motion.register_anchor(&e.uid, er);
                                            let p = ui.painter();
                                            let border = if picked {
                                                AIM_GOLD
                                            } else if usable {
                                                READY_GREEN
                                            } else {
                                                color_hex(e.color)
                                            };
                                            p.rect_filled(er, 4.0, color_dark(e.color));
                                            p.rect_stroke(
                                                er,
                                                4.0,
                                                Stroke::new(if usable || picked { 2.0 } else { 1.2 }, border),
                                                StrokeKind::Inside,
                                            );
                                            let ar = Rect::from_min_size(
                                                er.min + Vec2::new(3.0, 3.0),
                                                Vec2::splat(24.0),
                                            );
                                            art.paint_art(
                                                ui.ctx(),
                                                p,
                                                ar,
                                                &format!("card:{}", e.card_id),
                                                beat,
                                                Color32::WHITE,
                                            );
                                            if e.counters > 0 {
                                                p.text(
                                                    Pos2::new(er.right() - 10.0, er.center().y),
                                                    Align2::CENTER_CENTER,
                                                    format!("●{}", e.counters),
                                                    font_num(8.0),
                                                    GOLD,
                                                );
                                            } else if ab.is_some() {
                                                p.text(
                                                    Pos2::new(er.right() - 10.0, er.center().y),
                                                    Align2::CENTER_CENTER,
                                                    "▶",
                                                    font_label(9.0),
                                                    if usable { READY_GREEN } else { INK_MUTED },
                                                );
                                            }

                                            let tip = card_def(&e.card_id)
                                                .map(|d| format!("{}\n{}", d.name, d.rule))
                                                .unwrap_or_else(|| e.name.clone());
                                            let eresp = eresp.on_hover_text(tip);
                                            if eresp.clicked() {
                                                if ab.is_some() {
                                                    pending = Some(CombatAction::ActivateAbility(
                                                        e.uid.clone(),
                                                    ));
                                                } else {
                                                    *inspect_out = Some(InspectTarget {
                                                        card_id: e.card_id.clone(),
                                                        enhancements: Vec::new(),
                                                        in_duel: false,
                                                    });
                                                }
                                            } else if !had_pick && eresp.secondary_clicked() {
                                                *inspect_out = Some(InspectTarget {
                                                    card_id: e.card_id.clone(),
                                                    enhancements: Vec::new(),
                                                    in_duel: false,
                                                });
                                            }
                                        }
                                    });
                                    ui.add_space(6.0);
                                }

                                let total_items =
                                    c.walkers.len() + c.player_board.len().min(MAX_BOARD);
                                let row_w = total_items as f32 * 116.0;
                                let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                                ui.add_space(pad);

                                // Friendly Walkers
                                for w in &c.walkers {
                                    let threat: i32 = c
                                        .incoming_attackers
                                        .iter()
                                        .filter(|e| {
                                            e.walker_uid.as_deref() == Some(w.uid.as_str())
                                                && e.blocker_uid.is_none()
                                        })
                                        .filter_map(|e| {
                                            c.boss_board
                                                .iter()
                                                .find(|b| b.uid == e.attacker_uid)
                                                .map(|b| b.atk)
                                        })
                                        .sum();
                                    let aimed = c.incoming_attackers.iter().any(|e| {
                                        e.walker_uid.as_deref() == Some(w.uid.as_str())
                                    });
                                    let (wrect, wclick, loy_click) = paint_walker_card(
                                        ui,
                                        art,
                                        beat,
                                        run,
                                        w,
                                        aimed,
                                        threat,
                                        self.selected_ability.as_ref(),
                                    );
                                    self.motion.register_anchor(&w.uid, wrect);
                                    if let Some(loy_idx) = loy_click {
                                        pending = Some(CombatAction::ActivateLoyalty(
                                            w.uid.clone(),
                                            loy_idx,
                                        ));
                                    } else if wclick.clicked() {
                                        pending = Some(CombatAction::TapWalker(w.uid.clone()));
                                    } else if !had_pick && wclick.secondary_clicked() {
                                        *inspect_out = Some(InspectTarget {
                                            card_id: w.card_id.clone(),
                                            enhancements: Vec::new(),
                                            in_duel: false,
                                        });
                                    }
                                }

                                // Ally Cats
                                for u in c.player_board.iter().take(MAX_BOARD) {
                                    let is_declared =
                                        !in_instant && c.declared_attackers.contains(&u.uid);
                                    let can_atk = !in_instant && is_ready_attacker(u);
                                    let can_buff =
                                        aim_target == Some(TargetKind::FriendlyCreature);
                                    let atk_picked = self
                                        .selected_attacker_uid
                                        .as_deref()
                                        .and_then(|auid| {
                                            c.boss_board.iter().find(|b| b.uid == auid)
                                        });
                                    let untied = !u.tapped && u.frozen <= 0;
                                    let can_blk = in_block
                                        && !aiming
                                        && untied
                                        && atk_picked
                                            .is_none_or(|a| can_block_attacker(a, u));
                                    let is_blocking = (in_block || in_boss)
                                        && c.incoming_attackers.iter().any(|e| {
                                            e.blocker_uid.as_deref() == Some(u.uid.as_str())
                                        });
                                    let atk_pairing = in_react
                                        .then(|| {
                                            c.attack_pairings
                                                .iter()
                                                .find(|p| p.attacker_uid == u.uid)
                                        })
                                        .flatten();

                                    let role = if is_declared {
                                        Some("ATTACK")
                                    } else if let Some(pair_row) = atk_pairing {
                                        Some(if pair_row.blocker_uid.is_some() {
                                            "BLOCKED"
                                        } else {
                                            "OPEN"
                                        })
                                    } else if is_blocking {
                                        Some("BLOCK")
                                    } else {
                                        None
                                    };

                                    let highlight = can_buff || can_blk || can_atk;
                                    let is_sel = self.selected_blocker_uid.as_deref()
                                        == Some(u.uid.as_str());
                                    let doomed = forecast
                                        .as_ref()
                                        .is_some_and(|f| f.dies.contains(&u.uid));
                                    let pair = clash_num.get(u.uid.as_str()).copied();
                                    let eff_atk = effective_creature_damage(u, Some(run), false);

                                    let unit_ab = ability_of_unit(u).map(|ab| {
                                        let usable =
                                            ability_problem(run, AbilityHolder::Unit(u)).is_none();
                                        let picked = self.selected_ability.as_ref().is_some_and(
                                            |(uid, loy)| uid == &u.uid && loy.is_none(),
                                        );
                                        (ab, usable, picked)
                                    });

                                    let mut ab_clicked = false;
                                    let (rect, resp) = paint_unit_card(
                                        ui,
                                        art,
                                        beat,
                                        u,
                                        eff_atk,
                                        true,
                                        highlight,
                                        is_sel,
                                        is_declared,
                                        doomed,
                                        pair,
                                        role,
                                        0,
                                        None,
                                        unit_ab.as_ref().map(|(ab, usable, picked)| {
                                            (ab.name, ab.cost, *usable, *picked, &mut ab_clicked)
                                        }),
                                    );
                                    self.motion.register_anchor(&u.uid, rect);

                                    let mut ally_tip = format!("{} ({}/{} HP)", u.name, eff_atk, u.hp);
                                    if !u.kw.is_empty() {
                                        let kws: Vec<&str> =
                                            u.kw.iter().map(|k| k.info().label).collect();
                                        ally_tip.push_str(&format!("\n{}", kws.join(", ")));
                                    }
                                    if let Some(cid) = u.card_id.as_deref() {
                                        if let Some(d) = card_def(cid) {
                                            if !d.rule.is_empty() {
                                                ally_tip.push_str(&format!("\n{}", d.rule));
                                            }
                                        }
                                    }
                                    let resp = resp.on_hover_text(ally_tip);

                                    if ab_clicked {
                                        pending =
                                            Some(CombatAction::ActivateAbility(u.uid.clone()));
                                    } else if resp.clicked() {
                                        pending = Some(CombatAction::TapAlly(u.uid.clone()));
                                    } else if !had_pick && resp.secondary_clicked() {
                                        if let Some(cid) = u.card_id.as_ref() {
                                            *inspect_out = Some(InspectTarget {
                                                card_id: cid.clone(),
                                                enhancements: u.enhancements.clone(),
                                                in_duel: false,
                                            });
                                        }
                                    }
                                }
                            },
                        );

                        ui.add_space(6.0);

                        // === ROW 5: BOTTOM TRAY (Chef + Hand + Side Panel) ===
                        Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(0x16, 0x0c, 0x08, 228))
                            .stroke(Stroke::new(1.5, theme.frame.gamma_multiply(0.85)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // Chef Portrait + HP + Shield
                                    ui.vertical(|ui| {
                                        ui.set_width(96.0);
                                        let (chef_r, _) = ui.allocate_exact_size(
                                            Vec2::splat(64.0),
                                            Sense::hover(),
                                        );
                                        self.motion.register_anchor("chef", chef_r);
                                        let p = ui.painter();
                                        p.rect_filled(chef_r.expand(2.0), 6.0, PIXEL_INK);
                                        art.paint_art(
                                            ui.ctx(),
                                            p,
                                            chef_r,
                                            "hero:chef",
                                            beat,
                                            Color32::WHITE,
                                        );
                                        p.rect_stroke(
                                            chef_r.expand(2.0),
                                            6.0,
                                            Stroke::new(2.0, GOLD),
                                            StrokeKind::Outside,
                                        );
                                        if let Some(f) = forecast.as_ref() {
                                            paint_omen_badge(
                                                p,
                                                Pos2::new(chef_r.right() - 2.0, chef_r.top() + 8.0),
                                                f.player_damage,
                                                f.player_heal,
                                                f.fatal,
                                            );
                                        }
                                        ui.add_space(3.0);
                                        let (hp_r, _) = ui.allocate_exact_size(
                                            Vec2::new(92.0, 18.0),
                                            Sense::hover(),
                                        );
                                        paint_hp_bar(
                                            ui.painter(),
                                            hp_r,
                                            run.player_hp,
                                            run.player_max_hp,
                                            Color32::from_rgb(0x34, 0xa8, 0x53),
                                            Some(&format!("{}/{}", run.player_hp, run.player_max_hp)),
                                        );
                                        if c.shield_left > 0 {
                                            status_chip(
                                                ui,
                                                &format!("🛡 {}", c.shield_left),
                                                Color32::from_rgb(0x16, 0x35, 0x4d),
                                                INSTANT_BLUE,
                                            );
                                        }
                                    });

                                    ui.add_space(4.0);

                                    // Scrollable Hand
                                    let side_w = 172.0;
                                    let hand_w = (ui.available_width() - side_w - 12.0).max(200.0);
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(hand_w, 160.0),
                                        Layout::left_to_right(Align::Center),
                                        |ui| {
                                            ScrollArea::horizontal()
                                                .id_salt("combat_hand_scroll")
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        for inst in &c.hand {
                                                            let Some(def) = card_def(&inst.id) else {
                                                                continue;
                                                            };
                                                            let st = card_stats(inst, Some(run));
                                                            let prob = playability(run, inst);
                                                            let playable = prob.is_none();
                                                            let is_sel = self
                                                                .selected_hand_uid
                                                                .as_deref()
                                                                == Some(inst.uid.as_str());
                                                            let hl = if is_sel {
                                                                CardHighlight::Selected
                                                            } else if playable && in_instant {
                                                                CardHighlight::Instant
                                                            } else if playable {
                                                                CardHighlight::Playable
                                                            } else {
                                                                CardHighlight::Dimmed
                                                            };
                                                            let resp = card_face_widget(
                                                                ui,
                                                                art,
                                                                beat,
                                                                def,
                                                                Some(&st),
                                                                &inst.enhancements,
                                                                Vec2::new(108.0, 148.0),
                                                                hl,
                                                                false,
                                                            );
                                                            self.motion.register_anchor(
                                                                &inst.uid,
                                                                resp.rect,
                                                            );

                                                            // Small 'i' inspect corner button
                                                            let info_r = Rect::from_min_size(
                                                                resp.rect.left_bottom()
                                                                    + Vec2::new(4.0, -20.0),
                                                                Vec2::splat(16.0),
                                                            );
                                                            let info_resp = ui.interact(
                                                                info_r,
                                                                Id::new(("hand_info", &inst.uid)),
                                                                Sense::click(),
                                                            );
                                                            let ip = ui.painter();
                                                            ip.circle_filled(
                                                                info_r.center(),
                                                                7.5,
                                                                PIXEL_INK,
                                                            );
                                                            ip.circle_stroke(
                                                                info_r.center(),
                                                                7.5,
                                                                Stroke::new(1.0, BRASS),
                                                            );
                                                            ip.text(
                                                                info_r.center(),
                                                                Align2::CENTER_CENTER,
                                                                "i",
                                                                font_label(8.5),
                                                                GOLD,
                                                            );

                                                            if info_resp.clicked() {
                                                                *inspect_out = Some(InspectTarget {
                                                                    card_id: inst.id.clone(),
                                                                    enhancements: inst
                                                                        .enhancements
                                                                        .clone(),
                                                                    in_duel: false,
                                                                });
                                                            } else if resp.clicked() {
                                                                pending =
                                                                    Some(CombatAction::TapHand(
                                                                        inst.uid.clone(),
                                                                    ));
                                                            } else if !had_pick
                                                                && resp.secondary_clicked()
                                                            {
                                                                *inspect_out = Some(InspectTarget {
                                                                    card_id: inst.id.clone(),
                                                                    enhancements: inst
                                                                        .enhancements
                                                                        .clone(),
                                                                    in_duel: false,
                                                                });
                                                            }
                                                        }
                                                    });
                                                });
                                        },
                                    );

                                    ui.add_space(4.0);

                                    // Side Panel: Oven Heat + Mana Pips + Draw/Discard + Stops
                                    ui.vertical(|ui| {
                                        ui.set_width(side_w);
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "🔥 {}/{}",
                                                    c.heat, c.max_heat
                                                ))
                                                .font(font_num(12.5))
                                                .color(GOLD),
                                            );
                                            if c.heat_tax > 0 {
                                                ui.label(
                                                    RichText::new(format!("(-{} tax)", c.heat_tax))
                                                        .font(font_body(11.5))
                                                        .color(THREAT_RED),
                                                );
                                            }
                                        });

                                        // Colored & wild mana pips
                                        let mut pip_colors: Vec<Color32> = Vec::new();
                                        for _ in 0..c.mana.get("wild").max(0) {
                                            pip_colors.push(GOLD);
                                        }
                                        for col in MANA_COLORS {
                                            for _ in 0..c.mana.get(col.as_str()).max(0) {
                                                pip_colors.push(color_hex(col));
                                            }
                                        }
                                        let total_pips = c.max_heat.max(c.heat).max(1) as usize;
                                        let (pips_r, _) = ui.allocate_exact_size(
                                            Vec2::new(side_w - 6.0, 26.0),
                                            Sense::hover(),
                                        );
                                        let pp = ui.painter();
                                        let step =
                                            ((pips_r.width() - 12.0) / total_pips.max(1) as f32)
                                                .min(15.0);
                                        for idx in 0..total_pips {
                                            let cx = pips_r.left() + 8.0 + idx as f32 * step;
                                            let cy = pips_r.center().y;
                                            let col = pip_colors
                                                .get(idx)
                                                .copied()
                                                .unwrap_or(color_hex(Color::Marinara));
                                            let filled = (idx as i32) < c.heat;
                                            paint_mana_pip(pp, Pos2::new(cx, cy), 5.2, col, filled);
                                        }

                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "Draw: {} · Disc: {}",
                                                    c.draw_pile.len(),
                                                    c.discard_pile.len()
                                                ))
                                                .font(font_body(12.5))
                                                .color(INK_MUTED),
                                            );
                                        });
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            if pixel_button(
                                                ui,
                                                "Deck",
                                                Color32::from_rgb(0x3a, 0x26, 0x1b),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                pending = Some(CombatAction::ToggleDeck);
                                            }
                                            let stop_lbl = match run.stop_mode {
                                                StopMode::All => "Stops: All",
                                                StopMode::Key => "Stops: Key",
                                                StopMode::Off => "Stops: Off",
                                            };
                                            if pixel_button(
                                                ui,
                                                stop_lbl,
                                                Color32::from_rgb(0x28, 0x36, 0x48),
                                                true,
                                            )
                                            .on_hover_text(
                                                "When to pause for priority during Boss turns (All / Key / Off)",
                                            )
                                            .clicked()
                                            {
                                                pending = Some(CombatAction::CycleStops);
                                            }
                                        });
                                    });
                                });
                            });
                    });

                // === COMBAT ARROWS ===
                let painter = ui.painter();
                let mut arrow_clash = 0usize;
                if in_react {
                    for pair in &c.attack_pairings {
                        if let Some(b) = pair.blocker_uid.as_deref() {
                            arrow_clash += 1;
                            if let (Some(fr), Some(tr)) = (
                                self.motion.anchor_rect(&pair.attacker_uid),
                                self.motion.anchor_rect(b),
                            ) {
                                paint_combat_arrow(
                                    painter,
                                    fr.center(),
                                    tr.center(),
                                    PAIR_COLORS[(arrow_clash - 1) % PAIR_COLORS.len()],
                                    now,
                                );
                            }
                        } else {
                            let target = pair.target_uid.as_deref().unwrap_or("boss");
                            if let (Some(fr), Some(tr)) = (
                                self.motion.anchor_rect(&pair.attacker_uid),
                                self.motion.anchor_rect(target),
                            ) {
                                paint_combat_arrow(painter, fr.center(), tr.center(), AIM_GOLD, now);
                            }
                        }
                    }
                } else if in_block || (in_boss && !c.incoming_attackers.is_empty()) {
                    for inc in &c.incoming_attackers {
                        if let Some(b) = inc.blocker_uid.as_deref() {
                            if let (Some(fr), Some(tr)) = (
                                self.motion.anchor_rect(b),
                                self.motion.anchor_rect(&inc.attacker_uid),
                            ) {
                                paint_combat_arrow(
                                    painter,
                                    fr.center(),
                                    tr.center(),
                                    INSTANT_BLUE,
                                    now,
                                );
                            }
                        } else {
                            let target = inc.walker_uid.as_deref().unwrap_or("chef");
                            if let (Some(fr), Some(tr)) = (
                                self.motion.anchor_rect(&inc.attacker_uid),
                                self.motion.anchor_rect(target),
                            ) {
                                paint_combat_arrow(
                                    painter,
                                    fr.center(),
                                    tr.center(),
                                    THREAT_RED,
                                    now,
                                );
                            }
                        }
                    }
                } else {
                    for uid in &c.declared_attackers {
                        let target = c
                            .declared_targets
                            .get(uid)
                            .map(String::as_str)
                            .unwrap_or("boss");
                        if let (Some(fr), Some(tr)) = (
                            self.motion.anchor_rect(uid),
                            self.motion.anchor_rect(target),
                        ) {
                            paint_combat_arrow(painter, fr.center(), tr.center(), AIM_GOLD, now);
                        }
                    }
                }

                // Live aiming arrow from selected card/ability/blocker/attacker to pointer
                let live_anchor = self
                    .selected_hand_uid
                    .as_deref()
                    .or_else(|| self.selected_ability.as_ref().map(|(u, _)| u.as_str()))
                    .or_else(|| in_block.then_some(self.selected_blocker_uid.as_deref()).flatten())
                    .or_else(|| in_block.then_some(self.selected_attacker_uid.as_deref()).flatten());
                if let Some(anchor_id) = live_anchor {
                    if let (Some(fr), Some(ptr)) = (
                        self.motion.anchor_rect(anchor_id),
                        ui.ctx().pointer_latest_pos(),
                    ) {
                        paint_combat_arrow(painter, fr.center(), ptr, AIM_GOLD, now);
                    }
                }

                // === MOTION OVERLAYS (lunges, pops, bursts, spell reveals, banners) ===
                self.motion
                    .paint_overlays(ui.ctx(), painter, board_rect, art, now);
            }
        }

        // === WALKER ABILITY SHEET MODAL ===
        if let Some(w_uid) = self.walker_sheet_uid.clone() {
            if let Some(loy_idx) = self.show_walker_sheet_modal(ui, art, beat, &w_uid) {
                pending = Some(CombatAction::ActivateLoyalty(w_uid, loy_idx));
            }
        }

        // === APPLY COMBAT ACTION ===
        if let Some(act) = pending {
            let mut rng = SystemRng;
            match act {
                CombatAction::TapHand(uid) => {
                    let mut err_msg = None;
                    let mut enter_aim = false;
                    let mut played_pantry = false;
                    let mut played_ok = false;
                    if let Some(run) = self.run.as_mut() {
                        let card_opt = run
                            .combat
                            .as_ref()
                            .and_then(|c| c.hand.iter().find(|h| h.uid == uid).cloned());
                        if let Some(card) = card_opt {
                            if let Some(why) = playability(run, &card) {
                                err_msg = Some(why);
                            } else {
                                let st = card_stats(&card, Some(run));
                                if !matches!(
                                    st.def.target,
                                    TargetKind::None | TargetKind::StackSpell
                                ) {
                                    enter_aim = true;
                                } else {
                                    let res = play_card(run, &uid, None, &mut rng);
                                    if res.ok {
                                        played_ok = true;
                                        played_pantry = res.pantry;
                                    } else {
                                        err_msg = res.reason;
                                    }
                                }
                            }
                        }
                    }
                    if let Some(why) = err_msg {
                        self.flash(why, now);
                    } else if enter_aim {
                        let same = self.selected_hand_uid.as_deref() == Some(uid.as_str());
                        self.clear_picks();
                        if !same {
                            self.selected_hand_uid = Some(uid);
                        }
                        audio.play(Sfx::Play, sound_enabled, volume);
                    } else if played_ok {
                        self.clear_picks();
                        self.dirty_save = true;
                        audio.play(
                            if played_pantry { Sfx::Coin } else { Sfx::Play },
                            sound_enabled,
                            volume,
                        );
                        self.check_phase_sfx(audio, sound_enabled, volume);
                    }
                }
                CombatAction::TapBoss => {
                    if let Some((auid, loy)) = self.selected_ability.clone() {
                        self.apply_aimed_ability(
                            &auid,
                            loy,
                            TargetRef::Boss,
                            Sfx::Hit,
                            audio,
                            sound_enabled,
                            volume,
                            now,
                        );
                    } else if let Some(huid) = self.selected_hand_uid.clone() {
                        self.apply_aimed_hand(
                            &huid,
                            TargetRef::Boss,
                            Sfx::Hit,
                            audio,
                            sound_enabled,
                            volume,
                            now,
                        );
                    } else {
                        let has_decl = self.run.as_ref().is_some_and(|r| {
                            r.combat.as_ref().is_some_and(|c| {
                                c.sub_phase == SubPhase::Player && !c.declared_attackers.is_empty()
                            })
                        });
                        if has_decl {
                            self.commit_declared_attackers(audio, sound_enabled, volume);
                        }
                    }
                }
                CombatAction::TapEnemy(uid) => {
                    if let Some((auid, loy)) = self.selected_ability.clone() {
                        self.apply_aimed_ability(
                            &auid,
                            loy,
                            TargetRef::EnemyCreature { uid },
                            Sfx::Hit,
                            audio,
                            sound_enabled,
                            volume,
                            now,
                        );
                    } else if let Some(huid) = self.selected_hand_uid.clone() {
                        self.apply_aimed_hand(
                            &huid,
                            TargetRef::EnemyCreature { uid },
                            Sfx::Hit,
                            audio,
                            sound_enabled,
                            volume,
                            now,
                        );
                    } else {
                        self.handle_tap_enemy_unit(&uid, audio, sound_enabled, volume, now);
                    }
                }
                CombatAction::TapAlly(uid) => {
                    if let Some((auid, loy)) = self.selected_ability.clone() {
                        self.apply_aimed_ability(
                            &auid,
                            loy,
                            TargetRef::FriendlyCreature { uid },
                            Sfx::Play,
                            audio,
                            sound_enabled,
                            volume,
                            now,
                        );
                    } else if let Some(huid) = self.selected_hand_uid.clone() {
                        self.apply_aimed_hand(
                            &huid,
                            TargetRef::FriendlyCreature { uid },
                            Sfx::Play,
                            audio,
                            sound_enabled,
                            volume,
                            now,
                        );
                    } else {
                        self.handle_tap_ally_unit(&uid, audio, sound_enabled, volume, now);
                    }
                }
                CombatAction::TapWalker(uid) => {
                    let same = self.walker_sheet_uid.as_deref() == Some(uid.as_str());
                    self.clear_picks();
                    if !same {
                        self.walker_sheet_uid = Some(uid);
                    }
                    audio.play(Sfx::Play, sound_enabled, volume);
                }
                CombatAction::ActivateAbility(uid) => {
                    let mut err = None;
                    let mut needs_aim = false;
                    let mut ok_sfx = None;
                    if let Some(run) = self.run.as_mut() {
                        let ab_opt = run.combat.as_ref().and_then(|c| {
                            if let Some(u) = c.player_board.iter().find(|u| u.uid == uid) {
                                Some((
                                    ability_of_unit(u),
                                    ability_problem(run, AbilityHolder::Unit(u)),
                                ))
                            } else if let Some(e) = c.enchants.iter().find(|e| e.uid == uid) {
                                Some((
                                    ability_of_enchant(&e.card_id),
                                    ability_problem(run, AbilityHolder::Enchant(e)),
                                ))
                            } else {
                                None
                            }
                        });
                        if let Some((Some(ab), prob)) = ab_opt {
                            if let Some(why) = prob {
                                err = Some(why);
                            } else if ab.target != TargetKind::None
                                || ab.sacrifice == SacrificeKind::Target
                            {
                                needs_aim = true;
                            } else {
                                let res = activate_ability(run, &uid, None, &mut rng);
                                if res.ok {
                                    ok_sfx = Some(if ab.mana { Sfx::Coin } else { Sfx::Play });
                                } else {
                                    err = res.reason;
                                }
                            }
                        }
                    }
                    if let Some(why) = err {
                        self.flash(why, now);
                    } else if needs_aim {
                        let same = self
                            .selected_ability
                            .as_ref()
                            .is_some_and(|(u, l)| u == &uid && l.is_none());
                        self.clear_picks();
                        if !same {
                            self.selected_ability = Some((uid, None));
                        }
                        audio.play(Sfx::Play, sound_enabled, volume);
                    } else if let Some(sfx) = ok_sfx {
                        self.clear_picks();
                        self.dirty_save = true;
                        audio.play(sfx, sound_enabled, volume);
                        self.check_phase_sfx(audio, sound_enabled, volume);
                    }
                }
                CombatAction::ActivateLoyalty(uid, idx) => {
                    let mut err = None;
                    let mut needs_aim = false;
                    let mut ok_sfx = None;
                    if let Some(run) = self.run.as_mut() {
                        let info = run.combat.as_ref().and_then(|c| {
                            let w = c.walkers.iter().find(|w| w.uid == uid)?;
                            let def = walker_def_from_unit(w)?;
                            let ab = *def.loyalty_abilities.get(idx)?;
                            let prob = loyalty_problem(run, w, idx);
                            Some((ab, prob))
                        });
                        if let Some((ab, prob)) = info {
                            if let Some(why) = prob {
                                err = Some(why);
                            } else if ab.target != TargetKind::None {
                                needs_aim = true;
                            } else {
                                let res = activate_loyalty(run, &uid, idx, None, &mut rng);
                                if res.ok {
                                    ok_sfx = Some(if ab.delta < 0 { Sfx::Hit } else { Sfx::Play });
                                } else {
                                    err = res.reason;
                                }
                            }
                        }
                    }
                    self.walker_sheet_uid = None;
                    if let Some(why) = err {
                        self.flash(why, now);
                    } else if needs_aim {
                        let same = self
                            .selected_ability
                            .as_ref()
                            .is_some_and(|(u, l)| u == &uid && *l == Some(idx));
                        self.clear_picks();
                        if !same {
                            self.selected_ability = Some((uid, Some(idx)));
                        }
                        audio.play(Sfx::Play, sound_enabled, volume);
                    } else if let Some(sfx) = ok_sfx {
                        self.clear_picks();
                        self.dirty_save = true;
                        audio.play(sfx, sound_enabled, volume);
                        self.check_phase_sfx(audio, sound_enabled, volume);
                    }
                }
                CombatAction::Mulligan => {
                    if let Some(run) = self.run.as_mut() {
                        if mulligan_hand(run, &mut rng) {
                            self.clear_picks();
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                CombatAction::AttackAll => {
                    self.selected_hand_uid = None;
                    self.selected_ability = None;
                    if let Some(run) = self.run.as_mut() {
                        if declare_all_attackers(run) > 0 {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                CombatAction::ClearAttackers => {
                    if let Some(run) = self.run.as_mut() {
                        if let Some(c) = run.combat.as_mut() {
                            c.declared_attackers.clear();
                            c.declared_targets.clear();
                            self.dirty_save = true;
                        }
                    }
                }
                CombatAction::CommitAttack => {
                    self.clear_picks();
                    self.commit_declared_attackers(audio, sound_enabled, volume);
                }
                CombatAction::EndTurn => {
                    self.clear_picks();
                    if let Some(run) = self.run.as_mut() {
                        end_player_turn(run, &mut rng);
                        self.dirty_save = true;
                    }
                    audio.play(Sfx::Play, sound_enabled, volume);
                    self.check_phase_sfx(audio, sound_enabled, volume);
                }
                CombatAction::ResolveAttack => {
                    self.clear_picks();
                    if let Some(run) = self.run.as_mut() {
                        if resolve_attack_damage(run) {
                            self.dirty_save = true;
                            audio.play(Sfx::Hit, sound_enabled, volume);
                            self.check_phase_sfx(audio, sound_enabled, volume);
                        }
                    }
                }
                CombatAction::AutoBlock => {
                    self.clear_picks();
                    if let Some(run) = self.run.as_mut() {
                        auto_assign_blockers(run);
                        self.dirty_save = true;
                        audio.play(Sfx::Play, sound_enabled, volume);
                    }
                }
                CombatAction::ClearBlocks => {
                    self.clear_picks();
                    if let Some(run) = self.run.as_mut() {
                        if clear_blocks(run) {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                CombatAction::ConfirmBlocks => {
                    self.clear_picks();
                    if let Some(run) = self.run.as_mut() {
                        resolve_blocks_and_start_player_turn(run, &mut rng);
                        self.dirty_save = true;
                    }
                    audio.play(Sfx::Hit, sound_enabled, volume);
                    self.check_phase_sfx(audio, sound_enabled, volume);
                }
                CombatAction::PassPriority => {
                    self.clear_picks();
                    if let Some(run) = self.run.as_mut() {
                        if pass_priority(run, &mut rng) {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                            self.check_phase_sfx(audio, sound_enabled, volume);
                        }
                    }
                }
                CombatAction::CycleStops => {
                    let next = match self.stop_mode {
                        StopMode::All => StopMode::Key,
                        StopMode::Key => StopMode::Off,
                        StopMode::Off => StopMode::All,
                    };
                    self.stop_mode = next;
                    if let Some(run) = self.run.as_mut() {
                        set_stop_mode(run, next);
                        self.dirty_save = true;
                    }
                    audio.play(Sfx::Play, sound_enabled, volume);
                }
                CombatAction::ToggleDeck => {
                    self.show_deck_drawer = !self.show_deck_drawer;
                    audio.play(Sfx::Play, sound_enabled, volume);
                }
                CombatAction::Abandon => {
                    self.confirm_abandon = true;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_aimed_hand(
        &mut self,
        card_uid: &str,
        target: TargetRef,
        sfx: Sfx,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        now: f64,
    ) {
        let mut rng = SystemRng;
        let mut err = None;
        let mut ok = false;
        if let Some(run) = self.run.as_mut() {
            let res = play_card(run, card_uid, Some(target), &mut rng);
            if res.ok {
                ok = true;
            } else {
                err = res.reason;
            }
        }
        if ok {
            self.clear_picks();
            self.dirty_save = true;
            audio.play(sfx, sound_enabled, volume);
            self.check_phase_sfx(audio, sound_enabled, volume);
        } else if let Some(why) = err {
            self.flash(why, now);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_aimed_ability(
        &mut self,
        holder_uid: &str,
        loyalty_idx: Option<usize>,
        target: TargetRef,
        sfx: Sfx,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        now: f64,
    ) {
        let mut rng = SystemRng;
        let mut err = None;
        let mut ok = false;
        if let Some(run) = self.run.as_mut() {
            let res = match loyalty_idx {
                Some(idx) => activate_loyalty(run, holder_uid, idx, Some(target), &mut rng),
                None => activate_ability(run, holder_uid, Some(target), &mut rng),
            };
            if res.ok {
                ok = true;
            } else {
                err = res.reason;
            }
        }
        if ok {
            self.clear_picks();
            self.dirty_save = true;
            audio.play(sfx, sound_enabled, volume);
            self.check_phase_sfx(audio, sound_enabled, volume);
        } else if let Some(why) = err {
            self.flash(why, now);
        }
    }

    fn commit_declared_attackers(
        &mut self,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
    ) {
        let mut rng = SystemRng;
        let mut resolved = false;
        let mut ok = false;
        if let Some(run) = self.run.as_mut() {
            let res = commit_attackers_rng(run, true, &mut rng);
            ok = res.ok;
            resolved = res.resolved;
        }
        if ok {
            self.dirty_save = true;
            audio.play(
                if resolved { Sfx::Hit } else { Sfx::Play },
                sound_enabled,
                volume,
            );
            self.check_phase_sfx(audio, sound_enabled, volume);
        }
    }

    fn handle_tap_enemy_unit(
        &mut self,
        uid: &str,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        now: f64,
    ) {
        let Some(run) = self.run.as_mut() else {
            return;
        };
        let Some(c) = run.combat.as_ref() else {
            return;
        };
        let is_dark = c
            .boss_board
            .iter()
            .find(|u| u.uid == uid)
            .is_some_and(|u| u.dark.is_some());
        if is_dark && c.sub_phase == SubPhase::Player && !c.declared_attackers.is_empty() {
            let all_aiming = c
                .declared_attackers
                .iter()
                .all(|a| c.declared_targets.get(a).is_some_and(|t| t == uid));
            set_attack_target(run, if all_aiming { None } else { Some(uid) });
            self.dirty_save = true;
            audio.play(Sfx::Play, sound_enabled, volume);
            return;
        }

        if c.sub_phase == SubPhase::Block
            && c.incoming_attackers.iter().any(|e| e.attacker_uid == uid)
        {
            if let Some(b_uid) = self.selected_blocker_uid.clone() {
                if assign_blocker(run, Some(&b_uid), uid) {
                    self.clear_picks();
                    self.dirty_save = true;
                    audio.play(Sfx::Play, sound_enabled, volume);
                } else {
                    let msg = run
                        .combat
                        .as_ref()
                        .and_then(|cb| {
                            let blocker = cb.player_board.iter().find(|u| u.uid == b_uid)?;
                            let attacker = cb.boss_board.iter().find(|u| u.uid == uid);
                            Some(why_no_block(blocker, attacker))
                        })
                        .unwrap_or_else(|| "Cannot block that attacker".to_string());
                    self.flash(msg, now);
                }
                return;
            }
            let same = self.selected_attacker_uid.as_deref() == Some(uid);
            self.selected_attacker_uid = if same { None } else { Some(uid.to_string()) };
            audio.play(Sfx::Play, sound_enabled, volume);
        }
    }

    fn handle_tap_ally_unit(
        &mut self,
        uid: &str,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        now: f64,
    ) {
        let Some(run) = self.run.as_mut() else {
            return;
        };
        let Some(c) = run.combat.as_ref() else {
            return;
        };
        let Some(u) = c.player_board.iter().find(|x| x.uid == uid).cloned() else {
            return;
        };

        if c.sub_phase == SubPhase::Block {
            if u.tapped || u.frozen > 0 {
                self.flash(why_no_block(&u, None), now);
                return;
            }
            let held_atk = c
                .incoming_attackers
                .iter()
                .find(|e| e.blocker_uid.as_deref() == Some(uid))
                .map(|e| e.attacker_uid.clone());

            if let Some(a_uid) = self.selected_attacker_uid.clone() {
                if held_atk.as_deref() != Some(a_uid.as_str()) {
                    if assign_blocker(run, Some(uid), &a_uid) {
                        self.clear_picks();
                        self.dirty_save = true;
                        audio.play(Sfx::Play, sound_enabled, volume);
                    } else {
                        let reason = {
                            let attacker = run
                                .combat
                                .as_ref()
                                .and_then(|cb| cb.boss_board.iter().find(|x| x.uid == a_uid));
                            why_no_block(&u, attacker)
                        };
                        self.flash(reason, now);
                    }
                    return;
                }
            }
            self.selected_attacker_uid = None;
            if let Some(held) = held_atk {
                assign_blocker(run, None, &held);
                self.selected_blocker_uid = Some(uid.to_string());
                self.dirty_save = true;
            } else {
                let same = self.selected_blocker_uid.as_deref() == Some(uid);
                self.selected_blocker_uid = if same { None } else { Some(uid.to_string()) };
            }
            audio.play(Sfx::Play, sound_enabled, volume);
            return;
        }

        if c.sub_phase == SubPhase::Player {
            if is_ready_attacker(&u) || c.declared_attackers.iter().any(|a| a == uid) {
                toggle_declared_attacker(run, uid);
                self.dirty_save = true;
                audio.play(Sfx::Play, sound_enabled, volume);
            } else {
                self.flash(why_no_attack(&u), now);
            }
        }
    }

    fn show_walker_sheet_modal(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        beat: u8,
        walker_uid: &str,
    ) -> Option<usize> {
        let mut chosen_idx: Option<usize> = None;
        let mut close = false;

        let walker_data = self.run.as_ref().and_then(|run| {
            let c = run.combat.as_ref()?;
            let w = c.walkers.iter().find(|w| w.uid == walker_uid)?;
            let def = walker_def_from_unit(w)?;
            let abs: Vec<(usize, i32, &'static str, &'static str, Option<String>)> = def
                .loyalty_abilities
                .iter()
                .enumerate()
                .map(|(idx, ab)| (idx, ab.delta, ab.name, ab.rule, loyalty_problem(run, w, idx)))
                .collect();
            Some((w.clone(), def, abs))
        });

        let Some((w, def, abs)) = walker_data else {
            self.walker_sheet_uid = None;
            return None;
        };

        Window::new(format!("✨ {}", w.name))
            .id(Id::new("walker_ability_sheet"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ui.ctx(), |ui| {
                ui.set_min_width(340.0);
                ui.set_max_width(420.0);
                ui.horizontal(|ui| {
                    let (ar, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(ar.expand(2.0), 5.0, PIXEL_INK);
                    art.paint_art(
                        ui.ctx(),
                        p,
                        ar,
                        &format!("card:{}", w.card_id),
                        beat,
                        Color32::WHITE,
                    );
                    p.rect_stroke(
                        ar.expand(2.0),
                        5.0,
                        Stroke::new(2.0, AIM_GOLD),
                        StrokeKind::Outside,
                    );

                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&w.name)
                                    .font(font_num(13.0))
                                    .color(GOLD),
                            );
                            status_chip(
                                ui,
                                &format!("Loyalty: {}", w.loyalty),
                                Color32::from_rgb(0x4c, 0x38, 0x10),
                                AIM_GOLD,
                            );
                        });
                        if !def.static_rules.is_empty() || !def.triggers.is_empty() {
                            let passive = def.rule.split(" · ").next().unwrap_or(def.rule);
                            ui.label(
                                RichText::new(format!("Passive: {passive}"))
                                    .font(font_body(13.0))
                                    .color(INSTANT_BLUE),
                            );
                        }
                        let flavor = def.text.split(" Loyalty ").next().unwrap_or(def.text);
                        if !flavor.is_empty() {
                            ui.label(
                                RichText::new(flavor)
                                    .font(font_body(12.5))
                                    .color(INK_MUTED),
                            );
                        }
                    });
                });

                ui.add_space(8.0);
                for (idx, delta, name, rule, prob) in abs {
                    let usable = prob.is_none();
                    let delta_col = if delta > 0 {
                        READY_GREEN
                    } else if delta < 0 {
                        THREAT_RED
                    } else {
                        GOLD
                    };
                    let fill = if usable {
                        Color32::from_rgb(0x3a, 0x26, 0x1a)
                    } else {
                        Color32::from_rgb(0x26, 0x1a, 0x14)
                    };
                    Frame::new()
                        .fill(fill)
                        .stroke(Stroke::new(
                            1.5,
                            if usable { delta_col } else { NAV_BORDER },
                        ))
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if pixel_button(
                                    ui,
                                    &signed_delta(delta),
                                    if usable {
                                        delta_col.gamma_multiply(0.35)
                                    } else {
                                        Color32::from_rgb(0x2a, 0x20, 0x1c)
                                    },
                                    usable,
                                )
                                .clicked()
                                {
                                    chosen_idx = Some(idx);
                                }
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(name)
                                            .font(font_label(11.5))
                                            .color(if usable { GOLD } else { INK_MUTED }),
                                    );
                                    ui.label(
                                        RichText::new(rule)
                                            .font(font_body(13.0))
                                            .color(if usable { INK_PARCHMENT } else { INK_MUTED }),
                                    );
                                    if let Some(why) = prob {
                                        ui.label(
                                            RichText::new(why)
                                                .font(font_body(11.5))
                                                .color(ERROR_PINK),
                                        );
                                    }
                                });
                            });
                        });
                    ui.add_space(4.0);
                }

                ui.add_space(4.0);
                ui.vertical_centered(|ui| {
                    if pixel_button(ui, "Close", Color32::from_rgb(0x46, 0x2a, 0x1b), true)
                        .clicked()
                    {
                        close = true;
                    }
                });
            });

        if close {
            self.walker_sheet_uid = None;
        }
        chosen_idx
    }

    // -------------------------------------------------------------------------
    // 7. Reward Screen (RunPhase::Reward)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_reward_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
        inspect_out: &mut Option<InspectTarget>,
    ) {
        self.show_run_hud(ui, audio, sound_enabled, volume, None);
        ui.add_space(8.0);

        let mut take_card: Option<String> = None;
        let mut take_relic: Option<String> = None;
        let mut do_leave = false;

        if let Some(run) = self.run.as_ref() {
            if let Some(r) = run.reward.as_ref() {
                let is_boss = r.kind == CombatKind::Boss;

                ScrollArea::vertical().show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(if is_boss {
                                "Pizzeria Conquered!"
                            } else {
                                "Victory!"
                            })
                            .font(font_num(20.0))
                            .color(GOLD),
                        );
                        ui.add_space(6.0);

                        ui.horizontal_wrapped(|ui| {
                            status_chip(
                                ui,
                                &format!("{} defeated", r.foe_name),
                                BG_SURFACE,
                                INK_PARCHMENT,
                            );
                            let coin_txt = if r.interest > 0 {
                                format!("+{} 🪙 ({} interest)", r.coins, r.interest)
                            } else {
                                format!("+{} 🪙", r.coins)
                            };
                            status_chip(
                                ui,
                                &coin_txt,
                                Color32::from_rgb(0x46, 0x35, 0x14),
                                GOLD,
                            );
                            if r.healed > 0 {
                                status_chip(
                                    ui,
                                    &format!("+{} ♥", r.healed),
                                    Color32::from_rgb(0x1b, 0x42, 0x24),
                                    READY_GREEN,
                                );
                            }
                            if is_boss {
                                status_chip(
                                    ui,
                                    "Max ♥ up!",
                                    Color32::from_rgb(0x4c, 0x1f, 0x24),
                                    ERROR_PINK,
                                );
                            }
                            if r.relic_coins > 0 {
                                status_chip(
                                    ui,
                                    &format!("+{} 🪙 (Joker tray full)", r.relic_coins),
                                    Color32::from_rgb(0x46, 0x35, 0x14),
                                    GOLD,
                                );
                            }
                        });

                        if !self.status_flash.is_empty() {
                            ui.add_space(6.0);
                            flash_banner(ui, &self.status_flash);
                        }

                        // Elite relic drop notice
                        if let Some(rid) = r.relic.as_deref() {
                            if let Some(rdef) = relic_def(rid) {
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new("The Elite dropped a Chef Joker!")
                                        .font(font_label(12.0))
                                        .color(GOLD),
                                );
                                ui.add_space(4.0);
                                paint_relic_plaque(ui, rdef, false, false);
                            }
                        }

                        // Boss 3-relic pick
                        if is_boss {
                            if let Some(choices) = r.relic_choices.as_ref() {
                                if !choices.is_empty() {
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(if r.relic_taken.is_some() {
                                            "Chef Joker Claimed"
                                        } else {
                                            "Choose a Chef Joker"
                                        })
                                        .font(font_label(13.0))
                                        .color(GOLD),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for rid in choices {
                                            if let Some(rdef) = relic_def(rid) {
                                                let taken = r.relic_taken.as_deref()
                                                    == Some(rid.as_str());
                                                let disabled = r.relic_taken.is_some();
                                                if paint_relic_plaque(ui, rdef, taken, !disabled)
                                                    && !disabled
                                                {
                                                    take_relic = Some(rid.clone());
                                                }
                                            }
                                        }
                                    });
                                }
                            }
                        }

                        // 3 Reward Cards
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(if r.card_taken.is_some() {
                                "Added to your deck"
                            } else {
                                "Add a card to your deck"
                            })
                            .font(font_label(13.0))
                            .color(INK_PARCHMENT),
                        );
                        ui.add_space(8.0);

                        ui.horizontal(|ui| {
                            let row_w = r.cards.len() as f32 * 144.0;
                            let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                            ui.add_space(pad);
                            for ch in &r.cards {
                                let Some(def) = card_def(&ch.card_id) else {
                                    continue;
                                };
                                let inst = CardInst {
                                    uid: ch.uid.clone(),
                                    id: ch.card_id.clone(),
                                    enhancements: ch.enhancements.clone(),
                                    discount: 0,
                                    extra_kw: Vec::new(),
                                };
                                let st = card_stats(&inst, Some(run));
                                let taken = r.card_taken.as_deref() == Some(ch.uid.as_str());
                                let hl = if taken {
                                    CardHighlight::Selected
                                } else if r.card_taken.is_some() {
                                    CardHighlight::Dimmed
                                } else {
                                    CardHighlight::Playable
                                };
                                ui.vertical(|ui| {
                                    let resp = card_face_widget(
                                        ui,
                                        art,
                                        beat,
                                        def,
                                        Some(&st),
                                        &ch.enhancements,
                                        Vec2::new(132.0, 184.0),
                                        hl,
                                        false,
                                    );
                                    if resp.clicked() && r.card_taken.is_none() {
                                        take_card = Some(ch.uid.clone());
                                    } else if resp.secondary_clicked() {
                                        *inspect_out = Some(InspectTarget {
                                            card_id: ch.card_id.clone(),
                                            enhancements: ch.enhancements.clone(),
                                            in_duel: false,
                                        });
                                    }
                                    ui.horizontal(|ui| {
                                        if ui.small_button("i Inspect").clicked() {
                                            *inspect_out = Some(InspectTarget {
                                                card_id: ch.card_id.clone(),
                                                enhancements: ch.enhancements.clone(),
                                                in_duel: false,
                                            });
                                        }
                                        if taken {
                                            ui.label(
                                                RichText::new("✓ Taken")
                                                    .font(font_label(9.5))
                                                    .color(READY_GREEN),
                                            );
                                        }
                                    });
                                });
                                ui.add_space(8.0);
                            }
                        });

                        ui.add_space(16.0);
                        let next_lbl = if is_boss {
                            format!("Travel to Act {} →", run.act_index + 2)
                        } else if r.card_taken.is_some() {
                            "Back to map →".to_string()
                        } else {
                            "Skip".to_string()
                        };
                        if pixel_button(
                            ui,
                            &next_lbl,
                            if is_boss || r.card_taken.is_some() {
                                Color32::from_rgb(0x2d, 0x6b, 0x36)
                            } else {
                                Color32::from_rgb(0x4c, 0x31, 0x1e)
                            },
                            true,
                        )
                        .clicked()
                        {
                            do_leave = true;
                        }
                    });
                    ui.add_space(16.0);
                });
            }
        }

        let mut rng = SystemRng;
        if let Some(rid) = take_relic {
            let mut err = None;
            let mut ok = false;
            if let Some(run) = self.run.as_mut() {
                let res = take_reward_relic(run, &rid);
                ok = res.ok;
                err = res.reason;
            }
            if ok {
                self.dirty_save = true;
                audio.play(Sfx::Coin, sound_enabled, volume);
            } else if let Some(why) = err {
                self.flash(why, now);
            }
        }
        if let Some(cuid) = take_card {
            let mut left = false;
            let mut ok = false;
            if let Some(run) = self.run.as_mut() {
                let res = take_reward_card(run, &cuid, &mut rng);
                ok = res.ok;
                left = res.left;
            }
            if ok {
                if left {
                    self.leave_screen();
                }
                self.dirty_save = true;
                audio.play(Sfx::Coin, sound_enabled, volume);
            }
        }
        if do_leave {
            if let Some(run) = self.run.as_mut() {
                if leave_stop(run, &mut rng) {
                    self.leave_screen();
                    self.dirty_save = true;
                    audio.play(Sfx::Play, sound_enabled, volume);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // 8. Cast Iron Tavern Shop (RunPhase::Shop)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_shop_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
        inspect_out: &mut Option<InspectTarget>,
    ) {
        enum ShopClick {
            BuyCard(String),
            OpenPack(String),
            PickTopping(String),
            PickRecipe(EnhancementId),
            BuyRelic(String),
            Reroll,
            Clone,
            Trim,
            Heal,
            Deck,
            Leave,
        }

        let leave_clicked = self.show_run_hud(
            ui,
            audio,
            sound_enabled,
            volume,
            Some(("Back to the road →", true)),
        );
        let mut click: Option<ShopClick> = if leave_clicked {
            Some(ShopClick::Leave)
        } else {
            None
        };

        ui.add_space(6.0);

        if let Some(run) = self.run.as_ref() {
            if let Some(s) = run.shop.as_ref() {
                ScrollArea::vertical().show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("The Cast Iron Tavern")
                                .font(font_num(18.0))
                                .color(GOLD),
                        );
                    });

                    if !self.status_flash.is_empty() {
                        ui.add_space(4.0);
                        flash_banner(ui, &self.status_flash);
                    }
                    ui.add_space(8.0);

                    // Top Counter: Cards for Sale + 2 Booster Packs
                    Frame::new()
                        .fill(BG_PANEL)
                        .stroke(Stroke::new(1.5, NAV_BORDER))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                // Cards for sale
                                for slot in &s.cards {
                                    let Some(def) = card_def(&slot.card_id) else {
                                        continue;
                                    };
                                    let inst = CardInst {
                                        uid: slot.uid.clone(),
                                        id: slot.card_id.clone(),
                                        enhancements: slot.enhancements.clone(),
                                        discount: 0,
                                        extra_kw: Vec::new(),
                                    };
                                    let st = card_stats(&inst, Some(run));
                                    let can_buy = !slot.sold && run.coins >= slot.cost;
                                    ui.vertical(|ui| {
                                        let resp = card_face_widget(
                                            ui,
                                            art,
                                            beat,
                                            def,
                                            Some(&st),
                                            &slot.enhancements,
                                            Vec2::new(124.0, 174.0),
                                            if slot.sold {
                                                CardHighlight::Dimmed
                                            } else if can_buy {
                                                CardHighlight::Playable
                                            } else {
                                                CardHighlight::None
                                            },
                                            false,
                                        );
                                        if resp.clicked() && can_buy {
                                            click = Some(ShopClick::BuyCard(slot.uid.clone()));
                                        } else if resp.secondary_clicked() {
                                            *inspect_out = Some(InspectTarget {
                                                card_id: slot.card_id.clone(),
                                                enhancements: slot.enhancements.clone(),
                                                in_duel: false,
                                            });
                                        }
                                        ui.horizontal(|ui| {
                                            let price_lbl = if slot.sold {
                                                "SOLD".to_string()
                                            } else {
                                                format!("🪙 {}", slot.cost)
                                            };
                                            if pixel_button(
                                                ui,
                                                &price_lbl,
                                                Color32::from_rgb(0x52, 0x3b, 0x16),
                                                can_buy,
                                            )
                                            .clicked()
                                            {
                                                click = Some(ShopClick::BuyCard(slot.uid.clone()));
                                            }
                                            if ui.small_button("i").clicked() {
                                                *inspect_out = Some(InspectTarget {
                                                    card_id: slot.card_id.clone(),
                                                    enhancements: slot.enhancements.clone(),
                                                    in_duel: false,
                                                });
                                            }
                                        });
                                    });
                                    ui.add_space(6.0);
                                }

                                ui.add_space(12.0);

                                // 2 Booster Packs
                                for (idx, pack) in s.packs.iter().enumerate() {
                                    let can_buy = !pack.bought && run.coins >= pack.cost;
                                    Frame::new()
                                        .fill(Color32::from_rgb(0x2a, 0x1a, 0x24))
                                        .stroke(Stroke::new(
                                            1.8,
                                            if pack.bought {
                                                NAV_BORDER
                                            } else if can_buy {
                                                GOLD
                                            } else {
                                                BRASS
                                            },
                                        ))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(Margin::same(8))
                                        .show(ui, |ui| {
                                            ui.set_width(134.0);
                                            ui.vertical_centered(|ui| {
                                                let (pr, _) = ui.allocate_exact_size(
                                                    Vec2::splat(78.0),
                                                    Sense::hover(),
                                                );
                                                let p = ui.painter();
                                                p.rect_filled(pr.expand(2.0), 5.0, PIXEL_INK);
                                                art.paint_art(
                                                    ui.ctx(),
                                                    p,
                                                    pr,
                                                    &format!("pack:{idx}"),
                                                    beat,
                                                    if pack.bought {
                                                        Color32::from_gray(120)
                                                    } else {
                                                        Color32::WHITE
                                                    },
                                                );
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new(&pack.name)
                                                        .font(font_label(11.0))
                                                        .color(GOLD),
                                                );
                                                ui.label(
                                                    RichText::new(&pack.sub)
                                                        .font(font_body(12.0))
                                                        .color(INK_MUTED),
                                                );
                                                ui.add_space(4.0);
                                                let btn_lbl = if pack.bought {
                                                    "Opened".to_string()
                                                } else {
                                                    format!("🪙 {}", pack.cost)
                                                };
                                                if pixel_button(
                                                    ui,
                                                    &btn_lbl,
                                                    Color32::from_rgb(0x5a, 0x33, 0x64),
                                                    can_buy,
                                                )
                                                .clicked()
                                                {
                                                    click =
                                                        Some(ShopClick::OpenPack(pack.id.clone()));
                                                }
                                            });
                                        });
                                    ui.add_space(6.0);
                                }
                            });
                        });

                    ui.add_space(10.0);

                    // Lower Section: Relics + Workshop
                    ui.horizontal_top(|ui| {
                        // Relics column
                        Frame::new()
                            .fill(BG_PANEL)
                            .stroke(Stroke::new(1.5, NAV_BORDER))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Chef Jokers")
                                            .font(font_label(12.5))
                                            .color(GOLD),
                                    );
                                    ui.add_space(4.0);
                                    for slot in &s.relics {
                                        let Some(rdef) = relic_def(&slot.id) else {
                                            continue;
                                        };
                                        let can_buy = !slot.sold
                                            && run.coins >= slot.cost
                                            && run.relics.len() < MAX_RELICS;
                                        Frame::new()
                                            .fill(BG_SURFACE)
                                            .stroke(Stroke::new(
                                                1.5,
                                                if slot.sold {
                                                    NAV_BORDER
                                                } else {
                                                    rarity_color(rdef.rarity)
                                                },
                                            ))
                                            .corner_radius(CornerRadius::same(5))
                                            .inner_margin(Margin::same(8))
                                            .show(ui, |ui| {
                                                ui.set_min_width(280.0);
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(rdef.icon)
                                                            .font(font_body(22.0)),
                                                    );
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            RichText::new(rdef.name)
                                                                .font(font_label(11.5))
                                                                .color(GOLD),
                                                        );
                                                        ui.label(
                                                            RichText::new(rdef.desc)
                                                                .font(font_body(12.5))
                                                                .color(INK_MUTED),
                                                        );
                                                    });
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            let lbl = if slot.sold {
                                                                "Sold".to_string()
                                                            } else {
                                                                format!("🪙 {}", slot.cost)
                                                            };
                                                            if pixel_button(
                                                                ui,
                                                                &lbl,
                                                                Color32::from_rgb(0x52, 0x3b, 0x16),
                                                                can_buy,
                                                            )
                                                            .clicked()
                                                            {
                                                                click = Some(ShopClick::BuyRelic(
                                                                    slot.id.clone(),
                                                                ));
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }
                                });
                            });

                        ui.add_space(10.0);

                        // Workshop column
                        Frame::new()
                            .fill(BG_PANEL)
                            .stroke(Stroke::new(1.5, NAV_BORDER))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Kitchen Workshop")
                                            .font(font_label(12.5))
                                            .color(GOLD),
                                    );
                                    ui.add_space(6.0);

                                    let reroll_ok =
                                        run.free_rerolls > 0 || run.coins >= s.reroll_cost;
                                    let reroll_lbl = if run.free_rerolls > 0 {
                                        "🎲 Reroll (Free)".to_string()
                                    } else {
                                        format!("🎲 Reroll ({} 🪙)", s.reroll_cost)
                                    };
                                    if pixel_button(
                                        ui,
                                        &reroll_lbl,
                                        Color32::from_rgb(0x28, 0x42, 0x5c),
                                        reroll_ok,
                                    )
                                    .clicked()
                                    {
                                        click = Some(ShopClick::Reroll);
                                    }

                                    let clone_ok = !s.clone_used && run.coins >= s.clone_cost;
                                    let clone_lbl = if s.clone_used {
                                        "🪞 Clone a card (✓)".to_string()
                                    } else {
                                        format!("🪞 Clone a card ({} 🪙)", s.clone_cost)
                                    };
                                    if pixel_button(
                                        ui,
                                        &clone_lbl,
                                        Color32::from_rgb(0x46, 0x2e, 0x52),
                                        clone_ok,
                                    )
                                    .clicked()
                                    {
                                        click = Some(ShopClick::Clone);
                                    }

                                    let trim_ok = !s.trim_used
                                        && run.coins >= s.trim_cost
                                        && run.deck.len() > MIN_DECK;
                                    let trim_lbl = if s.trim_used {
                                        "✂ Trim a card (✓)".to_string()
                                    } else {
                                        format!("✂ Trim a card ({} 🪙)", s.trim_cost)
                                    };
                                    if pixel_button(
                                        ui,
                                        &trim_lbl,
                                        Color32::from_rgb(0x52, 0x28, 0x24),
                                        trim_ok,
                                    )
                                    .clicked()
                                    {
                                        click = Some(ShopClick::Trim);
                                    }

                                    let heal_ok = !s.heal_used
                                        && run.coins >= s.heal_cost
                                        && run.player_hp < run.player_max_hp;
                                    let heal_lbl = if s.heal_used {
                                        "♥ Heal +10 (✓)".to_string()
                                    } else {
                                        format!("♥ Heal +10 ({} 🪙)", s.heal_cost)
                                    };
                                    if pixel_button(
                                        ui,
                                        &heal_lbl,
                                        Color32::from_rgb(0x22, 0x52, 0x2e),
                                        heal_ok,
                                    )
                                    .clicked()
                                    {
                                        click = Some(ShopClick::Heal);
                                    }

                                    if pixel_button(
                                        ui,
                                        &format!("My Deck ({})", run.deck.len()),
                                        Color32::from_rgb(0x3e, 0x29, 0x1c),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        click = Some(ShopClick::Deck);
                                    }
                                });
                            });
                    });
                    ui.add_space(14.0);
                });

                // Booster Pack Reveal Modal
                if let Some(open_pack) = s.open_pack.as_ref() {
                    match open_pack {
                        OpenPackState::Topping { choices } => {
                            Window::new("🍕 Topping Pack — Choose a Card")
                                .id(Id::new("shop_topping_pack_modal"))
                                .collapsible(false)
                                .resizable(false)
                                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                                .show(ui.ctx(), |ui| {
                                    ui.horizontal(|ui| {
                                        for ch in choices {
                                            let Some(def) = card_def(&ch.card_id) else {
                                                continue;
                                            };
                                            let inst = CardInst {
                                                uid: ch.uid.clone(),
                                                id: ch.card_id.clone(),
                                                enhancements: ch.enhancements.clone(),
                                                discount: 0,
                                                extra_kw: Vec::new(),
                                            };
                                            let st = card_stats(&inst, Some(run));
                                            ui.vertical(|ui| {
                                                let resp = card_face_widget(
                                                    ui,
                                                    art,
                                                    beat,
                                                    def,
                                                    Some(&st),
                                                    &ch.enhancements,
                                                    Vec2::new(132.0, 184.0),
                                                    CardHighlight::Playable,
                                                    false,
                                                );
                                                if resp.clicked() {
                                                    click = Some(ShopClick::PickTopping(
                                                        ch.uid.clone(),
                                                    ));
                                                } else if resp.secondary_clicked() {
                                                    *inspect_out = Some(InspectTarget {
                                                        card_id: ch.card_id.clone(),
                                                        enhancements: ch.enhancements.clone(),
                                                        in_duel: false,
                                                    });
                                                }
                                                if ui.small_button("i Inspect").clicked() {
                                                    *inspect_out = Some(InspectTarget {
                                                        card_id: ch.card_id.clone(),
                                                        enhancements: ch.enhancements.clone(),
                                                        in_duel: false,
                                                    });
                                                }
                                            });
                                        }
                                    });
                                });
                        }
                        OpenPackState::Recipe { choices } => {
                            Window::new("✨ Foil & Seal Pack — Choose a Stamp")
                                .id(Id::new("shop_recipe_pack_modal"))
                                .collapsible(false)
                                .resizable(false)
                                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                                .show(ui.ctx(), |ui| {
                                    ui.horizontal(|ui| {
                                        for &enh in choices {
                                            let info = enh.info();
                                            Frame::new()
                                                .fill(BG_SURFACE)
                                                .stroke(Stroke::new(2.0, GOLD))
                                                .corner_radius(CornerRadius::same(6))
                                                .inner_margin(Margin::same(10))
                                                .show(ui, |ui| {
                                                    ui.set_width(150.0);
                                                    ui.vertical_centered(|ui| {
                                                        ui.label(
                                                            RichText::new(info.icon)
                                                                .font(font_body(28.0)),
                                                        );
                                                        ui.label(
                                                            RichText::new(info.name)
                                                                .font(font_label(11.5))
                                                                .color(GOLD),
                                                        );
                                                        ui.add_sized(
                                                            Vec2::new(140.0, 52.0),
                                                            egui::Label::new(
                                                                RichText::new(info.desc)
                                                                    .font(font_body(12.5))
                                                                    .color(INK_PARCHMENT),
                                                            )
                                                            .wrap(),
                                                        );
                                                        if pixel_button(
                                                            ui,
                                                            "Choose Stamp",
                                                            Color32::from_rgb(0x52, 0x34, 0x62),
                                                            true,
                                                        )
                                                        .clicked()
                                                        {
                                                            click =
                                                                Some(ShopClick::PickRecipe(enh));
                                                        }
                                                    });
                                                });
                                        }
                                    });
                                });
                        }
                    }
                }
            }
        }

        if let Some(c) = click {
            let mut rng = SystemRng;
            let mut err: Option<String> = None;
            match c {
                ShopClick::BuyCard(uid) => {
                    if let Some(run) = self.run.as_mut() {
                        let res = buy_shop_card(run, &uid);
                        if res.ok {
                            self.dirty_save = true;
                            audio.play(Sfx::Coin, sound_enabled, volume);
                        } else {
                            err = res.reason;
                        }
                    }
                }
                ShopClick::OpenPack(pid) => {
                    if let Some(run) = self.run.as_mut() {
                        let res = open_shop_pack(run, &pid, &mut rng);
                        if res.ok {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        } else {
                            err = res.reason;
                        }
                    }
                }
                ShopClick::PickTopping(uid) => {
                    if let Some(run) = self.run.as_mut() {
                        if pick_topping_choice(run, &uid) {
                            self.dirty_save = true;
                            audio.play(Sfx::Coin, sound_enabled, volume);
                        }
                    }
                }
                ShopClick::PickRecipe(enh) => {
                    if let Some(run) = self.run.as_mut() {
                        if pick_recipe_enhancement(run, enh) {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                ShopClick::BuyRelic(rid) => {
                    if let Some(run) = self.run.as_mut() {
                        let res = buy_shop_relic(run, &rid);
                        if res.ok {
                            self.dirty_save = true;
                            audio.play(Sfx::Coin, sound_enabled, volume);
                        } else {
                            err = res.reason;
                        }
                    }
                }
                ShopClick::Reroll => {
                    if let Some(run) = self.run.as_mut() {
                        if reroll_shop(run, &mut rng) {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                ShopClick::Clone => {
                    if let Some(run) = self.run.as_mut() {
                        if start_shop_work(run, DeckPickKind::Clone) {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                ShopClick::Trim => {
                    if let Some(run) = self.run.as_mut() {
                        if start_shop_work(run, DeckPickKind::Trim) {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                ShopClick::Heal => {
                    if let Some(run) = self.run.as_mut() {
                        if buy_slice_heal(run) {
                            self.dirty_save = true;
                            audio.play(Sfx::Coin, sound_enabled, volume);
                        }
                    }
                }
                ShopClick::Deck => {
                    self.show_deck_drawer = !self.show_deck_drawer;
                    audio.play(Sfx::Play, sound_enabled, volume);
                }
                ShopClick::Leave => {
                    if let Some(run) = self.run.as_mut() {
                        if leave_stop(run, &mut rng) {
                            self.leave_screen();
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
            }
            if let Some(why) = err {
                self.flash(why, now);
            }
        }
    }

    // -------------------------------------------------------------------------
    // 9. Break Room (RunPhase::Rest)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_rest_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
    ) {
        enum RestClick {
            Nap,
            Season,
            Toss,
            Leave,
        }
        self.show_run_hud(ui, audio, sound_enabled, volume, None);
        ui.add_space(10.0);

        let mut click: Option<RestClick> = None;

        if let Some(run) = self.run.as_ref() {
            if let Some(r) = run.rest.as_ref() {
                let season = r.seasoning.info();
                let nap_amt = ((run.player_max_hp as f64) * REST_HEAL).ceil() as i32;
                let actual_nap = (run.player_max_hp - run.player_hp).min(nap_amt);

                ScrollArea::vertical().show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("The Break Room")
                                .font(font_num(19.0))
                                .color(GOLD),
                        );
                        ui.add_space(10.0);
                        paint_emblem(ui, art, "hero:chef", beat, GOLD);
                        ui.add_space(10.0);

                        if !self.status_flash.is_empty() {
                            flash_banner(ui, &self.status_flash);
                            ui.add_space(6.0);
                        }

                        if r.done {
                            ui.label(
                                RichText::new(
                                    r.result.as_deref().unwrap_or("Rested and ready."),
                                )
                                .font(font_body(16.0))
                                .color(READY_GREEN),
                            );
                            ui.add_space(14.0);
                            if pixel_button(
                                ui,
                                "Back to work →",
                                Color32::from_rgb(0x2d, 0x6b, 0x36),
                                true,
                            )
                            .clicked()
                            {
                                click = Some(RestClick::Leave);
                            }
                        } else {
                            ui.label(
                                RichText::new(
                                    "The kettle is on. There is time for one thing before the next rush.",
                                )
                                .font(font_body(15.0))
                                .color(INK_MUTED),
                            );
                            ui.add_space(12.0);

                            let nap_detail = if actual_nap > 0 {
                                format!("Heal {actual_nap} ♥")
                            } else {
                                "You are already at full health".to_string()
                            };
                            if choice_plaque(ui, "🔥 Take a nap", &nap_detail, true) {
                                click = Some(RestClick::Nap);
                            }
                            ui.add_space(6.0);
                            if choice_plaque(
                                ui,
                                &format!("{} Season a card", season.icon),
                                &format!("{}: {}", season.name, season.desc),
                                true,
                            ) {
                                click = Some(RestClick::Season);
                            }
                            ui.add_space(6.0);
                            let can_toss = run.deck.len() > MIN_DECK;
                            if choice_plaque(
                                ui,
                                "✂ Throw one out",
                                if can_toss {
                                    "Remove a card from your deck"
                                } else {
                                    "Your deck is already thin"
                                },
                                can_toss,
                            ) {
                                click = Some(RestClick::Toss);
                            }

                            ui.add_space(12.0);
                            if pixel_button(
                                ui,
                                "Just move on",
                                Color32::from_rgb(0x46, 0x2a, 0x1b),
                                true,
                            )
                            .clicked()
                            {
                                click = Some(RestClick::Leave);
                            }
                        }
                    });
                });
            }
        }

        let _ = now;
        if let Some(c) = click {
            let mut rng = SystemRng;
            match c {
                RestClick::Nap => {
                    if let Some(run) = self.run.as_mut() {
                        if rest_nap(run) {
                            self.dirty_save = true;
                            audio.play(Sfx::Coin, sound_enabled, volume);
                        }
                    }
                }
                RestClick::Season => {
                    if let Some(run) = self.run.as_mut() {
                        if rest_season(run) {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                RestClick::Toss => {
                    if let Some(run) = self.run.as_mut() {
                        if rest_toss(run) {
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
                RestClick::Leave => {
                    if let Some(run) = self.run.as_mut() {
                        if leave_stop(run, &mut rng) {
                            self.leave_screen();
                            self.dirty_save = true;
                            audio.play(Sfx::Play, sound_enabled, volume);
                        }
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // 10. Mystery Order (RunPhase::Event)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_event_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
    ) {
        self.show_run_hud(ui, audio, sound_enabled, volume, None);
        ui.add_space(10.0);

        let mut picked_choice: Option<&'static str> = None;
        let mut do_leave = false;

        if let Some(run) = self.run.as_ref() {
            if let Some(ev) = run.event.as_ref() {
                let def = event_def(&ev.id).unwrap_or(&EVENTS[0]);

                ScrollArea::vertical().show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(def.title)
                                .font(font_num(18.0))
                                .color(GOLD),
                        );
                        ui.add_space(10.0);
                        paint_emblem(ui, art, def.art, beat, BRASS);
                        ui.add_space(10.0);

                        if !self.status_flash.is_empty() {
                            flash_banner(ui, &self.status_flash);
                            ui.add_space(6.0);
                        }

                        if let Some(res) = ev.result.as_ref() {
                            let col = match res.won {
                                Some(true) => READY_GREEN,
                                Some(false) => ERROR_PINK,
                                None => INK_PARCHMENT,
                            };
                            ui.add_sized(
                                Vec2::new(540.0_f32.min(ui.available_width() - 24.0), 40.0),
                                egui::Label::new(
                                    RichText::new(&res.text).font(font_body(16.0)).color(col),
                                )
                                .wrap(),
                            );
                            if !res.gains.is_empty() {
                                ui.add_space(8.0);
                                ui.horizontal_wrapped(|ui| {
                                    for g in &res.gains {
                                        status_chip(ui, g, BG_SURFACE, GOLD);
                                    }
                                });
                            }
                            ui.add_space(14.0);
                            if pixel_button(
                                ui,
                                "Back to map →",
                                Color32::from_rgb(0x2d, 0x6b, 0x36),
                                true,
                            )
                            .clicked()
                            {
                                do_leave = true;
                            }
                        } else {
                            ui.add_sized(
                                Vec2::new(560.0_f32.min(ui.available_width() - 24.0), 44.0),
                                egui::Label::new(
                                    RichText::new(def.text)
                                        .font(font_body(15.5))
                                        .color(INK_PARCHMENT),
                                )
                                .wrap(),
                            );
                            ui.add_space(12.0);
                            for ch in def.choices {
                                let can_afford = ch.cost <= run.coins;
                                let detail = if can_afford {
                                    ch.detail.to_string()
                                } else {
                                    format!("{} (need {} 🪙)", ch.detail, ch.cost)
                                };
                                if choice_plaque(ui, ch.label, &detail, can_afford) {
                                    picked_choice = Some(ch.id);
                                }
                                ui.add_space(6.0);
                            }
                        }
                    });
                });
            }
        }

        let mut rng = SystemRng;
        if let Some(cid) = picked_choice {
            let mut banner = None;
            let mut err = None;
            let mut sfx = None;
            if let Some(run) = self.run.as_mut() {
                let res = choose_event(run, cid, &mut rng);
                if res.ok {
                    self.dirty_save = true;
                    if res.fight {
                        sfx = Some(Sfx::Hit);
                        if let Some(c) = run.combat.as_ref() {
                            banner = Some((
                                format!("AMBUSH: {}", c.boss_name),
                                c.boss_passive.clone(),
                                format!("foe:{}", c.boss_sprite),
                            ));
                        }
                    } else {
                        sfx = Some(if res.won == Some(false) {
                            Sfx::Hit
                        } else {
                            Sfx::Coin
                        });
                    }
                } else {
                    err = res.reason;
                }
            }
            if let Some(why) = err {
                self.flash(why, now);
            } else {
                if let Some(s) = sfx {
                    audio.play(s, sound_enabled, volume);
                }
                if let Some((t, sub, key)) = banner {
                    self.leave_screen();
                    self.motion.clear();
                    self.motion.push_banner(t, sub, Some(key), now);
                }
            }
        }

        if do_leave {
            if let Some(run) = self.run.as_mut() {
                if leave_stop(run, &mut rng) {
                    self.leave_screen();
                    self.dirty_save = true;
                    audio.play(Sfx::Play, sound_enabled, volume);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // 11. Walk-in Fridge (RunPhase::Treasure)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_treasure_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        _beat: u8,
        _now: f64,
    ) {
        self.show_run_hud(ui, audio, sound_enabled, volume, None);
        ui.add_space(16.0);

        let mut do_leave = false;

        if let Some(run) = self.run.as_ref() {
            if let Some(t) = run.treasure.as_ref() {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("The Walk-in Fridge")
                            .font(font_num(19.0))
                            .color(GOLD),
                    );
                    ui.add_space(12.0);

                    let tex = art.ui_icon(ui.ctx(), "ico-chest");
                    let (cr, _) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::hover());
                    ui.painter().image(
                        tex.id(),
                        cr,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );

                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(if t.relic.is_some() {
                            "Behind the dough trays, something glitters."
                        } else {
                            "Your Joker tray is full, so you take the petty cash instead."
                        })
                        .font(font_body(15.5))
                        .color(INK_PARCHMENT),
                    );
                    ui.add_space(10.0);

                    if let Some(rid) = t.relic.as_deref() {
                        if let Some(rdef) = relic_def(rid) {
                            paint_relic_plaque(ui, rdef, true, false);
                        }
                    } else {
                        status_chip(
                            ui,
                            &format!("+{} 🪙", t.coins),
                            Color32::from_rgb(0x46, 0x35, 0x14),
                            GOLD,
                        );
                    }

                    ui.add_space(18.0);
                    if pixel_button(
                        ui,
                        "Back to map →",
                        Color32::from_rgb(0x2d, 0x6b, 0x36),
                        true,
                    )
                    .clicked()
                    {
                        do_leave = true;
                    }
                });
            }
        }

        if do_leave {
            let mut rng = SystemRng;
            if let Some(run) = self.run.as_mut() {
                if leave_stop(run, &mut rng) {
                    self.leave_screen();
                    self.dirty_save = true;
                    audio.play(Sfx::Play, sound_enabled, volume);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // 12. Deck Viewer / Picker Modal
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_deck_modal(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
        inspect_out: &mut Option<InspectTarget>,
    ) {
        let mut pick_card_uid: Option<String> = None;
        let mut close_modal = false;

        if let Some(run) = self.run.as_ref() {
            let pick = run.pick.clone();
            let price = if let Some(p) = pick.as_ref() {
                if p.source == DeckPickSource::Shop {
                    run.shop
                        .as_ref()
                        .map(|s| match p.kind {
                            DeckPickKind::Trim => s.trim_cost,
                            DeckPickKind::Clone => s.clone_cost,
                            DeckPickKind::Enhance => 0,
                        })
                        .unwrap_or(0)
                } else {
                    0
                }
            } else {
                0
            };
            let cost_str = if price > 0 {
                format!(" ({price} 🪙)")
            } else {
                String::new()
            };

            let heading = match pick.as_ref() {
                None => format!("🃏 Your Deck ({} cards)", run.deck.len()),
                Some(p) => match p.kind {
                    DeckPickKind::Enhance => {
                        let info = p
                            .enhancement_id
                            .unwrap_or(EnhancementId::ExtraCheese)
                            .info();
                        format!("{} Stamp {} onto a card", info.icon, info.name)
                    }
                    DeckPickKind::Trim => format!("✂ Choose a card to throw out{cost_str}"),
                    DeckPickKind::Clone => format!("🪞 Choose a card to copy{cost_str}"),
                },
            };
            let close_lbl = match pick.as_ref() {
                Some(p) if p.source == DeckPickSource::Event => "Skip",
                Some(_) => "Cancel",
                None => "Close",
            };

            let panel_size = ui.max_rect().size();
            let modal_w = (panel_size.x * 0.86).clamp(360.0, 860.0);
            let modal_h = (panel_size.y * 0.78).clamp(300.0, 560.0);

            Window::new(heading)
                .id(Id::new("adventure_deck_modal"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(modal_w, modal_h))
                .show(ui.ctx(), |ui| {
                    ui.horizontal(|ui| {
                        if let Some(p) = pick.as_ref() {
                            let hint = match p.kind {
                                DeckPickKind::Enhance => "Click a highlighted card to enhance it.",
                                DeckPickKind::Trim => "Click a card to permanently remove it.",
                                DeckPickKind::Clone => "Click a card to add a duplicate to your deck.",
                            };
                            ui.label(RichText::new(hint).font(font_body(14.0)).color(GOLD));
                        } else {
                            ui.label(
                                RichText::new("Click any card to inspect full stats.")
                                    .font(font_body(14.0))
                                    .color(INK_MUTED),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pixel_button(
                                ui,
                                &format!("✕ {close_lbl}"),
                                Color32::from_rgb(0x4c, 0x26, 0x1c),
                                true,
                            )
                            .clicked()
                            {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(6.0);

                    let cols = ((modal_w - 36.0) / 132.0).floor().max(2.0) as usize;
                    ScrollArea::vertical().show(ui, |ui| {
                        egui::Grid::new("deck_modal_gallery")
                            .num_columns(cols)
                            .spacing(Vec2::new(8.0, 8.0))
                            .show(ui, |ui| {
                                for (idx, inst) in run.deck.iter().enumerate() {
                                    let Some(def) = card_def(&inst.id) else {
                                        continue;
                                    };
                                    let st = card_stats(inst, Some(run));
                                    let valid_pick = match pick.as_ref() {
                                        None => true,
                                        Some(p) => match p.kind {
                                            DeckPickKind::Trim => true,
                                            DeckPickKind::Clone => !is_curse(inst),
                                            DeckPickKind::Enhance => {
                                                !is_curse(inst)
                                                    && !is_pantry(inst)
                                                    && p.enhancement_id.is_none_or(|e| {
                                                        !inst.enhancements.contains(&e)
                                                    })
                                            }
                                        },
                                    };
                                    let hl = if pick.is_some() {
                                        if valid_pick {
                                            CardHighlight::Playable
                                        } else {
                                            CardHighlight::Dimmed
                                        }
                                    } else {
                                        CardHighlight::None
                                    };

                                    let resp = card_face_widget(
                                        ui,
                                        art,
                                        beat,
                                        def,
                                        Some(&st),
                                        &inst.enhancements,
                                        Vec2::new(120.0, 166.0),
                                        hl,
                                        false,
                                    );
                                    if resp.clicked() {
                                        if pick.is_some() {
                                            if valid_pick {
                                                pick_card_uid = Some(inst.uid.clone());
                                            }
                                        } else {
                                            *inspect_out = Some(InspectTarget {
                                                card_id: inst.id.clone(),
                                                enhancements: inst.enhancements.clone(),
                                                in_duel: false,
                                            });
                                        }
                                    } else if resp.secondary_clicked() {
                                        *inspect_out = Some(InspectTarget {
                                            card_id: inst.id.clone(),
                                            enhancements: inst.enhancements.clone(),
                                            in_duel: false,
                                        });
                                    }

                                    if (idx + 1) % cols == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
                });
        }

        if let Some(uid) = pick_card_uid {
            let mut msg = None;
            let mut err = None;
            let mut ok = false;
            if let Some(run) = self.run.as_mut() {
                let res = apply_deck_action(run, &uid);
                ok = res.ok;
                msg = res.message;
                err = res.reason;
            }
            if ok {
                self.show_deck_drawer = false;
                self.dirty_save = true;
                audio.play(Sfx::Coin, sound_enabled, volume);
                if let Some(m) = msg {
                    self.flash(m, now);
                }
            } else if let Some(why) = err {
                self.flash(why, now);
            }
        }

        if close_modal {
            self.show_deck_drawer = false;
            if let Some(run) = self.run.as_mut() {
                if run.pick.is_some() {
                    run.pick = None;
                    self.dirty_save = true;
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // 13. Victory / Defeat (RunPhase::Victory | RunPhase::Defeat)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn show_end_screen(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
        beat: u8,
        now: f64,
    ) {
        let mut play_again = false;

        if let Some(run) = self.run.as_ref() {
            let won = run.phase == RunPhase::Victory;
            let act_name = act_def(run.act_index).name;
            let art_key = if won {
                "hero:chef".to_string()
            } else {
                let foe = run
                    .combat
                    .as_ref()
                    .map(|c| {
                        if c.boss_sprite.is_empty() {
                            c.boss_id.as_str()
                        } else {
                            c.boss_sprite.as_str()
                        }
                    })
                    .unwrap_or("ratking");
                format!("foe:{foe}")
            };

            let avail = ui.available_rect_before_wrap();
            let p = ui.painter();
            p.rect_filled(avail, 0.0, BG_HEARTH);

            // Rotating golden / crimson sunburst rays
            let center = Pos2::new(avail.center().x, avail.top() + 145.0);
            let ray_col = if won {
                Color32::from_rgba_unmultiplied(0xff, 0xd4, 0x52, 42)
            } else {
                Color32::from_rgba_unmultiplied(0xd8, 0x36, 0x36, 40)
            };
            let rays = 16usize;
            let base_ang = (now * 0.28) as f32;
            let max_r = avail.width().max(avail.height()) * 0.7;
            for i in 0..rays {
                let a0 = base_ang + (i as f32) * std::f32::consts::TAU / (rays as f32);
                let a1 = a0 + std::f32::consts::TAU / (rays as f32 * 2.1);
                let p1 = center + Vec2::new(a0.cos() * max_r, a0.sin() * max_r);
                let p2 = center + Vec2::new(a1.cos() * max_r, a1.sin() * max_r);
                p.add(Shape::convex_polygon(
                    vec![center, p1, p2],
                    ray_col,
                    Stroke::NONE,
                ));
            }

            ui.vertical_centered(|ui| {
                ui.add_space(68.0);
                paint_emblem(
                    ui,
                    art,
                    &art_key,
                    beat,
                    if won { GOLD } else { THREAT_RED },
                );
                ui.add_space(16.0);

                ui.label(
                    RichText::new(if won { "Victory!" } else { "Run Over" })
                        .font(font_num(24.0))
                        .color(if won { GOLD } else { THREAT_RED }),
                );
                ui.add_space(8.0);

                let subtitle = if won {
                    "Every rival pizzeria has fallen. Cast Iron Champion!".to_string()
                } else {
                    let boss = run
                        .combat
                        .as_ref()
                        .map(|c| c.boss_name.as_str())
                        .unwrap_or("The kitchen");
                    format!("{boss} got the better of you in {act_name}.")
                };
                ui.label(
                    RichText::new(subtitle)
                        .font(font_body(16.0))
                        .color(INK_PARCHMENT),
                );
                ui.add_space(14.0);

                // Summary chips
                ui.horizontal(|ui| {
                    let chip_row_w = 480.0_f32.min(ui.available_width());
                    let pad = ((ui.available_width() - chip_row_w) * 0.5).max(0.0);
                    ui.add_space(pad);
                    ui.horizontal_wrapped(|ui| {
                        status_chip(ui, &run.deck_name, BG_SURFACE, GOLD);
                        status_chip(
                            ui,
                            &format!("{}/{} acts cleared", run.act_clears.len(), ACTS.len()),
                            BG_SURFACE,
                            INK_PARCHMENT,
                        );
                        status_chip(
                            ui,
                            &format!(
                                "{} {} won",
                                run.fights_won,
                                if run.fights_won == 1 { "fight" } else { "fights" }
                            ),
                            BG_SURFACE,
                            READY_GREEN,
                        );
                        status_chip(
                            ui,
                            &format!("Biggest hit {}", run.max_hit),
                            BG_SURFACE,
                            AIM_GOLD,
                        );
                    });
                });

                ui.add_space(20.0);
                if pixel_button(
                    ui,
                    "🍕 Play Again",
                    if won {
                        Color32::from_rgb(0x2d, 0x6b, 0x36)
                    } else {
                        Color32::from_rgb(0x7a, 0x2c, 0x22)
                    },
                    true,
                )
                .clicked()
                {
                    play_again = true;
                }
            });
        }

        if play_again {
            self.run = None;
            self.paused_at_map = false;
            self.leave_screen();
            self.motion.clear();
            self.dirty_save = true;
            audio.play(Sfx::Play, sound_enabled, volume);
        }
    }

    // -------------------------------------------------------------------------
    // Utility Modals (Boss Preview, Abandon Confirm)
    // -------------------------------------------------------------------------

    fn show_boss_preview_modal(&mut self, ui: &mut Ui, art: &mut ArtCache, beat: u8) {
        let Some(run) = self.run.as_ref() else {
            self.show_boss_preview = false;
            return;
        };
        let act = act_def(run.act_index);
        let boss = act.boss;
        let mut close = false;

        Window::new(format!("👑 {}", boss.name))
            .id(Id::new("map_boss_preview_modal"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ui.ctx(), |ui| {
                ui.set_max_width(340.0);
                ui.vertical_centered(|ui| {
                    paint_emblem(ui, art, &format!("foe:{}", boss.sprite), beat, THREAT_RED);
                    ui.add_space(8.0);
                    if let Some(shop) = boss.shop {
                        ui.label(RichText::new(shop).font(font_label(11.5)).color(GOLD));
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(boss.passive)
                            .font(font_body(14.5))
                            .color(INK_PARCHMENT),
                    );
                    ui.add_space(10.0);
                    if pixel_button(ui, "Close", Color32::from_rgb(0x46, 0x2a, 0x1b), true)
                        .clicked()
                    {
                        close = true;
                    }
                });
            });

        if close {
            self.show_boss_preview = false;
        }
    }

    fn show_abandon_modal(
        &mut self,
        ui: &mut Ui,
        audio: &AudioEngine,
        sound_enabled: bool,
        volume: f32,
    ) {
        let mut cancel = false;
        let mut confirm = false;

        Window::new("Abandon Run?")
            .id(Id::new("confirm_abandon_modal"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ui.ctx(), |ui| {
                ui.set_min_width(300.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Abandon this run and choose a new deck?")
                            .font(font_body(15.0))
                            .color(INK_PARCHMENT),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.add_space(36.0);
                        if pixel_button(
                            ui,
                            "Keep Playing",
                            Color32::from_rgb(0x3a, 0x28, 0x1c),
                            true,
                        )
                        .clicked()
                        {
                            cancel = true;
                        }
                        ui.add_space(10.0);
                        if pixel_button(
                            ui,
                            "Abandon Run",
                            Color32::from_rgb(0x88, 0x24, 0x1e),
                            true,
                        )
                        .clicked()
                        {
                            confirm = true;
                        }
                    });
                });
            });

        if cancel {
            self.confirm_abandon = false;
        }
        if confirm {
            self.confirm_abandon = false;
            self.run = None;
            self.paused_at_map = false;
            self.leave_screen();
            self.motion.clear();
            self.dirty_save = true;
            audio.play(Sfx::Lose, sound_enabled, volume);
        }
    }
}

// =============================================================================
// Shared Rendering & Helper Functions
// =============================================================================

fn unit_art_key(u: &Unit) -> String {
    if u.sprite.as_deref() == Some("kitten_slice") {
        "card:kitten_slice".to_string()
    } else if let Some(cid) = u.card_id.as_deref() {
        format!("card:{cid}")
    } else {
        format!("foe:{}", u.sprite.as_deref().unwrap_or("rat"))
    }
}

fn stop_glyph(kind: StopType) -> &'static str {
    match kind {
        StopType::Fight => "ico-swords",
        StopType::Elite => "ico-skull",
        StopType::Event => "ico-quest",
        StopType::Shop => "ico-bag",
        StopType::Rest => "ico-fire",
        StopType::Treasure => "ico-chest",
        StopType::Boss => "ico-crown",
    }
}

fn rarity_color(r: Rarity) -> Color32 {
    match r {
        Rarity::Common => Color32::from_rgb(0xa8, 0x98, 0x84),
        Rarity::Uncommon => Color32::from_rgb(0x52, 0xc4, 0xe8),
        Rarity::Rare => GOLD,
    }
}

fn signed_delta(d: i32) -> String {
    if d > 0 {
        format!("+{d}")
    } else if d < 0 {
        format!("-{}", -d)
    } else {
        "0".to_string()
    }
}

fn map_node_pos(node: &MapNode, board: Rect) -> Pos2 {
    let mut seed: u32 = 0;
    for b in node.id.bytes() {
        seed = (seed * 31 + b as u32) % 9973;
    }
    let (jx, jy) = if node.node_type == StopType::Boss {
        (0.0_f32, 0.0_f32)
    } else {
        (
            (((seed % 7) as f32) - 3.0) * 0.045,
            ((((seed / 7) % 7) as f32) - 3.0) * 0.05,
        )
    };
    let along = (node.floor as f32 + 0.5 + jx) / (FLOORS as f32 + 1.0);
    let across = (node.lane as f32 + 0.5 + jy) / (LANES as f32);
    let pad_x = 34.0;
    let pad_y = 28.0;
    Pos2::new(
        board.left() + pad_x + along * (board.width() - pad_x * 2.0).max(10.0),
        board.top() + pad_y + across * (board.height() - pad_y * 2.0).max(10.0),
    )
}

fn status_chip(ui: &mut Ui, text: &str, fill: Color32, text_col: Color32) {
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, NAV_BORDER))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).font(font_label(10.5)).color(text_col));
        });
}

fn flash_banner(ui: &mut Ui, text: &str) {
    Frame::new()
        .fill(Color32::from_rgb(0x4c, 0x1c, 0x1a))
        .stroke(Stroke::new(1.5, ERROR_PINK))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(12, 5))
        .show(ui, |ui| {
            ui.label(RichText::new(text).font(font_label(11.0)).color(ERROR_PINK));
        });
}

fn paint_emblem(ui: &mut Ui, art: &mut ArtCache, key: &str, beat: u8, border: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(92.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r.expand(4.0), 8.0, PIXEL_INK);
    art.paint_art(ui.ctx(), p, r, key, beat, Color32::WHITE);
    p.rect_stroke(r.expand(4.0), 8.0, Stroke::new(2.5, border), StrokeKind::Outside);
}

fn paint_relic_plaque(ui: &mut Ui, rdef: &RelicDef, taken: bool, clickable: bool) -> bool {
    let mut clicked = false;
    let border = if taken {
        READY_GREEN
    } else {
        rarity_color(rdef.rarity)
    };
    Frame::new()
        .fill(if taken {
            Color32::from_rgb(0x1e, 0x38, 0x22)
        } else {
            BG_SURFACE
        })
        .stroke(Stroke::new(2.0, border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_max_width(250.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(rdef.icon).font(font_body(24.0)));
                ui.vertical(|ui| {
                    ui.label(RichText::new(rdef.name).font(font_label(11.5)).color(GOLD));
                    ui.label(
                        RichText::new(rdef.desc)
                            .font(font_body(12.5))
                            .color(INK_PARCHMENT),
                    );
                    if clickable {
                        if pixel_button(
                            ui,
                            "Claim Joker",
                            Color32::from_rgb(0x4a, 0x32, 0x16),
                            true,
                        )
                        .clicked()
                        {
                            clicked = true;
                        }
                    } else if taken {
                        ui.label(
                            RichText::new("✓ Claimed")
                                .font(font_label(9.5))
                                .color(READY_GREEN),
                        );
                    }
                });
            });
        });
    clicked
}

fn choice_plaque(ui: &mut Ui, label: &str, detail: &str, enabled: bool) -> bool {
    let mut clicked = false;
    let w = 440.0_f32.min(ui.available_width() - 24.0);
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(w, 50.0),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let p = ui.painter();
    let fill = if !enabled {
        Color32::from_rgb(0x24, 0x1a, 0x15)
    } else if resp.hovered() {
        Color32::from_rgb(0x4c, 0x30, 0x1c)
    } else {
        BG_SURFACE
    };
    let stroke = if !enabled {
        NAV_BORDER
    } else if resp.hovered() {
        GOLD
    } else {
        BRASS
    };
    p.rect_filled(rect, 6.0, fill);
    p.rect_stroke(rect, 6.0, Stroke::new(1.8, stroke), StrokeKind::Inside);
    p.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        label,
        font_label(12.0),
        if enabled { GOLD } else { INK_MUTED },
    );
    p.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 35.0),
        Align2::LEFT_CENTER,
        detail,
        font_body(13.0),
        if enabled { INK_PARCHMENT } else { INK_MUTED },
    );
    if enabled && resp.clicked() {
        clicked = true;
    }
    clicked
}

fn paint_omen_badge(painter: &egui::Painter, pos: Pos2, dmg: i32, heal: i32, fatal: bool) {
    if dmg <= 0 && heal <= 0 && !fatal {
        return;
    }
    let (text, col) = if fatal {
        ("LETHAL".to_string(), THREAT_RED)
    } else if dmg > 0 {
        (format!("-{dmg}"), THREAT_RED)
    } else {
        (format!("+{heal}"), READY_GREEN)
    };
    let pill = Rect::from_center_size(pos, Vec2::new((text.len() as f32 * 8.0 + 12.0).max(34.0), 18.0));
    painter.rect_filled(pill, 4.0, PIXEL_INK);
    painter.rect_stroke(pill, 4.0, Stroke::new(1.5, col), StrokeKind::Inside);
    painter.text(pill.center(), Align2::CENTER_CENTER, text, font_num(8.5), col);
}

#[allow(clippy::too_many_arguments)]
fn paint_unit_card(
    ui: &mut Ui,
    art: &mut ArtCache,
    beat: u8,
    u: &Unit,
    eff_atk: i32,
    is_ally: bool,
    highlight: bool,
    is_selected: bool,
    is_declared: bool,
    doomed: bool,
    pair: Option<usize>,
    role: Option<&str>,
    hunters: usize,
    aims_walker: Option<&str>,
    ability_chip: Option<(&str, i32, bool, bool, &mut bool)>,
) -> (Rect, egui::Response) {
    let size = Vec2::new(108.0, 120.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();

    let dark = u.dark.is_some() && u.dark_spec.is_some();
    let base_col = color_hex(u.color);
    let bg_col = if dark {
        Color32::from_rgb(0x28, 0x10, 0x36)
    } else {
        color_dark(u.color)
    };

    let (border_col, border_w) = if is_selected || is_declared {
        (AIM_GOLD, 3.0)
    } else if highlight {
        (if is_ally { READY_GREEN } else { THREAT_RED }, 2.6)
    } else if dark {
        (Color32::from_rgb(0xc0, 0x60, 0xff), 2.2)
    } else if resp.hovered() {
        (GOLD, 2.0)
    } else {
        (base_col.gamma_multiply(0.85), 1.6)
    };

    let tint = if u.tapped || u.frozen > 0 {
        Color32::from_gray(165)
    } else {
        Color32::WHITE
    };

    // Card stone frame
    p.rect_filled(rect.translate(Vec2::new(2.0, 2.0)), 5.0, Color32::from_black_alpha(120));
    p.rect_filled(rect, 5.0, bg_col);
    p.rect_stroke(rect, 5.0, Stroke::new(border_w, border_col), StrokeKind::Inside);

    // Name header
    let mut name = u.name.clone();
    if name.chars().count() > 14 {
        name = name.chars().take(13).collect::<String>() + "…";
    }
    p.text(
        Pos2::new(rect.center().x, rect.top() + 10.0),
        Align2::CENTER_CENTER,
        name,
        font_body(12.0),
        INK_PARCHMENT,
    );

    // Art window
    let art_r = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 48.0), Vec2::splat(56.0));
    p.rect_filled(art_r.expand(1.5), 3.0, PIXEL_INK);
    art.paint_art(ui.ctx(), p, art_r, &unit_art_key(u), beat, tint);
    p.rect_stroke(
        art_r.expand(1.5),
        3.0,
        Stroke::new(1.0, color_glow(u.color).gamma_multiply(0.7)),
        StrokeKind::Outside,
    );

    // Keywords row
    if !u.kw.is_empty() {
        let mut kx = rect.left() + 6.0;
        let ky = art_r.bottom() + 4.0;
        for kw in u.kw.iter().take(4) {
            let tex = art.ui_icon(ui.ctx(), kw_glyph_name(*kw));
            p.image(
                tex.id(),
                Rect::from_min_size(Pos2::new(kx, ky), Vec2::splat(13.0)),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                tint,
            );
            kx += 15.0;
        }
    }

    // Status pills (Frozen / Tapped / Sick)
    let state_txt = if u.frozen > 0 && !dark {
        Some(("FROZEN", INSTANT_BLUE))
    } else if is_ally && u.sick {
        Some(("SICK", INK_MUTED))
    } else if u.tapped && role.is_none() {
        Some(("TAPPED", INK_MUTED))
    } else {
        None
    };
    if let Some((txt, col)) = state_txt {
        let sr = Rect::from_center_size(art_r.center(), Vec2::new(54.0, 15.0));
        p.rect_filled(sr, 3.0, Color32::from_black_alpha(200));
        p.text(sr.center(), Align2::CENTER_CENTER, txt, font_label(8.0), col);
    }

    // Role banner at top
    if let Some(rl) = role {
        let rr = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() - 1.0),
            Vec2::new(58.0, 14.0),
        );
        let rcol = if rl == "BLOCK" { INSTANT_BLUE } else { AIM_GOLD };
        p.rect_filled(rr, 3.0, PIXEL_INK);
        p.rect_stroke(rr, 3.0, Stroke::new(1.0, rcol), StrokeKind::Inside);
        p.text(rr.center(), Align2::CENTER_CENTER, rl, font_label(8.0), rcol);
    }

    // Clash pair badge (top-left)
    if let Some(pnum) = pair {
        let pc = PAIR_COLORS[(pnum - 1) % PAIR_COLORS.len()];
        let pos = rect.left_top() + Vec2::new(10.0, 10.0);
        p.circle_filled(pos, 9.0, PIXEL_INK);
        p.circle_filled(pos, 7.5, pc);
        p.text(
            pos,
            Align2::CENTER_CENTER,
            format!("{pnum}"),
            font_num(8.0),
            INK_PARCHMENT,
        );
    }

    // Enhancement badge (top-right, when not doomed)
    if !u.enhancements.is_empty() && !doomed {
        let epos = rect.right_top() + Vec2::new(-10.0, 10.0);
        p.circle_filled(epos, 7.0, PIXEL_INK);
        p.circle_filled(epos, 5.5, GOLD);
        p.text(epos, Align2::CENTER_CENTER, "★", font_body(9.0), PIXEL_INK);
    }

    // Forecast doomed badge (top-right)
    if doomed {
        let pos = rect.right_top() + Vec2::new(-14.0, 10.0);
        let dr = Rect::from_center_size(pos, Vec2::new(30.0, 14.0));
        p.rect_filled(dr, 3.0, PIXEL_INK);
        p.rect_stroke(dr, 3.0, Stroke::new(1.0, THREAT_RED), StrokeKind::Inside);
        p.text(dr.center(), Align2::CENTER_CENTER, "DIES", font_label(7.5), THREAT_RED);
    }

    // Hunters / Walker aim indicator
    if let Some(wn) = aims_walker {
        let ar = Rect::from_center_size(
            Pos2::new(rect.center().x, art_r.bottom() - 4.0),
            Vec2::new(92.0, 13.0),
        );
        p.rect_filled(ar, 2.0, Color32::from_black_alpha(200));
        p.text(
            ar.center(),
            Align2::CENTER_CENTER,
            format!("→ {wn}"),
            font_body(10.0),
            THREAT_RED,
        );
    } else if hunters > 0 {
        let hr = Rect::from_center_size(
            Pos2::new(rect.left() + 24.0, rect.bottom() - 12.0),
            Vec2::new(36.0, 15.0),
        );
        p.rect_filled(hr, 3.0, PIXEL_INK);
        p.text(
            hr.center(),
            Align2::CENTER_CENTER,
            format!("⚔ {hunters}"),
            font_label(8.5),
            AIM_GOLD,
        );
    }

    // Bottom P/T or Dark Walker Loyalty plate
    let plate = Rect::from_min_max(
        Pos2::new(rect.right() - 48.0, rect.bottom() - 21.0),
        Pos2::new(rect.right() - 3.0, rect.bottom() - 3.0),
    );
    p.rect_filled(plate, 3.0, PIXEL_INK);
    p.rect_stroke(
        plate,
        3.0,
        Stroke::new(1.2, if dark { Color32::from_rgb(0xd0, 0x70, 0xff) } else { BRASS }),
        StrokeKind::Inside,
    );
    let stat_text = if let Some(ds) = u.dark_spec.as_ref() {
        format!("L:{}/{}", u.hp, ds.ult.cost)
    } else {
        format!("{eff_atk}/{}", u.hp)
    };
    let stat_col = if !dark && u.hp < u.max_hp {
        THREAT_RED
    } else if dark {
        Color32::from_rgb(0xe8, 0xa8, 0xff)
    } else {
        GOLD
    };
    p.text(
        plate.center(),
        Align2::CENTER_CENTER,
        stat_text,
        font_num(8.0),
        stat_col,
    );

    // Optional unit ability chip button (bottom-left)
    if let Some((ab_name, cost, usable, picked, clicked_out)) = ability_chip {
        let chip_r = Rect::from_min_max(
            Pos2::new(rect.left() + 3.0, rect.bottom() - 21.0),
            Pos2::new(rect.right() - 51.0, rect.bottom() - 3.0),
        );
        let chip_resp = ui.interact(chip_r, Id::new(("unit_ab", &u.uid)), Sense::click());
        let cfill = if picked {
            Color32::from_rgb(0x6e, 0x52, 0x16)
        } else if usable {
            Color32::from_rgb(0x26, 0x4c, 0x2a)
        } else {
            Color32::from_rgb(0x24, 0x1a, 0x16)
        };
        let cstroke = if picked {
            AIM_GOLD
        } else if usable {
            READY_GREEN
        } else {
            NAV_BORDER
        };
        p.rect_filled(chip_r, 3.0, cfill);
        p.rect_stroke(chip_r, 3.0, Stroke::new(1.0, cstroke), StrokeKind::Inside);
        let short_lbl = if cost > 0 {
            format!("{cost}🔥")
        } else {
            ab_name.chars().take(6).collect()
        };
        p.text(
            chip_r.center(),
            Align2::CENTER_CENTER,
            short_lbl,
            font_label(8.0),
            if usable { INK_PARCHMENT } else { INK_MUTED },
        );
        if chip_resp
            .on_hover_text(format!("Ability: {ab_name} (Cost: {cost} Heat)"))
            .clicked()
        {
            *clicked_out = true;
        }
    }

    (rect, resp)
}

#[allow(clippy::too_many_arguments)]
fn paint_walker_card(
    ui: &mut Ui,
    art: &mut ArtCache,
    beat: u8,
    run: &RunState,
    w: &WalkerUnit,
    aimed: bool,
    threat: i32,
    selected_ability: Option<&(String, Option<usize>)>,
) -> (Rect, egui::Response, Option<usize>) {
    let size = Vec2::new(112.0, 124.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();

    let border = if aimed { THREAT_RED } else { AIM_GOLD };
    p.rect_filled(rect.translate(Vec2::new(2.0, 2.0)), 6.0, Color32::from_black_alpha(120));
    p.rect_filled(rect, 5.0, color_dark(w.color));
    p.rect_stroke(rect, 5.0, Stroke::new(2.4, border), StrokeKind::Inside);

    let mut name = w.name.clone();
    if name.chars().count() > 14 {
        name = name.chars().take(13).collect::<String>() + "…";
    }
    p.text(
        Pos2::new(rect.center().x, rect.top() + 10.0),
        Align2::CENTER_CENTER,
        name,
        font_body(12.0),
        GOLD,
    );

    let art_r = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 46.0), Vec2::splat(52.0));
    p.rect_filled(art_r.expand(1.5), 3.0, PIXEL_INK);
    art.paint_art(
        ui.ctx(),
        p,
        art_r,
        &format!("card:{}", w.card_id),
        beat,
        Color32::WHITE,
    );
    p.rect_stroke(art_r.expand(1.5), 3.0, Stroke::new(1.2, AIM_GOLD), StrokeKind::Outside);

    // Loyalty shield badge (top-right)
    let lpos = rect.right_top() + Vec2::new(-13.0, 14.0);
    p.circle_filled(lpos, 11.0, PIXEL_INK);
    p.circle_filled(lpos, 9.2, Color32::from_rgb(0x6e, 0x4c, 0x12));
    p.circle_stroke(lpos, 9.2, Stroke::new(1.2, AIM_GOLD));
    p.text(
        lpos,
        Align2::CENTER_CENTER,
        format!("{}", w.loyalty),
        font_num(8.5),
        GOLD,
    );

    if aimed {
        let tr = Rect::from_center_size(
            Pos2::new(rect.center().x, art_r.bottom() - 4.0),
            Vec2::new(72.0, 14.0),
        );
        p.rect_filled(tr, 3.0, PIXEL_INK);
        let txt = if threat > 0 {
            format!("⚔ -{threat}")
        } else {
            "Blocked".to_string()
        };
        p.text(tr.center(), Align2::CENTER_CENTER, txt, font_label(8.0), THREAT_RED);
    }

    // Quick loyalty ability buttons across bottom
    let mut clicked_loy: Option<usize> = None;
    if let Some(def) = walker_def_from_unit(w) {
        let count = def.loyalty_abilities.len().max(1);
        let btn_w = ((rect.width() - 8.0) / count as f32) - 2.0;
        for (idx, ab) in def.loyalty_abilities.iter().enumerate() {
            let prob = loyalty_problem(run, w, idx);
            let usable = prob.is_none();
            let picked = selected_ability.is_some_and(|(u, l)| u == &w.uid && *l == Some(idx));
            let bx = rect.left() + 4.0 + idx as f32 * (btn_w + 2.0);
            let br = Rect::from_min_size(Pos2::new(bx, rect.bottom() - 22.0), Vec2::new(btn_w, 18.0));
            let bresp = ui.interact(br, Id::new(("walker_loy_btn", &w.uid, idx)), Sense::click());
            let col = if ab.delta > 0 {
                READY_GREEN
            } else if ab.delta < 0 {
                THREAT_RED
            } else {
                GOLD
            };
            p.rect_filled(
                br,
                3.0,
                if picked {
                    Color32::from_rgb(0x6e, 0x52, 0x16)
                } else if usable {
                    col.gamma_multiply(0.32)
                } else {
                    Color32::from_rgb(0x24, 0x1a, 0x16)
                },
            );
            p.rect_stroke(
                br,
                3.0,
                Stroke::new(1.0, if picked { AIM_GOLD } else if usable { col } else { NAV_BORDER }),
                StrokeKind::Inside,
            );
            p.text(
                br.center(),
                Align2::CENTER_CENTER,
                signed_delta(ab.delta),
                font_num(8.0),
                if usable { INK_PARCHMENT } else { INK_MUTED },
            );
            let tip = match prob {
                Some(why) => format!("{} ({}): {}\n{}", ab.name, signed_delta(ab.delta), ab.rule, why),
                None => format!("{} ({}): {}", ab.name, signed_delta(ab.delta), ab.rule),
            };
            if bresp.on_hover_text(tip).clicked() {
                clicked_loy = Some(idx);
            }
        }
    }

    (rect, resp, clicked_loy)
}

fn why_no_block(blocker: &Unit, attacker: Option<&Unit>) -> String {
    if blocker.frozen > 0 {
        format!("{} is frozen and cannot block", blocker.name)
    } else if blocker.tapped {
        format!("{} is tapped and cannot block", blocker.name)
    } else if attacker.is_some_and(|a| a.kw.contains(&Keyword::Flying)) {
        "Need Flying or Reach to block a Flier!".to_string()
    } else {
        format!("{} cannot block that", blocker.name)
    }
}

fn why_no_attack(u: &Unit) -> String {
    if u.frozen > 0 {
        format!("{} is frozen", u.name)
    } else if u.sick {
        format!("{} just arrived and can attack next turn", u.name)
    } else if u.tapped {
        format!("{} has already acted", u.name)
    } else {
        format!("{} has no attack", u.name)
    }
}
