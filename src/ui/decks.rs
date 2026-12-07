use std::fmt::Write as _;

use eframe::egui::{
    self, Align, Color32, ComboBox, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea,
    Sense, Stroke, TextEdit, Ui, Vec2,
};
use rand::RngCore;

use crate::art::ArtCache;
use crate::engine::cards::{CARD_DEFS, STARTER_DECKS, card_def};
use crate::engine::deck::{
    DECK_SIZE, MAX_DECKS, MAX_PANTRY, MIN_PANTRY, SavedDeck, copy_limit, decorate_deck,
    validate_saved_deck,
};
use crate::engine::types::{CardDef, CardKind, Color, MANA_COLORS};
use crate::ui::home::InspectTarget;
use crate::ui::theme::{
    AIM_GOLD, BG_PANEL, BG_SURFACE, BRASS, ERROR_PINK, GOLD, INK_MUTED, INK_PARCHMENT, NAV_BORDER,
    READY_GREEN, CardHighlight, card_face_widget, color_glow, color_hex, color_label, font_body,
    font_label, font_num, paint_mana_pip, pixel_button,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftTab {
    Collection,
    Deck,
}

pub struct DecksUi {
    pub draft: Option<SavedDeck>,
    pub is_new: bool,
    pub draft_tab: DraftTab,
    pub search: String,
    pub color_filter: Option<Color>,
    pub starter_pick: usize,
    pub error: String,
    pub confirm_delete: Option<String>,
}

impl Default for DecksUi {
    fn default() -> Self {
        Self::new()
    }
}

impl DecksUi {
    pub fn new() -> Self {
        Self {
            draft: None,
            is_new: false,
            draft_tab: DraftTab::Collection,
            search: String::new(),
            color_filter: None,
            starter_pick: 0,
            error: String::new(),
            confirm_delete: None,
        }
    }

    pub fn handle_back(&mut self) -> bool {
        if self.confirm_delete.is_some() {
            self.confirm_delete = None;
            return true;
        }
        if self.draft.is_some() {
            self.draft = None;
            self.error.clear();
            return true;
        }
        false
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        beat: u8,
        saved_decks: &mut Vec<SavedDeck>,
        inspect_out: &mut Option<InspectTarget>,
    ) -> bool {
        if self.draft.is_some() {
            self.show_editor(ui, art, beat, saved_decks, inspect_out)
        } else {
            self.show_list(ui, saved_decks)
        }
    }

    fn show_list(&mut self, ui: &mut Ui, saved_decks: &mut Vec<SavedDeck>) -> bool {
        let mut modified = false;

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let max_w = ui.available_width().min(680.0);
                ui.vertical_centered(|ui| {
                    ui.set_max_width(max_w);
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                        ui.add_space(6.0);
                        ui.label(RichText::new("Decks").font(font_num(18.0)).color(GOLD));
                        ui.add_space(10.0);

                        // Action bar: New deck + Starter copy
                        Frame::new()
                            .fill(BG_SURFACE)
                            .stroke(Stroke::new(1.5, NAV_BORDER))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    if pixel_button(
                                        ui,
                                        "New deck",
                                        Color32::from_rgb(0x46, 0x73, 0x4e),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        if saved_decks.len() >= MAX_DECKS {
                                            self.error = "Deck library is full".to_string();
                                        } else {
                                            self.start_draft(
                                                SavedDeck {
                                                    id: generate_deck_id(),
                                                    name: String::new(),
                                                    cards: Vec::new(),
                                                },
                                                true,
                                            );
                                        }
                                    }

                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new("Starter")
                                            .font(font_body(15.0))
                                            .color(INK_MUTED),
                                    );

                                    if !STARTER_DECKS.is_empty() {
                                        if self.starter_pick >= STARTER_DECKS.len() {
                                            self.starter_pick = 0;
                                        }
                                        let picked = &STARTER_DECKS[self.starter_pick];
                                        ComboBox::from_id_salt("mpc_starter_copy_select")
                                            .selected_text(
                                                RichText::new(picked.name)
                                                    .font(font_body(15.0))
                                                    .color(INK_PARCHMENT),
                                            )
                                            .show_ui(ui, |ui| {
                                                for (i, starter) in
                                                    STARTER_DECKS.iter().enumerate()
                                                {
                                                    ui.selectable_value(
                                                        &mut self.starter_pick,
                                                        i,
                                                        starter.name,
                                                    );
                                                }
                                            });

                                        if pixel_button(
                                            ui,
                                            "Copy",
                                            Color32::from_rgb(0x46, 0x2a, 0x1b),
                                            true,
                                        )
                                        .clicked()
                                        {
                                            if saved_decks.len() >= MAX_DECKS {
                                                self.error = "Deck library is full".to_string();
                                            } else {
                                                let starter = &STARTER_DECKS[self.starter_pick];
                                                let prefix: String =
                                                    starter.name.chars().take(25).collect();
                                                let copy_deck = SavedDeck {
                                                    id: generate_deck_id(),
                                                    name: format!("{prefix} Copy"),
                                                    cards: starter
                                                        .cards
                                                        .iter()
                                                        .map(|id| (*id).to_string())
                                                        .collect(),
                                                };
                                                self.start_draft(copy_deck, true);
                                            }
                                        }
                                    }
                                });
                            });

                        if !self.error.is_empty() {
                            ui.add_space(6.0);
                            error_banner(ui, &self.error);
                        }

                        ui.add_space(10.0);

                        if saved_decks.is_empty() {
                            Frame::new()
                                .fill(BG_PANEL)
                                .stroke(Stroke::new(1.0, NAV_BORDER))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(14, 24))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            RichText::new("No saved decks")
                                                .font(font_body(16.0))
                                                .color(INK_MUTED),
                                        );
                                    });
                                });
                        } else {
                            let mut to_edit: Option<SavedDeck> = None;
                            let mut to_delete: Option<String> = None;

                            for deck in saved_decks.iter() {
                                let decorated = decorate_deck(deck);
                                let confirming =
                                    self.confirm_delete.as_deref() == Some(deck.id.as_str());

                                Frame::new()
                                    .fill(BG_SURFACE)
                                    .stroke(Stroke::new(1.5, NAV_BORDER))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::symmetric(10, 8))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            // Main edit row button
                                            let edit_w = (ui.available_width()
                                                - if confirming { 188.0 } else { 88.0 })
                                            .max(120.0);
                                            let edit_resp = ui.allocate_ui_with_layout(
                                                Vec2::new(edit_w, 34.0),
                                                Layout::left_to_right(Align::Center),
                                                |ui| {
                                                    let (rect, resp) = ui.allocate_exact_size(
                                                        Vec2::new(edit_w, 34.0),
                                                        Sense::click(),
                                                    );
                                                    let fill = if resp.hovered() {
                                                        Color32::from_rgb(0x4b, 0x2e, 0x1e)
                                                    } else {
                                                        Color32::from_rgb(0x36, 0x21, 0x16)
                                                    };
                                                    let stroke = if resp.hovered() {
                                                        Stroke::new(1.5, GOLD)
                                                    } else {
                                                        Stroke::new(1.0, BRASS.gamma_multiply(0.75))
                                                    };
                                                    let p = ui.painter();
                                                    p.rect_filled(rect, 4.0, fill);
                                                    p.rect_stroke(
                                                        rect,
                                                        4.0,
                                                        stroke,
                                                        egui::StrokeKind::Inside,
                                                    );

                                                    // Colored faction dots on left
                                                    let mut x = rect.left() + 12.0;
                                                    for &col in decorated.colors.iter().take(5) {
                                                        paint_mana_pip(
                                                            p,
                                                            egui::Pos2::new(x, rect.center().y),
                                                            4.2,
                                                            color_hex(col),
                                                            true,
                                                        );
                                                        x += 12.0;
                                                    }
                                                    if !decorated.colors.is_empty() {
                                                        x += 4.0;
                                                    }

                                                    // Deck name
                                                    p.text(
                                                        egui::Pos2::new(x, rect.center().y),
                                                        egui::Align2::LEFT_CENTER,
                                                        &decorated.name,
                                                        font_label(13.0),
                                                        INK_PARCHMENT,
                                                    );

                                                    // Card count badge on right
                                                    p.text(
                                                        egui::Pos2::new(
                                                            rect.right() - 10.0,
                                                            rect.center().y,
                                                        ),
                                                        egui::Align2::RIGHT_CENTER,
                                                        format!(
                                                            "{}/{}",
                                                            deck.cards.len(),
                                                            DECK_SIZE
                                                        ),
                                                        font_num(9.0),
                                                        INK_MUTED,
                                                    );

                                                    resp
                                                },
                                            );

                                            if edit_resp.inner.clicked() {
                                                to_edit = Some(deck.clone());
                                            }

                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if confirming {
                                                        if pixel_button(
                                                            ui,
                                                            "Cancel",
                                                            Color32::from_rgb(0x46, 0x2a, 0x1b),
                                                            true,
                                                        )
                                                        .clicked()
                                                        {
                                                            self.confirm_delete = None;
                                                        }
                                                        if pixel_button(
                                                            ui,
                                                            "Delete",
                                                            Color32::from_rgb(0x9a, 0x2c, 0x24),
                                                            true,
                                                        )
                                                        .clicked()
                                                        {
                                                            to_delete = Some(deck.id.clone());
                                                        }
                                                        ui.label(
                                                            RichText::new("Sure?")
                                                                .font(font_body(14.0))
                                                                .color(ERROR_PINK),
                                                        );
                                                    } else if pixel_button(
                                                        ui,
                                                        "Delete",
                                                        Color32::from_rgb(0x46, 0x2a, 0x1b),
                                                        true,
                                                    )
                                                    .clicked()
                                                    {
                                                        self.confirm_delete = Some(deck.id.clone());
                                                        self.error.clear();
                                                    }
                                                },
                                            );
                                        });
                                    });
                                ui.add_space(6.0);
                            }

                            if let Some(deck) = to_edit {
                                self.start_draft(deck, false);
                            } else if let Some(del_id) = to_delete {
                                saved_decks.retain(|d| d.id != del_id);
                                self.confirm_delete = None;
                                self.error.clear();
                                modified = true;
                            }
                        }

                        ui.add_space(12.0);
                    });
                });
            });

        modified
    }

    fn show_editor(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        beat: u8,
        saved_decks: &mut Vec<SavedDeck>,
        inspect_out: &mut Option<InspectTarget>,
    ) -> bool {
        let mut modified = false;
        let mut close_draft = false;
        let mut try_save = false;

        // Top controls (fixed above scrollable catalog)
        if let Some(draft) = self.draft.as_mut() {
            // Header row: Deck builder + Done
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Deck builder")
                        .font(font_num(16.0))
                        .color(GOLD),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if pixel_button(ui, "Done", Color32::from_rgb(0x46, 0x2a, 0x1b), true)
                        .clicked()
                    {
                        close_draft = true;
                    }
                });
            });

            ui.add_space(6.0);

            // Name + Save row
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Name").font(font_body(15.0)).color(INK_MUTED));
                let name_w = (ui.available_width() - 96.0).clamp(140.0, 280.0);
                let resp = ui.add_sized(
                    [name_w, 28.0],
                    TextEdit::singleline(&mut draft.name)
                        .char_limit(30)
                        .hint_text("Deck name"),
                );
                if draft.name.chars().count() > 30 {
                    draft.name = draft.name.chars().take(30).collect();
                }
                if resp.changed() {
                    self.error.clear();
                }

                if pixel_button(ui, "Save", Color32::from_rgb(0x46, 0x73, 0x4e), true).clicked() {
                    try_save = true;
                }
            });

            ui.add_space(6.0);

            // Counts bar
            let total_cards = draft.cards.len();
            let pantry_total = draft
                .cards
                .iter()
                .filter(|id| card_def(id).is_some_and(|d| d.kind == CardKind::Mana))
                .count();

            Frame::new()
                .fill(BG_PANEL)
                .stroke(Stroke::new(1.0, NAV_BORDER))
                .corner_radius(CornerRadius::same(5))
                .inner_margin(Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        let cards_col = if total_cards == DECK_SIZE {
                            READY_GREEN
                        } else {
                            GOLD
                        };
                        ui.label(
                            RichText::new(format!("{total_cards}/{DECK_SIZE} cards"))
                                .font(font_label(12.5))
                                .color(cards_col),
                        );
                        ui.label(RichText::new("·").color(INK_MUTED));

                        let pantry_ok = (MIN_PANTRY..=MAX_PANTRY).contains(&pantry_total);
                        let pantry_col = if pantry_ok { READY_GREEN } else { AIM_GOLD };
                        ui.label(
                            RichText::new(format!(
                                "{pantry_total} Pantry ({MIN_PANTRY}-{MAX_PANTRY})"
                            ))
                            .font(font_label(12.5))
                            .color(pantry_col),
                        );

                        for c in MANA_COLORS {
                            let c_count = draft
                                .cards
                                .iter()
                                .filter(|id| {
                                    card_def(id)
                                        .is_some_and(|d| d.kind == CardKind::Mana && d.color == c)
                                })
                                .count();
                            if c_count > 0 {
                                ui.add_space(4.0);
                                let (pip_r, _) =
                                    ui.allocate_exact_size(Vec2::splat(11.0), Sense::hover());
                                paint_mana_pip(
                                    ui.painter(),
                                    pip_r.center(),
                                    4.0,
                                    color_hex(c),
                                    true,
                                );
                                ui.label(
                                    RichText::new(format!("{} {c_count}", c.info().icon))
                                        .font(font_body(14.0))
                                        .color(color_glow(c)),
                                );
                            }
                        }
                    });
                });

            if !self.error.is_empty() {
                ui.add_space(4.0);
                error_banner(ui, &self.error);
            }

            ui.add_space(6.0);

            // Tabs + search + color filter
            ui.horizontal_wrapped(|ui| {
                let coll_fill = if self.draft_tab == DraftTab::Collection {
                    Color32::from_rgb(0x88, 0x56, 0x28)
                } else {
                    Color32::from_rgb(0x3a, 0x23, 0x17)
                };
                if pixel_button(ui, "Collection", coll_fill, true).clicked()
                    && self.draft_tab != DraftTab::Collection
                {
                    self.draft_tab = DraftTab::Collection;
                    self.search.clear();
                    self.color_filter = None;
                }

                let deck_fill = if self.draft_tab == DraftTab::Deck {
                    Color32::from_rgb(0x88, 0x56, 0x28)
                } else {
                    Color32::from_rgb(0x3a, 0x23, 0x17)
                };
                if pixel_button(ui, "Deck", deck_fill, true).clicked()
                    && self.draft_tab != DraftTab::Deck
                {
                    self.draft_tab = DraftTab::Deck;
                    self.search.clear();
                    self.color_filter = None;
                }

                ui.add_space(4.0);
                let search_w = (ui.available_width() - 145.0).clamp(110.0, 210.0);
                ui.add_sized(
                    [search_w, 26.0],
                    TextEdit::singleline(&mut self.search).hint_text("Search cards"),
                );

                let selected_label = match self.color_filter {
                    None => "All colors",
                    Some(c) => color_label(c),
                };
                ComboBox::from_id_salt("mpc_deck_color_filter")
                    .selected_text(
                        RichText::new(selected_label)
                            .font(font_body(14.5))
                            .color(INK_PARCHMENT),
                    )
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.color_filter, None, "All colors");
                        for c in MANA_COLORS {
                            ui.selectable_value(&mut self.color_filter, Some(c), color_label(c));
                        }
                        ui.selectable_value(
                            &mut self.color_filter,
                            Some(Color::Iron),
                            color_label(Color::Iron),
                        );
                    });
            });

            ui.add_space(6.0);

            // Scrollable responsive card grid
            let search_lc = self.search.trim().to_ascii_lowercase();
            let color_filter = self.color_filter;
            let tab = self.draft_tab;

            let visible: Vec<&'static CardDef> = CARD_DEFS
                .iter()
                .filter(|def| {
                    if tab == DraftTab::Deck && !draft.cards.iter().any(|id| id == def.id) {
                        return false;
                    }
                    if let Some(c) = color_filter {
                        if def.color != c {
                            return false;
                        }
                    }
                    if !search_lc.is_empty()
                        && !def.name.to_ascii_lowercase().contains(&search_lc)
                    {
                        return false;
                    }
                    true
                })
                .collect();

            let mut add_id: Option<&'static str> = None;
            let mut remove_id: Option<&'static str> = None;

            ScrollArea::vertical()
                .id_salt("mpc_deck_catalog_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if visible.is_empty() {
                        ui.add_space(20.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No cards")
                                    .font(font_body(16.0))
                                    .color(INK_MUTED),
                            );
                        });
                        return;
                    }

                    let avail_w = ui.available_width();
                    let gap = 10.0;
                    let card_w = if avail_w < 380.0 { 118.0 } else { 132.0 };
                    let card_h = if avail_w < 380.0 { 164.0 } else { 182.0 };
                    let cols = ((avail_w + gap) / (card_w + gap)).floor().max(1.0) as usize;
                    let deck_len = draft.cards.len();

                    for row in visible.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for def in row {
                                let count =
                                    draft.cards.iter().filter(|id| id.as_str() == def.id).count();
                                let limit = copy_limit(def.id);
                                let hl = if count > 0 {
                                    CardHighlight::Selected
                                } else {
                                    CardHighlight::None
                                };

                                ui.vertical(|ui| {
                                    ui.set_width(card_w);
                                    let resp = card_face_widget(
                                        ui,
                                        art,
                                        beat,
                                        def,
                                        None,
                                        &[],
                                        Vec2::new(card_w, card_h),
                                        hl,
                                        false,
                                    );
                                    if resp.clicked() {
                                        *inspect_out = Some(InspectTarget {
                                            card_id: def.id.to_string(),
                                            enhancements: Vec::new(),
                                            in_duel: false,
                                        });
                                    }

                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        let can_remove = count > 0;
                                        let can_add = deck_len < DECK_SIZE && count < limit;

                                        let btn_w = 34.0;
                                        let mid_w = (card_w - btn_w * 2.0 - 12.0).max(24.0);

                                        if ui
                                            .add_enabled(
                                                can_remove,
                                                egui::Button::new(
                                                    RichText::new("−")
                                                        .font(font_label(14.0))
                                                        .color(if can_remove {
                                                            INK_PARCHMENT
                                                        } else {
                                                            INK_MUTED
                                                        }),
                                                )
                                                .min_size(Vec2::new(btn_w, 26.0)),
                                            )
                                            .clicked()
                                        {
                                            remove_id = Some(def.id);
                                        }

                                        ui.allocate_ui_with_layout(
                                            Vec2::new(mid_w, 26.0),
                                            Layout::centered_and_justified(
                                                egui::Direction::LeftToRight,
                                            ),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!("{count}"))
                                                        .font(font_num(11.0))
                                                        .color(if count > 0 {
                                                            GOLD
                                                        } else {
                                                            INK_MUTED
                                                        }),
                                                );
                                            },
                                        );

                                        if ui
                                            .add_enabled(
                                                can_add,
                                                egui::Button::new(
                                                    RichText::new("+")
                                                        .font(font_label(14.0))
                                                        .color(if can_add {
                                                            INK_PARCHMENT
                                                        } else {
                                                            INK_MUTED
                                                        }),
                                                )
                                                .min_size(Vec2::new(btn_w, 26.0)),
                                            )
                                            .clicked()
                                        {
                                            add_id = Some(def.id);
                                        }
                                    });
                                });
                            }
                        });
                        ui.add_space(10.0);
                    }
                });

            if let Some(id) = add_id {
                let count = draft.cards.iter().filter(|c| c.as_str() == id).count();
                if draft.cards.len() < DECK_SIZE && count < copy_limit(id) {
                    draft.cards.push(id.to_string());
                    self.error.clear();
                }
            }
            if let Some(id) = remove_id {
                if let Some(pos) = draft.cards.iter().position(|c| c.as_str() == id) {
                    draft.cards.remove(pos);
                    self.error.clear();
                }
            }
        }

        if try_save {
            if let Some(draft) = self.draft.as_ref() {
                if self.is_new && saved_decks.len() >= MAX_DECKS {
                    self.error = "Deck library is full".to_string();
                } else {
                    match validate_saved_deck(draft) {
                        Ok(()) => {
                            let mut cleaned = draft.clone();
                            cleaned.name = cleaned.name.trim().to_string();
                            if let Some(existing) =
                                saved_decks.iter_mut().find(|d| d.id == cleaned.id)
                            {
                                *existing = cleaned;
                            } else {
                                saved_decks.push(cleaned);
                            }
                            self.draft = None;
                            self.is_new = false;
                            self.error.clear();
                            modified = true;
                        }
                        Err(err) => {
                            self.error = err;
                        }
                    }
                }
            }
        } else if close_draft {
            self.draft = None;
            self.is_new = false;
            self.error.clear();
        }

        modified
    }

    fn start_draft(&mut self, deck: SavedDeck, is_new: bool) {
        self.draft = Some(deck);
        self.is_new = is_new;
        self.draft_tab = DraftTab::Collection;
        self.search.clear();
        self.color_filter = None;
        self.error.clear();
        self.confirm_delete = None;
    }
}

fn error_banner(ui: &mut Ui, message: &str) {
    Frame::new()
        .fill(Color32::from_rgb(0x46, 0x18, 0x16))
        .stroke(Stroke::new(1.2, ERROR_PINK.gamma_multiply(0.85)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(message).font(font_body(14.5)).color(ERROR_PINK));
        });
}

fn generate_deck_id() -> String {
    let mut bytes = [0u8; 16];
    rand::rng().fill_bytes(&mut bytes);
    let mut id = String::with_capacity(5 + 32);
    id.push_str("deck-");
    for b in bytes {
        let _ = write!(&mut id, "{b:02x}");
    }
    id
}
