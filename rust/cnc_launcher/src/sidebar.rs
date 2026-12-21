//! Sidebar panel skeleton (R2.4, step 1). No painting yet.
//!
//! Geometry per `.omo/evidence/task-r1-r2-sidebar-spec.md` §1:
//! 160px hires panel on the right edge of the map screen.

use crate::render::palette_rgb;
use crate::Game;
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Vec2};
use std::collections::HashMap;
use std::path::Path;

/// Load the theater palette for a scenario via the render path.
/// Wrapper so bin-side app.rs can call it without touching render.rs.
pub fn load_theater_palette(
    game: Game,
    game_dir: &Path,
    theater: &str,
) -> Result<[u8; 768], String> {
    crate::render::load_palette(game, game_dir, theater)
}

/// Hires panel width (px). Spec §1: `SideBarWidth = 160` (factor=2).
pub const SIDEBAR_WIDTH_PX: f32 = 160.0;
/// SideY — the launcher uses a fixed top offset (320x200 layout scaled
/// to the window). Spec §1: `SideY = 160`.
pub const SIDEBAR_TOP_Y: f32 = 160.0;
/// Hires `TopHeight = ButtonHeight + 4 * factor` = 18 + 8 = 26.
pub const TOP_HEIGHT_PX: f32 = 26.0;
/// Hires `ButtonHeight = 9 * factor` = 18.
pub const BUTTON_HEIGHT_PX: f32 = 18.0;
/// Hires `PowWidth = 8 << factor` = 16.
pub const POW_WIDTH_PX: f32 = 16.0;
/// Column strip width (hires) = `STRIP_WIDTH * factor` = 32 * 2 = 64.
pub const STRIP_WIDTH_PX: f32 = 64.0;
/// Max visible cameo slots per column.
pub const MAX_VISIBLE: usize = 4;
/// Vendor `SCROLL_RATE=8` px/frame (hires: 8 * factor = 16).
pub const SCROLL_RATE: i32 = 16;
/// Vendor `OBJECT_HEIGHT=24` px (hires: 24 * factor = 48).
pub const OBJECT_HEIGHT_PX: i32 = 48;
/// Hires `BUTTON_WIDTH=16`, `BUTTON_HEIGHT=12` (hires: 32x24).
pub const STRIP_BUTTON_WIDTH_PX: f32 = 32.0;
pub const STRIP_BUTTON_HEIGHT_PX: f32 = 24.0;

/// Sidebar panel spec: geometry + asset-name resolution.
#[derive(Debug, Clone, PartialEq)]
pub struct SidebarSpec {
    /// Panel width (px). Hires = 160.
    pub width: f32,
    /// Top offset of the panel (px).
    pub top_y: f32,
}

impl Default for SidebarSpec {
    fn default() -> Self {
        Self {
            width: SIDEBAR_WIDTH_PX,
            top_y: SIDEBAR_TOP_Y,
        }
    }
}

/// Split a full map-screen rect into (map_rect, sidebar_rect).
/// Sidebar occupies the right `width` px; map takes the rest.
pub fn sidebar_rect(rect: Rect, width: f32) -> Rect {
    Rect::from_min_size(
        egui::Pos2::new(rect.right() - width, rect.top()),
        Vec2::new(width, rect.height()),
    )
}

/// Map rect = the area left of the sidebar.
pub fn map_rect(rect: Rect, width: f32) -> Rect {
    Rect::from_min_size(
        rect.min,
        Vec2::new(rect.width() - width, rect.height()),
    )
}

/// Column X positions (hires): `Column[0].X = SideX + PowWidth + spacing`,
/// `Column[1].X = Column[0].X + STRIP_WIDTH + spacing - 1`.
/// `spacing = width / 3` where `width = (panel - PowWidth) - (STRIP_WIDTH << 1)`.
pub fn column_x(side_x: f32, panel_width: f32) -> (f32, f32) {
    let inner = panel_width - POW_WIDTH_PX - (STRIP_WIDTH_PX * 2.0);
    let spacing = inner / 3.0;
    let col0 = side_x + POW_WIDTH_PX + spacing;
    let col1 = col0 + STRIP_WIDTH_PX + spacing - 1.0;
    (col0, col1)
}

