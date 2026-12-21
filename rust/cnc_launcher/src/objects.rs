//! Building type registry + static building drawing (R1 todo 3).
//!
//! Registry extracted mechanically from vendor `BDATA.CPP` ctor calls
//! (`CnC_Remastered_Collection/TIBERIANDAWN/BDATA.CPP`), same discipline as
//! `templates.rs` for `CDATA.CPP`. Each `static BuildingTypeClass const
//! ClassXXX(...)` call carries (in ctor-arg order): `StructType` enum id,
//! TXT name, quoted `IniName` (= the SHP stem / ImageName), and a
//! `BSizeType` size. Provenance lines (BDATA.CPP, verbatim):
//!
//! ```c
//! static BuildingTypeClass const ClassV09(
//!     STRUCT_V09,
//!     TXT_CIV9,                               // NAME: Short name of the structure.
//!     "V09",                                  // NAME: Short name of the structure.
//!     ...
//!     BSIZE_11,                               // SIZE: Building size.
//! ```
//!
//! ```c
//! static BuildingTypeClass const ClassPower(
//!     STRUCT_POWER,
//!     TXT_POWER,                              // NAME: Short name of the structure.
//!     "NUKE",                                 // NAME: Short name of the structure.
//!     ...
//!     BSIZE_22,                               // SIZE: Building size.
//! ```
//!
//! Enum order mirrors vendor `StructType` (`BDATASTUB.H:152`, derived from
//! `DEFINES.H`); `STRUCT_ROAD` sits under `#ifdef OBSOLETE` and is NOT
//! defined in the extraction, so the walls follow V37 directly at 60..64
//! (`STRUCT_COUNT == 65`). `Pointers[]` (`BDATA.CPP:3864`) confirms the
//! heap slot order matches the enum order 1:1.

use crate::Game;
use crate::render::palette_rgb;
use crate::scenario::{cell_to_xy, ScenarioObjects};
use cnc_mixfile_td::MixFile;
use std::collections::HashMap;
use std::path::Path;

/// Vendor `BSizeType` (`abstract_td/abstractstub.h:218-228`):
/// `BSIZE_NONE=-1`, then 0..=8 for the nine real sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BSize {
    S11 = 0,
    S21 = 1,
    S12 = 2,
    S22 = 3,
    S23 = 4,
    S32 = 5,
    S33 = 6,
    S42 = 7,
    S55 = 8,
}

impl BSize {
    /// Index into the vendor `CenterOffset[BSIZE_COUNT]` table.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// One building type: vendor ctor args, vendor-ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingDef {
    /// `StructType` enum ordinal (vendor heap slot / `Pointers[]` index).
    pub enum_id: u8,
    /// Vendor `IniName` — the SHP stem (`ImageName` per
    /// `BDATA.CPP:4168` `_makepath(fullname, NULL, NULL, IniName, ".SHP")`).
    pub ini_name: &'static str,
    /// Vendor `Size` ctor arg.
    pub size: BSize,
    /// Vendor `is_theater` ctor arg (15th bool). Theater buildings load
    /// `IniName + "." + theater_suffix` instead of `IniName + ".SHP"`
    /// (`BDATA.CPP:4502-4505`).
    pub is_theater: bool,
}

