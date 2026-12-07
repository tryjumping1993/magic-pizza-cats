use eframe::egui::{
    self, Align, Align2, Color32, ComboBox, CornerRadius, Frame, Key, Layout, Margin, Pos2, Rect,
    RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::art::ArtCache;
use crate::engine::cards::{STARTER_DECKS, card_def};
use crate::engine::combat::{can_block_attacker, is_ready_attacker};
use crate::engine::deck::SavedDeck;
use crate::engine::duel::{
    DuelAction, DuelPhase, DuelView, DuelWinner, PublicCombatView,
};
use crate::engine::types::{
    EnchantUnit, MANA_COLORS, TargetKind, TargetRef, Unit, WalkerUnit,
};
use crate::net::duel_link::{DuelEvent, DuelRole, DuelSession, LobbyStatus};
use crate::platform;
use crate::ui::home::InspectTarget;
use crate::ui::theme::{
    AIM_GOLD, BG_PANEL, BG_SURFACE, BRASS, DIALOG_BG, DIALOG_BORDER, ERROR_PINK, GOLD, INK_MUTED,
    INK_PARCHMENT, INSTANT_BLUE, NAV_BORDER, PAIR_COLORS, PIXEL_INK, READY_GREEN, THREAT_RED,
    CardHighlight, board_theme_for, card_face_widget, color_dark, color_glow, color_hex, font_body,
    font_label, font_num, kw_glyph_name, paint_board_backdrop, paint_hp_bar, paint_mana_pip,
    pixel_button,
};

#[derive(Debug, Clone)]
pub struct PendingDuelAction {
    pub kind: String,
    pub uid: String,
    pub target_kind: TargetKind,
    pub ability_index: Option<usize>,
}

pub struct DuelUi {
    pub session: DuelSession,
    pub lobby_deck_id: String,
    pub join_code: String,
    pub lobby_status: LobbyStatus,
    pub lobby_message: String,
    pub copied_feedback: f64,
    pub view: Option<DuelView>,
    pub error: String,
    pub pending: Option<PendingDuelAction>,
    pub attackers: Vec<String>,
    pub attack_walker: Option<String>,
    pub blocker: Option<String>,
    pub show_abilities: bool,
}

impl Default for DuelUi {
    fn default() -> Self {
        Self::new()
    }
}

impl DuelUi {
    pub fn new() -> Self {
        let default_deck = STARTER_DECKS
            .first()
            .map(|d| d.id.to_string())
            .unwrap_or_default();
        Self {
            session: DuelSession::new(),
            lobby_deck_id: default_deck,
            join_code: String::new(),
            lobby_status: LobbyStatus::Idle,
            lobby_message: String::new(),
            copied_feedback: 0.0,
            view: None,
            error: String::new(),
            pending: None,
            attackers: Vec::new(),
            attack_walker: None,
            blocker: None,
            show_abilities: false,
        }
    }

    pub fn in_active_match(&self) -> bool {
        self.view.as_ref().is_some_and(|v| v.winner.is_none())
    }

    pub fn leave(&mut self) {
        self.session.close();
        self.view = None;
        self.lobby_status = LobbyStatus::Idle;
        self.lobby_message.clear();
        self.copied_feedback = 0.0;
        self.error.clear();
        self.pending = None;
        self.attackers.clear();
        self.attack_walker = None;
        self.blocker = None;
        self.show_abilities = false;
    }

    pub fn poll(&mut self) {
        for ev in self.session.poll() {
            match ev {
                DuelEvent::Status(status, message) => {
                    self.lobby_status = status;
                    self.lobby_message = message;
                    if status == LobbyStatus::Error
                        && self.view.as_ref().is_none_or(|v| v.winner.is_none())
                    {
                        self.view = None;
                    }
                }
                DuelEvent::View(next) => {
                    let phase_changed = self.view.as_ref().is_some_and(|prev| {
                        next.priority != prev.priority
                            || next.phase != prev.phase
                            || next.ply != prev.ply
                    });
                    if phase_changed {
                        self.pending = None;
                        self.attackers.clear();
                        self.attack_walker = None;
                        self.blocker = None;
                    } else {
                        let self_side = next.you;
                        let rival_side = 1 - self_side;
                        self.attackers.retain(|uid| {
                            next.players[self_side]
                                .board
                                .iter()
                                .any(|u| u.uid == *uid)
                        });
                        if let Some(w_uid) = &self.attack_walker {
                            if !next.players[rival_side]
                                .walkers
                                .iter()
                                .any(|w| w.uid == *w_uid)
                            {
                                self.attack_walker = None;
                            }
                        }
                    }
                    self.view = Some(next);
                    self.error.clear();
                }
                DuelEvent::Error(msg) => {
                    self.error = msg;
                }
            }
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        beat: u8,
        now: f64,
        saved_decks: &[SavedDeck],
        inspect_out: &mut Option<InspectTarget>,
    ) {
        self.ensure_valid_lobby_deck(saved_decks);
        if self.view.is_some() {
            self.show_board(ui, art, beat, inspect_out);
        } else {
            self.show_lobby(ui, now, saved_decks);
        }
    }

    fn ensure_valid_lobby_deck(&mut self, saved_decks: &[SavedDeck]) {
        let valid = STARTER_DECKS.iter().any(|d| d.id == self.lobby_deck_id)
            || saved_decks.iter().any(|d| d.id == self.lobby_deck_id);
        if !valid {
            if let Some(first) = STARTER_DECKS.first() {
                self.lobby_deck_id = first.id.to_string();
            }
        }
    }

    fn selected_deck(&self, saved_decks: &[SavedDeck]) -> Option<SavedDeck> {
        if let Some(saved) = saved_decks.iter().find(|d| d.id == self.lobby_deck_id) {
            return Some(saved.clone());
        }
        STARTER_DECKS
            .iter()
            .find(|d| d.id == self.lobby_deck_id)
            .or_else(|| STARTER_DECKS.first())
            .map(|starter| SavedDeck {
                id: starter.id.to_string(),
                name: starter.name.to_string(),
                cards: starter.cards.iter().map(|c| (*c).to_string()).collect(),
            })
    }

    fn show_lobby(&mut self, ui: &mut Ui, now: f64, saved_decks: &[SavedDeck]) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let max_w = ui.available_width().min(460.0);
                ui.vertical_centered(|ui| {
                    ui.set_max_width(max_w);
                    ui.add_space(16.0);
                    ui.label(RichText::new("Duel").font(font_num(20.0)).color(GOLD));
                    ui.add_space(14.0);

                    Frame::new()
                        .fill(BG_SURFACE)
                        .stroke(Stroke::new(2.0, DIALOG_BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(16))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                match self.lobby_status {
                                    LobbyStatus::Idle | LobbyStatus::Error => {
                                        self.show_lobby_idle(ui, saved_decks);
                                    }
                                    LobbyStatus::Starting | LobbyStatus::Joining => {
                                        let label = if self.lobby_status == LobbyStatus::Starting {
                                            "Opening room…"
                                        } else {
                                            "Joining room…"
                                        };
                                        ui.vertical_centered(|ui| {
                                            ui.add_space(10.0);
                                            ui.label(
                                                RichText::new(label)
                                                    .font(font_label(14.0))
                                                    .color(GOLD),
                                            );
                                            ui.add_space(14.0);
                                            if pixel_button(
                                                ui,
                                                "Cancel",
                                                Color32::from_rgb(0x46, 0x2a, 0x1b),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                self.leave();
                                            }
                                            ui.add_space(6.0);
                                        });
                                    }
                                    LobbyStatus::Waiting => {
                                        ui.vertical_centered(|ui| {
                                            ui.label(
                                                RichText::new("Room code")
                                                    .font(font_body(15.0))
                                                    .color(INK_MUTED),
                                            );
                                            ui.add_space(6.0);

                                            Frame::new()
                                                .fill(BG_PANEL)
                                                .stroke(Stroke::new(2.0, GOLD))
                                                .corner_radius(CornerRadius::same(6))
                                                .inner_margin(Margin::symmetric(16, 12))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new(&self.lobby_message)
                                                            .font(font_num(18.0))
                                                            .color(GOLD),
                                                    );
                                                });

                                            ui.add_space(10.0);
                                            let copy_label = if now < self.copied_feedback {
                                                "Copied"
                                            } else {
                                                "Copy"
                                            };
                                            if pixel_button(
                                                ui,
                                                copy_label,
                                                Color32::from_rgb(0x46, 0x73, 0x4e),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                if platform::copy_to_clipboard(&self.lobby_message)
                                                {
                                                    self.copied_feedback = now + 2.0;
                                                }
                                            }

                                            ui.add_space(12.0);
                                            ui.label(
                                                RichText::new("Waiting for rival…")
                                                    .font(font_body(15.5))
                                                    .color(INK_MUTED),
                                            );
                                            ui.add_space(12.0);
                                            if pixel_button(
                                                ui,
                                                "Cancel",
                                                Color32::from_rgb(0x46, 0x2a, 0x1b),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                self.leave();
                                            }
                                        });
                                    }
                                    LobbyStatus::Connected => {
                                        ui.vertical_centered(|ui| {
                                            ui.add_space(10.0);
                                            ui.label(
                                                RichText::new("Connected! Preparing match…")
                                                    .font(font_label(13.5))
                                                    .color(READY_GREEN),
                                            );
                                            ui.add_space(12.0);
                                            if pixel_button(
                                                ui,
                                                "Cancel",
                                                Color32::from_rgb(0x46, 0x2a, 0x1b),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                self.leave();
                                            }
                                        });
                                    }
                                }
                            });
                        });
                });
            });
    }

    fn show_lobby_idle(&mut self, ui: &mut Ui, saved_decks: &[SavedDeck]) {
        ui.label(RichText::new("Deck").font(font_label(12.5)).color(INK_MUTED));
        ui.add_space(4.0);

        let selected_name = saved_decks
            .iter()
            .find(|d| d.id == self.lobby_deck_id)
            .map(|d| d.name.as_str())
            .or_else(|| {
                STARTER_DECKS
                    .iter()
                    .find(|d| d.id == self.lobby_deck_id)
                    .map(|d| d.name)
            })
            .unwrap_or("Select deck");

        ComboBox::from_id_salt("mpc_duel_deck_pick")
            .width(ui.available_width())
            .selected_text(
                RichText::new(selected_name)
                    .font(font_body(15.5))
                    .color(INK_PARCHMENT),
            )
            .show_ui(ui, |ui| {
                for starter in STARTER_DECKS {
                    ui.selectable_value(
                        &mut self.lobby_deck_id,
                        starter.id.to_string(),
                        starter.name,
                    );
                }
                if !saved_decks.is_empty() {
                    ui.separator();
                    for deck in saved_decks {
                        ui.selectable_value(
                            &mut self.lobby_deck_id,
                            deck.id.clone(),
                            deck.name.as_str(),
                        );
                    }
                }
            });

        ui.add_space(12.0);

        if ui
            .add_sized(
                [ui.available_width(), 38.0],
                egui::Button::new(
                    RichText::new("Host game")
                        .font(font_label(14.0))
                        .color(INK_PARCHMENT),
                )
                .fill(Color32::from_rgb(0x77, 0x64, 0xba))
                .stroke(Stroke::new(1.5, GOLD.gamma_multiply(0.85)))
                .corner_radius(CornerRadius::same(5)),
            )
            .clicked()
        {
            if let Some(deck) = self.selected_deck(saved_decks) {
                self.session.open(DuelRole::Host, deck, "");
            }
        }

        ui.add_space(14.0);
        ui.separator();
        ui.add_space(10.0);

        ui.label(
            RichText::new("Join room")
                .font(font_label(12.5))
                .color(INK_MUTED),
        );
        ui.add_space(4.0);

        let mut submit_join = false;
        ui.horizontal(|ui| {
            let input_w = (ui.available_width() - 140.0).max(120.0);
            let resp = ui.add_sized(
                [input_w, 30.0],
                TextEdit::singleline(&mut self.join_code)
                    .char_limit(16)
                    .hint_text("XXXXX-XXXXX"),
            );
            if resp.changed() {
                self.join_code = self.join_code.to_ascii_uppercase();
            }
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                submit_join = true;
            }

            if pixel_button(ui, "Paste", Color32::from_rgb(0x46, 0x2a, 0x1b), true).clicked() {
                if let Some(clip) = platform::paste_from_clipboard() {
                    self.join_code = clip.trim().chars().take(16).collect::<String>().to_ascii_uppercase();
                }
            }

            let can_join = !self.join_code.trim().is_empty();
            if pixel_button(
                ui,
                "Join",
                Color32::from_rgb(0x46, 0x73, 0x4e),
                can_join,
            )
            .clicked()
            {
                submit_join = true;
            }
        });

        if submit_join && !self.join_code.trim().is_empty() {
            if let Some(deck) = self.selected_deck(saved_decks) {
                let code = self.join_code.clone();
                self.session.open(DuelRole::Guest, deck, &code);
            }
        }

        if !self.lobby_message.is_empty() {
            ui.add_space(10.0);
            Frame::new()
                .fill(Color32::from_rgb(0x46, 0x18, 0x16))
                .stroke(Stroke::new(1.2, ERROR_PINK.gamma_multiply(0.85)))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(
                        RichText::new(&self.lobby_message)
                            .font(font_body(14.5))
                            .color(ERROR_PINK),
                    );
                });
        }
    }

    fn show_board(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        beat: u8,
        inspect_out: &mut Option<InspectTarget>,
    ) {
        let Some(view) = self.view.clone() else {
            return;
        };

        // Match finished screen
        if let Some(winner) = view.winner {
            let (headline, accent) = match winner {
                DuelWinner::Draw => ("Draw", GOLD),
                DuelWinner::Side(s) if s == view.you => ("Victory", READY_GREEN),
                DuelWinner::Side(_) => ("Defeat", THREAT_RED),
            };
            let self_p = &view.players[view.you];
            let rival_p = &view.players[1 - view.you];

            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                Frame::new()
                    .fill(DIALOG_BG)
                    .stroke(Stroke::new(2.5, accent))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(24))
                    .show(ui, |ui| {
                        ui.set_min_width(260.0);
                        ui.vertical_centered(|ui| {
                            let (art_r, _) =
                                ui.allocate_exact_size(Vec2::splat(88.0), Sense::hover());
                            art.paint_art(
                                ui.ctx(),
                                ui.painter(),
                                art_r,
                                "hero:chef",
                                beat,
                                Color32::WHITE,
                            );
                            ui.add_space(10.0);
                            ui.label(RichText::new(headline).font(font_num(22.0)).color(accent));
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!(
                                    "You: ♥ {}   ·   Rival: ♥ {}",
                                    self_p.hp.max(0),
                                    rival_p.hp.max(0)
                                ))
                                .font(font_body(16.0))
                                .color(INK_PARCHMENT),
                            );
                            ui.add_space(16.0);
                            if pixel_button(
                                ui,
                                "Lobby",
                                Color32::from_rgb(0x77, 0x64, 0xba),
                                true,
                            )
                            .clicked()
                            {
                                self.leave();
                            }
                        });
                    });
            });
            return;
        }

        // Paint themed hearth backdrop behind the board
        let full_rect = ui.max_rect();
        paint_board_backdrop(ui.painter(), full_rect, board_theme_for(0, None));

        let self_side = view.you;
        let rival_side = 1 - self_side;

        ScrollArea::vertical()
            .id_salt("mpc_duel_board_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        // 1. Rival lane
                        self.show_player_lane(ui, art, beat, &view, rival_side, inspect_out);

                        ui.add_space(6.0);

                        // 2. Center status / stack / controls strip
                        self.show_center_strip(ui, &view);

                        ui.add_space(6.0);

                        // 3. Friendly lane
                        self.show_player_lane(ui, art, beat, &view, self_side, inspect_out);

                        ui.add_space(8.0);

                        // 4. Bottom hand & tools tray
                        self.show_tray(ui, art, beat, &view, inspect_out);
                    });
            });
    }

    fn show_player_lane(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        beat: u8,
        view: &DuelView,
        side: usize,
        inspect_out: &mut Option<InspectTarget>,
    ) {
        let p: &PublicCombatView = &view.players[side];
        let is_self = side == view.you;
        let mine = view.priority == view.you;
        let chef_targetable = !is_self
            && self
                .pending
                .as_ref()
                .is_some_and(|pend| pend.target_kind == TargetKind::AnyEnemy);

        let lane_stroke = if is_self {
            Color32::from_rgb(0x6d, 0x8a, 0x52)
        } else {
            Color32::from_rgb(0x8e, 0x48, 0x3b)
        };

        Frame::new()
            .fill(Color32::from_rgba_unmultiplied(0x18, 0x0e, 0x09, 200))
            .stroke(Stroke::new(1.5, lane_stroke))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());

                // Header bar
                ui.horizontal_wrapped(|ui| {
                    let chef_fill = if chef_targetable {
                        Color32::from_rgb(0x9a, 0x30, 0x24)
                    } else if is_self {
                        Color32::from_rgb(0x3a, 0x54, 0x32)
                    } else {
                        Color32::from_rgb(0x52, 0x2a, 0x24)
                    };
                    let chef_stroke = if chef_targetable {
                        Stroke::new(2.2, AIM_GOLD)
                    } else {
                        Stroke::new(1.2, BRASS)
                    };
                    let chef_label = if is_self { "You" } else { "Rival" };
                    let chef_btn = egui::Button::new(
                        RichText::new(chef_label)
                            .font(font_label(12.0))
                            .color(if chef_targetable { AIM_GOLD } else { INK_PARCHMENT }),
                    )
                    .fill(chef_fill)
                    .stroke(chef_stroke)
                    .corner_radius(CornerRadius::same(4));
                    if ui.add(chef_btn).clicked() && chef_targetable {
                        self.choose_target(TargetRef::Boss);
                    }

                    // HP bar
                    let (hp_r, _) = ui.allocate_exact_size(Vec2::new(86.0, 18.0), Sense::hover());
                    paint_hp_bar(
                        ui.painter(),
                        hp_r,
                        p.hp,
                        p.max_hp,
                        if is_self {
                            Color32::from_rgb(0x3a, 0xa8, 0x56)
                        } else {
                            Color32::from_rgb(0xc8, 0x3e, 0x32)
                        },
                        Some(&format!("♥ {}/{}", p.hp, p.max_hp)),
                    );

                    // Heat
                    ui.label(
                        RichText::new(format!("🔥 {}/{}", p.heat, p.max_heat))
                            .font(font_label(12.0))
                            .color(GOLD),
                    );

                    // Wild mana pip
                    let wild = p.mana.get("wild");
                    if wild > 0 {
                        ui.label(
                            RichText::new(format!("✦ {wild}"))
                                .font(font_label(11.5))
                                .color(GOLD),
                        );
                    }

                    // Colored mana pips
                    for c in MANA_COLORS {
                        let count = p.mana.get(c.as_str());
                        if count > 0 {
                            let (pip_r, _) =
                                ui.allocate_exact_size(Vec2::splat(11.0), Sense::hover());
                            paint_mana_pip(ui.painter(), pip_r.center(), 4.0, color_hex(c), true);
                            ui.label(
                                RichText::new(format!("{count}"))
                                    .font(font_num(9.5))
                                    .color(color_glow(c)),
                            );
                        }
                    }

                    // Coins
                    ui.label(
                        RichText::new(format!("🪙 {}", p.coins))
                            .font(font_label(11.5))
                            .color(AIM_GOLD),
                    );

                    // Hand & deck counts
                    ui.label(
                        RichText::new(format!(
                            "Hand {} · Deck {}",
                            p.hand_count, p.deck_count
                        ))
                        .font(font_body(13.5))
                        .color(INK_MUTED),
                    );
                });

                ui.add_space(6.0);

                // Creatures row
                if p.board.is_empty() {
                    ui.label(
                        RichText::new(if is_self {
                            "No cats on your skillet"
                        } else {
                            "No rival cats"
                        })
                        .font(font_body(13.5))
                        .color(INK_MUTED),
                    );
                } else {
                    ScrollArea::horizontal()
                        .id_salt(if is_self {
                            "mpc_duel_self_cats"
                        } else {
                            "mpc_duel_rival_cats"
                        })
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for unit in &p.board {
                                    let clicked = self.paint_cat_chip(ui, art, beat, view, side, unit);
                                    if clicked {
                                        self.handle_cat_click(view, side, unit, mine, inspect_out);
                                    }
                                }
                            });
                        });
                }

                // Walkers & Enchants row
                if !p.walkers.is_empty() || !p.enchants.is_empty() {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for w in &p.walkers {
                            let targeted = !is_self
                                && self.attack_walker.as_deref() == Some(w.uid.as_str());
                            if paint_walker_chip(ui, art, beat, w, targeted).clicked() {
                                *inspect_out = Some(InspectTarget {
                                    card_id: w.card_id.clone(),
                                    enhancements: Vec::new(),
                                    in_duel: true,
                                });
                            }
                        }
                        for e in &p.enchants {
                            if paint_enchant_chip(ui, art, beat, e).clicked() {
                                *inspect_out = Some(InspectTarget {
                                    card_id: e.card_id.clone(),
                                    enhancements: Vec::new(),
                                    in_duel: true,
                                });
                            }
                        }
                    });
                }
            });
    }

    fn paint_cat_chip(
        &self,
        ui: &mut Ui,
        art: &mut ArtCache,
        beat: u8,
        view: &DuelView,
        side: usize,
        unit: &Unit,
    ) -> bool {
        let is_self = side == view.you;
        let mine = view.priority == view.you;
        let chosen = self.attackers.contains(&unit.uid)
            || self.blocker.as_deref() == Some(unit.uid.as_str());

        let attack_pos = view.attacks.iter().position(|r| r.uid == unit.uid);
        let block_pos = view
            .attacks
            .iter()
            .position(|r| r.blocker.as_deref() == Some(unit.uid.as_str()));
        let attacker_row = attack_pos.map(|idx| &view.attacks[idx]);

        let aim_spell = self.pending.as_ref().is_some_and(|pend| {
            (pend.target_kind == TargetKind::FriendlyCreature && is_self)
                || (matches!(
                    pend.target_kind,
                    TargetKind::EnemyCreature | TargetKind::AnyEnemy
                ) && !is_self)
        });
        let can_receive_block = !is_self
            && view.phase == DuelPhase::Block
            && mine
            && attacker_row.is_some()
            && self.blocker.as_deref().is_some_and(|b_uid| {
                view.players[view.you]
                    .board
                    .iter()
                    .find(|u| u.uid == b_uid)
                    .is_some_and(|blk| can_block_attacker(unit, blk))
            });
        let ready_action = is_self
            && self.pending.is_none()
            && ((view.may_attack && is_ready_attacker(unit))
                || (view.phase == DuelPhase::Block && mine && !unit.tapped && unit.frozen <= 0));

        let pair_color = attack_pos
            .filter(|&idx| view.attacks[idx].blocker.is_some())
            .or(block_pos)
            .map(|idx| PAIR_COLORS[idx % PAIR_COLORS.len()]);

        let status = if let Some(row) = attacker_row {
            if row.blocker.is_some() {
                "Blocked"
            } else {
                "Attacking"
            }
        } else if block_pos.is_some() {
            "Blocking"
        } else if unit.frozen > 0 {
            "Frozen"
        } else if unit.tapped {
            "Tapped"
        } else if unit.sick {
            "New"
        } else {
            ""
        };

        let size = Vec2::new(104.0, 114.0);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let base = color_hex(unit.color);
            let dark = color_dark(unit.color);

            let (border_col, border_w) = if chosen {
                (AIM_GOLD, 3.0)
            } else if aim_spell || can_receive_block {
                (THREAT_RED, 3.0)
            } else if ready_action {
                (READY_GREEN, 2.2)
            } else if resp.hovered() {
                (GOLD, 2.0)
            } else {
                (base.gamma_multiply(0.85), 1.6)
            };

            let tint = if unit.tapped || unit.frozen > 0 {
                Color32::from_gray(175)
            } else {
                Color32::WHITE
            };

            p.rect_filled(
                rect.translate(Vec2::new(2.0, 2.0)),
                5.0,
                Color32::from_black_alpha(120),
            );
            p.rect_filled(rect, 5.0, dark);
            p.rect_stroke(rect, 5.0, Stroke::new(border_w, border_col), StrokeKind::Inside);

            // Art box
            let art_r = Rect::from_center_size(
                Pos2::new(rect.center().x, rect.top() + 34.0),
                Vec2::splat(52.0),
            );
            p.rect_filled(art_r.expand(1.5), 3.0, PIXEL_INK);
            if let Some(cid) = unit.card_id.as_deref() {
                art.paint_art(ui.ctx(), p, art_r, &format!("card:{cid}"), beat, tint);
            } else if let Some(sp) = unit.sprite.as_deref() {
                art.paint_art(ui.ctx(), p, art_r, &format!("foe:{sp}"), beat, tint);
            } else {
                p.text(
                    art_r.center(),
                    Align2::CENTER_CENTER,
                    &unit.icon,
                    font_body(24.0),
                    INK_PARCHMENT,
                );
            }

            // Pairing badge (top-left)
            if let Some(pc) = pair_color {
                let c = rect.left_top() + Vec2::new(11.0, 11.0);
                p.circle_filled(c, 7.0, PIXEL_INK);
                p.circle_filled(c, 5.2, pc);
            }

            // Name
            let mut name = unit.name.clone();
            if name.chars().count() > 13 {
                name = name.chars().take(12).collect::<String>() + "…";
            }
            p.text(
                Pos2::new(rect.center().x, art_r.bottom() + 9.0),
                Align2::CENTER_CENTER,
                name,
                font_body(12.5),
                INK_PARCHMENT,
            );

            // Keyword glyphs (left of bottom row)
            let mut kx = rect.left() + 5.0;
            for kw in unit.kw.iter().take(3) {
                let tex = art.ui_icon(ui.ctx(), kw_glyph_name(*kw));
                let kr = Rect::from_min_size(Pos2::new(kx, rect.bottom() - 20.0), Vec2::splat(13.0));
                p.image(
                    tex.id(),
                    kr,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    tint,
                );
                kx += 14.0;
            }

            // ATK/HP plate (bottom-right)
            let plate = Rect::from_min_max(
                Pos2::new(rect.right() - 44.0, rect.bottom() - 21.0),
                Pos2::new(rect.right() - 4.0, rect.bottom() - 4.0),
            );
            p.rect_filled(plate, 3.0, PIXEL_INK);
            p.rect_stroke(plate, 3.0, Stroke::new(1.0, BRASS), StrokeKind::Inside);
            p.text(
                plate.center(),
                Align2::CENTER_CENTER,
                format!("{}/{}", unit.atk, unit.hp),
                font_num(8.5),
                if unit.hp < unit.max_hp {
                    THREAT_RED
                } else {
                    GOLD
                },
            );

            // Status strip
            if !status.is_empty() {
                let badge = Rect::from_min_max(
                    Pos2::new(rect.left() + 4.0, art_r.bottom() + 18.0),
                    Pos2::new(rect.right() - 4.0, rect.bottom() - 23.0),
                );
                let col = match status {
                    "Attacking" => THREAT_RED,
                    "Blocking" | "Blocked" => INSTANT_BLUE,
                    "Frozen" => Color32::from_rgb(0x7d, 0xd3, 0xfc),
                    _ => INK_MUTED,
                };
                p.text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    status,
                    font_label(8.5),
                    col,
                );
            }
        }

        resp.clicked()
    }

    fn handle_cat_click(
        &mut self,
        view: &DuelView,
        side: usize,
        unit: &Unit,
        mine: bool,
        inspect_out: &mut Option<InspectTarget>,
    ) {
        let is_self = side == view.you;

        if let Some(pend) = self.pending.as_ref() {
            if is_self && pend.target_kind == TargetKind::FriendlyCreature {
                self.choose_target(TargetRef::FriendlyCreature {
                    uid: unit.uid.clone(),
                });
                return;
            }
            if !is_self
                && matches!(
                    pend.target_kind,
                    TargetKind::EnemyCreature | TargetKind::AnyEnemy
                )
            {
                self.choose_target(TargetRef::EnemyCreature {
                    uid: unit.uid.clone(),
                });
                return;
            }
            return;
        }

        if view.phase == DuelPhase::Block && mine {
            if is_self && !unit.tapped && unit.frozen <= 0 {
                if self.blocker.as_deref() == Some(unit.uid.as_str()) {
                    self.blocker = None;
                } else {
                    self.blocker = Some(unit.uid.clone());
                }
                return;
            }
            if !is_self && view.attacks.iter().any(|r| r.uid == unit.uid) {
                let chosen_blocker = self.blocker.take();
                self.submit(DuelAction::Block {
                    attacker: unit.uid.clone(),
                    blocker: chosen_blocker,
                });
                return;
            }
        } else if is_self && view.may_attack && is_ready_attacker(unit) {
            if let Some(pos) = self.attackers.iter().position(|id| id == &unit.uid) {
                self.attackers.remove(pos);
            } else {
                self.attackers.push(unit.uid.clone());
            }
            return;
        }

        if let Some(cid) = unit.card_id.as_deref() {
            *inspect_out = Some(InspectTarget {
                card_id: cid.to_string(),
                enhancements: unit.enhancements.clone(),
                in_duel: true,
            });
        }
    }

    fn show_center_strip(&mut self, ui: &mut Ui, view: &DuelView) {
        let self_side = view.you;
        let rival_side = 1 - self_side;
        let mine = view.priority == self_side;

        let caption = match view.phase {
            DuelPhase::Block => {
                if mine {
                    "Blockers"
                } else {
                    "Rival blocking"
                }
            }
            DuelPhase::Damage => "Damage step",
            DuelPhase::Main | DuelPhase::Over => {
                if !view.stack.is_empty() {
                    if mine {
                        "Your priority"
                    } else {
                        "Rival priority"
                    }
                } else if view.turn == self_side {
                    "Your turn"
                } else {
                    "Rival turn"
                }
            }
        };

        let attacking = view.may_attack && !self.attackers.is_empty();
        let can_pass = mine && (!view.stack.is_empty() || view.phase == DuelPhase::Damage);
        let can_end = mine
            && view.turn == self_side
            && view.phase == DuelPhase::Main
            && view.stack.is_empty();

        Frame::new()
            .fill(Color32::from_rgba_unmultiplied(0x28, 0x18, 0x11, 225))
            .stroke(Stroke::new(
                1.5,
                if mine { GOLD } else { NAV_BORDER },
            ))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    // Turn / Priority / Phase status
                    ui.label(
                        RichText::new(caption)
                            .font(font_label(13.0))
                            .color(if mine { GOLD } else { INK_MUTED }),
                    );
                    ui.label(
                        RichText::new(format!("Turn {}", view.ply))
                            .font(font_body(13.5))
                            .color(INK_MUTED),
                    );

                    // Stack pills
                    if !view.stack.is_empty() {
                        ui.label(RichText::new("Stack:").font(font_label(11.0)).color(INSTANT_BLUE));
                        for item in &view.stack {
                            let name = card_def(&item.id).map(|d| d.name).unwrap_or(&item.id);
                            let who = if item.owner == self_side { "You" } else { "Rival" };
                            Frame::new()
                                .fill(BG_PANEL)
                                .stroke(Stroke::new(1.2, INSTANT_BLUE))
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!("{name} ({who})"))
                                            .font(font_body(13.0))
                                            .color(INK_PARCHMENT),
                                    );
                                });
                        }
                    }

                    // Rival Walker attack-target ComboBox when attacking
                    let rival_walkers = &view.players[rival_side].walkers;
                    if attacking && !rival_walkers.is_empty() {
                        let target_label = self
                            .attack_walker
                            .as_deref()
                            .and_then(|uid| rival_walkers.iter().find(|w| w.uid == uid))
                            .map(|w| w.name.as_str())
                            .unwrap_or("Rival chef");
                        ComboBox::from_id_salt("mpc_duel_attack_target")
                            .selected_text(
                                RichText::new(format!("Target: {target_label}"))
                                    .font(font_body(14.0))
                                    .color(AIM_GOLD),
                            )
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.attack_walker, None, "Rival chef");
                                for w in rival_walkers {
                                    ui.selectable_value(
                                        &mut self.attack_walker,
                                        Some(w.uid.clone()),
                                        format!("{} (◆ {})", w.name, w.loyalty),
                                    );
                                }
                            });
                    }

                    // Contextual primary action buttons
                    if let Some(pend) = &self.pending {
                        let prompt = match pend.target_kind {
                            TargetKind::FriendlyCreature => "Pick a friendly cat",
                            TargetKind::EnemyCreature => "Pick an enemy cat",
                            TargetKind::AnyEnemy => "Pick Rival chef or enemy cat",
                            TargetKind::None | TargetKind::StackSpell => "Select target",
                        };
                        ui.label(
                            RichText::new(prompt)
                                .font(font_label(11.5))
                                .color(AIM_GOLD),
                        );
                        if pixel_button(ui, "Cancel", Color32::from_rgb(0x46, 0x2a, 0x1b), true)
                            .clicked()
                        {
                            self.pending = None;
                        }
                    } else if attacking {
                        let label = format!("Attack ({})", self.attackers.len());
                        if pixel_button(ui, &label, Color32::from_rgb(0xb7, 0x56, 0x37), true)
                            .clicked()
                        {
                            let uids = std::mem::take(&mut self.attackers);
                            let walker = self.attack_walker.take();
                            self.submit(DuelAction::Attack { uids, walker });
                        }
                    } else if mine && view.phase == DuelPhase::Block {
                        if pixel_button(
                            ui,
                            "Confirm blocks",
                            Color32::from_rgb(0x46, 0x73, 0x4e),
                            true,
                        )
                        .clicked()
                        {
                            self.blocker = None;
                            self.submit(DuelAction::Lock);
                        }
                    } else if can_pass {
                        let label = if view.stack.is_empty() {
                            "Damage"
                        } else {
                            "Pass"
                        };
                        if pixel_button(ui, label, Color32::from_rgb(0x77, 0x64, 0xba), true)
                            .clicked()
                        {
                            self.submit(DuelAction::Pass);
                        }
                    } else if can_end {
                        if pixel_button(ui, "End turn", Color32::from_rgb(0xb7, 0x56, 0x37), true)
                            .clicked()
                        {
                            self.submit(DuelAction::End);
                        }
                    }

                    if pixel_button(ui, "Resign", Color32::from_rgb(0x5a, 0x20, 0x1c), true)
                        .clicked()
                    {
                        self.submit(DuelAction::Resign);
                    }

                    if !self.error.is_empty() {
                        ui.label(
                            RichText::new(&self.error)
                                .font(font_body(14.0))
                                .color(ERROR_PINK),
                        );
                    }
                });
            });
    }

    fn show_tray(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        beat: u8,
        view: &DuelView,
        inspect_out: &mut Option<InspectTarget>,
    ) {
        Frame::new()
            .fill(Color32::from_rgba_unmultiplied(0x16, 0x0d, 0x09, 225))
            .stroke(Stroke::new(1.5, NAV_BORDER))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());

                // Tools row
                ui.horizontal_wrapped(|ui| {
                    if pixel_button(
                        ui,
                        "🪙 3 · Draw",
                        Color32::from_rgb(0x6b, 0x4d, 0x22),
                        view.may_draw,
                    )
                    .clicked()
                    {
                        self.submit(DuelAction::Draw);
                    }

                    if !view.abilities.is_empty() {
                        let ab_fill = if self.show_abilities {
                            Color32::from_rgb(0x77, 0x64, 0xba)
                        } else {
                            Color32::from_rgb(0x46, 0x2a, 0x1b)
                        };
                        let label = format!("Abilities ({})", view.abilities.len());
                        if pixel_button(ui, &label, ab_fill, true).clicked() {
                            self.show_abilities = !self.show_abilities;
                        }
                    }
                });

                // Collapsible abilities list
                if self.show_abilities && !view.abilities.is_empty() {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for ab in &view.abilities {
                            let suffix = if let Some(d) = ab.delta {
                                if d >= 0 {
                                    format!(" +{d}")
                                } else {
                                    format!(" {d}")
                                }
                            } else if let Some(c) = ab.cost.filter(|&c| c > 0) {
                                format!(" · {c}🔥")
                            } else {
                                String::new()
                            };
                            let text = format!("{} · {}{suffix}", ab.who, ab.name);
                            if pixel_button(
                                ui,
                                &text,
                                Color32::from_rgb(0x3a, 0x2a, 0x48),
                                ab.legal,
                            )
                            .clicked()
                            {
                                self.aim("ability", ab.uid.clone(), ab.target, ab.index);
                            }
                        }
                    });
                }

                ui.add_space(6.0);

                // Horizontal scrollable hand
                if view.hand.is_empty() {
                    ui.label(
                        RichText::new("Hand is empty")
                            .font(font_body(14.0))
                            .color(INK_MUTED),
                    );
                } else {
                    let card_size = Vec2::new(112.0, 152.0);
                    ScrollArea::horizontal()
                        .id_salt("mpc_duel_hand_scroll")
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                for card in &view.hand {
                                    let Some(def) = card_def(&card.id) else {
                                        continue;
                                    };
                                    let is_selected = self
                                        .pending
                                        .as_ref()
                                        .is_some_and(|p| p.uid == card.uid);
                                    let highlight = if is_selected {
                                        CardHighlight::Selected
                                    } else if card.legal && def.instant {
                                        CardHighlight::Instant
                                    } else if card.legal {
                                        CardHighlight::Playable
                                    } else {
                                        CardHighlight::Dimmed
                                    };

                                    ui.vertical(|ui| {
                                        ui.set_width(card_size.x);
                                        let resp = card_face_widget(
                                            ui,
                                            art,
                                            beat,
                                            def,
                                            None,
                                            &card.enhancements,
                                            card_size,
                                            highlight,
                                            false,
                                        );

                                        // Reflect effective cost if discounted or modified
                                        if card.cost != def.cost {
                                            if let Some(eff_cost) = card.cost {
                                                let gem = resp.rect.left_top() + Vec2::new(12.0, 12.0);
                                                let painter = ui.painter();
                                                painter.circle_filled(gem, 10.5, PIXEL_INK);
                                                painter.circle_filled(gem, 8.8, READY_GREEN.gamma_multiply(0.75));
                                                painter.text(
                                                    gem + Vec2::new(0.0, 0.5),
                                                    Align2::CENTER_CENTER,
                                                    format!("{eff_cost}"),
                                                    font_num(9.0),
                                                    PIXEL_INK,
                                                );
                                            }
                                        }

                                        if resp.clicked() {
                                            if card.legal {
                                                self.aim("play", card.uid.clone(), def.target, None);
                                            } else {
                                                *inspect_out = Some(InspectTarget {
                                                    card_id: card.id.clone(),
                                                    enhancements: card.enhancements.clone(),
                                                    in_duel: true,
                                                });
                                            }
                                        }

                                        ui.add_space(3.0);
                                        if ui
                                            .add_sized(
                                                [card_size.x, 20.0],
                                                egui::Button::new(
                                                    RichText::new("i  Inspect")
                                                        .font(font_label(9.5))
                                                        .color(INK_MUTED),
                                                )
                                                .fill(BG_SURFACE)
                                                .stroke(Stroke::new(1.0, NAV_BORDER))
                                                .corner_radius(CornerRadius::same(3)),
                                            )
                                            .clicked()
                                        {
                                            *inspect_out = Some(InspectTarget {
                                                card_id: card.id.clone(),
                                                enhancements: card.enhancements.clone(),
                                                in_duel: true,
                                            });
                                        }
                                    });
                                }
                            });
                        });
                }
            });
    }

    fn submit(&mut self, action: DuelAction) {
        self.error.clear();
        self.session.submit(action);
    }

    fn aim(&mut self, kind: &str, uid: String, target: TargetKind, ability_index: Option<usize>) {
        if matches!(target, TargetKind::None | TargetKind::StackSpell) {
            let action = if kind == "ability" {
                DuelAction::Ability {
                    uid,
                    index: ability_index,
                    target: None,
                }
            } else {
                DuelAction::Play { uid, target: None }
            };
            self.pending = None;
            self.submit(action);
            return;
        }
        self.pending = Some(PendingDuelAction {
            kind: kind.to_string(),
            uid,
            target_kind: target,
            ability_index,
        });
        self.attackers.clear();
    }

    fn choose_target(&mut self, target: TargetRef) {
        let Some(req) = self.pending.take() else {
            return;
        };
        let action = if req.kind == "ability" {
            DuelAction::Ability {
                uid: req.uid,
                index: req.ability_index,
                target: Some(target),
            }
        } else {
            DuelAction::Play {
                uid: req.uid,
                target: Some(target),
            }
        };
        self.submit(action);
    }
}

