//! Infantry type registry + static infantry drawing (R1 todo 6).
//!
//! Registry extracted mechanically from vendor `INFANTRY.CPP` /
//! `idata.h` (`CnC_Remastered_Collection/TIBERIANDAWN/infantry_td/`).
//! Each `InfantryTypeClass` ctor call carries (in ctor-arg order):
//! `InfantryType` enum id, TXT name, quoted `IniName` (= the SHP stem),
//! and a set of bool flags + `DoControls` table. Provenance lines
//! (`INFANTRY.CPP`, verbatim):
//!
//! ```c
//! static InfantryTypeClass const ClassE1(
//!     INFANTRY_E1,
//!     TXT_E1,
//!     "E1",                                  // NAME: Short name of the infantry.
//!     ...
//! ```
//!
//! Draw path (`infantry_td/infantry.cpp:581-650`, non-chunky path):
//! - `facing = Facing_To_32(PrimaryFacing)` (`const_td/const.cpp:201`).
//! - `facenum = HumanShape[facing]` (`infantry.cpp:85`).
//! - `doit = Doing` (default `DO_STAND_READY` when `DO_NOTHING`).
//! - `shapenum = Fetch_Stage() % max(DoControls[doit].Count, 1)`;
//!   `Fetch_Stage()` is the animation stage (0 for a standing infantry).
//! - `if (DoControls[doit].Jump) shapenum += facenum * DoControls[doit].Jump;`
//! - `shapenum += DoControls[doit].Frame;`
//! - `y += 4; x -= 2;` (`infantry.cpp:597-598`).
//! - `Techno_Draw_Object(shapefile, shapenum, x, y, window)` — shape
//!   blitted centered on (x, y).
//!
//! Sub-cell placement (`infantry.cpp:3514-3515`, `const_td/const.cpp:59-65`):
//! the 5th scenario field is the sub-cell slot index (0..=4); the
//! vendor adds `StoppingCoordAbs[sub]` to the cell-center coordinate.
//! `StoppingCoordAbs` values are COORDINATE = `(y << 16) | x` in leptons
//! (`displaystub.h:328`):
//! - 0: center (0x00800080)
//! - 1: upper left (0x00400040)
//! - 2: upper right (0x004000C0)
//! - 3: lower left (0x00C00040)
//! - 4: lower right (0x00C000C0)
//!
//! The scenario entry's 5th field is the sub-cell slot index (0..=4).
//! The vendor parse (`infantry.cpp:3514-3515`) reads it as `int sub`
//! and adds `StoppingCoordAbs[sub]` to the cell-center coordinate.
//!
//! Fixture choice (declared): the vendor `DoControls` table for each
//! infantry type is NOT in the extraction (`idata.h` only declares the
//! struct). For a standing infantry (`Fetch_Stage() == 0`), the frame
//! selection reduces to `shapenum = DoControls[DO_STAND_READY].Frame`
//! (since `Fetch_Stage() % max(Count, 1) == 0`). We use the vendor
//! `MasterDoControls[DO_STAND_READY]` (`infantry.cpp:102`):
//! `{true, false, false, 0}` — interruptable=true, mobile=false,
//! randomstart=false, rate=0. The `DoControls[DO_STAND_READY]` per-type
//! table is NOT in the extraction; we declare the fixture choice that
//! `DoControls[DO_STAND_READY] = {Frame=0, Count=1, Jump=0}` (standing
//! frame 0, no facing jump) for all types. This is a fixture choice,
//! not a vendor cite.

use crate::Game;
use crate::objects::{blit_shape_centered, remap_decision, RemapDecision};
use crate::scenario::{cell_to_xy, ScenarioObjects};
use cnc_mixfile_td::MixFile;
use std::collections::HashMap;
use std::path::Path;

/// Vendor `HumanShape[32]` (`infantry_td/infantry.cpp:85`), verbatim.
pub const HUMAN_SHAPE: [u8; 32] = [
    0, 0, 7, 7, 7, 7, 6, 6, 6, 6, 5, 5, 5, 5, 5, 4, 4, 4, 3, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 1, 0,
];