/// Vendor-ordered registry, one row per `BuildingTypeClass` ctor call.
/// Order == `StructType` enum ordinal == `Pointers[]` index.
pub static BUILDINGS: [BuildingDef; 65] = [
    BuildingDef { enum_id: 0,  ini_name: "WEAP", size: BSize::S33, is_theater: false }, // STRUCT_WEAP
    BuildingDef { enum_id: 1,  ini_name: "GTWR", size: BSize::S11, is_theater: false }, // STRUCT_GTOWER
    BuildingDef { enum_id: 2,  ini_name: "ATWR", size: BSize::S12, is_theater: false }, // STRUCT_ATOWER
    BuildingDef { enum_id: 3,  ini_name: "OBLI", size: BSize::S12, is_theater: false }, // STRUCT_OBELISK
    BuildingDef { enum_id: 4,  ini_name: "HQ",   size: BSize::S22, is_theater: false }, // STRUCT_RADAR
    BuildingDef { enum_id: 5,  ini_name: "GUN",  size: BSize::S11, is_theater: false }, // STRUCT_TURRET
    BuildingDef { enum_id: 6,  ini_name: "FACT", size: BSize::S32, is_theater: false }, // STRUCT_CONST
    BuildingDef { enum_id: 7,  ini_name: "PROC", size: BSize::S33, is_theater: false }, // STRUCT_REFINERY
    BuildingDef { enum_id: 8,  ini_name: "SILO", size: BSize::S21, is_theater: false }, // STRUCT_STORAGE
    BuildingDef { enum_id: 9,  ini_name: "HPAD", size: BSize::S22, is_theater: false }, // STRUCT_HELIPAD
    BuildingDef { enum_id: 10, ini_name: "SAM",  size: BSize::S21, is_theater: false }, // STRUCT_SAM
    BuildingDef { enum_id: 11, ini_name: "AFLD", size: BSize::S42, is_theater: false }, // STRUCT_AIRSTRIP
    BuildingDef { enum_id: 12, ini_name: "NUKE", size: BSize::S22, is_theater: false }, // STRUCT_POWER
    BuildingDef { enum_id: 13, ini_name: "NUK2", size: BSize::S22, is_theater: false }, // STRUCT_ADVANCED_POWER
    BuildingDef { enum_id: 14, ini_name: "HOSP", size: BSize::S22, is_theater: false }, // STRUCT_HOSPITAL
    BuildingDef { enum_id: 15, ini_name: "PYLE", size: BSize::S22, is_theater: false }, // STRUCT_BARRACKS
    BuildingDef { enum_id: 16, ini_name: "ARCO", size: BSize::S21, is_theater: false }, // STRUCT_TANKER
    BuildingDef { enum_id: 17, ini_name: "FIX",  size: BSize::S33, is_theater: false }, // STRUCT_REPAIR
    BuildingDef { enum_id: 18, ini_name: "BIO",  size: BSize::S22, is_theater: false }, // STRUCT_BIO_LAB
    BuildingDef { enum_id: 19, ini_name: "HAND", size: BSize::S23, is_theater: false }, // STRUCT_HAND
    BuildingDef { enum_id: 20, ini_name: "TMPL", size: BSize::S33, is_theater: false }, // STRUCT_TEMPLE
    BuildingDef { enum_id: 21, ini_name: "EYE",  size: BSize::S22, is_theater: false }, // STRUCT_EYE
    BuildingDef { enum_id: 22, ini_name: "MISS", size: BSize::S32, is_theater: false }, // STRUCT_MISSION
    BuildingDef { enum_id: 23, ini_name: "V01",  size: BSize::S22, is_theater: true },  // STRUCT_V01
    BuildingDef { enum_id: 24, ini_name: "V02",  size: BSize::S22, is_theater: true },  // STRUCT_V02
    BuildingDef { enum_id: 25, ini_name: "V03",  size: BSize::S22, is_theater: true },  // STRUCT_V03
    BuildingDef { enum_id: 26, ini_name: "V04",  size: BSize::S22, is_theater: true },  // STRUCT_V04
    BuildingDef { enum_id: 27, ini_name: "V05",  size: BSize::S21, is_theater: true },  // STRUCT_V05
    BuildingDef { enum_id: 28, ini_name: "V06",  size: BSize::S21, is_theater: true },  // STRUCT_V06
    BuildingDef { enum_id: 29, ini_name: "V07",  size: BSize::S21, is_theater: true },  // STRUCT_V07
    BuildingDef { enum_id: 30, ini_name: "V08",  size: BSize::S11, is_theater: true },  // STRUCT_V08
    BuildingDef { enum_id: 31, ini_name: "V09",  size: BSize::S11, is_theater: true },  // STRUCT_V09
    BuildingDef { enum_id: 32, ini_name: "V10",  size: BSize::S11, is_theater: true },  // STRUCT_V10
    BuildingDef { enum_id: 33, ini_name: "V11",  size: BSize::S11, is_theater: true },  // STRUCT_V11
    BuildingDef { enum_id: 34, ini_name: "V12",  size: BSize::S11, is_theater: true },  // STRUCT_V12
    BuildingDef { enum_id: 35, ini_name: "V13",  size: BSize::S11, is_theater: true },  // STRUCT_V13
    BuildingDef { enum_id: 36, ini_name: "V14",  size: BSize::S11, is_theater: true },  // STRUCT_V14
    BuildingDef { enum_id: 37, ini_name: "V15",  size: BSize::S11, is_theater: true },  // STRUCT_V15
    BuildingDef { enum_id: 38, ini_name: "V16",  size: BSize::S11, is_theater: true },  // STRUCT_V16
    BuildingDef { enum_id: 39, ini_name: "V17",  size: BSize::S11, is_theater: true },  // STRUCT_V17
    BuildingDef { enum_id: 40, ini_name: "V18",  size: BSize::S11, is_theater: true },  // STRUCT_V18
    BuildingDef { enum_id: 41, ini_name: "V19",  size: BSize::S11, is_theater: false }, // STRUCT_PUMP
    BuildingDef { enum_id: 42, ini_name: "V20",  size: BSize::S22, is_theater: true },  // STRUCT_V20
    BuildingDef { enum_id: 43, ini_name: "V21",  size: BSize::S22, is_theater: true },  // STRUCT_V21
    BuildingDef { enum_id: 44, ini_name: "V22",  size: BSize::S21, is_theater: true },  // STRUCT_V22
    BuildingDef { enum_id: 45, ini_name: "V23",  size: BSize::S11, is_theater: true },  // STRUCT_V23
    BuildingDef { enum_id: 46, ini_name: "V24",  size: BSize::S22, is_theater: true },  // STRUCT_V24
    BuildingDef { enum_id: 47, ini_name: "V25",  size: BSize::S22, is_theater: true },  // STRUCT_V25
    BuildingDef { enum_id: 48, ini_name: "V26",  size: BSize::S21, is_theater: true },  // STRUCT_V26
    BuildingDef { enum_id: 49, ini_name: "V27",  size: BSize::S11, is_theater: true },  // STRUCT_V27
    BuildingDef { enum_id: 50, ini_name: "V28",  size: BSize::S11, is_theater: true },  // STRUCT_V28
    BuildingDef { enum_id: 51, ini_name: "V29",  size: BSize::S11, is_theater: true },  // STRUCT_V29
    BuildingDef { enum_id: 52, ini_name: "V30",  size: BSize::S21, is_theater: true },  // STRUCT_V30
    BuildingDef { enum_id: 53, ini_name: "V31",  size: BSize::S21, is_theater: true },  // STRUCT_V31
    BuildingDef { enum_id: 54, ini_name: "V32",  size: BSize::S21, is_theater: true },  // STRUCT_V32
    BuildingDef { enum_id: 55, ini_name: "V33",  size: BSize::S21, is_theater: true },  // STRUCT_V33
    BuildingDef { enum_id: 56, ini_name: "V34",  size: BSize::S11, is_theater: true },  // STRUCT_V34
    BuildingDef { enum_id: 57, ini_name: "V35",  size: BSize::S11, is_theater: true },  // STRUCT_V35
    BuildingDef { enum_id: 58, ini_name: "V36",  size: BSize::S11, is_theater: true },  // STRUCT_V36
    BuildingDef { enum_id: 59, ini_name: "V37",  size: BSize::S42, is_theater: true },  // STRUCT_V37
    BuildingDef { enum_id: 60, ini_name: "SBAG", size: BSize::S11, is_theater: false }, // STRUCT_SANDBAG_WALL
    BuildingDef { enum_id: 61, ini_name: "CYCL", size: BSize::S11, is_theater: false }, // STRUCT_CYCLONE_WALL
    BuildingDef { enum_id: 62, ini_name: "BRIK", size: BSize::S11, is_theater: false }, // STRUCT_BRICK_WALL
    BuildingDef { enum_id: 63, ini_name: "BARB", size: BSize::S11, is_theater: false }, // STRUCT_BARBWIRE_WALL
    BuildingDef { enum_id: 64, ini_name: "WOOD", size: BSize::S11, is_theater: false }, // STRUCT_WOOD_WALL
];

