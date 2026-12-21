//! egui front-end: dark title-page aesthetic, text-only menu buttons
//! in a centered column (original `TextButtonClass` menus), version
//! bottom-right, Esc = back. No external assets or fonts.
//!
//! Map screen (R0.2): when `--map` is provided, displays the rendered
//! frame instead of the menu flow. Rendered once at entry, drawn 1:1
//! (zoom 1.0 exact) through an interactive camera (todo 8, render-objects
//! wave): arrow keys / edge-scroll pan, wheel zoom around the cursor,
//! nearest-neighbor at every zoom, solid black background. No chrome.

//! Note: edge-scroll + wheel zoom are USER-DIRECTED presentation features
//! (2026-12-20), not vendor-parity claims.

use cnc_launcher::{
    difficulty_label, menu_items, side_options, version_string, ExpansionKind, Game, Launcher,
    MpKind, Screen, DIFFICULTY_MAX,
};
use cnc_launcher::render::MapFrame;
use cnc_launcher::sidebar::{self, SidebarState};
use cnc_launcher::menu::GameOptionsClass;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};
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
    /// Theater palette for the sidebar (256 x RGB).
    palette: [u8; 768],
    /// Game kind (TD/RA), needed to probe UPDATEC/CONQUER mixes.
    game: Game,
    /// Sidebar paint state (lazy texture registration).
    sidebar: SidebarState,
    /// Game install directory (for sidebar asset probing).
    game_dir: PathBuf,
}

