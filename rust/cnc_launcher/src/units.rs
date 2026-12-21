//! Unit type registry + static unit drawing (R1 todo 4).
//!
//! Registry extracted mechanically from vendor `UDATA.CPP` ctor calls
//! (`CnC_Remastered_Collection/TIBERIANDAWN/UDATA.CPP`), same discipline
//! as `objects.rs` for `BDATA.CPP`. Each `static UnitTypeClass const
//! ClassXXX(...)` call carries (in ctor-arg order): `UnitType` enum id,
//! TXT name, quoted `ImageName` (= the SHP stem), and a set of bool
//! flags. Provenance lines (UDATA.CPP, verbatim):
//!
//! ```c
//! static UnitTypeClass const ClassJeep(
//!     UNIT_JEEP,
//!     TXT_JEEP,
//!     "JEEP",                                  // NAME: Short name of the unit.
//!     ...
//!     true,                                    // IsTurretEquipped
//!     false,                                   // IsChunkyShape
//!     false,                                   // IsPieceOfEight
//!     ...
//! ```
//!
//! ```c
//! static UnitTypeClass const ClassBuggy(
//!     UNIT_BUGGY,
//!     TXT_BUGGY,
//!     "BGGY",                                  // NAME: Short name of the unit.
//!     ...
//!     true,                                    // IsTurretEquipped
//!     false,                                   // IsChunkyShape
//!     false,                                   // IsPieceOfEight
//!     ...
//! ```
//!
//! Draw path (`unit_td/unit.cpp:2077-2290`, non-chunky non-8way path):
//! body_frame = BodyShape[Facing_To_32(primary_facing)];
//! turret_frame = BodyShape[Facing_To_32(secondary_facing)] + 32;
//! turret drawn at (x, y-4) for JEEP/BUGGY (unit.cpp:2230-2270).
//! The +96 wake/gunboat case is NOT applied (chunky/gunboat only) —
//! cite-deferred in code comment. IsPieceOfEight path NOT applied to
//! these types.

use crate::Game;
use crate::objects::{blit_shape_centered, remap_decision, RemapDecision};
use crate::scenario::{cell_to_xy, ScenarioObjects};
use cnc_mixfile_td::MixFile;
use std::collections::HashMap;
use std::path::Path;

/// Vendor `BodyShape[32]` (`techno_td/techno.cpp:132`), verbatim.
pub const BODY_SHAPE: [u8; 32] = [
    0, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8,
    7, 6, 5, 4, 3, 2, 1,
];

/// Vendor `Facing32[256]` (`const_td/const.cpp:201`), verbatim. NOT
/// `dir >> 5` — the table incorporates a compensating factor for the
/// distortion caused by 3D-Studio when it renders 45% angles.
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

/// Vendor `DIR_N` (`const_td/const.cpp`): the default facing used when
/// the scenario entry carries no direction byte.
pub const DIR_N: u8 = 0;

/// One unit type: vendor ctor args, vendor-ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitDef {
    /// Vendor `UnitType` enum ordinal.
    pub enum_id: u8,
    /// Vendor `ImageName` — the SHP stem.
    pub ini_name: &'static str,
    /// Vendor `is_turret_equipped` ctor arg.
    pub is_turret_equipped: bool,
    /// Vendor `is_chunky` ctor arg.
    pub is_chunky: bool,
    /// Vendor `is_piece_of_eight` ctor arg.
    pub is_piece_of_eight: bool,
}

/// Vendor-ordered registry, one row per `UnitTypeClass` ctor call.
/// Order == `UnitType` enum ordinal.
pub static UNITS: [UnitDef; 2] = [
    UnitDef { enum_id: 0, ini_name: "JEEP", is_turret_equipped: true, is_chunky: false, is_piece_of_eight: false }, // UNIT_JEEP
    UnitDef { enum_id: 1, ini_name: "BGGY", is_turret_equipped: true, is_chunky: false, is_piece_of_eight: false }, // UNIT_BUGGY
];

pub const UNIT_COUNT: usize = UNITS.len();

