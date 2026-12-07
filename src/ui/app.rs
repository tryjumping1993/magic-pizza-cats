use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, CornerRadius, Stroke, Vec2};
use serde::{Deserialize, Serialize};

use crate::art::ArtCache;
use crate::audio::AudioEngine;
use crate::engine::adventure::{load_run_json, save_run_json};
use crate::engine::deck::{SavedDeck, load_decks_json, save_decks_json};
use crate::engine::rng::SystemRng;
use crate::engine::types::StopMode;
use crate::net::LobbyStatus;
use crate::platform;
use crate::ui::adventure::{AdventureOutputAction, AdventureUi};
use crate::ui::decks::DecksUi;
use crate::ui::duel::DuelUi;
use crate::ui::home::{
    HomeAction, InspectTarget, SettingsAction, show_help, show_home, show_inspect_modal,
    show_settings_modal,
};
use crate::ui::theme::{
    BG_HEARTH, DIALOG_BG, DIALOG_BORDER, GOLD, INK_PARCHMENT, NAV_BG, NAV_BORDER, font_body,
    font_label, install_fonts_and_style, pixel_button,
};
use crate::updater::ReleaseUpdater;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    Home,
    Adventure,
    Decks,
    Duel,
    Help,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppSettings {
    sound_enabled: bool,
    volume: f32,
    stop_mode: StopMode,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            sound_enabled: true,
            volume: 0.5,
            stop_mode: StopMode::All,
        }
    }
}

pub struct MpcApp {
    route: Route,
    art: ArtCache,
    audio: AudioEngine,
    updater: ReleaseUpdater,
    settings: AppSettings,
    saved_decks: Vec<SavedDeck>,
    adventure: AdventureUi,
    decks_ui: DecksUi,
    duel_ui: DuelUi,
    show_settings: bool,
    inspect: Option<InspectTarget>,
    confirm_leave_duel: Option<Route>,
    confirm_exit: bool,
    started_at: Instant,
    fonts_installed: bool,
}

impl MpcApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts_and_style(&cc.egui_ctx);

        let settings: AppSettings = platform::load_json_file("settings.json").unwrap_or_default();

        let saved_decks: Vec<SavedDeck> = platform::load_json_file::<serde_json::Value>("decks.json")
            .and_then(|v| serde_json::to_string(&v).ok())
            .map(|s| {
                load_decks_json(&s)
                    .into_iter()
                    .map(|d| SavedDeck {
                        id: d.id,
                        name: d.name,
                        cards: d.cards,
                    })
                    .collect()
            })
            .unwrap_or_default();

        let saved_run = platform::load_json_file::<serde_json::Value>("run.json")
            .and_then(|v| serde_json::to_string(&v).ok())
            .and_then(|s| {
                let mut rng = SystemRng;
                load_run_json(&s, &mut rng)
            });

        let updater = ReleaseUpdater::new();
        updater.check(false);

        Self {
            route: Route::Home,
            art: ArtCache::new(),
            audio: AudioEngine::new(),
            updater,
            adventure: AdventureUi::new(saved_run, settings.stop_mode),
            settings,
            saved_decks,
            decks_ui: DecksUi::new(),
            duel_ui: DuelUi::new(),
            show_settings: false,
            inspect: None,
            confirm_leave_duel: None,
            confirm_exit: false,
            started_at: Instant::now(),
            fonts_installed: true,
        }
    }

    fn save_settings(&self) {
        let _ = platform::save_json_file("settings.json", &self.settings);
    }

    fn save_decks(&self) {
        let json = save_decks_json(&self.saved_decks);
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&json) {
            let _ = platform::save_json_file("decks.json", &val);
        }
    }

    fn save_run(&self) {
        if let Some(run) = &self.adventure.run {
            let json = save_run_json(run);
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&json) {
                let _ = platform::save_json_file("run.json", &val);
            }
        } else {
            let path = platform::data_dir().join("run.json");
            let _ = std::fs::remove_file(path);
        }
    }

    fn navigate(&mut self, next: Route) {
        if self.route == Route::Duel && next != Route::Duel {
            if self.duel_ui.in_active_match() {
                self.confirm_leave_duel = Some(next);
                return;
            }
            self.duel_ui.leave();
        }
        if next == Route::Adventure {
            self.adventure.paused_at_map = false;
        }
        self.route = next;
    }

    fn handle_back(&mut self) {
        if self.confirm_exit {
            self.confirm_exit = false;
            return;
        }
        if self.confirm_leave_duel.is_some() {
            self.confirm_leave_duel = None;
            return;
        }
        if self.show_settings {
            self.show_settings = false;
            return;
        }
        if self.inspect.is_some() {
            self.inspect = None;
            return;
        }
        if self.route == Route::Adventure && self.adventure.handle_back() {
            return;
        }
        if self.route == Route::Decks && self.decks_ui.handle_back() {
            return;
        }
        if self.route == Route::Home {
            self.confirm_exit = true;
            return;
        }
        self.navigate(Route::Home);
    }

    fn show_meta_nav(&mut self, ui: &mut egui::Ui) {
        let nav_frame = egui::Frame::NONE
            .fill(NAV_BG)
            .stroke(Stroke::new(1.0, NAV_BORDER))
            .inner_margin(egui::Margin::symmetric(10, 6));
        nav_frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                if self.route != Route::Home {
                    if pixel_button(ui, "← Home", Color32::from_rgb(0x4b, 0x2d, 0x1c), true)
                        .clicked()
                    {
                        self.handle_back();
                    }
                } else {
                    ui.label(
                        egui::RichText::new(format!("v{}", platform::app_version_name()))
                            .font(font_label(10.0))
                            .color(Color32::from_rgb(0xb8, 0x9b, 0x76)),
                    );
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if pixel_button(ui, "⚙ Settings", Color32::from_rgb(0x4b, 0x2d, 0x1c), true)
                        .clicked()
                    {
                        self.show_settings = true;
                    }
                });
            });
        });
    }
}

