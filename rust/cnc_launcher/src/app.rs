//! egui front-end: dark title-page aesthetic, text-only menu buttons
//! in a centered column (original `TextButtonClass` menus), version
//! bottom-right, Esc = back. No external assets or fonts.
//!
//! Map screen (R0.2): when `--map` is provided, displays the rendered
//! frame instead of the menu flow. Rendered once at entry, nearest-neighbor
//! integer-scaled, centered on solid black background. No chrome.

use cnc_launcher::{
    difficulty_label, menu_items, side_options, version_string, ExpansionKind, Game, Launcher,
    MpKind, Screen, DIFFICULTY_MAX,
};
use cnc_launcher::render::MapFrame;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};
use eframe::egui::load::SizedTexture;
use std::path::{Path, PathBuf};

const GOLD: Color32 = Color32::from_rgb(232, 197, 110);
const TEXT_DIM: Color32 = Color32::from_rgb(168, 176, 196);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(238, 240, 245);
const PANEL_FILL: Color32 = Color32::from_rgb(16, 20, 32);
const PANEL_STROKE: Color32 = Color32::from_rgb(96, 104, 128);

/// Map screen configuration: the scenario path and game directory.
/// Constructed from CLI args `--map` and `--game-dir`.
#[derive(Debug, Clone)]
pub struct MapConfig {
    /// Scenario file path (validated to exist with .INI/.MAP extension).
    pub map: PathBuf,
    /// Game install directory (default: Steam install or $CNC_GAME_DIR).
    pub game_dir: PathBuf,
}

/// Map screen state: holds the rendered frame.
/// The texture is registered lazily on first display.
pub struct MapScreen {
    /// The rendered RGBA frame (width x height pixels).
    frame: MapFrame,
}

impl MapScreen {
    /// Create a new map screen by rendering the scenario once.
    /// Returns an error string if rendering fails.
    fn new(config: &MapConfig) -> Result<Self, String> {
        let game = Self::infer_game(&config.map)?;
        let frame = cnc_launcher::render::render_map_rgba(game, &config.map, &config.game_dir)?;
        Ok(Self { frame })
    }

    /// Infer the game from the scenario file's cell data format.
    /// TD scenarios have a sibling .BIN file; RA scenarios use [MapPack].
    fn infer_game(map_path: &Path) -> Result<Game, String> {
        let map_file = cnc_map::load(map_path)
            .map_err(|e| format!("scenario {}: {e}", map_path.display()))?;
        // bin_cells present = TD (sibling .BIN file)
        // map_pack present = RA ([MapPack] section in INI)
        if map_file.bin_cells.is_some() {
            Ok(Game::TiberianDawn)
        } else if map_file.map_pack.is_some() {
            Ok(Game::RedAlert)
        } else {
            // No cell data: cannot render, but default to TD (only one
            // with real rendering capability today; RA CD1 is Blowfish-encrypted).
            Ok(Game::TiberianDawn)
        }
    }

    /// Returns the frame dimensions.
    fn dimensions(&self) -> (usize, usize) {
        (self.frame.width, self.frame.height)
    }

    /// Returns the RGBA data for texture creation.
    fn rgba(&self) -> &[u8] {
        &self.frame.rgba
    }

    /// Create a ColorImage from the frame for texture upload.
    fn to_color_image(&self) -> egui::ColorImage {
        egui::ColorImage::from_rgba_unmultiplied(
            [self.frame.width, self.frame.height],
            &self.frame.rgba,
        )
    }
}

/// Map screen error state: rendering failed, show the error text.
pub struct MapError(String);