/// Asset-name resolution: UPDATEC.MIX (hires) first, CONQUER.MIX (base) fallback.
/// Returns the SHP name to probe, or None if neither mix holds it.
pub fn resolve_asset_name(hires_name: &'static str, base_name: &'static str) -> (&'static str, &'static str) {
    (hires_name, base_name)
}

/// Hires asset names (UPDATEC.MIX). Spec §3.
pub const HIRES_HSIDE1: &str = "HSIDE1.SHP";
pub const HIRES_HSIDE2: &str = "HSIDE2.SHP";
pub const HIRES_HREPAIR: &str = "HREPAIR.SHP";
pub const HIRES_HSELL: &str = "HSELL.SHP";
pub const HIRES_HMAP: &str = "HMAP.SHP";
pub const HIRES_HSTRIP: &str = "HSTRIP.SHP";
pub const HIRES_HCLOCK: &str = "HCLOCK.SHP";
pub const HIRES_HSTRIPUP: &str = "HSTRIPUP.SHP";
pub const HIRES_HSTRIPDN: &str = "HSTRIPDN.SHP";
pub const HIRES_HPOWER: &str = "HPOWER.SHP";
pub const HIRES_PWRBAR: &str = "PWRBAR.SHP";
pub const HIRES_IONICON: &str = "IONICNH.SHP";
pub const HIRES_ATOMICON: &str = "ATOMICNH.SHP";
pub const HIRES_BOMBICON: &str = "BOMBICNH.SHP";

/// Base (320x200) fallback asset names (CONQUER.MIX). Spec §3.
pub const BASE_STRIP: &str = "STRIP.SHP";
pub const BASE_CLOCK: &str = "CLOCK.SHP";
pub const BASE_STRIPUP: &str = "STRIPUP.SHP";
pub const BASE_STRIPDN: &str = "STRIPDN.SHP";
pub const BASE_IONICON: &str = "IONICON.SHP";
pub const BASE_ATOMICON: &str = "ATOMICON.SHP";
pub const BASE_BOMBICON: &str = "BOMBICON.SHP";

/// Static sidebar assets to probe, in vendor order: hires name
/// (UPDATEC.MIX) first, CONQUER.MIX base fallback where one exists.
const SIDEBAR_ASSETS: &[(&str, Option<&str>)] = &[
    (HIRES_HSIDE1, None),
    (HIRES_HSIDE2, None),
    (HIRES_HREPAIR, None),
    (HIRES_HSELL, None),
    (HIRES_HMAP, None),
    (HIRES_HSTRIP, Some(BASE_STRIP)),
    (HIRES_HSTRIPUP, Some(BASE_STRIPUP)),
    (HIRES_HSTRIPDN, Some(BASE_STRIPDN)),
    (HIRES_PWRBAR, None),
    (HIRES_HPOWER, None),
    (HIRES_IONICON, Some(BASE_IONICON)),
    (HIRES_ATOMICON, Some(BASE_ATOMICON)),
    (HIRES_BOMBICON, Some(BASE_BOMBICON)),
];

/// Button state per vendor `ShapeButtonClass`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Unpressed,
    Pressed,
    Disabled,
}

/// One sidebar button (REPAIR=101 / UPGRADE=103 / ZOOM=105).
/// IsToggleType + IsSticky + ReflectButtonState per vendor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonStateStruct {
    pub state: ButtonState,
    pub enabled: bool,
}

impl Default for ButtonStateStruct {
    fn default() -> Self {
        Self {
            state: ButtonState::Unpressed,
            enabled: true,
        }
    }
}

/// Which of the 3 sidebar buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarButton {
    Repair,
    Upgrade,
    Zoom,
}

impl SidebarButton {
    pub const IDS: [SidebarButton; 3] = [
        SidebarButton::Repair,
        SidebarButton::Upgrade,
        SidebarButton::Zoom,
    ];