impl eframe::App for MpcApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.fonts_installed {
            install_fonts_and_style(&ctx);
            self.fonts_installed = true;
        }

        let now = self.started_at.elapsed().as_secs_f64();
        let beat = ((self.started_at.elapsed().as_millis() / 520) % 2) as u8;

        // Poll network duel events every frame
        self.duel_ui.poll();

        // Handle Escape / Android Back key
        let back_pressed = ctx.input(|i| {
            i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::BrowserBack)
        });
        if back_pressed {
            self.handle_back();
        }

        // Main content frame
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG_HEARTH))
            .show(ui, |ui| match self.route {
                Route::Adventure => {
                    let prev_stop = self.adventure.stop_mode;
                    let act = self.adventure.show(
                        ui,
                        &mut self.art,
                        &self.audio,
                        self.settings.sound_enabled,
                        self.settings.volume,
                        beat,
                        now,
                        &self.saved_decks,
                        &mut self.inspect,
                    );
                    if self.adventure.stop_mode != prev_stop {
                        self.settings.stop_mode = self.adventure.stop_mode;
                        self.save_settings();
                    }
                    if self.adventure.take_save_dirty() {
                        self.save_run();
                    }
                    match act {
                        AdventureOutputAction::GoHome => self.navigate(Route::Home),
                        AdventureOutputAction::OpenSettings => self.show_settings = true,
                        AdventureOutputAction::None => {}
                    }
                }
                _ => {
                    self.show_meta_nav(ui);
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| match self.route {
                            Route::Home => {
                                let update_state = self.updater.state();
                                let update_ref = if self.updater.is_enabled() {
                                    Some(&update_state)
                                } else {
                                    None
                                };
                                match show_home(ui, &mut self.art, beat, update_ref) {
                                    HomeAction::GoAdventure => self.navigate(Route::Adventure),
                                    HomeAction::GoDuel => self.navigate(Route::Duel),
                                    HomeAction::GoDecks => self.navigate(Route::Decks),
                                    HomeAction::GoHelp => self.navigate(Route::Help),
                                    HomeAction::InstallUpdate => self.updater.install(),
                                    HomeAction::None => {}
                                }
                            }
                            Route::Decks => {
                                let changed = self.decks_ui.show(
                                    ui,
                                    &mut self.art,
                                    beat,
                                    &mut self.saved_decks,
                                    &mut self.inspect,
                                );
                                if changed {
                                    self.save_decks();
                                }
                            }
                            Route::Duel => {
                                self.duel_ui.show(
                                    ui,
                                    &mut self.art,
                                    beat,
                                    now,
                                    &self.saved_decks,
                                    &mut self.inspect,
                                );
                            }
                            Route::Help => {
                                show_help(ui);
                            }
                            Route::Adventure => {}
                        });
                }
            });

        // Settings modal
        if self.show_settings {
            let update_state = self.updater.state();
            let (action, changed) = show_settings_modal(
                &ctx,
                &mut self.settings.sound_enabled,
                &mut self.settings.volume,
                self.updater.is_enabled(),
                &update_state,
            );
            if changed {
                self.save_settings();
            }
            match action {
                SettingsAction::CheckUpdate => self.updater.check(true),
                SettingsAction::InstallUpdate => self.updater.install(),
                SettingsAction::Close => self.show_settings = false,
                SettingsAction::None => {}
            }
        }

        // Card inspect modal
        if let Some(target) = self.inspect.clone() {
            if show_inspect_modal(&ctx, &mut self.art, beat, &target) {
                self.inspect = None;
            }
        }

        // Confirm leave active duel modal
        if let Some(dest) = self.confirm_leave_duel {
            let mut close = false;
            let mut confirmed = false;
            egui::Window::new("Leave duel?")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(DIALOG_BG)
                        .stroke(Stroke::new(2.0, DIALOG_BORDER))
                        .corner_radius(CornerRadius::same(8)),
                )
                .show(&ctx, |ui| {
                    ui.label(
                        egui::RichText::new("Leaving now will disconnect from your rival.")
                            .font(font_body(15.0))
                            .color(INK_PARCHMENT),
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if pixel_button(ui, "Keep playing", Color32::from_rgb(0x46, 0x73, 0x4e), true)
                            .clicked()
                        {
                            close = true;
                        }
                        if pixel_button(ui, "Leave duel", Color32::from_rgb(0xb7, 0x42, 0x37), true)
                            .clicked()
                        {
                            confirmed = true;
                            close = true;
                        }
                    });
                });
            if confirmed {
                self.duel_ui.leave();
                self.route = dest;
            }
            if close {
                self.confirm_leave_duel = None;
            }
        }

        // Confirm exit modal
        if self.confirm_exit {
            let mut close = false;
            let mut exit = false;
            egui::Window::new("Exit Magic Pizza Cats?")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(DIALOG_BG)
                        .stroke(Stroke::new(2.0, DIALOG_BORDER))
                        .corner_radius(CornerRadius::same(8)),
                )
                .show(&ctx, |ui| {
                    ui.label(
                        egui::RichText::new("Exit Magic Pizza Cats?")
                            .font(font_body(15.0))
                            .color(GOLD),
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if pixel_button(ui, "Keep playing", Color32::from_rgb(0x46, 0x73, 0x4e), true)
                            .clicked()
                        {
                            close = true;
                        }
                        if pixel_button(ui, "Exit", Color32::from_rgb(0xb7, 0x42, 0x37), true)
                            .clicked()
                        {
                            exit = true;
                            close = true;
                        }
                    });
                });
            if close {
                self.confirm_exit = false;
            }
            if exit {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        // Schedule repaint: fast during animations/active duel/updater, 520ms otherwise for 2-frame idle sprites
        let fast = self.adventure.motion.has_active_animations(now)
            || self.route == Route::Adventure
            || (self.route == Route::Duel && self.duel_ui.lobby_status != LobbyStatus::Idle)
            || self.updater.state().is_busy();
        if fast {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else {
            ctx.request_repaint_after(Duration::from_millis(260));
        }
    }
}