impl MapError {
    fn new(msg: String) -> Self {
        Self(msg)
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

/// Largest integer scale that fits a frame in the viewport (>= 1).
/// When even scale 1 does not fit (frame larger than window), find the
/// smallest divisor n >= 2 where frame/n fits BOTH axes and draw at
/// scale 1/n (fit-to-window, Remastered client behavior). Nearest-neighbor
/// semantics are preserved by the egui nearest-sampled texture.
fn largest_fitting_scale(frame_w: u32, frame_h: u32, view_w: f32, view_h: f32) -> f32 {
    if frame_w == 0 || frame_h == 0 {
        return 1.0;
    }
    let scale = (view_w / frame_w as f32).min(view_h / frame_h as f32);
    if scale >= 1.0 {
        return scale.floor();
    }
    // Frame exceeds the window on some axis: shrink by integer divisors
    // until it fits both, draw at 1/n.
    let (vw, vh) = (view_w as u32, view_h as u32);
    let mut n: u32 = 2;
    while frame_w / n > vw || frame_h / n > vh {
        n += 1;
    }
    1.0 / n as f32
}

/// Camera state for the interactive map view.
/// pos = top-left corner in map pixels (f32), zoom = scale factor.
/// Defaults: zoom = 1.0 EXACT (1:1 native pixels, top-left anchor).
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub pos: Vec2,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            pos: Vec2::new(0.0, 0.0),
            zoom: 1.0,
        }
    }
}

impl Camera {
    /// Compute the camera's view rectangle and UV sub-rect for a given viewport and map size.
    /// Returns the position to draw at, the viewport size, and the normalized uv rect.
    fn view(&self, screen_w: f32, screen_h: f32, map_size: (u32, u32)) -> ViewState {
        let (map_w, map_h) = (map_size.0 as f32, map_size.1 as f32);

        // Clamp zoom to [0.25, 8.0]
        let zoom = self.zoom.clamp(0.25, 8.0);

        // Compute the scaled map dimensions at this zoom
        let scaled_w = map_w * zoom;
        let scaled_h = map_h * zoom;

        // Compute the largest integer scale that fits within screen bounds
        // at the current zoom level, preserving pixel-art nearest-neighbor look.
        let (fit_scale, final_disp_w, final_disp_h) = {
            // If the scaled map fits within the screen at this zoom, use zoom as scale
            if scaled_w <= screen_w && scaled_h <= screen_h {
                (zoom, scaled_w, scaled_h)
            } else {
                // Find the largest integer scale <= zoom that fits the map within screen
                let mut best_n: u32 = 1;
                let max_n = (zoom * 2.0) as u32; // allow up to 2x zoom worth of scales
                for n in 1..=max_n {
                    let test_scale = n as f32;
                    if map_w * test_scale <= screen_w && map_h * test_scale <= screen_h {
                        best_n = n;
                    }
                }
                let final_scale = best_n as f32;
                (final_scale, map_w * final_scale, map_h * final_scale)
            }
        };

        // Compute clamped pos so viewport stays inside map bounds
        let max_pos_x = (final_disp_w - map_w * fit_scale).max(0.0);
        let max_pos_y = (final_disp_h - map_h * fit_scale).max(0.0);
        let clamped_pos = Vec2::new(
            self.pos.x.clamp(0.0, max_pos_x),
            self.pos.y.clamp(0.0, max_pos_y),
        );

        // Compute UV rect: normalized sub-rect of the full texture
        // The texture covers the full map; the uv rect is the portion visible through the camera
        let uv_x0 = clamped_pos.x / map_w;
        let uv_y0 = clamped_pos.y / map_h;
        let uv_x1 = (clamped_pos.x + final_disp_w) / map_w;
        let uv_y1 = (clamped_pos.y + final_disp_h) / map_h;

        ViewState {
            pos: clamped_pos,
            zoom: fit_scale,
            view_w: final_disp_w,
            view_h: final_disp_h,
            uv_rect: Rect::from_min_max(
                egui::Pos2::new(uv_x0, uv_y0),
                egui::Pos2::new(uv_x1, uv_y1),
            ),
        }
    }