pub const BUILDING_COUNT: usize = BUILDINGS.len();

/// Look up a building by its scenario type name (`IniName`,
/// case-insensitive — vendor `From_Name` uses `stricmp`,
/// `BDATA.CPP:4210-4217`).
pub fn by_name(name: &str) -> Option<&'static BuildingDef> {
    BUILDINGS
        .iter()
        .find(|b| b.ini_name.eq_ignore_ascii_case(name))
}

/// Vendor `BuildingTypeClass::Dimensions` cell table
/// (`BDATA.CPP:4543-4556`): `{Width, Height}` per `BSizeType`, in cells.
static DIMENSIONS_CELLS: [(u8, u8); 9] = [
    (1, 1), // BSIZE_11
    (2, 1), // BSIZE_21
    (1, 2), // BSIZE_12
    (2, 2), // BSIZE_22
    (2, 3), // BSIZE_23
    (3, 2), // BSIZE_32
    (3, 3), // BSIZE_33
    (4, 2), // BSIZE_42
    (5, 5), // BSIZE_55
];

/// Footprint in cells for a building size (vendor `Dimensions()`).
pub fn dimensions_cells(size: BSize) -> (u8, u8) {
    DIMENSIONS_CELLS[size.index()]
}

/// Vendor `ICON_PIXEL_W` / `ICON_PIXEL_H` (`display_td/display_td.h:42-43`).
pub const ICON_PIXEL_W: usize = 24;
pub const ICON_PIXEL_H: usize = 24;
/// Vendor `ICON_LEPTON_W` / `ICON_LEPTON_H` (`display_td/display_td.h:44-45`).
const ICON_LEPTON: i32 = 256;

/// Vendor `Lepton_To_Pixel` (`displaystub.h:360-363`): round-half-up on
/// the 256-lepton cell, negatives biased.
fn lepton_to_pixel(lepton: i32) -> i32 {
    ((lepton * ICON_PIXEL_W as i32) + (ICON_LEPTON / 2)
        - if lepton < 0 { ICON_LEPTON - 1 } else { 0 })
        / ICON_LEPTON
}

/// Vendor `CenterOffset[BSIZE_COUNT]` (`building_td/building.cpp:123-135`),
/// COORDINATE = `(y << 16) | x` in leptons (`displaystub.h:328`).
/// This is the pixel anchor offset from the building's anchor-cell origin
/// to the shape's `SHAPE_CENTER` point (`BuildingClass::Center_Coord`,
/// `building_td/building.cpp:3413`).
static CENTER_OFFSET_LEPTONS: [(i32, i32); 9] = [
    (0x0080, 0x0080), // BSIZE_11
    (0x00FF, 0x0080), // BSIZE_21
    (0x0080, 0x00FF), // BSIZE_12
    (0x00FF, 0x00FF), // BSIZE_22
    (0x00FF, 0x0180), // BSIZE_23
    (0x0180, 0x00FF), // BSIZE_32
    (0x0180, 0x0180), // BSIZE_33
    (0x0200, 0x00FF), // BSIZE_42
    (0x0280, 0x0280), // BSIZE_55
];

/// Anchor semantics (mirrored from vendor `BuildingClass::Draw_It`,
/// `building_td/building.cpp:506-646`, via `ObjectClass::Render`
/// `object_td/object.cpp:916-965`):
///
/// - The scenario cell is the building's **anchor cell** — the top-left
///   cell of its foundation (`Coord`); the vendor places buildings so the
///   anchor cell is the top-left of the occupy list.
/// - `Center_Coord() = Coord + CenterOffset[Size]` (`building.cpp:3413`).
/// - `Render()` calls `Coord_To_Pixel(Render_Coord())` and `Draw_It(x, y)`
///   draws the shape with `SHAPE_CENTER|SHAPE_WIN_REL`
///   (`Techno_Draw_Object`, `techno_td/techno.cpp:3428-3455`), i.e. the
///   shape is blitted **centered** on that pixel.
///
/// So: pixel = anchor_cell_origin + round(CenterOffset leptons -> pixels).
/// For BSIZE_11 that is (12,12) = the anchor cell's centre; for BSIZE_22
/// (24,24) = the corner where the four foundation cells meet.
pub fn draw_origin_px(size: BSize, anchor_px_x: i32, anchor_px_y: i32) -> (i32, i32) {
    let (lx, ly) = CENTER_OFFSET_LEPTONS[size.index()];
    (
        anchor_px_x + lepton_to_pixel(lx),
        anchor_px_y + lepton_to_pixel(ly),
    )
}

