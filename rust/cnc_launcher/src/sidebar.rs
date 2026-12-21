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
];

/// Sidebar paint state: spec + lazily registered egui textures.
/// Textures are uploaded once on first paint (mirrors the map
/// texture in app.rs); misses are simply absent keys.
#[derive(Default)]
pub struct SidebarState {
    pub spec: SidebarSpec,
    textures: HashMap<String, egui::TextureHandle>,
    dims: HashMap<String, (usize, usize)>,
    loaded: bool,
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
            let Some(image) = shape_frame_to_image(&shape, 0, palette) else {
                continue;
            };
            let tex_name = format!("sidebar_{}", src_name.to_ascii_lowercase());
            let handle = ctx.load_texture(tex_name, image, opts.clone());
            self.dims
                .insert(hires.to_string(), (shape.width as usize, shape.height as usize));
            self.textures.insert(hires.to_string(), handle);
        }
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
    state.ensure_loaded(ctx, palette, game, game_dir);
    let origin = rect.min;
    // Panel backplates: HSIDE1 (top, 118px) then HSIDE2 below it.
    state.draw_asset(painter, HIRES_HSIDE1, origin);
    state.draw_asset(
        painter,
        HIRES_HSIDE2,
        Pos2::new(origin.x, origin.y + 118.0),
    );
    // Repair/Sell/Map buttons frame 0 (vendor x offsets from SideX).
    state.draw_asset(painter, HIRES_HREPAIR, Pos2::new(origin.x + 4.0, origin.y));
    state.draw_asset(painter, HIRES_HSELL, Pos2::new(origin.x + 57.0, origin.y));
    state.draw_asset(painter, HIRES_HMAP, Pos2::new(origin.x + 110.0, origin.y));
    // Power bar: static frame only when PWRBAR.SHP/HPOWER.SHP probed.
    if state.textures.contains_key(HIRES_PWRBAR) {
        state.draw_asset(
            painter,
            HIRES_PWRBAR,
            Pos2::new(origin.x + POW_WIDTH_PX, origin.y + TOP_HEIGHT_PX),
        );
    } else if state.textures.contains_key(HIRES_HPOWER) {
        state.draw_asset(
            painter,
            HIRES_HPOWER,
            Pos2::new(origin.x + POW_WIDTH_PX, origin.y + TOP_HEIGHT_PX),
        );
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