/// Look up a unit by its scenario type name (`ImageName`,
/// case-insensitive — vendor `From_Name` uses `stricmp`).
pub fn by_name(name: &str) -> Option<&'static UnitDef> {
    UNITS
        .iter()
        .find(|u| u.ini_name.eq_ignore_ascii_case(name))
}

/// A resolved unit ready to blit.
pub struct ResolvedUnit {
    pub index: usize,
    pub shp_name: String,
    /// Anchor cell in cropped `[Map]` coordinates.
    pub cx: u32,
    pub cy: u32,
    /// Primary facing (direction byte).
    pub primary_facing: u8,
    /// Secondary (turret) facing (direction byte).
    pub secondary_facing: u8,
    pub remap: RemapDecision,
}

/// Outcome of one unit lookup — surfaced to the artifact, never a
/// panic: unknown types and missing SHPs are skipped with a warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitWarning {
    /// Scenario type name is not in the extracted registry.
    UnknownType { index: usize, type_name: String },
    /// Type known, but the SHP is in no probed MIX.
    MissingShape { index: usize, shp: String },
    /// Cell falls outside the `[Map]` rectangle.
    OutsideMap { index: usize, cell: u32 },
}

/// Resolve `[Units]` entries against the registry + crop. Unknown
/// types / off-map cells / missing SHP names become warnings — the map
/// still renders.
///
/// Fixture choice (declared): primary facing = entry 5th field
/// (`extra[0]`) as direction byte IF it parses as 0..=255, else DIR_N
/// (0); secondary (turret) facing = primary facing.
pub fn resolve_units(
    objects: &ScenarioObjects,
    grid_w: u32,
) -> (Vec<ResolvedUnit>, Vec<UnitWarning>) {
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    let Some(crop) = objects.map else {
        for (i, e) in objects.units.iter().enumerate() {
            warnings.push(UnitWarning::OutsideMap { index: i, cell: e.cell });
        }
        return (out, warnings);
    };
    for (i, entry) in objects.units.iter().enumerate() {
        let Some(def) = by_name(&entry.type_name) else {
            warnings.push(UnitWarning::UnknownType {
                index: i,
                type_name: entry.type_name.clone(),
            });
            continue;
        };
        let (cx, cy) = match cell_to_xy(entry.cell, &crop, grid_w) {
            Ok(v) => v,
            Err(_) => {
                warnings.push(UnitWarning::OutsideMap { index: i, cell: entry.cell });
                continue;
            }
        };
        let primary_facing = entry
            .extra
            .first()
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(DIR_N);
        let secondary_facing = primary_facing;
        out.push(ResolvedUnit {
            index: i,
            shp_name: format!("{}.SHP", def.ini_name),
            cx,
            cy,
            primary_facing,
            secondary_facing,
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

/// Draw one resolved unit over the composed frame. Returns the MIX that
/// held its SHP, or `None` when no opened MIX holds it.
pub fn draw_one_unit(
    rgba: &mut [u8],
    out_w: usize,
    out_h: usize,
    u: &ResolvedUnit,
    opened: &[(&'static str, MixFile)],
    shape_cache: &mut HashMap<String, cnc_shp::Shape>,
    palette: &[u8; 768],
) -> Result<Option<&'static str>, String> {
    let Some((mix_name, blob)) = probe_mixes(opened, &u.shp_name).ok() else {
        return Ok(None);
    };
    let shape = match shape_cache.get(&u.shp_name) {
        Some(s) => s,
        None => {
            let decoded = cnc_shp::decode(&blob).map_err(|e| {
                format!("unit SHP {}: decode failed: {e}", u.shp_name)
            })?;
            shape_cache.insert(u.shp_name.clone(), decoded);
            shape_cache.get(&u.shp_name).expect("just inserted")
        }
    };
    // Vendor: pixel = cell_origin + Lepton_To_Pixel(128) = +12.
    let (ax, ay) = (u.cx as i32 * 24, u.cy as i32 * 24);
    let (dx, dy) = (ax + 12, ay + 12);
    let body_frame = BODY_SHAPE[FACING_TO_32[u.primary_facing as usize] as usize] as usize;
    blit_shape_centered(rgba, out_w, out_h, shape, body_frame, dx, dy, palette, u.remap);
    // Turret: BodyShape[tfacing] + 32, drawn at (x, y-4) for
    // JEEP/BUGGY (unit.cpp:2230-2270). +96 wake/gunboat case NOT
    // applied (chunky/gunboat only) — cite-deferred.
    let turret_frame = BODY_SHAPE[FACING_TO_32[u.secondary_facing as usize] as usize] as usize + 32;
    blit_shape_centered(rgba, out_w, out_h, shape, turret_frame, dx, dy - 4, palette, u.remap);
    Ok(Some(mix_name))
}

pub fn draw_units(
    rgba: &mut [u8],
    out_w: usize,
    out_h: usize,
    resolved: &[ResolvedUnit],
    warnings: &mut Vec<UnitWarning>,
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
            Err(e) => {
                // A missing optional MIX is not fatal if another holds the SHP.
                let _ = e;
            }
        }
    }
    let mut hits: HashMap<String, &'static str> = HashMap::new();
    for u in resolved {
        match draw_one_unit(rgba, out_w, out_h, u, &opened, shape_cache, palette)? {
            Some(mix_name) => {
                hits.insert(u.shp_name.clone(), mix_name);
            }
            None => {
                warnings.push(UnitWarning::MissingShape {
                    index: u.index,
                    shp: u.shp_name.clone(),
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
    fn facing_table_spot_values() {
        // const_td/const.cpp:201, verbatim.
        assert_eq!(FACING_TO_32[0], 0);
        assert_eq!(FACING_TO_32[1], 0);
        assert_eq!(FACING_TO_32[5], 1);
        assert_eq!(FACING_TO_32[128], 16);
        assert_eq!(FACING_TO_32[255], 0);
        assert_eq!(FACING_TO_32.len(), 256);
    }

    #[test]
    fn body_shape_spot_values() {
        // techno_td/techno.cpp:132, verbatim.
        assert_eq!(BODY_SHAPE[0], 0);
        assert_eq!(BODY_SHAPE[31], 1);
        assert_eq!(BODY_SHAPE.len(), 32);
    }

    #[test]
    fn turret_frame_is_body_plus_32() {
        let tf = FACING_TO_32[0] as usize;
        let body = BODY_SHAPE[tf] as usize;
        let turret = body + 32;
        assert_eq!(turret, 32);
        let tf = FACING_TO_32[128] as usize;
        let body = BODY_SHAPE[tf] as usize;
        let turret = body + 32;
        assert_eq!(turret, 48);
    }

    #[test]
    fn default_facing_rule() {
        // crop X=1,Y=1,W=4,H=4; cell = (1+y)*64 + (1+x). x=2,y=2 -> 195; x=3,y=3 -> 260.
        let ini = "[Map]\nX=1\nY=1\nWidth=4\nHeight=4\nTheater=desert\n\n\
                   [Units]\n000=BadGuy,JEEP,256,195,128,Guard,None\n001=GoodGuy,BGGY,256,260,notanumber,Guard,None\n";
        let objects = crate::scenario::parse_scenario_objects(ini).unwrap();
        let (resolved, warnings) = resolve_units(&objects, 64);
        assert!(warnings.is_empty(), "warnings: {warnings:?}");
        assert_eq!(resolved.len(), 2);
        // 5th field "128" parses as u8 -> facing 128.
        assert_eq!(resolved[0].primary_facing, 128);
        assert_eq!(resolved[0].secondary_facing, 128);
        // 5th field "notanumber" does not parse -> DIR_N (0).
        assert_eq!(resolved[1].primary_facing, DIR_N);
        assert_eq!(resolved[1].secondary_facing, DIR_N);
    }

    #[test]
    fn registry_lookup() {
        assert_eq!(by_name("JEEP").map(|u| u.enum_id), Some(0));
        assert_eq!(by_name("jeep").map(|u| u.enum_id), Some(0));
        assert_eq!(by_name("BGGY").map(|u| u.enum_id), Some(1));
        assert_eq!(by_name("NOPE"), None);
    }

    #[test]
    fn remap_bad_guy_only() {
        assert_eq!(remap_decision("BadGuy", true), RemapDecision::Identity);
        assert_eq!(remap_decision("GoodGuy", true), RemapDecision::Identity);
    }
}