/// Theater SHP suffix (`const_td/const.cpp:282-287`
/// `TheaterDataType.Suffix`).
fn theater_suffix(theater: &str) -> Option<&'static str> {
    match theater {
        "desert" => Some("DES"),
        "jungle" => Some("JUN"),
        "temperate" | "temperat" => Some("TEM"),
        "winter" => Some("WIN"),
        _ => None,
    }
}

/// The SHP file stem the vendor loads for this building in `theater`
/// (`BDATA.CPP:4168` non-theater / `BDATA.CPP:4502-4505` theater).
pub fn shp_name(def: &BuildingDef, theater: &str) -> Option<String> {
    if def.is_theater {
        Some(format!("{}.{}", def.ini_name, theater_suffix(theater)?))
    } else {
        Some(format!("{}.SHP", def.ini_name))
    }
}

/// Outcome of one structure lookup — surfaced to the artifact, never a
/// panic: unknown types and missing SHPs are skipped with a warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureWarning {
    /// Scenario type name is not in the extracted registry.
    UnknownType { index: usize, type_name: String },
    /// Type known, but the theater- and name-resolved SHP is in no probed MIX.
    MissingShape { index: usize, shp: String },
    /// Cell falls outside the `[Map]` rectangle.
    OutsideMap { index: usize, cell: u32 },
}

/// Remap decision for a structure, per vendor
/// `HouseClass::Remap_Table` (`house_td/house.cpp:2203-2231`):
///
/// ```c
/// if (GameToPlay == GAME_NORMAL) {
///     if (!unit && Class->House == HOUSE_BAD) return(RemapRed);
///     ...
///     return(Class->RemapTable);
/// } else {
///     return(RemapTable);   // per-instance
/// }
/// ```
///
/// TD is always GAME_NORMAL here. `Class->House` (the HouseTypeClass
/// default house) is only `HOUSE_BAD` for Nod-side types — the civilian
/// structures on SCMC5EA are ownable-by-Neutral types with
/// `Class->House == HOUSE_NEUTRAL`, so the vendor takes the
/// `Class->RemapTable` branch, **not** RemapRed. The per-house-type
/// `RemapTable` values are NOT in the extraction (`housestub.cpp:55`
/// zeroes `RemapRed/LtBlue/Green/Gold/Blue/Orange`, and the shipped
/// `RemapGold`/`RemapNone` in `const_td/const.cpp:294` are identity
/// tables). Rule applied: Neutral (and any house whose type table we
/// cannot derive) draws **unremapped** — palette indices straight
/// through — which is exactly what an identity `RemapTable` does and
/// matches the shipped `RemapGold`/`RemapNone` contents. No RGB is
/// invented; a real remap lane is deferred rather than approximated.
///
/// `remap_decision` keys off the scenario `house` string and whether the
/// object is a unit (units/infantry) per the GAME_NORMAL + non-unit +
/// HOUSE_BAD branch of `house_td/house.cpp:2203-2231`. Units never get
/// RemapRed; only non-unit buildings do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemapDecision {
    /// Draw palette indices unchanged (identity remap).
    Identity,
    /// Vendor `RemapRed` path (BAD-house buildings, GAME_NORMAL only).
    RemapRed,
}

pub fn remap_decision(house: &str, unit: bool) -> RemapDecision {
    // GAME_NORMAL + non-unit + HOUSE_BAD -> RemapRed (house_td/house.cpp:2203-2231).
    if !unit && house.eq_ignore_ascii_case("BadGuy") {
        RemapDecision::RemapRed
    } else {
        RemapDecision::Identity
    }
}

/// Vendor `RemapRed` table (`const_td/const.cpp:313-345`), shipped verbatim:
/// identity except indices 176..191.
pub static REMAP_RED: [u8; 256] = [
    0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,
    16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,
    32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,
    48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,
    64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,
    80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,
    96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,
    112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,
    128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,
    144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,
    160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,
    127,126,125,124,122,46,120,47,125,124,123,122,42,121,120,120,
    192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,
    208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,
    224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,
    240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,
];

/// A resolved structure ready to blit.
pub struct ResolvedStructure {
    pub index: usize,
    pub shp_name: String,
    /// Anchor cell in cropped `[Map]` coordinates.
    pub cx: u32,
    pub cy: u32,
    pub size: BSize,
    pub remap: RemapDecision,
}