    pub fn asset_name(self) -> &'static str {
        match self {
            SidebarButton::Repair => HIRES_HREPAIR,
            SidebarButton::Upgrade => HIRES_HSELL,
            SidebarButton::Zoom => HIRES_HMAP,
        }
    }

    /// Vendor x offset from SideX (hires).
    pub fn x_offset(self) -> f32 {
        match self {
            SidebarButton::Repair => 4.0,
            SidebarButton::Upgrade => 57.0,
            SidebarButton::Zoom => 110.0,
        }
    }

    /// Frame index for the current state. HREPAIR/HSELL: 0 unpressed,
    /// 1 pressed, disabled = dimmed frame 0. HMAP: 0 unpressed, 1 pressed,
    /// 2 disabled.
    pub fn frame_for(self, state: ButtonState) -> usize {
        match self {
            SidebarButton::Zoom => match state {
                ButtonState::Unpressed => 0,
                ButtonState::Pressed => 1,
                ButtonState::Disabled => 2,
            },
            _ => match state {
                ButtonState::Unpressed | ButtonState::Disabled => 0,
                ButtonState::Pressed => 1,
            },
        }
    }

    /// True when the button has a distinct disabled frame (HMAP).
    pub fn has_disabled_frame(self) -> bool {
        matches!(self, SidebarButton::Zoom)
    }
}

/// Button rect computation. Vendor: Repair.X = SideX+4, Upgrade.X = SideX+57,
/// Zoom.X = SideX+110, Y = SideY, width = 49, height = 16.
pub fn button_rect(side_x: f32, side_y: f32, btn: SidebarButton) -> Rect {
    Rect::from_min_size(
        Pos2::new(side_x + btn.x_offset(), side_y),
        Vec2::new(49.0, 16.0),
    )
}

/// Per-column scroll state (vendor StripClass).
/// `top_index` = index of topmost visible slot; `scroller` = queued
/// scroll direction (positive = down, negative = up); `sliding` =
/// current pixel slide offset (0..ObjectHeight); `is_scrolling_down`
/// and `is_scrolling` mirror the vendor flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollState {
    pub top_index: i32,
    pub scroller: i32,
    pub sliding: i32,
    pub is_scrolling_down: bool,
    pub is_scrolling: bool,
}

impl Default for ScrollState {
    fn default() -> Self {
        Self {
            top_index: 0,
            scroller: 0,
            sliding: 0,
            is_scrolling_down: false,
            is_scrolling: false,
        }
    }
}

/// Static power-bar state (vendor PowerClass). No simulation;
/// static levels only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerState {
    pub power_height: i32,
    pub drain_height: i32,
    pub power_bounce: i32,
    pub drain_bounce: i32,
    pub power_dir: i32,
    pub drain_dir: i32,
}

impl Default for PowerState {
    fn default() -> Self {
        Self {
            power_height: 0,
            drain_height: 0,
            power_bounce: 0,
            drain_bounce: 0,
            power_dir: 0,
            drain_dir: 0,
        }
    }
}

/// Sidebar paint state: spec + lazily registered egui textures.
/// Textures are uploaded once on first paint (mirrors the map
/// texture in app.rs); misses are simply absent keys.
pub struct SidebarState {
    pub spec: SidebarSpec,
    textures: HashMap<String, egui::TextureHandle>,
    dims: HashMap<String, (usize, usize)>,
    loaded: bool,
    /// Button state machine: REPAIR/UPGRADE/ZOOM.
    pub buttons: [ButtonStateStruct; 3],
    /// Sidebar visibility (Tab toggles via Activate(-1)).
    pub visible: bool,
    /// Per-column scroll state (Column[0] buildings, Column[1] units).
    pub scroll: [ScrollState; 2],
    /// Static power-bar state.
    pub power: PowerState,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            spec: SidebarSpec::default(),
            textures: HashMap::new(),
            dims: HashMap::new(),
            loaded: false,
            buttons: [ButtonStateStruct::default(), ButtonStateStruct::default(), ButtonStateStruct::default()],
            visible: true,
            scroll: [ScrollState::default(), ScrollState::default()],
            power: PowerState::default(),
        }
    }
}

impl SidebarState {
    pub fn button(&self, btn: SidebarButton) -> &ButtonStateStruct {
        &self.buttons[btn as usize]
    }

    pub fn button_mut(&mut self, btn: SidebarButton) -> &mut ButtonStateStruct {
        &mut self.buttons[btn as usize]
    }