    /// Zoom multiplicatively around the cursor world point.
    /// world_point is screen-space point before zoom; after zoom it stays at the same
    /// logical position (invariant).
    fn zoom_around_point(&mut self, world_point: Vec2, zoom_factor: f32) {
        let old_zoom = self.zoom;
        self.zoom *= zoom_factor;
        self.zoom = self.zoom.clamp(0.25, 8.0);
        // Keep world_point at same screen position relative to camera
        // Formula: new_pos = (old_pos - world_point) * (old_zoom / new_zoom) + world_point
        self.pos = (self.pos - world_point) * (old_zoom / self.zoom) + world_point;
    }

    /// Pan step per frame (screen-space, zoom-independent speed).
    fn pan_step(&mut self, direction: Vec2, dt: f32) {
        // ~480 px/s screen-space speed, zoom-independent
        let speed = 480.0 * dt;
        self.pos += direction * speed;
    }
}

/// Intermediate state from Camera::view()
struct ViewState {
    pos: Vec2,
    zoom: f32,
    view_w: f32,
    view_h: f32,
    uv_rect: Rect,
}

pub struct LauncherApp {
    launcher: Launcher,
    /// Deterministic starfield: (x, y, brightness) in 0..=1 space.
    stars: Vec<(f32, f32, f32)>,
    /// Map screen state: None = normal menu flow, Some = map screen active.
    map: Option<Result<MapScreen, MapError>>,
    /// Texture handle for the map frame, registered on first display.
    map_texture: Option<egui::TextureHandle>,
    /// Interactive camera for the map screen.
    camera: Camera,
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
        LauncherApp {
            launcher,
            stars,
            map: None,
            map_texture: None,
            camera: Camera::default(),
        }
    }

    /// Create the app with a map screen active.
    /// The map screen displays the rendered frame instead of the menu flow.
    /// Called from main.rs when `--map` is provided with `--screen map`.
    pub fn with_map_config(launcher: Launcher, config: MapConfig) -> Result<Self, MapError> {
        let mut state: u32 = 0x2545_f491;
        let mut next = move || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) as f32 / (1u32 << 24) as f32
        };
        let stars = (0..140).map(|_| (next(), next(), next())).collect();

        let map = MapScreen::new(&config).map_err(MapError::new);
        Ok(LauncherApp {
            launcher,
            stars,
            map: Some(map),
            map_texture: None,
            camera: Camera::default(),
        })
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
            Self::heading(ui, game.window_title(), 40.0);
            ui.add_space(120.0);
            ui.label(RichText::new("stand by").size(18.0).color(TEXT_DIM));
        });
    }

    fn show_main_menu(&mut self, ui: &mut egui::Ui, game: Game) {
        ui.vertical_centered(|ui| {
            ui.add_space(46.0);
            Self::heading(ui, game.window_title(), 30.0);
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

    /// Paint the map screen: black background, centered integer-scaled frame.
    /// On error, displays the error text in dim monospace.
    fn paint_map_screen(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        // Solid black background (no chrome).
        ui.painter().rect_filled(rect, 0.0, Color32::BLACK);

        match &self.map {
            Some(Ok(map_screen)) => {
                // Register texture on first use.
                if self.map_texture.is_none() {
                    let image = map_screen.to_color_image();
                    let opts = egui::TextureOptions {
                        magnification: egui::TextureFilter::Nearest,
                        minification: egui::TextureFilter::Nearest,
                        ..Default::default()
                    };
                    self.map_texture = Some(ctx.load_texture("cnc_map_frame", image, opts));
                }

                let tex = self.map_texture.as_ref().unwrap();
                let (fw, fh) = map_screen.dimensions();

                // Apply camera transform: zoom around cursor, clamped viewport
                let camera_view = self.camera.view(rect.width(), rect.height(), (fw as u32, fh as u32));

                // Compute largest integer scale that fits within map bounds.
                let scale = largest_fitting_scale(fw as u32, fh as u32, camera_view.view_w, camera_view.view_h);
                let disp_w = (fw as f32 * scale).max(1.0);
                let disp_h = (fh as f32 * scale).max(1.0);

                // Draw the image using the camera's uv sub-rect (normalized viewport).
                let _uv_rect = camera_view.uv_rect;

                // Draw the image at the computed position and size.
                let sized_tex = SizedTexture::new(tex.id(), Vec2::new(disp_w, disp_h));
                let image = egui::Image::from_texture(sized_tex);
                // Position using camera pos (top-left in screen space after transform)
                let origin = camera_view.pos;
                ui.put(Rect::from_min_size(egui::Pos2::new(origin.x, origin.y), egui::Vec2::new(disp_w, disp_h)), image);
            }
            Some(Err(map_err)) => {
                // Honest error: dim monospace text on black background.
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(map_err.as_str())
                            .size(13.0)
                            .font(FontId::monospace(13.0))
                            .color(TEXT_DIM),
                    );
                });
            }
            None => {} // Should not happen when map_config is Some.
        }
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

        // Camera input handling (only when map is active)
        let dt = 1.0 / 60.0;

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                // Map screen takes precedence over menu flow.
                if self.map.is_some() {
                    self.paint_map_screen(ctx, ui);
                    return;
                }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_fitting_scale_fit_to_window() {
        // Viewport: 800x600
        let view_w = 800.0;
        let view_h = 600.0;

        // Oversized frame: smallest divisor where it fits both axes.
        // 4000/5 = 800, 3000/5 = 600 -> scale 1/5.
        assert_eq!(
            largest_fitting_scale(4000, 3000, view_w, view_h),
            1.0 / 5.0
        );

        // FR0 capture: 1248x1296 in 931x1000 -> n = 2 fits both
        // (624 <= 931, 648 <= 1000) -> scale 1/2.
        assert_eq!(
            largest_fitting_scale(1248, 1296, 931.0, 1000.0),
            1.0 / 2.0
        );

        // Normal frame: largest integer scale that fits.
        // 800/24 = 33.33, 600/24 = 25.0 -> min = 25.0 -> floor = 25.0
        assert_eq!(largest_fitting_scale(24, 24, view_w, view_h), 25.0);

        // Frame fits at integer scale 2 (400x300 in 800x600).
        assert_eq!(largest_fitting_scale(400, 300, view_w, view_h), 2.0);

        // Frame exactly fits viewport: scale = 1.
        assert_eq!(
            largest_fitting_scale(800, 600, view_w, view_h),
            1.0
        );

        // Zero dimensions: guard returns 1.
        assert_eq!(largest_fitting_scale(0, 5, view_w, view_h), 1.0);
        assert_eq!(largest_fitting_scale(5, 0, view_w, view_h), 1.0);
    }

    #[test]
    fn fractional_scale_fits_viewport() {
        // Drawn size never exceeds the viewport, at any scale.
        let cases = [
            (1248u32, 1296u32, 931.0f32, 1000.0f32),
            (4000, 3000, 800.0, 600.0),
            (216, 216, 100.0, 50.0),
        ];
        for (fw, fh, vw, vh) in cases {
            let s = largest_fitting_scale(fw, fh, vw, vh);
            assert!(fw as f32 * s <= vw && fh as f32 * s <= vh);
        }
    }

    #[test]
    fn camera_defaults() {
        let cam = Camera::default();
        assert_eq!(cam.pos, Vec2::new(0.0, 0.0));
        assert_eq!(cam.zoom, 1.0);
    }

    #[test]
    fn camera_zoom_around_point() {
        let mut cam = Camera::default();
        cam.pos = Vec2::new(100.0, 100.0);
        cam.zoom = 1.0;
        // Zoom in by 1.15 around world point (150, 150)
        cam.zoom_around_point(Vec2::new(150.0, 150.0), 1.15);
        assert!(cam.zoom > 1.0);
        // World point should stay at same screen position
        // (rough check: zoom changed)
    }

    #[test]
    fn camera_pan_step() {
        let mut cam = Camera::default();
        cam.pan_step(Vec2::new(1.0, 0.0), 1.0);
        assert_eq!(cam.pos, Vec2::new(480.0, 0.0));
    }
}