impl MapScreen {
    /// Create a new map screen by rendering the scenario once.
    /// Returns an error string if rendering fails.
    fn new(config: &MapConfig) -> Result<Self, String> {
        let game = Self::infer_game(&config.map)?;
        let frame = cnc_launcher::render::render_map_rgba(game, &config.map, &config.game_dir)?;
        let map_file = cnc_map::load(&config.map)
            .map_err(|e| format!("scenario {}: {e}", config.map.display()))?;
        let theater = map_file.map.info.theater.to_ascii_lowercase();
        if theater.is_empty() {
            return Err(format!(
                "scenario {}: [Map] Theater is empty",
                config.map.display()
            ));
        }
        let palette = sidebar::load_theater_palette(game, &config.game_dir, &theater)?;
        Ok(Self {
            frame,
            palette,
            game,
            sidebar: SidebarState::default(),
            game_dir: config.game_dir.clone(),
        })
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

    /// Sidebar paint state (lazy texture registration).
    fn sidebar(&mut self) -> &mut SidebarState {
        &mut self.sidebar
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

/// Interactive camera for the live map view (todo 8, render-objects
/// wave). Pure presentation state: `pos` is the map-space pixel at the
/// viewport's top-left, `zoom` is screen px per map px. Defaults are
/// zoom 1.0 EXACT (1:1 native pixels) anchored top-left (pos 0,0).
///
/// Arrow-key pan, edge scroll and wheel zoom are USER-DIRECTED
/// presentation features (2026-12-20), NOT vendor-parity claims.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// Map-space pixel at the viewport top-left.
    pub pos: Vec2,
    /// Screen px per map px. 1:1 at the default.
    pub zoom: f32,
}

/// Map-view pan speed, screen px/s (zoom-independent).
pub const PAN_SPEED_PX_PER_SEC: f32 = 480.0;
/// Pointer distance (px) from a window edge that triggers edge scroll.
pub const EDGE_SCROLL_MARGIN_PX: f32 = 20.0;
/// Multiplicative wheel-zoom step per scroll line.
pub const WHEEL_ZOOM_FACTOR_PER_LINE: f32 = 1.15;
/// Zoom clamp range.
pub const ZOOM_MIN: f32 = 0.25;
pub const ZOOM_MAX: f32 = 8.0;

impl Default for Camera {
    fn default() -> Self {
        Self {
            pos: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl Camera {
    /// Map-space point under a screen-space cursor offset (`cursor` is
    /// measured from the viewport top-left, in screen px).
    pub fn world_at(&self, cursor: Vec2) -> Vec2 {
        self.pos + cursor / self.zoom
    }

    /// Map-space size of the visible viewport for a screen size.
    pub fn viewport_map_size(&self, view: Vec2) -> Vec2 {
        view / self.zoom
    }
}

/// Clamp `zoom` into [ZOOM_MIN, ZOOM_MAX].
pub fn clamp_zoom(zoom: f32) -> f32 {
    zoom.clamp(ZOOM_MIN, ZOOM_MAX)
}

/// One pan step: screen-space `dir` (-1..=1 per axis) held for `dt`
/// seconds at PAN_SPEED_PX_PER_SEC screen px/s. Returns the map-space
/// delta (screen px / zoom, so the on-screen speed is zoom-independent).
pub fn pan_step(dir: Vec2, dt: f32, zoom: f32) -> Vec2 {
    dir * (PAN_SPEED_PX_PER_SEC * dt) / zoom
}

/// Edge-scroll direction for a screen-space pointer position inside a
/// `view`-sized rect: each axis is -1/0/+1 when the pointer is within
/// `margin` px of the low/high edge. (0,0) = no edge triggered.
pub fn edge_direction(pointer: Vec2, view: Vec2, margin: f32) -> Vec2 {
    let x = if pointer.x < margin {
        -1.0
    } else if pointer.x > view.x - margin {
        1.0
    } else {
        0.0
    };
    let y = if pointer.y < margin {
        -1.0
    } else if pointer.y > view.y - margin {
        1.0
    } else {
        0.0
    };
    Vec2::new(x, y)
}

/// Zoom `cam` by `factor` (multiplicative), keeping the world point
/// under `cursor` (screen px from viewport top-left) fixed on screen.
/// Zoom is clamped to [ZOOM_MIN, ZOOM_MAX].
pub fn zoom_at_point(cam: &Camera, cursor: Vec2, factor: f32) -> Camera {
    let world = cam.world_at(cursor);
    let zoom = clamp_zoom(cam.zoom * factor);
    let pos = world - cursor / zoom;
    Camera { pos, zoom }
}

/// Clamp the camera so the viewport (screen `view` px at `cam.zoom`)
/// never leaves the map. When the viewport is larger than the map on an
/// axis, the map is centered on that axis.
pub fn clamp_camera(cam: &Camera, map_size: Vec2, view: Vec2) -> Camera {
    let visible = cam.viewport_map_size(view);
    let clamp_axis = |pos: f32, map: f32, vis: f32| -> f32 {
        if vis >= map {
            // Viewport covers (or exceeds) the map: center it.
            (map - vis) / 2.0
        } else {
            pos.clamp(0.0, map - vis)
        }
    };
    Camera {
        pos: Vec2::new(
            clamp_axis(cam.pos.x, map_size.x, visible.x),
            clamp_axis(cam.pos.y, map_size.y, visible.y),
        ),
        zoom: cam.zoom,
    }
}

/// Draw rect + UV rect for the map image in `rect`. When the viewport
/// exceeds the map on an axis, the map is drawn at natural size centered
/// on that axis (black bars on the sides); UV is the full map on that
/// axis. Otherwise the image fills the viewport with the visible sub-rect.
pub fn map_draw_and_uv(
    cam: &Camera,
    map_size: Vec2,
    rect: Rect,
) -> (Rect, Rect) {
    let view = rect.size();
    let visible = cam.viewport_map_size(view);
    let map_px = map_size * cam.zoom;

    let centered_x = visible.x >= map_size.x;
    let centered_y = visible.y >= map_size.y;

    let draw_w = if centered_x { map_px.x } else { view.x };
    let draw_h = if centered_y { map_px.y } else { view.y };
    let draw_x = if centered_x { (view.x - map_px.x) / 2.0 } else { 0.0 };
    let draw_y = if centered_y { (view.y - map_px.y) / 2.0 } else { 0.0 };
    let draw_rect = Rect::from_min_size(
        rect.min + Vec2::new(draw_x, draw_y),
        Vec2::new(draw_w, draw_h),
    );

    let uv_min = Vec2::new(
        if centered_x { 0.0 } else { cam.pos.x / map_size.x },
        if centered_y { 0.0 } else { cam.pos.y / map_size.y },
    );
    let uv_max = Vec2::new(
        if centered_x { 1.0 } else { (cam.pos.x + visible.x) / map_size.x },
        if centered_y { 1.0 } else { (cam.pos.y + visible.y) / map_size.y },
    );
    let uv = Rect::from_min_max(
        Pos2::new(uv_min.x, uv_min.y),
        Pos2::new(uv_max.x, uv_max.y),
    );
    (draw_rect, uv)
}

pub struct LauncherApp {
    launcher: Launcher,
    /// Deterministic starfield: (x, y, brightness) in 0..=1 space.
    stars: Vec<(f32, f32, f32)>,
    /// Map screen state: None = normal menu flow, Some = map screen active.
    map: Option<Result<MapScreen, MapError>>,
    /// Texture handle for the map frame, registered on first display.
    map_texture: Option<egui::TextureHandle>,
    /// Interactive map camera (todo 8). Menu flow ignores it.
    camera: Camera,
    /// In-game options dialog (goptions_td port). Openable via Esc on the map screen.
    options: GameOptionsClass,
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
            options: GameOptionsClass::default(),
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
            camera: camera_from_env(),
            options: GameOptionsClass::default(),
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

    /// Drive the map camera from input (todo 8): arrow keys held pan
    /// continuously, edge scroll at the window margin while focused,
    /// wheel zooms around the cursor. All camera state changes go
    /// through the pure `Camera` helpers in this file.
    fn update_camera(&mut self, ctx: &egui::Context, rect: Rect, map_size: Vec2) {
        let view = rect.size();
        let (dt, focused, arrows, pointer, wheel_lines) = ctx.input(|i| {
            let mut dir = Vec2::ZERO;
            if i.key_down(egui::Key::ArrowLeft) {
                dir.x -= 1.0;
            }
            if i.key_down(egui::Key::ArrowRight) {
                dir.x += 1.0;
            }
            if i.key_down(egui::Key::ArrowUp) {
                dir.y -= 1.0;
            }
            if i.key_down(egui::Key::ArrowDown) {
                dir.y += 1.0;
            }
            // Normalize diagonals so diagonal pan is not faster.
            if dir != Vec2::ZERO {
                dir = dir.normalized();
            }
            let mut lines = 0.0_f32;
            for event in &i.events {
                if let egui::Event::MouseWheel { unit, delta, .. } = event {
                    lines += match unit {
                        egui::MouseWheelUnit::Line => delta.y,
                        egui::MouseWheelUnit::Point => delta.y / 50.0,
                        egui::MouseWheelUnit::Page => delta.y * 3.0,
                    };
                }
            }
            (
                i.stable_dt,
                i.focused,
                dir,
                i.pointer.hover_pos(),
                lines,
            )
        });

        if arrows != Vec2::ZERO && dt > 0.0 {
            self.camera.pos += pan_step(arrows, dt, self.camera.zoom);
        }

        if focused {
            if let Some(pointer_pos) = pointer {
                let rel = pointer_pos - rect.min;
                let dir = edge_direction(rel, view, EDGE_SCROLL_MARGIN_PX);
                if dir != Vec2::ZERO && dt > 0.0 {
                    self.camera.pos += pan_step(dir, dt, self.camera.zoom);
                }
                if wheel_lines != 0.0 {
                    let factor = WHEEL_ZOOM_FACTOR_PER_LINE.powf(wheel_lines);
                    self.camera = zoom_at_point(&self.camera, rel, factor);
                }
            }
        }

        self.camera = clamp_camera(&self.camera, map_size, view);
    }

    /// Paint the map screen: black background, camera viewport over the
    /// uploaded full-map texture (uv sub-rect, nearest at every zoom —
    /// pixel art stays pixelated). On error, displays the error text.
    fn paint_map_screen(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        // Solid black background (no chrome).
        ui.painter().rect_filled(rect, 0.0, Color32::BLACK);

        let sidebar_w = sidebar::SIDEBAR_WIDTH_PX;
        let map_rect = sidebar::map_rect(rect, sidebar_w);
        let sidebar_rect = sidebar::sidebar_rect(rect, sidebar_w);

        match &self.map {
            Some(Ok(map_screen)) => {
                // Register texture on first use; never re-uploaded.
                if self.map_texture.is_none() {
                    let image = map_screen.to_color_image();
                    let opts = egui::TextureOptions {
                        magnification: egui::TextureFilter::Nearest,
                        minification: egui::TextureFilter::Nearest,
                        ..Default::default()
                    };
                    self.map_texture = Some(ctx.load_texture("cnc_map_frame", image, opts));
                }

                let (fw, fh) = map_screen.dimensions();
                let map_size = Vec2::new(fw as f32, fh as f32);

                self.update_camera(ctx, map_rect, map_size);

                let tex = self.map_texture.as_ref().unwrap();

                let (draw_rect, uv) = map_draw_and_uv(&self.camera, map_size, map_rect);
                ui.painter()
                    .image(tex.id(), draw_rect, uv, Color32::WHITE);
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

        // Sidebar (right-edge panel) — only when the map screen is OK.
        if let Some(Ok(map_screen)) = &mut self.map {
            let palette = map_screen.palette.clone();
            let game = map_screen.game;
            let game_dir = map_screen.game_dir.clone();
            let sidebar_state = map_screen.sidebar();
            if sidebar_state.visible {
                // Background gadget swallows clicks (Help_Text NONE, normal mouse).
                let _bg = ui.interact(
                    sidebar_rect,
                    ui.id().with("sidebar_background"),
                    egui::Sense::click(),
                );
            }
            sidebar::paint_sidebar(
                ctx,
                ui.painter(),
                sidebar_rect,
                sidebar_state,
                &palette,
                game,
                &game_dir,
            );
            if sidebar_state.visible {
                for btn in sidebar::SidebarButton::IDS {
                    let rect = sidebar::button_rect(sidebar_rect.min.x, sidebar_rect.min.y, btn);
                    let resp = ui.interact(
                        rect,
                        ui.id().with(format!("sidebar_button_{:?}", btn)),
                        egui::Sense::click(),
                    );
                    if resp.clicked() {
                        sidebar_state.toggle_button(btn);
                    }
                }
                // Strip scroll buttons (STRIPUP/STRIPDN).
                let (col0, col1) = sidebar::column_x(sidebar_rect.min.x, sidebar_rect.width());
                let col_y = sidebar_rect.min.y + sidebar::TOP_HEIGHT_PX + 1.0;
                let btn_y = col_y + 192.0;
                for (col_idx, col_x) in [col0, col1].iter().enumerate() {
                    let up_rect = Rect::from_min_size(
                        Pos2::new(*col_x, btn_y),
                        Vec2::new(sidebar::STRIP_BUTTON_WIDTH_PX, sidebar::STRIP_BUTTON_HEIGHT_PX),
                    );
                    let up_resp = ui.interact(
                        up_rect,
                        ui.id().with(format!("sidebar_strip_up_{col_idx}")),
                        egui::Sense::click(),
                    );
                    if up_resp.clicked() {
                        sidebar_state.click_strip_button(col_idx, true);
                    }
                    let dn_rect = Rect::from_min_size(
                        Pos2::new(*col_x + 32.0, btn_y),
                        Vec2::new(sidebar::STRIP_BUTTON_WIDTH_PX, sidebar::STRIP_BUTTON_HEIGHT_PX),
                    );
                    let dn_resp = ui.interact(
                        dn_rect,
                        ui.id().with(format!("sidebar_strip_dn_{col_idx}")),
                        egui::Sense::click(),
                    );
                    if dn_resp.clicked() {
                        sidebar_state.click_strip_button(col_idx, false);
                    }
                }
            }
        }

        self.paint_version(ui);
    }
}

/// Debug camera preset from `CNC_CAMERA_ZOOM` / `CNC_CAMERA_POS`
/// (todo 8 capture aid): `CNC_CAMERA_ZOOM=4.0` starts at zoom 4.0;
/// `CNC_CAMERA_POS=x,y` sets the map-space top-left corner. Unset =
/// the 1:1 default. Documented debug knob, not user-facing UI.
fn camera_from_env() -> Camera {
    let zoom = std::env::var("CNC_CAMERA_ZOOM")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .map(clamp_zoom)
        .unwrap_or(1.0);
    let pos = std::env::var("CNC_CAMERA_POS")
        .ok()
        .and_then(|v| {
            let mut parts = v.split(',');
            let x = parts.next()?.trim().parse::<f32>().ok()?;
            let y = parts.next()?.trim().parse::<f32>().ok()?;
            Some(Vec2::new(x, y))
        })
        .unwrap_or(Vec2::ZERO);
    Camera { pos, zoom }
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
            if self.options.open {
                self.options.esc();
            } else if self.map.is_some() {
                self.options.open();
            } else {
                self.launcher.back();
            }
        }
        // Options dialog keyboard nav (map screen only).
        if self.options.open {
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                self.options.nav_up();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                self.options.nav_down();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                let _ = self.options.activate();
            }
        }
        // Tab toggles sidebar visibility (Activate(-1)).
        if ctx.input(|i| i.key_pressed(egui::Key::Tab)) {
            if let Some(Ok(map_screen)) = &mut self.map {
                map_screen.sidebar().toggle_visibility();
            }
        }
        // KN_UP/KN_DOWN scroll both sidebar columns.
        if !self.options.open {
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                if let Some(Ok(map_screen)) = &mut self.map {
                    map_screen.sidebar().scroll_both(true);
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                if let Some(Ok(map_screen)) = &mut self.map {
                    map_screen.sidebar().scroll_both(false);
                }
            }
        }
        // Tick scroll/power state machines each frame.
        if let Some(Ok(map_screen)) = &mut self.map {
            let sb = map_screen.sidebar();
            sb.tick_scroll();
            sb.tick_power();
        }
        self.launcher.tick();

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                // Map screen takes precedence over menu flow.
                if self.map.is_some() {
                    self.paint_map_screen(ctx, ui);
                    if self.options.open {
                        let screen = ui.max_rect();
                        if let Some(btn) = self.options.paint(ui, screen) {
                            let _ = self.options.click(btn);
                        }
                    }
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
    fn camera_defaults_zoom_1_pos_zero() {
        let cam = Camera::default();
        assert_eq!(cam.zoom, 1.0);
        assert_eq!(cam.pos, Vec2::ZERO);
    }

    #[test]
    fn zoom_at_point_keeps_world_point_fixed() {
        let cam = Camera::default();
        let cursor = Vec2::new(100.0, 80.0);
        let world = cam.world_at(cursor);
        let new_cam = zoom_at_point(&cam, cursor, 2.0);
        let world_after = new_cam.world_at(cursor);
        assert!((world - world_after).length() < 1e-3, "world point drifted: {world:?} -> {world_after:?}");
        assert!((new_cam.zoom - 2.0).abs() < 1e-6);
    }

    #[test]
    fn zoom_at_point_clamps_at_max() {
        let cam = Camera { pos: Vec2::ZERO, zoom: 7.0 };
        let new_cam = zoom_at_point(&cam, Vec2::new(50.0, 50.0), 2.0);
        assert_eq!(new_cam.zoom, ZOOM_MAX);
    }

    #[test]
    fn clamp_camera_keeps_viewport_inside_map() {
        let map = Vec2::new(1000.0, 800.0);
        let view = Vec2::new(400.0, 300.0);
        let cam = Camera { pos: Vec2::new(-50.0, 900.0), zoom: 1.0 };
        let clamped = clamp_camera(&cam, map, view);
        assert!(clamped.pos.x >= 0.0);
        assert!(clamped.pos.y <= map.y - view.y / 1.0);
        assert!(clamped.pos.y >= 0.0);
    }

    #[test]
    fn clamp_camera_centers_when_viewport_exceeds_map() {
        let map = Vec2::new(100.0, 100.0);
        let view = Vec2::new(400.0, 300.0);
        let cam = Camera { pos: Vec2::new(50.0, 50.0), zoom: 1.0 };
        let clamped = clamp_camera(&cam, map, view);
        assert!((clamped.pos.x - (100.0 - 400.0) / 2.0).abs() < 1e-3);
        assert!((clamped.pos.y - (100.0 - 300.0) / 2.0).abs() < 1e-3);
    }

    #[test]
    fn map_draw_and_uv_centers_when_viewport_exceeds_map() {
        let map = Vec2::new(100.0, 100.0);
        let view = Vec2::new(400.0, 300.0);
        let zoom = 0.25;
        let cam = Camera { pos: Vec2::ZERO, zoom };
        let rect = Rect::from_min_size(Pos2::ZERO, view);
        let (draw_rect, uv) = map_draw_and_uv(&cam, map, rect);
        // Natural size: 100 * 0.25 = 25 px. Centered in 400x300 view.
        assert!((draw_rect.size().x - 25.0).abs() < 1e-3);
        assert!((draw_rect.size().y - 25.0).abs() < 1e-3);
        assert!((draw_rect.min.x - (400.0 - 25.0) / 2.0).abs() < 1e-3);
        assert!((draw_rect.min.y - (300.0 - 25.0) / 2.0).abs() < 1e-3);
        // UV full map on both axes (centered).
        assert!((uv.min.x - 0.0).abs() < 1e-6 && (uv.max.x - 1.0).abs() < 1e-6);
        assert!((uv.min.y - 0.0).abs() < 1e-6 && (uv.max.y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn map_draw_and_uv_full_viewport_when_viewport_smaller() {
        let map = Vec2::new(1000.0, 800.0);
        let view = Vec2::new(400.0, 300.0);
        let cam = Camera { pos: Vec2::new(100.0, 50.0), zoom: 1.0 };
        let rect = Rect::from_min_size(Pos2::ZERO, view);
        let (draw_rect, uv) = map_draw_and_uv(&cam, map, rect);
        assert!((draw_rect.size().x - 400.0).abs() < 1e-3);
        assert!((draw_rect.size().y - 300.0).abs() < 1e-3);
        assert!((draw_rect.min.x - 0.0).abs() < 1e-3);
        assert!((draw_rect.min.y - 0.0).abs() < 1e-3);
        assert!((uv.min.x - 0.1).abs() < 1e-3);
        assert!((uv.max.x - 0.5).abs() < 1e-3);
        assert!((uv.min.y - 0.0625).abs() < 1e-3);
        assert!((uv.max.y - 0.4375).abs() < 1e-3);
    }

    #[test]
    fn pan_step_is_zoom_independent_screen_speed() {
        let step = pan_step(Vec2::new(1.0, 0.0), 1.0, 2.0);
        // 480 px/s screen speed / zoom 2.0 = 240 map px
        assert!((step.x - 240.0).abs() < 1e-3);
        assert_eq!(step.y, 0.0);
    }

    #[test]
    fn edge_direction_triggers_near_edges() {
        let view = Vec2::new(800.0, 600.0);
        assert_eq!(edge_direction(Vec2::new(5.0, 300.0), view, 20.0), Vec2::new(-1.0, 0.0));
        assert_eq!(edge_direction(Vec2::new(795.0, 300.0), view, 20.0), Vec2::new(1.0, 0.0));
        assert_eq!(edge_direction(Vec2::new(400.0, 300.0), view, 20.0), Vec2::ZERO);
    }
}