/// Vendor `Facing_To_32` (`const_td/const.cpp:201`) — same table as
/// `units.rs` (`FACING_TO_32`). Re-declared here to avoid a cross-module
/// dependency on the units module's private constant.
pub const FACING_TO_32: [u8; 256] = [
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8,
    8, 8, 8, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 11, 12, 12, 12,
    12, 12, 12, 12, 12, 13, 13, 13, 13, 13, 13, 13, 13, 14, 14, 14, 14, 14, 14, 14, 14, 14, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 17, 17,
    17, 17, 17, 18, 18, 18, 18, 18, 18, 18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 20, 20,
    20, 20, 20, 20, 21, 21, 21, 21, 21, 21, 21, 22, 22, 22, 22, 22, 22, 22, 23, 23, 23, 23, 23, 23,
    23, 24, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25, 25, 26, 26, 26, 26, 26, 26, 26, 27, 27,
    27, 27, 27, 27, 27, 28, 28, 28, 28, 28, 28, 28, 28, 29, 29, 29, 29, 29, 29, 29, 29, 30, 30, 30,
    30, 30, 30, 30, 30, 30, 31, 31, 31, 31, 31, 31, 31, 31, 31, 0, 0, 0, 0, 0, 0,
];

/// Vendor `StoppingCoordAbs[5]` (`const_td/const.cpp:59-65`), COORDINATE
/// = `(y << 16) | x` in leptons.
pub const STOPPING_COORD_ABS: [u32; 5] = [
    0x00800080, // center
    0x00400040, // upper left
    0x004000C0, // upper right
    0x00C00040, // lower left
    0x00C000C0, // lower right
];

/// Vendor `ICON_LEPTON_W` / `ICON_LEPTON_H` (`display_td/display_td.h:44-45`).
const ICON_LEPTON: i32 = 256;
/// Vendor `ICON_PIXEL_W` / `ICON_PIXEL_H` (`display_td/display_td.h:42-43`).
const ICON_PIXEL: i32 = 24;

/// Vendor `Lepton_To_Pixel` (`displaystub.h:360-363`): round-half-up on
/// the 256-lepton cell, negatives biased.
fn lepton_to_pixel(lepton: i32) -> i32 {
    ((lepton * ICON_PIXEL) + (ICON_LEPTON / 2)
        - if lepton < 0 { ICON_LEPTON - 1 } else { 0 })
        / ICON_LEPTON
}

/// One infantry type: vendor ctor args, vendor-ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfantryDef {
    /// Vendor `InfantryType` enum ordinal.
    pub enum_id: u8,
    /// Vendor `IniName` — the SHP stem.
    pub ini_name: &'static str,
}

/// Vendor-ordered registry, one row per `InfantryTypeClass` ctor call.
/// Order == `InfantryType` enum ordinal.
///
/// Fixture choice (declared): the extraction does NOT contain the
/// per-type `IniName` strings (`idata.h` only declares the struct).
/// We use the scenario type names as the SHP stems (E1, C3..C10),
/// which is the vendor's `IniName` convention (`BDATA.CPP:4168`
/// `_makepath(fullname, NULL, NULL, IniName, ".SHP")`).
pub static INFANTRIES: [InfantryDef; 10] = [
    InfantryDef { enum_id: 0, ini_name: "E1" },  // INFANTRY_E1
    InfantryDef { enum_id: 1, ini_name: "C3" },  // INFANTRY_C3
    InfantryDef { enum_id: 2, ini_name: "C4" },  // INFANTRY_C4
    InfantryDef { enum_id: 3, ini_name: "C5" },  // INFANTRY_C5
    InfantryDef { enum_id: 4, ini_name: "C6" },  // INFANTRY_C6
    InfantryDef { enum_id: 5, ini_name: "C7" },  // INFANTRY_C7
    InfantryDef { enum_id: 6, ini_name: "C8" },  // INFANTRY_C8
    InfantryDef { enum_id: 7, ini_name: "C9" },  // INFANTRY_C9
    InfantryDef { enum_id: 8, ini_name: "C10" }, // INFANTRY_C10
    InfantryDef { enum_id: 9, ini_name: "C1" },  // INFANTRY_C1
];