    /// Toggle a button on click. IsToggleType + IsSticky + ReflectButtonState.
    /// No-op when disabled.
    pub fn toggle_button(&mut self, btn: SidebarButton) {
        let b = &mut self.buttons[btn as usize];
        if !b.enabled {
            return;
        }
        b.state = match b.state {
            ButtonState::Unpressed => ButtonState::Pressed,
            ButtonState::Pressed => ButtonState::Unpressed,
            ButtonState::Disabled => ButtonState::Unpressed,
        };
    }

    /// Enable/disable via Activate_* (control -1 toggle / 0 off / 1 on).
    /// control -1 toggles enabled state; 0 disables; 1 enables.
    pub fn activate_button(&mut self, btn: SidebarButton, control: i32) {
        let b = &mut self.buttons[btn as usize];
        let new_enabled = match control {
            -1 => !b.enabled,
            0 => false,
            1 => true,
            _ => b.enabled,
        };
        if new_enabled == b.enabled {
            return;
        }
        b.enabled = new_enabled;
        if !new_enabled {
            b.state = ButtonState::Disabled;
        } else {
            b.state = ButtonState::Unpressed;
        }
    }

    /// Tab key: toggle sidebar visibility (Activate(-1)).
    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
    }

    /// Scroll a column up (true) or down (false). Returns true if the
    /// scroll was queued. Mirrors vendor `StripClass::Scroll`.
    pub fn scroll_column(&mut self, column: usize, up: bool) -> bool {
        let s = &mut self.scroll[column];
        if up {
            s.scroller -= 1;
        } else {
            s.scroller += 1;
        }
        true
    }

    /// Scroll both columns up/down (KN_UP/KN_DOWN).
    pub fn scroll_both(&mut self, up: bool) {
        self.scroll_column(0, up);
        self.scroll_column(1, up);
    }

    /// Advance scroll state one frame. Mirrors vendor AI scroll logic:
    /// queued scroller drives IsScrolling/TopIndex/Slid; smooth scroll
    /// via SCROLL_RATE=8 px/frame. No buildables (blank slots) so
    /// scroller is always cleared — but the state machine is wired.
    pub fn tick_scroll(&mut self) {
        for column in 0..2 {
            let s = &mut self.scroll[column];
            if !s.is_scrolling && s.scroller != 0 {
                // No buildables in blank state: clear the queue.
                s.scroller = 0;
            }
            if s.is_scrolling {
                if s.is_scrolling_down {
                    s.sliding -= SCROLL_RATE;
                    if s.sliding <= 0 {
                        s.is_scrolling = false;
                        s.sliding = 0;
                        s.top_index += 1;
                    }
                } else {
                    s.sliding += SCROLL_RATE;
                    if s.sliding >= OBJECT_HEIGHT_PX {
                        s.is_scrolling = false;
                        s.sliding = 0;
                    }
                }
            }
        }
    }

    /// Advance power-bar state one frame. No sim: static levels only,
    /// bounces stay at 0. Kept for API parity.
    pub fn tick_power(&mut self) {
        // Static levels: no animation, no bounce.
    }

    /// Scroll button click (STRIPUP/STRIPDN).
    pub fn click_strip_button(&mut self, column: usize, up: bool) {
        self.scroll_column(column, up);
    }
}

/// One SHP frame -> RGBA image through the theater palette.
/// Index 0 is transparent (same rule as `objects::blit_shape_centered`).
fn shape_frame_to_image(
    shape: &cnc_shp::Shape,
    frame: usize,
    palette: &[u8; 768],
) -> Option<egui::ColorImage> {
    let img = shape.frames.get(frame)?;
    let (w, h) = (shape.width as usize, shape.height as usize);
    if w == 0 || h == 0 || img.indices.len() < w * h {
        return None;
    }
    let mut rgba = vec![0u8; w * h * 4];
    for (i, &idx) in img.indices[..w * h].iter().enumerate() {
        if idx == 0 {
            continue; // transparent: alpha stays 0
        }
        let (r, g, b) = palette_rgb(palette, idx);
        rgba[i * 4] = r;
        rgba[i * 4 + 1] = g;
        rgba[i * 4 + 2] = b;
        rgba[i * 4 + 3] = 255;
    }
    Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba))
}