fn paint_walker_chip(
    ui: &mut Ui,
    art: &mut ArtCache,
    beat: u8,
    w: &WalkerUnit,
    targeted: bool,
) -> egui::Response {
    let size = Vec2::new(124.0, 44.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let border = if targeted {
            THREAT_RED
        } else if resp.hovered() {
            GOLD
        } else {
            AIM_GOLD.gamma_multiply(0.8)
        };
        p.rect_filled(rect, 5.0, color_dark(w.color));
        p.rect_stroke(rect, 5.0, Stroke::new(if targeted { 2.5 } else { 1.5 }, border), StrokeKind::Inside);

        let art_r = Rect::from_min_size(rect.min + Vec2::new(5.0, 5.0), Vec2::splat(34.0));
        p.rect_filled(art_r.expand(1.0), 3.0, PIXEL_INK);
        art.paint_art(ui.ctx(), p, art_r, &format!("card:{}", w.card_id), beat, Color32::WHITE);

        p.text(
            Pos2::new(art_r.right() + 7.0, rect.top() + 14.0),
            Align2::LEFT_CENTER,
            &w.name,
            font_body(13.0),
            INK_PARCHMENT,
        );
        p.text(
            Pos2::new(art_r.right() + 7.0, rect.bottom() - 12.0),
            Align2::LEFT_CENTER,
            format!("◆ {}", w.loyalty),
            font_num(9.5),
            AIM_GOLD,
        );
    }
    resp
}

