//! Scenario object sections (`[Units]` / `[Structures]` / `[Infantry]` /
//! `[Aircraft]`) parsed from a scenario INI.
//!
//! Entry format (observed in shipped TD INIs):
//! `NNN=House,Type,Strength,Cell,...` — `Strength` 256 = 100%, `Cell` is an
//! opaque absolute grid cell number (y*width+x semantics come from the
//! vendor; this module only applies the `[Map]` X/Y crop, never interprets
//! the cell). Unknown trailing fields are carried through verbatim in
//! [`ScenarioEntry::extra`], never dropped, never interpreted.
//!
//! Malformed entries (fewer than 4 fields, or non-numeric strength/cell)
//! are a hard parse error naming the offending line — no silent skipping.
//!
//! The `[Map]` X/Y crop mirrors `render.rs`: terrain cells are indexed
//! `cell_no = (map_y + cy) * grid_w + (map_x + cx)`, so the inverse mapping
//! for an absolute cell number is `x = cell % grid_w - map_x`,
//! `y = cell / grid_w - map_y`.

use std::path::Path;

/// One parsed object-section entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioEntry {
    /// House name (e.g. `Neutral`, `GoodGuy`).
    pub house: String,
    /// Type name (e.g. `v09`).
    pub type_name: String,
    /// Strength; 256 = 100% (observed).
    pub strength: u32,
    /// Absolute grid cell number (opaque; only the crop offset is applied).
    pub cell: u32,
    /// Unknown trailing fields, verbatim (whitespace-trimmed), in order.
    pub extra: Vec<String>,
}

/// `[Map]` rectangle (X/Y crop origin + Width/Height).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapCrop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Parsed object sections plus the `[Map]` crop.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScenarioObjects {
    pub units: Vec<ScenarioEntry>,
    pub structures: Vec<ScenarioEntry>,
    pub infantry: Vec<ScenarioEntry>,
    pub aircraft: Vec<ScenarioEntry>,
    /// `[Map]` crop, `None` when the section is absent or lacks X/Y.
    pub map: Option<MapCrop>,
}

/// Parse the four object sections (and `[Map]`) from INI text.
///
/// Sections absent from the file yield empty lists. Entries with fewer
/// than 4 comma-separated fields, or with non-numeric strength/cell,
/// return an error naming the line number and raw line.
pub fn parse_scenario_objects(text: &str) -> Result<ScenarioObjects, String> {
    let mut out = ScenarioObjects::default();
    let mut section = String::new();
    let mut map_x: Option<u32> = None;
    let mut map_y: Option<u32> = None;
    let mut map_w: Option<u32> = None;
    let mut map_h: Option<u32> = None;

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            // Non-section, non-entry line: ignore (e.g. stray text).
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if section.eq_ignore_ascii_case("Map") {
            match key.to_ascii_uppercase().as_str() {
                "X" => map_x = Some(parse_u32(key, value, line_no, raw)?),
                "Y" => map_y = Some(parse_u32(key, value, line_no, raw)?),
                "WIDTH" => map_w = Some(parse_u32(key, value, line_no, raw)?),
                "HEIGHT" => map_h = Some(parse_u32(key, value, line_no, raw)?),
                _ => {}
            }
            continue;
        }
        let target = match section.to_ascii_uppercase().as_str() {
            "UNITS" => &mut out.units,
            "STRUCTURES" => &mut out.structures,
            "INFANTRY" => &mut out.infantry,
            "AIRCRAFT" => &mut out.aircraft,
            _ => continue,
        };
        target.push(parse_entry(value, line_no, raw)?);
    }

    if let (Some(x), Some(y), Some(width), Some(height)) = (map_x, map_y, map_w, map_h) {
        out.map = Some(MapCrop { x, y, width, height });
    }
    Ok(out)
}

/// Load and parse a scenario INI from disk.
pub fn load_scenario_objects(path: &Path) -> Result<ScenarioObjects, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("scenario {}: {e}", path.display()))?;
    parse_scenario_objects(&text)
        .map_err(|e| format!("scenario {}: {e}", path.display()))
}

/// Inverse of the terrain crop in `render.rs`: absolute cell number ->
/// cropped (x, y). `grid_w` is the fixed grid width the cell numbering
/// comes from (TD `.BIN`: 64, RA `[MapPack]`: 128).
///
/// Errors when the cell falls outside the grid or before the crop origin
/// (i.e. the cell is not part of the cropped rectangle).
pub fn cell_to_xy(cell: u32, crop: &MapCrop, grid_w: u32) -> Result<(u32, u32), String> {
    if grid_w == 0 {
        return Err("cell_to_xy: grid_w is 0".to_string());
    }
    let abs_x = cell % grid_w;
    let abs_y = cell / grid_w;
    if abs_x < crop.x || abs_y < crop.y {
        return Err(format!(
            "cell {cell}: absolute grid position ({abs_x},{abs_y}) is before the [Map] crop origin ({},{})",
            crop.x, crop.y
        ));
    }
    let x = abs_x - crop.x;
    let y = abs_y - crop.y;
    if x >= crop.width || y >= crop.height {
        return Err(format!(
            "cell {cell}: cropped position ({x},{y}) is outside the [Map] rectangle {}x{}",
            crop.width, crop.height
        ));
    }
    Ok((x, y))
}