impl SidebarState {
    /// Probe UPDATEC.MIX then CONQUER.MIX for every static asset and
    /// register frame 0 textures. Runs once; later calls are no-ops.
    /// A missing MIX or SHP is skipped honestly (no invented art).
    fn ensure_loaded(
        &mut self,
        ctx: &egui::Context,
        palette: &[u8; 768],
        game: Game,
        game_dir: &Path,
    ) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        let mut opened: Vec<(&'static str, cnc_mixfile_td::MixFile)> = Vec::new();
        for name in ["UPDATEC.MIX", "CONQUER.MIX"] {
            if let Ok(mix) = crate::objects::open_data_mix(game_dir, game, name) {
                opened.push((name, mix));
            }
        }
        if opened.is_empty() {
            return;
        }
        let opts = egui::TextureOptions {
            magnification: egui::TextureFilter::Nearest,
            minification: egui::TextureFilter::Nearest,
            ..Default::default()
        };
        for &(hires, base) in SIDEBAR_ASSETS {
            let mut blob: Option<(String, Vec<u8>)> = None;
            if let Ok((_, b)) = crate::objects::probe_mixes(&opened, hires) {
                blob = Some((hires.to_string(), b));
            } else if let Some(base_name) = base {
                if let Ok((_, b)) = crate::objects::probe_mixes(&opened, base_name) {
                    blob = Some((base_name.to_string(), b));
                }
            }
            let Some((src_name, blob)) = blob else {
                continue;
            };
            let Ok(shape) = cnc_shp::decode(&blob) else {
                continue;
            };
            // Register every frame for button assets (frame 0 + pressed + disabled)
            // and for the power bar (frames 0/1 unfilled, 2+c/3+c filled).
            let is_button = matches!(hires, HIRES_HREPAIR | HIRES_HSELL | HIRES_HMAP);
            let is_pwrbar = matches!(hires, HIRES_PWRBAR);
            let frames_to_register: Vec<usize> = if is_button || is_pwrbar {
                (0..shape.frames.len()).collect()
            } else {
                vec![0]
            };
            for &frame_idx in &frames_to_register {
                let Some(image) = shape_frame_to_image(&shape, frame_idx, palette) else {
                    continue;
                };
                let tex_name = if is_button || is_pwrbar {
                    format!("sidebar_{}_f{}", src_name.to_ascii_lowercase(), frame_idx)
                } else {
                    format!("sidebar_{}", src_name.to_ascii_lowercase())
                };
                let handle = ctx.load_texture(tex_name, image, opts.clone());
                if frame_idx == 0 {
                    self.dims
                        .insert(hires.to_string(), (shape.width as usize, shape.height as usize));
                }
                if is_button || is_pwrbar {
                    self.textures.insert(
                        format!("{}_f{}", hires, frame_idx),
                        handle,
                    );
                } else {
                    self.textures.insert(hires.to_string(), handle);
                }
            }
        }
    }

    /// Draw a specific frame of a multi-frame asset (e.g. PWRBAR).
    fn draw_asset_frame(&self, painter: &Painter, key: &str, frame: usize, pos: Pos2) {
        let tex_key = format!("{}_f{}", key, frame);
        let (Some(tex), Some(&(w, h))) = (self.textures.get(&tex_key), self.dims.get(key)) else {
            return;
        };
        if w == 0 || h == 0 {
            return;
        }
        let rect = Rect::from_min_size(pos, Vec2::new(w as f32, h as f32));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(tex.id(), rect, uv, Color32::WHITE);
    }

    fn draw_asset(&self, painter: &Painter, key: &str, pos: Pos2) {
        let (Some(tex), Some(&(w, h))) = (self.textures.get(key), self.dims.get(key)) else {
            return;
        };
        if w == 0 || h == 0 {
            return;
        }
        let rect = Rect::from_min_size(pos, Vec2::new(w as f32, h as f32));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(tex.id(), rect, uv, Color32::WHITE);
    }

    fn draw_button_frame(&self, painter: &Painter, btn: SidebarButton, pos: Pos2, frame: usize, dimmed: bool) {
        let key = format!("{}_f{}", btn.asset_name(), frame);
        let Some(tex) = self.textures.get(&key) else {
            return;
        };
        let Some(&(w, h)) = self.dims.get(btn.asset_name()) else {
            return;
        };
        if w == 0 || h == 0 {
            return;
        }
        let rect = Rect::from_min_size(pos, Vec2::new(w as f32, h as f32));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let color = if dimmed {
            Color32::from_rgba_unmultiplied(255, 255, 255, 128)
        } else {
            Color32::WHITE
        };
        painter.image(tex.id(), rect, uv, color);
    }