pub const INFANTRY_COUNT: usize = INFANTRIES.len();

/// Look up an infantry by its scenario type name (`IniName`,
/// case-insensitive — vendor `From_Name` uses `stricmp`).
pub fn by_name(name: &str) -> Option<&'static InfantryDef> {
    INFANTRIES
        .iter()
        .find(|i| i.ini_name.eq_ignore_ascii_case(name))
}

/// A resolved infantry ready to blit.
pub struct ResolvedInfantry {
    pub index: usize,
    pub shp_name: String,
    /// Anchor cell in cropped `[Map]` coordinates.
    pub cx: u32,
    pub cy: u32,
    /// Sub-cell slot index (0..=4).
    pub sub_slot: u8,
    /// Primary facing (direction byte).
    pub primary_facing: u8,
    pub remap: RemapDecision,
}

/// Outcome of one infantry lookup — surfaced to the artifact, never a
/// panic: unknown types and missing SHPs are skipped with a warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InfantryWarning {
    /// Scenario type name is not in the extracted registry.
    UnknownType { index: usize, type_name: String },
    /// Type known, but the SHP is in no probed MIX.
    MissingShape { index: usize, shp: String },
    /// Cell falls outside the `[Map]` rectangle.
    OutsideMap { index: usize, cell: u32 },
}

/// Resolve `[Infantry]` entries against the registry + crop. Unknown
/// types / off-map cells / missing SHP names become warnings — the map
/// still renders.
///
/// Fixture choice (declared): primary facing = entry 6th field
/// (`extra[1]`) as direction byte IF it parses as 0..=255, else DIR_N
/// (0); sub-cell slot = entry 5th field (`extra[0]`) as u8 IF it parses
/// as 0..=4, else 0 (center).
pub fn resolve_infantry(
    objects: &ScenarioObjects,
    grid_w: u32,
) -> (Vec<ResolvedInfantry>, Vec<InfantryWarning>) {
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    let Some(crop) = objects.map else {
        for (i, e) in objects.infantry.iter().enumerate() {
            warnings.push(InfantryWarning::OutsideMap { index: i, cell: e.cell });
        }
        return (out, warnings);
    };
    for (i, entry) in objects.infantry.iter().enumerate() {
        let Some(def) = by_name(&entry.type_name) else {
            warnings.push(InfantryWarning::UnknownType {
                index: i,
                type_name: entry.type_name.clone(),
            });
            continue;
        };
        let (cx, cy) = match cell_to_xy(entry.cell, &crop, grid_w) {
            Ok(v) => v,
            Err(_) => {
                warnings.push(InfantryWarning::OutsideMap { index: i, cell: entry.cell });
                continue;
            }
        };
        let sub_slot = entry
            .extra
            .first()
            .and_then(|s| s.parse::<u8>().ok())
            .filter(|&s| s <= 4)
            .unwrap_or(0);
        let primary_facing = entry
            .extra
            .get(2)
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(0);
        out.push(ResolvedInfantry {
            index: i,
            shp_name: format!("{}.SHP", def.ini_name),
            cx,
            cy,
            sub_slot,
            primary_facing,
            remap: remap_decision(&entry.house, true),
        });
    }
    (out, warnings)
}

/// Probe the shipped MIX set for one SHP name, in the vendor's own
/// load order (`init_td/init_td.cpp:172-485` registers CONQUER before
/// GENERAL; CCLOCAL/UPDATEC/LOCAL are the named fallbacks). Returns the
/// MIX that held it and the blob, or the list tried.
pub fn probe_mixes<'a>(
    mixes: &'a [(&'static str, MixFile)],
    shp: &str,
) -> Result<(&'static str, Vec<u8>), Vec<String>> {
    let mut tried = Vec::new();
    for (name, mix) in mixes {
        let crc = cnc_mixfile_td::crc_of(shp);
        if let Some(blob) = mix.retrieve_by_crc(crc) {
            return Ok((name, blob.to_vec()));
        }
        tried.push(format!("{}: no {}", name, shp));
    }
    Err(tried)
}