/// Resolve `[Structures]` entries against the registry + crop. Unknown
/// types / off-map cells / missing SHP names become warnings — the map
/// still renders.
pub fn resolve_structures(
    objects: &ScenarioObjects,
    grid_w: u32,
    theater: &str,
) -> (Vec<ResolvedStructure>, Vec<StructureWarning>) {
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    let Some(crop) = objects.map else {
        for (i, e) in objects.structures.iter().enumerate() {
            warnings.push(StructureWarning::OutsideMap { index: i, cell: e.cell });
        }
        return (out, warnings);
    };
    for (i, entry) in objects.structures.iter().enumerate() {
        let Some(def) = by_name(&entry.type_name) else {
            warnings.push(StructureWarning::UnknownType {
                index: i,
                type_name: entry.type_name.clone(),
            });
            continue;
        };
        let (cx, cy) = match cell_to_xy(entry.cell, &crop, grid_w) {
            Ok(v) => v,
            Err(_) => {
                warnings.push(StructureWarning::OutsideMap { index: i, cell: entry.cell });
                continue;
            }
        };
        let Some(shp) = shp_name(def, theater) else {
            warnings.push(StructureWarning::MissingShape {
                index: i,
                shp: def.ini_name.to_string(),
            });
            continue;
        };
        out.push(ResolvedStructure {
            index: i,
            shp_name: shp,
            cx,
            cy,
            size: def.size,
            remap: remap_decision(&entry.house, false),
        });
    }
    (out, warnings)
}