fn parse_u32(key: &str, value: &str, line_no: usize, raw: &str) -> Result<u32, String> {
    value.parse::<u32>().map_err(|_| {
        format!("line {line_no}: [Map] {key}={value:?} is not a non-negative integer: {raw:?}")
    })
}

fn parse_entry(value: &str, line_no: usize, raw: &str) -> Result<ScenarioEntry, String> {
    let fields: Vec<&str> = value.split(',').map(|f| f.trim()).collect();
    if fields.len() < 4 {
        return Err(format!(
            "line {line_no}: entry {value:?} has {} field(s), expected at least 4 (House,Type,Strength,Cell): {raw:?}",
            fields.len()
        ));
    }
    let strength = fields[2].parse::<u32>().map_err(|_| {
        format!("line {line_no}: strength {:?} is not a non-negative integer: {raw:?}", fields[2])
    })?;
    let cell = fields[3].parse::<u32>().map_err(|_| {
        format!("line {line_no}: cell {:?} is not a non-negative integer: {raw:?}", fields[3])
    })?;
    Ok(ScenarioEntry {
        house: fields[0].to_string(),
        type_name: fields[1].to_string(),
        strength,
        cell,
        extra: fields[4..].iter().map(|s| s.to_string()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Real lines copied verbatim from SCMC5EA [Structures].
    const FIXTURE: &str = "\
[Map]
X=1
Y=1
Width=61
Height=61
Theater=winter

[Structures]
000=Neutral,v09,256,2408,0,None
001=Neutral,v19,256,1750,0,None
002=Neutral,v19,256,2279,0,None

[Units]

[Infantry]

[Aircraft]
";

    #[test]
    fn fixture_structures_parse() {
        let parsed = parse_scenario_objects(FIXTURE).unwrap();
        assert_eq!(parsed.structures.len(), 3);
        assert_eq!(parsed.structures[0].house, "Neutral");
        assert_eq!(parsed.structures[0].type_name, "v09");
        assert_eq!(parsed.structures[0].strength, 256);
        assert_eq!(parsed.structures[0].cell, 2408);
        assert_eq!(parsed.structures[0].extra, vec!["0", "None"]);
        assert_eq!(parsed.structures[1].cell, 1750);
        assert_eq!(parsed.structures[2].cell, 2279);
        assert!(parsed.units.is_empty());
        assert!(parsed.infantry.is_empty());
        assert!(parsed.aircraft.is_empty());
        let crop = parsed.map.unwrap();
        assert_eq!((crop.x, crop.y, crop.width, crop.height), (1, 1, 61, 61));
    }

    #[test]
    fn shipped_smc5ea_census() {
        let path = Path::new(
            "/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered/Data/CNCDATA/TIBERIAN_DAWN/COMMUNITY/SCMC5EA.INI",
        );
        let parsed = load_scenario_objects(path).unwrap();
        assert_eq!(parsed.structures.len(), 18, "SCMC5EA structures");
        assert_eq!(parsed.units.len(), 0, "SCMC5EA units");
        assert_eq!(parsed.infantry.len(), 0, "SCMC5EA infantry");
        assert_eq!(parsed.aircraft.len(), 0, "SCMC5EA aircraft");
        assert_eq!(parsed.structures[0].cell, 2408);
        assert_eq!(parsed.structures[0].extra, vec!["0", "None"]);
    }

    #[test]
    fn empty_sections_yield_empty_lists() {
        let parsed = parse_scenario_objects("[Units]\n\n[Structures]\n\n[Infantry]\n\n[Aircraft]\n").unwrap();
        assert!(parsed.units.is_empty());
        assert!(parsed.structures.is_empty());
        assert!(parsed.infantry.is_empty());
        assert!(parsed.aircraft.is_empty());
        assert!(parsed.map.is_none());
    }

    #[test]
    fn crop_math_matches_render_convention() {
        // [Map] X=1,Y=1,Width=61,Height=61, TD grid 64 (render.rs: grid_w = BIN_GRID_WIDTH).
        let crop = MapCrop { x: 1, y: 1, width: 61, height: 61 };
        let (x, y) = cell_to_xy(2408, &crop, 64).unwrap();
        // render.rs: cell_no = (map_y + cy) * grid_w + (map_x + cx)
        assert_eq!((1 + y) * 64 + (1 + x), 2408);
        assert_eq!((x, y), (39, 36));
        // Out-of-rectangle cell errors.
        assert!(cell_to_xy(0, &crop, 64).is_err());
        assert!(cell_to_xy(63, &crop, 64).is_err());
    }

    #[test]
    fn malformed_entries_error_naming_line() {
        let err = parse_scenario_objects("[Structures]\n000=Neutral,v09\n").unwrap_err();
        assert!(err.contains("line 2"), "error names line: {err}");
        let err = parse_scenario_objects("[Structures]\n000=Neutral,v09,256,notanumber\n").unwrap_err();
        assert!(err.contains("line 2"), "error names line: {err}");
        assert!(err.contains("cell"), "error names field: {err}");
        let err = parse_scenario_objects("[Structures]\n000=Neutral,v09,notanumber,2408\n").unwrap_err();
        assert!(err.contains("strength"), "error names field: {err}");
    }
}
