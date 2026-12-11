//! egui front-end: dark title-page aesthetic, text-only menu buttons
//! in a centered column (original `TextButtonClass` menus), version
//! bottom-right, Esc = back. No external assets or fonts.

use cnc_launcher::{
    difficulty_label, menu_items, side_options, version_string, ExpansionKind, Game, Launcher,
    MpKind, Screen, DIFFICULTY_MAX,
};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Stroke};
const GOLD: Color32 = Color32::from_rgb(232, 197, 110);
const TEXT_DIM: Color32 = Color32::from_rgb(168, 176, 196);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(238, 240, 245);
const PANEL_FILL: Color32 = Color32::from_rgb(16, 20, 32);
const PANEL_STROKE: Color32 = Color32::from_rgb(96, 104, 128);

pub struct LauncherApp {
    launcher: Launcher,
    /// Deterministic starfield: (x, y, brightness) in 0..=1 space.
    stars: Vec<(f32, f32, f32)>,
}

impl LauncherApp {
    pub fn new(launcher: Launcher) -> Self {
        // LCG starfield, same every run.
        let mut state: u32 = 0x2545_f491;
        let mut next = move || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) as f32 / (1u32 << 24) as f32
        };
        let stars = (0..140).map(|_| (next(), next(), next())).collect();
        LauncherApp { launcher, stars }
    }

    fn accent(&self) -> Color32 {
        match self.launcher.current_game() {
            Some(Game::RedAlert) => Color32::from_rgb(196, 64, 48),
            Some(Game::TiberianDawn) => Color32::from_rgb(64, 168, 88),
            None => Color32::from_rgb(96, 120, 180),
        }
    }

    fn paint_background(&self, ui: &egui::Ui) {
        let rect = ui.max_rect();
        let accent = self.accent();
        let top = Color32::from_rgb(4, 6, 12);
        let bottom = Color32::from_rgb(
            10 + accent.r() / 6,
            12 + accent.g() / 8,
            20 + accent.b() / 8,
        );
        // Vertical gradient in bands.
        let bands = 48;
        for i in 0..bands {
            let t = i as f32 / bands as f32;
            let c = Color32::from_rgb(
                lerp(top.r(), bottom.r(), t),
                lerp(top.g(), bottom.g(), t),
                lerp(top.b(), bottom.b(), t),
            );
            let y0 = rect.top() + rect.height() * t;
            let y1 = rect.top() + rect.height() * (t + 1.0 / bands as f32) + 1.0;
            ui.painter().rect_filled(
                Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), y1)),
                0.0,
                c,
            );
        }
        // Starfield.
        for &(x, y, b) in &self.stars {
            let p = Pos2::new(
                rect.left() + x * rect.width(),
                rect.top() + y * rect.height() * 0.75,
            );
            let shade = 60 + (b * 160.0) as u8;
            ui.painter()
                .circle_filled(p, 1.1, Color32::from_rgb(shade, shade, shade + 20));
        }
        // Horizon glow along the bottom edge.
        let glow_h = 34.0_f32;
        let glow_y = rect.bottom() - glow_h;
        for i in 0..24 {
            let t = i as f32 / 24.0_f32;
            let a = ((1.0 - t) * 16.0) as u8;
            let y0 = glow_y + t * glow_h;
            let y1 = glow_y + (t + 1.0 / 24.0) * glow_h + 1.0;
            ui.painter().rect_filled(
                Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), y1)),
                0.0,
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), a),
            );
        }
    }

    fn paint_version(&self, ui: &egui::Ui) {
        let Some(game) = self.launcher.current_game() else {
            return;
        };
        let rect = ui.max_rect();
        let pos = Pos2::new(rect.right() - 10.0, rect.bottom() - 8.0);
        ui.painter().text(
            pos,
            Align2::RIGHT_BOTTOM,
            version_string(game),
            FontId::proportional(13.0),
            TEXT_DIM,
        );
    }

    /// Text-only menu button: transparent fill, brightens on hover
    /// with a gold underline. Returns true when clicked.
    fn text_button(ui: &mut egui::Ui, label: &str, width: f32, selected: bool) -> bool {
        let fill = if selected {
            Color32::from_rgba_unmultiplied(232, 197, 110, 36)
        } else {
            Color32::TRANSPARENT
        };
        let color = if selected { GOLD } else { TEXT_BRIGHT };
        let resp = ui.add_sized(
            [width, 30.0],
            egui::Button::new(RichText::new(label).size(20.0).color(color))
                .fill(fill)
                .stroke(Stroke::NONE),
        );
        if resp.hovered() || selected {
            let r = resp.rect;
            let y = r.bottom() - 3.0;
            ui.painter().line_segment(
                [Pos2::new(r.left() + 6.0, y), Pos2::new(r.right() - 6.0, y)],
                Stroke::new(1.5_f32, GOLD),
            );
        }
        resp.clicked()
    }

    fn heading(ui: &mut egui::Ui, text: &str, size: f32) {
        ui.label(RichText::new(text).size(size).color(TEXT_BRIGHT).strong());
    }

    fn dialog<F>(ui: &mut egui::Ui, title: &str, body: F)
    where
        F: FnOnce(&mut egui::Ui),
    {
        egui::Frame::none()
            .fill(PANEL_FILL)
            .stroke(Stroke::new(1.0_f32, PANEL_STROKE))
            .rounding(4.0)
            .inner_margin(egui::Margin::same(22.0))
            .show(ui, |ui| {
                ui.set_width(440.0);
                ui.vertical_centered(|ui| {
                    Self::heading(ui, title, 22.0);
                    ui.add_space(14.0);
                    body(ui);
                });
            });
    }

    fn back_button(&mut self, ui: &mut egui::Ui) {
        if Self::text_button(ui, "Back", 160.0, false) {
            self.launcher.back();
        }
    }

    fn show_game_select(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(90.0);
            Self::heading(ui, "COMMAND & CONQUER", 34.0);
            ui.add_space(6.0);
            ui.label(RichText::new("Select Game").size(17.0).color(TEXT_DIM));
            ui.add_space(44.0);
            if Self::text_button(ui, "Red Alert", 340.0, false) {
                self.launcher.select_game(Game::RedAlert);
            }
            ui.add_space(10.0);
            if Self::text_button(ui, "Command & Conquer", 340.0, false) {
                self.launcher.select_game(Game::TiberianDawn);
            }
        });
    }

    fn show_title(&self, ui: &mut egui::Ui, game: Game) {
        ui.vertical_centered(|ui| {
            ui.add_space(150.0);
            Self::heading(ui, game.display_name(), 40.0);
            ui.add_space(120.0);
            ui.label(RichText::new("stand by").size(18.0).color(TEXT_DIM));
        });
    }

    fn show_main_menu(&mut self, ui: &mut egui::Ui, game: Game) {
        ui.vertical_centered(|ui| {
            ui.add_space(46.0);
            Self::heading(ui, game.display_name(), 30.0);
            ui.add_space(26.0);
            for item in menu_items(game) {
                if Self::text_button(ui, item.label, 340.0, false) {
                    self.launcher.press_menu(item.action);
                }
                ui.add_space(2.0);
            }
            if !self.launcher.status.is_empty() {
                ui.add_space(14.0);
                ui.scope(|ui| {
                    ui.set_width(460.0);
                    ui.label(RichText::new(&self.launcher.status).size(13.0).color(GOLD));
                });
            }
        });
    }

    fn show_difficulty(&mut self, ui: &mut egui::Ui, _game: Game) {
        ui.vertical_centered(|ui| {
            ui.add_space(90.0);
            let level = self.launcher.difficulty_level;
            Self::dialog(ui, "Select a difficulty level.", |ui| {
                ui.horizontal(|ui| {
                    for l in 0..=DIFFICULTY_MAX {
                        if Self::text_button(ui, difficulty_label(l), 76.0, l == level) {
                            self.launcher.set_difficulty(l);
                        }
                    }
                });
                ui.add_space(18.0);
                if Self::text_button(ui, "OK", 160.0, false) {
                    self.launcher.confirm_difficulty();
                }
                ui.add_space(6.0);
                self.back_button(ui);
            });
        });
    }

    fn show_side_pick(&mut self, ui: &mut egui::Ui, game: Game) {
        ui.vertical_centered(|ui| {
            ui.add_space(90.0);
            let chosen = self.launcher.side;
            Self::dialog(ui, "Choose Side", |ui| {
                for side in side_options(game) {
                    if Self::text_button(ui, side.label(), 300.0, chosen == Some(side)) {
                        self.launcher.choose_side(side);
                    }
                    ui.add_space(8.0);
                }
                ui.add_space(10.0);
                if Self::text_button(ui, "OK", 160.0, false) {
                    self.launcher.confirm_side();
                }
                ui.add_space(6.0);
                self.back_button(ui);
            });
        });
    }

    fn show_expansion(&mut self, ui: &mut egui::Ui, game: Game) {
        let kinds: &[ExpansionKind] = match game {
            Game::RedAlert => &[ExpansionKind::Counterstrike, ExpansionKind::Aftermath],
            Game::TiberianDawn => &[ExpansionKind::NewMissions, ExpansionKind::BonusMissions],
        };
        ui.vertical_centered(|ui| {
            ui.add_space(90.0);
            let chosen = self.launcher.expansion;
            Self::dialog(ui, "Expansion Missions", |ui| {
                for kind in kinds {
                    if Self::text_button(ui, kind.label(), 320.0, chosen == Some(*kind)) {
                        self.launcher.choose_expansion(*kind);
                    }
                    ui.add_space(8.0);
                }
                ui.add_space(10.0);
                if Self::text_button(ui, "OK", 160.0, false) {
                    self.launcher.confirm_expansion();
                }
                ui.add_space(6.0);
                self.back_button(ui);
            });
        });
    }

    fn show_load(&mut self, ui: &mut egui::Ui, _game: Game) {
        ui.vertical_centered(|ui| {
            ui.add_space(90.0);
            Self::dialog(ui, "Load Mission", |ui| {
                ui.label(
                    RichText::new("(no saved games scanned yet)")
                        .size(16.0)
                        .color(TEXT_DIM),
                );
                ui.add_space(18.0);
                if Self::text_button(ui, "Load", 160.0, false) {
                    self.launcher.confirm_load();
                }
                ui.add_space(6.0);
                self.back_button(ui);
            });
        });
    }

    fn show_multiplayer(&mut self, ui: &mut egui::Ui, _game: Game) {
        ui.vertical_centered(|ui| {
            ui.add_space(70.0);
            let chosen = self.launcher.mp_kind;
            Self::dialog(ui, "Multiplayer Game", |ui| {
                for kind in MpKind::ALL {
                    if Self::text_button(ui, kind.label(), 300.0, chosen == Some(kind)) {
                        self.launcher.choose_mp(kind);
                    }
                    ui.add_space(6.0);
                }
                ui.add_space(10.0);
                if Self::text_button(ui, "OK", 160.0, false) {
                    self.launcher.confirm_multiplayer();
                }
                ui.add_space(6.0);
                self.back_button(ui);
            });
        });
    }

    fn show_intro(&mut self, ui: &mut egui::Ui, game: Game) {
        let title = match game {
            Game::RedAlert => "Intro",
            Game::TiberianDawn => "Intro & Sneak Peek",
        };
        ui.vertical_centered(|ui| {
            ui.add_space(90.0);
            Self::dialog(ui, title, |ui| {
                ui.label(
                    RichText::new("Teaser reel placeholder - movie playback is not wired yet.")
                        .size(15.0)
                        .color(TEXT_DIM),
                );
                ui.add_space(18.0);
                if Self::text_button(ui, "Play Intro", 200.0, false) {
                    self.launcher.confirm_intro();
                }
                ui.add_space(6.0);
                self.back_button(ui);
            });
        });
    }
}

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.launcher.should_quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.launcher.back();
        }
        self.launcher.tick();

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                self.paint_background(ui);
                match self.launcher.screen {
                    Screen::GameSelect => self.show_game_select(ui),
                    Screen::Title(g) => self.show_title(ui, g),
                    Screen::MainMenu(g) => self.show_main_menu(ui, g),
                    Screen::Difficulty(g) => self.show_difficulty(ui, g),
                    Screen::SidePick(g) => self.show_side_pick(ui, g),
                    Screen::Expansion(g) => self.show_expansion(ui, g),
                    Screen::Load(g) => self.show_load(ui, g),
                    Screen::Multiplayer(g) => self.show_multiplayer(ui, g),
                    Screen::Intro(g) => self.show_intro(ui, g),
                }
                self.paint_version(ui);
            });
    }
}