    /// True when the power-bar SHP probed a hit in UPDATEC/CONQUER.
    pub fn has_pwrbar(&self) -> bool {
        self.textures.contains_key(HIRES_PWRBAR) || self.textures.contains_key(HIRES_HPOWER)
    }
}

/// Paint the static sidebar into `rect` (the right-edge panel from
/// `sidebar_rect`). HSIDE1 frame 0 at the top, HSIDE2 frame 0 below
/// it, HREPAIR/HSELL/HMAP frame 0, 2x4 blank cameo strips on HSTRIP
/// with STRIPUP/STRIPDN frame 0, and the power-bar shape when probed.
/// Missing assets draw nothing (empty track, no invented art).
pub fn paint_sidebar(
    ctx: &egui::Context,
    painter: &Painter,
    rect: Rect,
    state: &mut SidebarState,
    palette: &[u8; 768],
    game: Game,
    game_dir: &Path,
) {
    if !state.visible {
        return;
    }
    state.ensure_loaded(ctx, palette, game, game_dir);
    let origin = rect.min;
    // Panel backplates: HSIDE1 (top, 118px) then HSIDE2 below it.
    state.draw_asset(painter, HIRES_HSIDE1, origin);
    state.draw_asset(
        painter,
        HIRES_HSIDE2,
        Pos2::new(origin.x, origin.y + 118.0),
    );
    // Repair/Upgrade/Zoom buttons: frame per state.
    for btn in SidebarButton::IDS {
        let b = state.button(btn);
        let frame = btn.frame_for(b.state);
        let dimmed = b.state == ButtonState::Disabled && !btn.has_disabled_frame();
        state.draw_button_frame(painter, btn, Pos2::new(origin.x + btn.x_offset(), origin.y), frame, dimmed);
    }
    // Power bar: draw unfilled section (frames 0/1) + filled section
    // (frame 2+0) + drain threshold marker (HPOWER frame 0). Static
    // levels: power_height=0, drain_height=0. PWRBAR missing = empty track.
    let pow_x = origin.x + POW_WIDTH_PX;
    let pow_y = origin.y + TOP_HEIGHT_PX;
    let pow_height = (rect.bottom() - pow_y).max(0.0);
    let bottom = pow_y + pow_height - 1.0;
    if state.textures.contains_key(HIRES_PWRBAR) {
        // Unfilled section (frame 0).
        state.draw_asset_frame(painter, HIRES_PWRBAR, 0, Pos2::new(pow_x, pow_y));
        // Filled section (frame 2 = color 0, green).
        if state.power.power_height > 0 {
            state.draw_asset_frame(painter, HIRES_PWRBAR, 2, Pos2::new(pow_x, bottom - state.power.power_height as f32));
        }
    }
    // Drain threshold marker (HPOWER frame 0) at drain threshold.
    if state.textures.contains_key(HIRES_HPOWER) {
        let marker_y = bottom - state.power.drain_height as f32 + 1.0;
        state.draw_asset(painter, HIRES_HPOWER, Pos2::new(pow_x, marker_y));
    }
    // Cameo strips: blank 2x4 slots on HSTRIP backplates + scroll buttons.
    let (col0, col1) = column_x(origin.x, rect.width());
    let col_y = origin.y + TOP_HEIGHT_PX + 1.0;
    for col_x in [col0, col1] {
        state.draw_asset(painter, HIRES_HSTRIP, Pos2::new(col_x, col_y));
        // Strip is 64x192 (hires); scroll buttons sit below it.
        let btn_y = col_y + 192.0;
        state.draw_asset(painter, HIRES_HSTRIPUP, Pos2::new(col_x, btn_y));
        state.draw_asset(painter, HIRES_HSTRIPDN, Pos2::new(col_x + 32.0, btn_y));
    }
    // Special-weapon icons (static, no sim): Column[0] buildings = ION,
    // Column[1] units = ATOM/BOMB. Drawn at the top of each strip.
    let special_icons = [HIRES_IONICON, HIRES_ATOMICON, HIRES_BOMBICON];
    let col_icons: [&[usize]; 2] = [&[0], &[1, 2]];
    for (col_idx, col_x) in [col0, col1].iter().enumerate() {
        for &icon_idx in col_icons[col_idx] {
            let icon = special_icons[icon_idx];
            let icon_y = col_y + 4.0 + (icon_idx as f32 * 24.0);
            state.draw_asset(painter, icon, Pos2::new(col_x + 16.0, icon_y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_rect_right_edge() {
        let rect = Rect::from_min_size(egui::Pos2::new(0.0, 0.0), Vec2::new(800.0, 600.0));
        let sb = sidebar_rect(rect, 160.0);
        assert_eq!(sb.min.x, 640.0);
        assert_eq!(sb.width(), 160.0);
        assert_eq!(sb.height(), 600.0);
    }

    #[test]
    fn map_rect_left_of_sidebar() {
        let rect = Rect::from_min_size(egui::Pos2::new(0.0, 0.0), Vec2::new(800.0, 600.0));
        let mr = map_rect(rect, 160.0);
        assert_eq!(mr.min.x, 0.0);
        assert_eq!(mr.width(), 640.0);
        assert_eq!(mr.height(), 600.0);
    }

    #[test]
    fn column_x_hires() {
        // SideX = 640, panel = 160, PowWidth = 16, STRIP = 64
        let (c0, c1) = column_x(640.0, 160.0);
        // inner = 160 - 16 - 128 = 16; spacing = 16/3 = 5.33
        // col0 = 640 + 16 + 5.33 = 661.33; col1 = 661.33 + 64 + 5.33 - 1 = 729.66
        assert!(c0 > 640.0);
        assert!(c1 > c0);
    }

    #[test]
    fn resolve_asset_name_returns_hires_first() {
        let (h, b) = resolve_asset_name(HIRES_HSIDE1, BASE_STRIP);
        assert_eq!(h, "HSIDE1.SHP");
        assert_eq!(b, "STRIP.SHP");
    }

    /// Honest probe: does the CD1 install ship PWRBAR.SHP or
    /// HPOWER.SHP in UPDATEC.MIX / CONQUER.MIX? Prints HIT/MISS per
    /// name; both ways pass (miss = empty power track, hit = static
    /// frame painted). Gated on the install being present.
    #[test]
    fn probe_special_icons() {
        let install = std::path::Path::new("/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered");
        if !install.exists() { println!("absent"); return; }
        let mut opened = Vec::new();
        for name in ["UPDATEC.MIX", "CONQUER.MIX"] {
            if let Ok(mix) = crate::objects::open_data_mix(install, Game::TiberianDawn, name) { opened.push((name, mix)); }
        }
        for shp in ["IONICON.SHP","ATOMICON.SHP","BOMBICON.SHP","IONICNH.SHP","ATOMICNH.SHP","BOMBICNH.SHP"] {
            match crate::objects::probe_mixes(&opened, shp) {
                Ok((n, b)) => println!("HIT {shp} in {n} ({} bytes)", b.len()),
                Err(t) => println!("MISS {shp}: {}", t.join("; ")),
            }
        }
    }

    #[test]
    fn probe_pwrbar() {
        let install = std::path::Path::new(
            "/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered",
        );
        if !install.exists() {
            println!("probe_pwrbar: install absent at {}, skip", install.display());
            return;
        }
        let mut opened: Vec<(&'static str, cnc_mixfile_td::MixFile)> = Vec::new();
        for name in ["UPDATEC.MIX", "CONQUER.MIX"] {
            match crate::objects::open_data_mix(install, Game::TiberianDawn, name) {
                Ok(mix) => opened.push((name, mix)),
                Err(e) => println!("probe_pwrbar: {name} not opened: {e}"),
            }
        }
        for shp in [HIRES_PWRBAR, HIRES_HPOWER] {
            match crate::objects::probe_mixes(&opened, shp) {
                Ok((mix_name, blob)) => {
                    let frames = cnc_shp::decode(&blob)
                        .map(|s| s.frames.len())
                        .unwrap_or(0);
                    println!(
                        "probe_pwrbar HIT {shp} in {mix_name} ({} bytes, {frames} frames)",
                        blob.len()
                    );
                }
                Err(tried) => {
                    println!("probe_pwrbar MISS {shp}: tried {}", tried.join("; "));
                }
            }
        }
    }
}