fn paint_enchant_chip(
    ui: &mut Ui,
    art: &mut ArtCache,
    beat: u8,
    e: &EnchantUnit,
) -> egui::Response {
    let size = Vec2::new(124.0, 44.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let border = if resp.hovered() {
            GOLD
        } else {
            color_hex(e.color).gamma_multiply(0.85)
        };
        p.rect_filled(rect, 5.0, color_dark(e.color));
        p.rect_stroke(rect, 5.0, Stroke::new(1.5, border), StrokeKind::Inside);

        let art_r = Rect::from_min_size(rect.min + Vec2::new(5.0, 5.0), Vec2::splat(34.0));
        p.rect_filled(art_r.expand(1.0), 3.0, PIXEL_INK);
        art.paint_art(ui.ctx(), p, art_r, &format!("card:{}", e.card_id), beat, Color32::WHITE);

        let mut name = e.name.clone();
        if name.chars().count() > 11 {
            name = name.chars().take(10).collect::<String>() + "…";
        }
        p.text(
            Pos2::new(art_r.right() + 7.0, rect.top() + 14.0),
            Align2::LEFT_CENTER,
            name,
            font_body(12.5),
            INK_PARCHMENT,
        );
        if e.counters > 0 {
            p.text(
                Pos2::new(art_r.right() + 7.0, rect.bottom() - 12.0),
                Align2::LEFT_CENTER,
                format!("★ {}", e.counters),
                font_num(9.0),
                GOLD,
            );
        }
    }
    resp
}