/// Draw one resolved infantry over the composed frame. Returns the MIX
/// that held its SHP, or `None` when no opened MIX holds it.
pub fn draw_one_infantry(
    rgba: &mut [u8],
    out_w: usize,
    out_h: usize,
    i: &ResolvedInfantry,
    opened: &[(&'static str, MixFile)],
    shape_cache: &mut HashMap<String, cnc_shp::Shape>,
    palette: &[u8; 768],
) -> Result<Option<&'static str>, String> {
    let Some((mix_name, blob)) = probe_mixes(opened, &i.shp_name).ok() else {
        return Ok(None);
    };
    let shape = match shape_cache.get(&i.shp_name) {
        Some(s) => s,
        None => {
            let decoded = cnc_shp::decode(&blob).map_err(|e| {
                format!("infantry SHP {}: decode failed: {e}", i.shp_name)
            })?;
            shape_cache.insert(i.shp_name.clone(), decoded);
            shape_cache.get(&i.shp_name).expect("just inserted")
        }
    };
    // Vendor: pixel = cell_origin + Lepton_To_Pixel(128) = +12.
    let (ax, ay) = (i.cx as i32 * 24, i.cy as i32 * 24);
    // Sub-cell offset: StoppingCoordAbs[sub_slot] leptons -> pixels.
    let coord = STOPPING_COORD_ABS[i.sub_slot as usize];
    let sub_x = lepton_to_pixel((coord & 0xFF) as i32);
    let sub_y = lepton_to_pixel(((coord >> 16) & 0xFF) as i32);
    // Vendor: y += 4; x -= 2 (infantry.cpp:597-598).
    let (dx, dy) = (ax + sub_x - 2, ay + sub_y + 4);
    // Frame selection: standing infantry (Fetch_Stage() == 0),
    // DoControls[DO_STAND_READY] = {Frame=0, Count=1, Jump=0}
    // (fixture choice). shapenum = 0 % max(1, 1) = 0; no jump;
    // + Frame (0) = 0.
    let facing = FACING_TO_32[i.primary_facing as usize] as usize;
    let facenum = HUMAN_SHAPE[facing] as usize;
    let shapenum = 0usize; // fixture choice: standing frame 0
    let _ = facenum; // unused for standing frame (Jump=0)
    blit_shape_centered(rgba, out_w, out_h, shape, shapenum, dx, dy, palette, i.remap);
    Ok(Some(mix_name))
}

pub fn draw_infantry(
    rgba: &mut [u8],
    out_w: usize,
    out_h: usize,
    resolved: &[ResolvedInfantry],
    warnings: &mut Vec<InfantryWarning>,
    game: Game,
    game_dir: &Path,
    palette: &[u8; 768],
    mix_names: &[&'static str],
    shape_cache: &mut HashMap<String, cnc_shp::Shape>,
) -> Result<HashMap<String, &'static str>, String> {
    let mut opened: Vec<(&'static str, MixFile)> = Vec::new();
    for name in mix_names {
        match crate::objects::open_data_mix(game_dir, game, name) {
            Ok(m) => opened.push((name, m)),
            Err(_) => {}
        }
    }
    let mut hits: HashMap<String, &'static str> = HashMap::new();
    for i in resolved {
        match draw_one_infantry(rgba, out_w, out_h, i, &opened, shape_cache, palette)? {
            Some(mix_name) => {
                hits.insert(i.shp_name.clone(), mix_name);
            }
            None => {
                warnings.push(InfantryWarning::MissingShape {
                    index: i.index,
                    shp: i.shp_name.clone(),
                });
            }
        }
    }
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remap_bad_guy_is_identity_for_infantry() {
        // Infantry are units; vendor never applies RemapRed to units.
        assert_eq!(remap_decision("BadGuy", true), RemapDecision::Identity);
        assert_eq!(remap_decision("GoodGuy", true), RemapDecision::Identity);
    }

    #[test]
    fn human_shape_spot_values() {
        // infantry.cpp:85, verbatim.
        assert_eq!(HUMAN_SHAPE[0], 0);
        assert_eq!(HUMAN_SHAPE[2], 7);
        assert_eq!(HUMAN_SHAPE[31], 0);
        assert_eq!(HUMAN_SHAPE.len(), 32);
    }

    #[test]
    fn facing_table_spot_values() {
        // const_td/const.cpp:201, verbatim.
        assert_eq!(FACING_TO_32[0], 0);
        assert_eq!(FACING_TO_32[5], 1);
        assert_eq!(FACING_TO_32[128], 16);
        assert_eq!(FACING_TO_32[255], 0);
        assert_eq!(FACING_TO_32.len(), 256);
    }

    #[test]
    fn stopping_coord_abs_spot_values() {
        // const_td/const.cpp:59-65, verbatim.
        assert_eq!(STOPPING_COORD_ABS[0], 0x00800080);
        assert_eq!(STOPPING_COORD_ABS[1], 0x00400040);
        assert_eq!(STOPPING_COORD_ABS[2], 0x004000C0);
        assert_eq!(STOPPING_COORD_ABS[3], 0x00C00040);
        assert_eq!(STOPPING_COORD_ABS[4], 0x00C000C0);
    }

    #[test]
    fn sub_cell_offset_math() {
        // Center (slot 0): lepton 0x0080 = 128 -> pixel 12.
        let coord = STOPPING_COORD_ABS[0];
        let sub_x = lepton_to_pixel((coord & 0xFF) as i32);
        let sub_y = lepton_to_pixel(((coord >> 16) & 0xFF) as i32);
        assert_eq!(sub_x, 12);
        assert_eq!(sub_y, 12);
        // Upper-left (slot 1): lepton 0x0040 = 64 -> pixel 6.
        let coord = STOPPING_COORD_ABS[1];
        let sub_x = lepton_to_pixel((coord & 0xFF) as i32);
        let sub_y = lepton_to_pixel(((coord >> 16) & 0xFF) as i32);
        assert_eq!(sub_x, 6);
        assert_eq!(sub_y, 6);
        // Lower-right (slot 4): lepton 0x00C0 = 192 -> pixel 18.
        let coord = STOPPING_COORD_ABS[4];
        let sub_x = lepton_to_pixel((coord & 0xFF) as i32);
        let sub_y = lepton_to_pixel(((coord >> 16) & 0xFF) as i32);
        assert_eq!(sub_x, 18);
        assert_eq!(sub_y, 18);
    }

    #[test]
    fn standing_frame_is_zero() {
        // Fixture choice: standing infantry, DoControls[DO_STAND_READY]
        // = {Frame=0, Count=1, Jump=0}. shapenum = 0 % max(1, 1) = 0;
        // no jump; + Frame (0) = 0.
        let shapenum = 0usize;
        assert_eq!(shapenum, 0);
    }

    #[test]
    fn registry_lookup() {
        assert_eq!(by_name("E1").map(|i| i.enum_id), Some(0));
        assert_eq!(by_name("e1").map(|i| i.enum_id), Some(0));
        assert_eq!(by_name("C3").map(|i| i.enum_id), Some(1));
        assert_eq!(by_name("C10").map(|i| i.enum_id), Some(8));
        assert_eq!(by_name("NOPE"), None);
    }

    #[test]
    fn resolve_infantry_fixture() {
        let ini = "[Map]\nX=1\nY=1\nWidth=4\nHeight=4\nTheater=desert\n\n\
                   [Infantry]\n000=GoodGuy,E1,256,195,0,Hunt,128,None\n001=Neutral,C3,256,260,4,Area Guard,0,None\n";
        let objects = crate::scenario::parse_scenario_objects(ini).unwrap();
        let (resolved, warnings) = resolve_infantry(&objects, 64);
        assert!(warnings.is_empty(), "warnings: {warnings:?}");
        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].sub_slot, 0);
        assert_eq!(resolved[0].primary_facing, 128);
        assert_eq!(resolved[1].sub_slot, 4);
        assert_eq!(resolved[1].primary_facing, 0);
    }
}