/// Open a data MIX (CONQUER, GENERAL, CCLOCAL, UPDATEC, LOCAL) and index
/// it for CRC lookup. Errors name the file; no guessing.
pub fn open_data_mix(game_dir: &Path, game: Game, name: &str) -> Result<MixFile, String> {
    let data_root = match game {
        Game::RedAlert => "RED_ALERT",
        Game::TiberianDawn => "TIBERIAN_DAWN",
    };
    let path = game_dir
        .join("Data")
        .join("CNCDATA")
        .join(data_root)
        .join("CD1")
        .join(name);
    if !path.exists() {
        return Err(format!("{} not found under {}", name, path.display()));
    }
    let mut mix = MixFile::open(path.to_str().expect("path ASCII"));
    if !mix.is_linked() {
        return Err(format!("{}: header not readable", path.display()));
    }
    if !mix.cache() {
        return Err(format!("{}: data section could not be cached", path.display()));
    }
    Ok(mix)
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

/// Vendor `LTGREEN` / `BLACK` palette indices (`ColorType`,
/// `display_td/displaystub.h:97-98`: TBLACK=0, PURPLE, CYAN, GREEN,
/// LTGREEN, ... BLUE, BLACK, ...). The shadow marker colour in every
/// TD SHP is `LTGREEN` (4); the UnitShadow fade target is `BLACK` (12).
const LTGREEN_INDEX: u8 = 4;
const BLACK_INDEX: u8 = 12;
/// Vendor `UShadowCols` translucency (`display_td/display_td.cpp:376-378`:
/// `{LTGREEN, BLACK, 130, 0}`, `USHADOW_COL_COUNT == 1`).
const UNIT_SHADOW_FRAC: u8 = 130;

/// Vendor `Conquer_Build_Fading_Table` (`jshell_td/jshell.cpp:466-500`,
/// per `display_td/display_td.cpp:498-501`): indices 0 and 240..255 keep
/// identity; every other index is adjusted toward `palette[dest]` by
/// `frac` (`r' = r + (dest_r - r) * frac / 255`, same for g/b) and snapped
/// to the nearest entry in the 240..255 exception range by RGB distance.
fn build_fading_table(palette: &[u8; 768], dest: u8, frac: u8) -> [u8; 256] {
    let mut table = [0u8; 256];
    let (dr, dg, db) = (
        palette[dest as usize * 3] as i32,
        palette[dest as usize * 3 + 1] as i32,
        palette[dest as usize * 3 + 2] as i32,
    );
    let adjust = |c: u8, d: i32| -> i32 { c as i32 + (d - c as i32) * frac as i32 / 255 };
    for i in 0..256usize {
        if i == 0 || i > 255 - 16 {
            table[i] = i as u8;
            continue;
        }
        let (tr, tg, tb) = (
            adjust(palette[i * 3], dr),
            adjust(palette[i * 3 + 1], dg),
            adjust(palette[i * 3 + 2], db),
        );
        let mut best = 240u8;
        let mut best_dist = i64::MAX;
        for id in 240..=255u8 {
            let d = (palette[id as usize * 3] as i32 - tr).pow(2) as i64
                + (palette[id as usize * 3 + 1] as i32 - tg).pow(2) as i64
                + (palette[id as usize * 3 + 2] as i32 - tb).pow(2) as i64;
            if d < best_dist {
                best_dist = d;
                best = id;
            }
        }
        table[i] = best;
    }
    table
}

/// Blit one SHP frame centred on `draw_px`, honouring the vendor
/// `SHAPE_CENTER` semantics and index-0 transparency, over the already
/// composed terrain. `remap == Identity` passes indices through.
///
/// Shadow pixels (`SHAPE_GHOST`, `techno_td/techno.cpp:3436-3443` for
/// `VISUAL_NORMAL`): `Map.UnitShadow` (`display_td/display_td.cpp:498-501`)
/// is a translucent table whose `is_translucent` marker is 0xFF everywhere
/// except `marker[LTGREEN] = 0`. A marked pixel is remapped through the
/// fade-to-BLACK(130) table and then stamped opaquely — never blended,
/// never skipped. Unmarked pixels keep the raw palette colour.
pub fn blit_shape_centered(
    rgba: &mut [u8],
    out_w: usize,
    out_h: usize,
    shape: &cnc_shp::Shape,
    frame: usize,
    draw_px_x: i32,
    draw_px_y: i32,
    palette: &[u8; 768],
    _remap: RemapDecision,
) {
    let Some(img) = shape.frames.get(frame) else {
        return;
    };
    // Vendor translucent tables, built per blit from the live palette
    // (the vendor builds them once per theater in `Init_Theater`).
    let fading_table = build_fading_table(palette, BLACK_INDEX, UNIT_SHADOW_FRAC);
    let mut is_translucent = [0xFFu8; 256];
    is_translucent[LTGREEN_INDEX as usize] = 0;
    let (w, h) = (shape.width as i32, shape.height as i32);
    // SHAPE_CENTER: shape centre lands on draw_px.
    let left = draw_px_x - w / 2;
    let top = draw_px_y - h / 2;
    for y in 0..h {
        let dy = top + y;
        if dy < 0 || dy >= out_h as i32 {
            continue;
        }
        for x in 0..w {
            let dx = left + x;
            if dx < 0 || dx >= out_w as i32 {
                continue;
            }
            let mut idx = img.indices[(y as usize) * (w as usize) + (x as usize)];
            if idx == 0 {
                continue; // transparent
            }
            if is_translucent[idx as usize] != 0xFF {
                idx = fading_table[idx as usize];
            }
            let idx = match _remap {
                RemapDecision::Identity => idx,
                RemapDecision::RemapRed => REMAP_RED[idx as usize],
            };
            let o = ((dy as usize) * out_w + dx as usize) * 4;
            let (r, g, b) = palette_rgb(palette, idx);
            rgba[o] = r;
            rgba[o + 1] = g;
            rgba[o + 2] = b;
            rgba[o + 3] = 255;
        }
    }
}

/// Draw every resolved structure over the composed terrain frame.
/// Probes the named data MIXes plus the theater MIX (theater-suffixed
/// building SHPs such as `V09.WIN` ship only in `WINTER.MIX` /
/// `TEMPERAT.MIX` — verified by the todo-3 hit-rate probe). Warnings
/// are appended per skipped structure; the map still renders.
/// Open the theater MIX (required) plus the named data MIXes (optional,
/// skipped when absent) for object drawing — the shared set `compose`
/// opens once for its merged north-to-south pass.
pub fn open_all_mixes(
    game_dir: &Path,
    game: Game,
    theater: &str,
    mix_names: &[&'static str],
) -> Result<Vec<(&'static str, MixFile)>, String> {
    let mut opened: Vec<(&'static str, MixFile)> = Vec::new();
    if let Some(suffix) = theater_suffix(theater) {
        let theater_mix: &'static str = match suffix {
            "DES" => "DESERT.MIX",
            "JUN" => "JUNGLE.MIX",
            "TEM" => "TEMPERAT.MIX",
            _ => "WINTER.MIX",
        };
        match open_data_mix(game_dir, game, theater_mix) {
            Ok(m) => opened.push((theater_mix, m)),
            Err(e) => return Err(e),
        }
    }
    for name in mix_names {
        match open_data_mix(game_dir, game, name) {
            Ok(m) => opened.push((name, m)),
            Err(e) => {
                // A missing optional MIX is not fatal if another holds the SHP.
                let _ = e;
            }
        }
    }
    Ok(opened)
}

/// Draw one resolved structure over the composed frame. Returns the
/// MIX that held its SHP, or `None` when no opened MIX holds it.
pub fn draw_one_structure(
    rgba: &mut [u8],
    out_w: usize,
    out_h: usize,
    st: &ResolvedStructure,
    opened: &[(&'static str, MixFile)],
    shape_cache: &mut HashMap<String, cnc_shp::Shape>,
    palette: &[u8; 768],
) -> Result<Option<&'static str>, String> {
    let Some((mix_name, blob)) = probe_mixes(opened, &st.shp_name).ok() else {
        return Ok(None);
    };
    let shape = match shape_cache.get(&st.shp_name) {
        Some(s) => s,
        None => {
            let decoded = cnc_shp::decode(&blob).map_err(|e| {
                format!("structure SHP {}: decode failed: {e}", st.shp_name)
            })?;
            shape_cache.insert(st.shp_name.clone(), decoded);
            shape_cache.get(&st.shp_name).expect("just inserted")
        }
    };
    let (ax, ay) = (
        st.cx as i32 * ICON_PIXEL_W as i32,
        st.cy as i32 * ICON_PIXEL_H as i32,
    );
    let (dx, dy) = draw_origin_px(st.size, ax, ay);
    blit_shape_centered(rgba, out_w, out_h, shape, 0, dx, dy, palette, st.remap);
    Ok(Some(mix_name))
}

pub fn draw_structures(
    rgba: &mut [u8],
    out_w: usize,
    out_h: usize,
    resolved: &[ResolvedStructure],
    warnings: &mut Vec<StructureWarning>,
    game: Game,
    game_dir: &Path,
    theater: &str,
    palette: &[u8; 768],
    mix_names: &[&'static str],
    shape_cache: &mut HashMap<String, cnc_shp::Shape>,
) -> Result<HashMap<String, &'static str>, String> {
    let opened = open_all_mixes(game_dir, game, theater, mix_names)?;
    let mut hits: HashMap<String, &'static str> = HashMap::new();
    for st in resolved {
        match draw_one_structure(rgba, out_w, out_h, st, &opened, shape_cache, palette)? {
            Some(mix_name) => {
                hits.insert(st.shp_name.clone(), mix_name);
            }
            None => {
                warnings.push(StructureWarning::MissingShape {
                    index: st.index,
                    shp: st.shp_name.clone(),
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
    fn registry_is_vendor_ordered_and_lookupable() {
        assert_eq!(BUILDING_COUNT, 65, "STRUCT_COUNT per bdatastub.h:152");
        assert_eq!(BUILDINGS[0].ini_name, "WEAP"); // STRUCT_WEAP == 0
        assert_eq!(BUILDINGS[31].ini_name, "V09"); // STRUCT_V09 == 31
        assert_eq!(BUILDINGS[41].ini_name, "V19"); // STRUCT_PUMP == 41
        assert_eq!(BUILDINGS[41].enum_id, 41);
        assert_eq!(BUILDINGS[64].ini_name, "WOOD"); // STRUCT_WOOD_WALL == 64
        // enum ids strictly increasing == vendor heap-slot order
        for w in BUILDINGS.windows(2) {
            assert!(w[1].enum_id > w[0].enum_id);
        }
        assert_eq!(by_name("V09").map(|b| b.enum_id), Some(31));
        assert_eq!(by_name("v09").map(|b| b.enum_id), Some(31)); // stricmp
        assert_eq!(by_name("NUKE").map(|b| b.enum_id), Some(12));
        assert_eq!(by_name("NOPE"), None);
    }

    #[test]
    fn dimensions_table_matches_vendor() {
        // BDATA.CPP:4543-4556, in BSizeType enum order.
        let want = [
            (BSize::S11, (1, 1)),
            (BSize::S21, (2, 1)),
            (BSize::S12, (1, 2)),
            (BSize::S22, (2, 2)),
            (BSize::S23, (2, 3)),
            (BSize::S32, (3, 2)),
            (BSize::S33, (3, 3)),
            (BSize::S42, (4, 2)),
            (BSize::S55, (5, 5)),
        ];
        for (size, cells) in want {
            assert_eq!(dimensions_cells(size), cells, "{size:?}");
        }
        // V09 is BSIZE_11 -> 1x1; V37 is BSIZE_42 -> 4x2.
        assert_eq!(dimensions_cells(by_name("V09").unwrap().size), (1, 1));
        assert_eq!(dimensions_cells(by_name("V37").unwrap().size), (4, 2));
    }

    #[test]
    fn draw_origin_matches_center_offset_table() {
        // building_td/building.cpp:123-135: BSIZE_11 = 0x00800080 ->
        // Lepton_To_Pixel(128) = (128*24 + 128)/256 = 12; BSIZE_22 =
        // 0x00FF00FF -> Lepton_To_Pixel(255) = (255*24 + 128)/256 = 24.
        assert_eq!(draw_origin_px(BSize::S11, 0, 0), (12, 12));
        assert_eq!(draw_origin_px(BSize::S22, 0, 0), (24, 24));
        // 0x00FF in x for BSIZE_21 (0x008000FF): x=255 -> 24, y=128 -> 12.
        assert_eq!(draw_origin_px(BSize::S21, 24, 36), (48, 48));
        // Anchor cell origin is cell * 24.
        assert_eq!(draw_origin_px(BSize::S11, 5 * 24, 3 * 24), (5 * 24 + 12, 3 * 24 + 12));
    }

    #[test]
    fn shp_names_resolve_theater_and_plain() {
        assert_eq!(shp_name(&BUILDINGS[31], "winter").unwrap(), "V09.WIN");
        assert_eq!(shp_name(&BUILDINGS[31], "temperate").unwrap(), "V09.TEM");
        assert_eq!(shp_name(&BUILDINGS[12], "winter").unwrap(), "NUKE.SHP");
        assert_eq!(shp_name(&BUILDINGS[41], "winter").unwrap(), "V19.SHP"); // PUMP non-theater
        assert_eq!(theater_suffix("arctic"), None);
        assert_eq!(shp_name(&BUILDINGS[31], "arctic"), None);
    }

    #[test]
    fn neutral_remap_is_identity_and_unknown_types_warn() {
        assert_eq!(remap_decision("Neutral", false), RemapDecision::Identity);
        assert_eq!(remap_decision("GoodGuy", false), RemapDecision::Identity);
        let ini = "[Map]\nX=1\nY=1\nWidth=61\nHeight=61\nTheater=winter\n\n\
                   [Structures]\n000=Neutral,v09,256,2408,0,None\n001=Neutral,zz9,256,100,0,None\n";
        let objects = crate::scenario::parse_scenario_objects(ini).unwrap();
        let (resolved, warnings) = resolve_structures(&objects, 64, "winter");
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].shp_name, "V09.WIN");
        assert_eq!(resolved[0].cx, 39);
        assert_eq!(resolved[0].cy, 36);
        assert_eq!(resolved[0].remap, RemapDecision::Identity);
        assert_eq!(
            warnings,
            vec![StructureWarning::UnknownType {
                index: 1,
                type_name: "zz9".into()
            }]
        );
    }

    #[test]
    fn remap_decision_bad_guy_only() {
        assert_eq!(remap_decision("BadGuy", false), RemapDecision::RemapRed);
        assert_eq!(remap_decision("badguy", false), RemapDecision::RemapRed);
        assert_eq!(remap_decision("Neutral", false), RemapDecision::Identity);
        assert_eq!(remap_decision("GoodGuy", false), RemapDecision::Identity);
        assert_eq!(remap_decision("BadGuy", true), RemapDecision::Identity);
    }

    #[test]
    fn remap_red_table_is_identity_except_176_191() {
        for i in 0..256 {
            if (176..=191).contains(&i) {
                assert_ne!(REMAP_RED[i], i as u8, "index {i} should be non-identity");
            } else {
                assert_eq!(REMAP_RED[i], i as u8, "index {i} should be identity");
            }
        }
        assert_eq!(REMAP_RED[176], 127);
    }

    #[test]
    fn blit_applies_remap_red_table() {
        let shape = cnc_shp::Shape {
            width: 1,
            height: 1,
            frames: vec![cnc_shp::ShapeFrame {
                remap: None,
                indices: vec![176],
            }],
        };
        let mut palette = [0u8; 768];
        palette[127 * 3] = 63; // index 127 -> red
        palette[176 * 3] = 1;  // index 176 -> near-black (should NOT be used)
        let mut rgba = vec![0u8; 4];
        blit_shape_centered(&mut rgba, 1, 1, &shape, 0, 0, 0, &palette, RemapDecision::RemapRed);
        assert_eq!(rgba, [252, 0, 0, 255]);
    }

    #[test]
    fn off_map_cells_warn_not_panic() {
        let ini = "[Map]\nX=1\nY=1\nWidth=4\nHeight=4\nTheater=winter\n\n\
                   [Structures]\n000=Neutral,v09,256,0,0,None\n";
        let objects = crate::scenario::parse_scenario_objects(ini).unwrap();
        let (resolved, warnings) = resolve_structures(&objects, 64, "winter");
        assert!(resolved.is_empty());
        assert!(matches!(warnings[0], StructureWarning::OutsideMap { cell: 0, .. }));
    }

    #[test]
    fn blit_is_centered_and_transparent_on_zero() {
        // 3x3 shape, frame 0 all index 1, on a 10x10 frame: centre (5,5)
        // means rows 4..6, cols 4..6 painted.
        let shape = cnc_shp::Shape {
            width: 3,
            height: 3,
            frames: vec![cnc_shp::ShapeFrame {
                remap: None,
                indices: vec![1; 9],
            }],
        };
        // 6-bit palette entry 1 = 63 -> 8-bit 252 via the vendor
        // `v << 2 | v >> 6` expansion (same as terrain palette_rgb).
        let mut palette = [0u8; 768];
        palette[3] = 63; // index 1 -> blue-ish
        let mut rgba = vec![7u8; 10 * 10 * 4];
        blit_shape_centered(&mut rgba, 10, 10, &shape, 0, 5, 5, &palette, RemapDecision::Identity);
        let px = |x: usize, y: usize| -> [u8; 4] {
            rgba[(y * 10 + x) * 4..(y * 10 + x) * 4 + 4].try_into().unwrap()
        };
        assert_eq!(px(4, 4), [252, 0, 0, 255]);
        assert_eq!(px(6, 6), [252, 0, 0, 255]);
        assert_eq!(px(3, 4), [7, 7, 7, 7]); // outside the shape: untouched backdrop
        // Index 0 pixels stay terrain.
        let shape0 = cnc_shp::Shape {
            width: 1,
            height: 1,
            frames: vec![cnc_shp::ShapeFrame {
                remap: None,
                indices: vec![0],
            }],
        };
        let mut rgba2 = vec![9u8; 4];
        blit_shape_centered(&mut rgba2, 1, 1, &shape0, 0, 0, 0, &palette, RemapDecision::Identity);
        assert_eq!(rgba2, vec![9u8; 4]);
    }

    #[test]
    fn blit_remaps_shadow_marker_through_unit_fading_table() {
        // Palette: LTGREEN(4) = neon green (0,63,0); BLACK(12) = (0,0,0);
        // exception entry 240 = (0,31,0) — the exact adjust(130) target of
        // index 4 toward black: 63 + (0-63)*130/255 = 31.
        let mut palette = [0u8; 768];
        palette[4 * 3 + 1] = 63;
        palette[240 * 3 + 1] = 31;
        let fading = build_fading_table(&palette, BLACK_INDEX, UNIT_SHADOW_FRAC);
        assert_eq!(fading[0], 0);
        assert_eq!(fading[240], 240);
        assert_eq!(fading[255], 255);
        assert_eq!(fading[LTGREEN_INDEX as usize], 240);
        // A 1x1 shadow-marked pixel stamps the faded colour opaquely:
        // palette_rgb(240) = (0, 31<<2|31>>6, 0) = (0,124,0) — not the raw
        // neon palette_rgb(4) = (0,252,0).
        let shape = cnc_shp::Shape {
            width: 1,
            height: 1,
            frames: vec![cnc_shp::ShapeFrame {
                remap: None,
                indices: vec![LTGREEN_INDEX],
            }],
        };
        let mut rgba = vec![9u8; 4];
        blit_shape_centered(&mut rgba, 1, 1, &shape, 0, 0, 0, &palette, RemapDecision::Identity);
        assert_eq!(rgba, [0, 124, 0, 255]);
    }

    #[test]
    fn scmc5ea_structures_all_resolve() {
        let path = std::path::Path::new(
            "/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered/Data/CNCDATA/TIBERIAN_DAWN/COMMUNITY/SCMC5EA.INI",
        );
        if !path.exists() {
            return;
        }
        let objects = crate::scenario::load_scenario_objects(path).unwrap();
        let (resolved, warnings) = resolve_structures(&objects, 64, "winter");
        assert_eq!(resolved.len(), 18, "all 18 SCMC5EA structures resolve");
        assert!(warnings.is_empty(), "no warnings: {warnings:?}");
        // Theater shapes carry the winter suffix; non-theater ones (e.g.
        // V19 pump, per BDATA.CPP:4502-4505) keep the plain ".SHP" name.
        assert!(resolved.iter().all(|r| r.shp_name.ends_with(".WIN") || r.shp_name.ends_with(".SHP")));
    }
}
