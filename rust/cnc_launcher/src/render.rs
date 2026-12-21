//! Map-to-RGBA render path (Wave R0 checkbox R0.4 consumer side).
//!
//! Composes a headless RGBA frame for a scenario map, using only original
//! asset data through the migrated decoders:
//!
//! - Scenario INI (+ TD `.BIN` / RA `[MapPack]`) via the sibling `cnc-map`
//!   parser (`CnCRemasteredRustMigration`-external `cnc-asset-tools` crate).
//! - Theater palette from the game install's own files.
//! - Tile pixels via the sibling `cnc-tileset` decoder (24x24 indexed
//!   icons; the icon geometry is taken from the decoded tileset itself,
//!   matching `ICON_PIXEL_W/H == 24` in the original
//!   `TIBERIANDAWN/DISPLAY.H:42-49` / `REDALERT/DISPLAY.H:42`).
//! - Template-to-tileset resolution via the generated registry in
//!   `templates.rs` (vendor `TIBERIANDAWN/CDATA.CPP`): each cell's low
//!   byte selects a template (vendor `MapClass::Read_Binary`,
//!   `MAP.CPP:675-679`) whose `ini_name + "." + theater_suffix`
//!   names the blob inside the theater `*.MIX` container, CRC-looked-up
//!   through `cnc_mixfile_td`. Blobs are decoded lazily, once each, into
//!   a per-render cache.
//!
//! Frame layout: `width = map cells wide * icon width`,
//! `height = map cells high * icon height`, RGBA rows top-down. Cells
//! whose template is masked out of this theater render as opaque black
//! (the vendor never loads image data for those); every other cell —
//! `0xFFFF`/`TEMPLATE_NONE`, an out-of-range template id, or an icon
//! that fails the vendor's icon-range/map validation — draws the
//! CLEAR1 clear-ground tile (`CELL.CPP` `Clear_Icon`), never black.

use crate::Game;
use crate::templates;
use cnc_mixfile_td::MixFile;
use std::collections::HashMap;
use std::path::Path;

/// One object in the merged ground-layer pass: a resolved structure,
/// unit, or infantry. Sorted by (cy asc, cx asc) per the vendor's
/// `LayerClass::Sort` (`displaystub.cpp:401-413`).
enum MergedObject<'a> {
    Structure(&'a crate::objects::ResolvedStructure),
    Unit(&'a crate::units::ResolvedUnit),
    Infantry(&'a crate::infantry::ResolvedInfantry),
}

impl<'a> MergedObject<'a> {
    fn cx(&self) -> u32 {
        match self {
            MergedObject::Structure(s) => s.cx,
            MergedObject::Unit(u) => u.cx,
            MergedObject::Infantry(i) => i.cx,
        }
    }
    fn cy(&self) -> u32 {
        match self {
            MergedObject::Structure(s) => s.cy,
            MergedObject::Unit(u) => u.cy,
            MergedObject::Infantry(i) => i.cy,
        }
    }
}

/// One rendered map frame: tightly packed RGBA8, rows top-down.
///
/// `blobs_decoded` is the number of distinct theater tileset blobs the
/// render pulled through the lazy-decode cache (0 for empty maps).
#[derive(Debug)]
pub struct MapFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    pub blobs_decoded: usize,
}

/// TD icon size in pixels; the blob scanner below only accepts 24x24
/// tileset blobs, so every decoded tileset matches these.
const ICON_W: usize = 24;
const ICON_H: usize = 24;

/// Vendor theater bit in `TemplateDef::theater_mask`
/// (`TIBERIANDAWN/DEFINES.H:1989-2003`).
fn theater_bit(theater: &str) -> Option<u8> {
    match theater {
        "desert" => Some(0),
        "jungle" => Some(1),
        "temperate" | "temperat" => Some(2),
        "winter" => Some(3),
        _ => None,
    }
}

/// Render `scenario` (parsed per `game`) into an RGBA frame, sourcing
/// palettes and tile data from `game_dir` (the C&C Remastered install).
///
/// Every failure names the missing or broken thing; no input produces a
/// panic (no `unwrap` on asset data).
pub fn render_map_rgba(game: Game, scenario: &Path, game_dir: &Path) -> Result<MapFrame, String> {
    let map_file = cnc_map::load(scenario)
        .map_err(|e| format!("scenario {}: {e}", scenario.display()))?;
    let info = &map_file.map.info;
    let width = info.width as usize;
    let height = info.height as usize;
    if width == 0 || height == 0 {
        return Err(format!(
            "scenario {}: invalid map dimensions {}x{}",
            scenario.display(),
            info.width,
            info.height
        ));
    }

    let cells = scenario_cells(&map_file, scenario)?;

    let theater = map_file.map.info.theater.to_ascii_lowercase();
    if theater.is_empty() {
        return Err(format!(
            "scenario {}: [Map] Theater is empty",
            scenario.display()
        ));
    }
    let bit = theater_bit(&theater).ok_or_else(|| {
        format!("scenario {}: unknown theater {theater:?}", scenario.display())
    })?;

    let palette = load_palette(game, game_dir, &theater)?;

    // Absolute grid cell numbering: TD `.BIN` is a fixed 64x64 grid, RA
    // `[MapPack]` a fixed 128x128 grid (same grids `parse_bin_cropped` /
    // `crop_tiles` crop from).
    let grid_w = match game {
        Game::TiberianDawn => cnc_map::BIN_GRID_WIDTH,
        Game::RedAlert => cnc_map::PACK_GRID_WIDTH,
    };

    // Lazy blob cache: blob name (ini_name + theater suffix) -> decoded
    // tileset. Only templates actually referenced by map cells decode.
    let mut cache: HashMap<String, cnc_tileset::Tileset> = HashMap::new();
    let objects = crate::scenario::load_scenario_objects(scenario)
        .map_err(|e| format!("scenario {}: {e}", scenario.display()))?;
    compose(
        width,
        height,
        &cells,
        game,
        game_dir,
        &theater,
        bit,
        info.x,
        info.y,
        grid_w,
        &mut cache,
        &palette,
        &objects,
    )
}

/// The map's tile indices, cropped to the `[Map]` rectangle: TD `.BIN`
/// cells when a sibling BIN exists, otherwise the RA `[MapPack]` tile
/// plane.
fn scenario_cells(map_file: &cnc_map::MapFile, scenario: &Path) -> Result<Vec<u16>, String> {
    let info = &map_file.map.info;
    let expect = info.width as usize * info.height as usize;
    let (cells, source) = if let Some(bin) = &map_file.bin_cells {
        (bin.clone(), "sibling .BIN")
    } else if let Some(pack) = &map_file.map_pack {
        (
            cnc_map::crop_tiles(pack, info)
                .map_err(|e| format!("scenario {}: MapPack tile plane: {e}", scenario.display()))?,
            "[MapPack]",
        )
    } else {
        return Err(format!(
            "scenario {}: no cell data (no sibling .BIN and no [MapPack] section)",
            scenario.display()
        ));
    };
    if cells.len() != expect {
        return Err(format!(
            "scenario {}: {source} yields {} cells for a {}x{} map (expected {expect})",
            scenario.display(),
            cells.len(),
            info.width,
            info.height
        ));
    }
    Ok(cells)
}

/// Locate and decode the theater palette (256 x RGB, 6-bit DOS values)
/// from the install's loose `.PAL` files.
pub(crate) fn load_palette(game: Game, game_dir: &Path, theater: &str) -> Result<[u8; 768], String> {
    let data_root = match game {
        Game::RedAlert => "RED_ALERT",
        Game::TiberianDawn => "TIBERIAN_DAWN",
    };
    // TD ships the temperate palette as TEMPERAT.PAL (8-letter DOS stem).
    let upper;
    let stem = if theater == "temperate" {
        "TEMPERAT"
    } else {
        upper = theater.to_ascii_uppercase();
        upper.as_str()
    };
    let pal_name = format!("{stem}.PAL");
    let mut tried = Vec::new();
    for dir in ["CD1", "CD2", "CD3", "CUSTOMMAPS"] {
        let path = game_dir
            .join("Data")
            .join("CNCDATA")
            .join(data_root)
            .join(dir)
            .join(&pal_name);
        if !path.exists() {
            tried.push(path.display().to_string());
            continue;
        }
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("palette {}: {e}", path.display()))?;
        if bytes.len() < 768 {
            return Err(format!(
                "palette {}: truncated ({} bytes, expected 768)",
                path.display(),
                bytes.len()
            ));
        }
        let mut palette = [0u8; 768];
        palette.copy_from_slice(&bytes[..768]);
        return Ok(palette);
    }
    // TD: fallback to theater MIX (DESERT.PAL, WINTER.PAL live inside their MIXes)
    if matches!(game, Game::TiberianDawn) {
        let mix_path = game_dir
            .join("Data")
            .join("CNCDATA")
            .join(data_root)
            .join("CD1")
            .join(format!("{stem}.MIX"));
        if mix_path.exists() {
            let mut mix = MixFile::open(mix_path.to_str().expect("path ASCII"));
            if !mix.is_linked() {
                return Err(format!(
                    "theater palette container {}: header not readable",
                    mix_path.display()
                ));
            }
            if !mix.cache() {
                return Err(format!(
                    "theater palette container {}: data section could not be cached",
                    mix_path.display()
                ));
            }
            let crc = cnc_mixfile_td::crc_of(&pal_name);
            let blob = mix.retrieve_by_crc(crc).ok_or_else(|| {
                format!(
                    "no {} entry in theater palette container {}",
                    pal_name,
                    mix_path.display()
                )
            })?;
            if blob.len() < 768 {
                return Err(format!(
                    "palette {} inside {}: truncated ({} bytes, expected 768)",
                    pal_name,
                    mix_path.display(),
                    blob.len()
                ));
            }
            let mut palette = [0u8; 768];
            palette.copy_from_slice(&blob[..768]);
            return Ok(palette);
        }
    }
    Err(format!(
        "no {theater} palette ({pal_name}) for {game:?} under {}; \
         RA theater palettes ship only inside REDALERT.MIX/MAIN.MIX, whose \
         nested-MIX reads cnc_mixfile does not expose",
        tried.join(", ")
    ))
}

/// Open the theater MIX and index its TD tileset blobs.
fn open_theater_mix<'a>(
    mix: &'a mut MixFile,
    mix_path: &Path,
) -> Result<(&'a [u8], HashMap<i32, (usize, usize)>), String> {
    if !mix.is_linked() {
        return Err(format!(
            "theater tileset container {}: header not readable",
            mix_path.display()
        ));
    }
    if !mix.cache() {
        return Err(format!(
            "theater tileset container {}: data section could not be cached",
            mix_path.display()
        ));
    }
    let data = mix.cached_data().ok_or_else(|| {
        format!(
            "theater tileset container {}: data section not resident after cache",
            mix_path.display()
        )
    })?;
    // Scan entries for TD tileset blobs (24x24, header td_size == len)
    let mut blob_index: HashMap<i32, (usize, usize)> = HashMap::new();
    for (crc, off, size) in mix.entries() {
        let s = off.max(0) as usize;
        let e = s.checked_add(size.max(0) as usize).ok_or_else(|| {
            format!(
                "entry CRC {crc:#010x} in {}: offset/size overflow",
                mix_path.display()
            )
        })?;
        let blob = data.get(s..e).ok_or_else(|| {
            format!(
                "entry CRC {crc:#010x} in {}: offsets run past cached data",
                mix_path.display()
            )
        })?;
        if blob.len() >= 32 {
            let w = u16::from_le_bytes([blob[0], blob[1]]);
            let h = u16::from_le_bytes([blob[2], blob[3]]);
            let td_size = u32::from_le_bytes([blob[8], blob[9], blob[10], blob[11]]) as usize;
            if w == ICON_W as u16 && h == ICON_H as u16 && td_size == blob.len() {
                blob_index.insert(crc, (s, blob.len()));
            }
        }
    }
    if blob_index.is_empty() {
        return Err(format!(
            "theater tileset container {}: no TD tileset blobs found among {} entries",
            mix_path.display(),
            mix.count()
        ));
    }
    Ok((data, blob_index))
}

/// Decode (or fetch from the memo cache) the tileset blob for one
/// template in this theater.
fn tileset_for_template<'a>(
    tmpl: &templates::TemplateDef,
    theater: &str,
    data: &'a [u8],
    blob_index: &'a HashMap<i32, (usize, usize)>,
    mix_path: &Path,
    cache: &'a mut HashMap<String, cnc_tileset::Tileset>,
) -> Result<&'a cnc_tileset::Tileset, String> {
    let suffix = templates::theater_suffix(&theater.to_ascii_uppercase()).ok_or_else(|| {
        format!("unknown theater {theater} for template {}", tmpl.ini_name)
    })?;
    let blob_name = format!("{}.{}", tmpl.ini_name, suffix);
    if !cache.contains_key(&blob_name) {
        let crc = cnc_mixfile_td::crc_of(&blob_name);
        let (off, size) = blob_index.get(&crc).ok_or_else(|| {
            format!(
                "template {} ({}): blob {} not found in theater MIX {}",
                tmpl.enum_id,
                tmpl.ini_name,
                blob_name,
                mix_path.display()
            )
        })?;
        let blob = data
            .get(*off..*off + *size)
            .ok_or_else(|| {
                format!("blob {} in {}: slice failed", blob_name, mix_path.display())
            })?;
        let decoded = cnc_tileset::decode(blob).map_err(|e| {
            format!(
                "failed to decode tileset blob {} in {}: {e}",
                blob_name,
                mix_path.display()
            )
        })?;
        cache.insert(blob_name.clone(), decoded);
    }
    Ok(cache.get(&blob_name).expect("decoded above on cache miss"))
}

/// Draw the CLEAR1 clear-ground tile for a cell the vendor would render
/// as `TEMPLATE_NONE` (`CELL.CPP:928-936`): resolve `TEMPLATES[0]`
/// (CLEAR1, mask 15 — loads in every theater) through the shared
/// tileset cache, then blit it with the vendor `Clear_Icon()` index
/// (`CELL.CPP:1748-1752`): `(cell & 0x03) | ((cell >> 4) & 0x0C)` on the
/// absolute grid cell number.
#[allow(clippy::too_many_arguments)]
fn draw_clear_cell(
    rgba: &mut [u8],
    out_w: usize,
    cx: usize,
    cy: usize,
    cell_no: usize,
    theater: &str,
    data: &[u8],
    blob_index: &HashMap<i32, (usize, usize)>,
    mix_path: &Path,
    cache: &mut HashMap<String, cnc_tileset::Tileset>,
    palette: &[u8; 768],
) -> Result<(), String> {
    let tmpl = &templates::TEMPLATES[0];
    let tileset = tileset_for_template(tmpl, theater, data, blob_index, mix_path, cache)?;
    let clear_icon = (cell_no & 0x03) | ((cell_no >> 4) & 0x0C);
    draw_cell(rgba, out_w, cx, cy, tileset, clear_icon, palette);
    Ok(())
}

/// Blit one 24x24 cell into the frame: `icon` goes through the
/// tileset's icon map to a stored image, indexed through the palette.
/// An icon-map `0xFF` (or an out-of-range image) draws opaque black,
/// matching the vendor's "no tile drawn here".
fn draw_cell(
    rgba: &mut [u8],
    out_w: usize,
    cx: usize,
    cy: usize,
    tileset: &cnc_tileset::Tileset,
    icon: usize,
    palette: &[u8; 768],
) {
    let image = tileset.map.get(icon).copied().unwrap_or(0xFF) as usize;
    let img = tileset.images.get(image);
    for y in 0..ICON_H {
        for x in 0..ICON_W {
            let idx = img
                .and_then(|im| im.get(y * ICON_W + x).copied())
                .unwrap_or(0);
            let (r, g, b) = palette_rgb(palette, idx);
            let o = ((cy * ICON_H + y) * out_w + cx * ICON_W + x) * 4;
            rgba[o] = r;
            rgba[o + 1] = g;
            rgba[o + 2] = b;
            rgba[o + 3] = 255;
        }
    }
}

/// Compose the frame: cell (x, y) names a template (low byte) and an
/// icon (high byte) through the template registry's tileset blob; the
/// icon map selects the stored image, indexed through the palette.
/// Cells whose template is masked out of this theater render as opaque
/// black, matching the vendor's "no tile drawn here":
/// `TemplateTypeClass::Init` only loads image data for templates whose
/// mask includes the theater (`cdata_td/cdata.cpp:2595-2607`), and
/// cells whose template has no loaded shape are left undrawn
/// (`map_td.cpp:786-795`). Every other cell — `0xFFFF`/`TEMPLATE_NONE`,
/// an out-of-range template id, or an icon that fails the vendor's
/// icon-range/map validation — draws the CLEAR1 clear-ground tile
/// (`CELL.CPP` `Clear_Icon`), never black. A template the mask allows
/// but whose blob is missing from the theater MIX is an honest named
/// error rather than a guessed fallback.
#[allow(clippy::too_many_arguments)]
fn compose(
    width: usize,
    height: usize,
    cells: &[u16],
    game: Game,
    game_dir: &Path,
    theater: &str,
    theater_bit: u8,
    map_x: u32,
    map_y: u32,
    grid_w: u32,
    cache: &mut HashMap<String, cnc_tileset::Tileset>,
    palette: &[u8; 768],
    objects: &crate::scenario::ScenarioObjects,
) -> Result<MapFrame, String> {
    let data_root = match game {
        Game::RedAlert => "RED_ALERT",
        Game::TiberianDawn => "TIBERIAN_DAWN",
    };
    let upper;
    let stem = if theater == "temperate" {
        "TEMPERAT"
    } else {
        upper = theater.to_ascii_uppercase();
        upper.as_str()
    };
    let mix_path = game_dir
        .join("Data")
        .join("CNCDATA")
        .join(data_root)
        .join("CD1")
        .join(format!("{stem}.MIX"));
    if !mix_path.exists() {
        return Err(format!(
            "theater tileset container {} not found for theater {theater:?}",
            mix_path.display()
        ));
    }
    let mut mix = MixFile::open(mix_path.to_str().expect("path ASCII"));
    let (data, blob_index) = open_theater_mix(&mut mix, &mix_path)?;
    let out_w = width * ICON_W;
    let out_h = height * ICON_H;
    let mut rgba = vec![0u8; out_w * out_h * 4];
    for (i, &cell) in cells.iter().enumerate() {
        let cy = i / width;
        let cx = i % width;
        let cell_no = (map_y as usize + cy) * grid_w as usize + (map_x as usize + cx);
        // Vendor `MapClass::Read_Binary` cell word: low byte = TType, high
        // byte = TIcon (MAP.CPP:675-679; Write_Binary MAP.CPP:857-866 writes
        // TType first).
        let template_id = (cell & 0xFF) as usize;
        let icon = (cell >> 8) as usize;
        // Vendor: TType 255 -> TEMPLATE_NONE (MAP.CPP:683-684); NONE cells
        // draw CLEAR1 + Clear_Icon ground (CELL.CPP:930-936), never black.
        if template_id == 0xFF || template_id >= templates::TEMPLATE_COUNT {
            draw_clear_cell(
                &mut rgba, out_w, cx, cy, cell_no, theater, &data, &blob_index, &mix_path, cache,
                palette,
            )?;
            continue;
        }
        let tmpl = &templates::TEMPLATES[template_id];
        // Vendor-faithful: a template masked out of this theater never
        // loads image data (cdata.cpp TemplateTypeClass::Init), so the
        // cell is simply not drawn.
        if tmpl.theater_mask & (1 << theater_bit) == 0 {
            continue;
        }
        let tileset = tileset_for_template(
            tmpl,
            theater,
            &data,
            &blob_index,
            &mix_path,
            cache,
        )?;
        // Vendor icon fixup (MAP.CPP:688-704): for non-CLEAR1 templates,
        // an icon out of range or with map entry 0xFF resets to
        // TEMPLATE_NONE + icon 0 (CLEAR1 ground). CLEAR1 skips validation.
        let map_v = tileset.map.get(icon).copied();
        let ok = template_id == 0 /* CLEAR1: vendor skips validation */
            || (icon < tmpl.width as usize * tmpl.height as usize
                && map_v.is_some()
                && map_v != Some(0xFF));
        if ok {
            draw_cell(&mut rgba, out_w, cx, cy, tileset, icon, palette);
        } else {
            draw_clear_cell(
                &mut rgba, out_w, cx, cy, cell_no, theater, &data, &blob_index, &mix_path, cache,
                palette,
            )?;
        }
    }

    // Objects draw over terrain in ONE merged ground-layer pass, sorted
    // by (cy asc, cx asc) — the vendor's `LayerClass::Sort`
    // (`displaystub.cpp:401-413`, `Coord_Y(a) > Coord_Y(b) ||
    // (Coord_Y(a) == Coord_Y(b) && Coord_X(a) > Coord_X(b))`). TD only
    // this wave; RA rendering is blocked on the Blowfish key lane, and
    // its structure SHPs live in encrypted mixes.
    if game == Game::TiberianDawn {
        let (structures, mut structure_warnings) =
            crate::objects::resolve_structures(objects, grid_w, theater);
        let (units, mut unit_warnings) = crate::units::resolve_units(objects, grid_w);
        let (infantry, mut infantry_warnings) =
            crate::infantry::resolve_infantry(objects, grid_w);

        let mut merged: Vec<MergedObject> = Vec::new();
        for st in &structures {
            merged.push(MergedObject::Structure(st));
        }
        for u in &units {
            merged.push(MergedObject::Unit(u));
        }
        for i in &infantry {
            merged.push(MergedObject::Infantry(i));
        }
        // Vendor `LayerClass::Sort`: ascending by center Y, then center X.
        merged.sort_by(|a, b| (a.cy(), a.cx()).cmp(&(b.cy(), b.cx())));

        let opened = crate::objects::open_all_mixes(
            game_dir,
            game,
            theater,
            &["CONQUER.MIX", "GENERAL.MIX", "CCLOCAL.MIX", "UPDATEC.MIX", "LOCAL.MIX"],
        )?;
        let mut shape_cache: HashMap<String, cnc_shp::Shape> = HashMap::new();
        let mut structure_hits: Vec<(String, &'static str)> = Vec::new();
        let mut unit_hits: Vec<(String, &'static str)> = Vec::new();
        let mut infantry_hits: Vec<(String, &'static str)> = Vec::new();
        for obj in &merged {
            match obj {
                MergedObject::Structure(st) => {
                    match crate::objects::draw_one_structure(
                        &mut rgba,
                        out_w,
                        out_h,
                        st,
                        &opened,
                        &mut shape_cache,
                        palette,
                    )? {
                        Some(mix_name) => structure_hits.push((st.shp_name.clone(), mix_name)),
                        None => structure_warnings.push(
                            crate::objects::StructureWarning::MissingShape {
                                index: st.index,
                                shp: st.shp_name.clone(),
                            },
                        ),
                    }
                }
                MergedObject::Unit(u) => {
                    match crate::units::draw_one_unit(
                        &mut rgba,
                        out_w,
                        out_h,
                        u,
                        &opened,
                        &mut shape_cache,
                        palette,
                    )? {
                        Some(mix_name) => unit_hits.push((u.shp_name.clone(), mix_name)),
                        None => unit_warnings.push(
                            crate::units::UnitWarning::MissingShape {
                                index: u.index,
                                shp: u.shp_name.clone(),
                            },
                        ),
                    }
                }
                MergedObject::Infantry(i) => {
                    match crate::infantry::draw_one_infantry(
                        &mut rgba,
                        out_w,
                        out_h,
                        i,
                        &opened,
                        &mut shape_cache,
                        palette,
                    )? {
                        Some(mix_name) => infantry_hits.push((i.shp_name.clone(), mix_name)),
                        None => infantry_warnings.push(
                            crate::infantry::InfantryWarning::MissingShape {
                                index: i.index,
                                shp: i.shp_name.clone(),
                            },
                        ),
                    }
                }
            }
        }
        for w in &structure_warnings {
            eprintln!("structure warning: {w:?}");
        }
        for w in &unit_warnings {
            eprintln!("unit warning: {w:?}");
        }
        for w in &infantry_warnings {
            eprintln!("infantry warning: {w:?}");
        }
        if !structure_hits.is_empty() {
            let mut rows: Vec<_> = structure_hits.iter().collect();
            rows.sort();
            for (shp, mix) in rows {
                eprintln!("structure mix hit: {shp} <- {mix}");
            }
        }
        if !unit_hits.is_empty() {
            let mut rows: Vec<_> = unit_hits.iter().collect();
            rows.sort();
            for (shp, mix) in rows {
                eprintln!("unit mix hit: {shp} <- {mix}");
            }
        }
        if !infantry_hits.is_empty() {
            let mut rows: Vec<_> = infantry_hits.iter().collect();
            rows.sort();
            for (shp, mix) in rows {
                eprintln!("infantry mix hit: {shp} <- {mix}");
            }
        }
    }

    Ok(MapFrame {
        width: out_w,
        height: out_h,
        rgba,
        blobs_decoded: cache.len(),
    })
}

/// Expand 6-bit DOS palette components to 8-bit (`v << 2`, the classic
/// low-bit replication `v | v >> 6` collapses to the same high bits).
pub(crate) fn palette_rgb(palette: &[u8; 768], index: u8) -> (u8, u8, u8) {
    let o = index as usize * 3;
    let scale = |v: u8| v << 2 | v >> 6;
    (
        scale(palette[o]),
        scale(palette[o + 1]),
        scale(palette[o + 2]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn merged_object_sort_is_cy_then_cx_ascending() {
        // Vendor `LayerClass::Sort` (displaystub.cpp:401-413): ascending
        // by center Y, then center X.
        let st = crate::objects::ResolvedStructure {
            index: 0,
            shp_name: "A".into(),
            cx: 5,
            cy: 3,
            size: crate::objects::BSize::S11,
            remap: crate::objects::RemapDecision::Identity,
        };
        let st2 = crate::objects::ResolvedStructure {
            index: 1,
            shp_name: "B".into(),
            cx: 2,
            cy: 3,
            size: crate::objects::BSize::S11,
            remap: crate::objects::RemapDecision::Identity,
        };
        let st3 = crate::objects::ResolvedStructure {
            index: 2,
            shp_name: "C".into(),
            cx: 9,
            cy: 1,
            size: crate::objects::BSize::S11,
            remap: crate::objects::RemapDecision::Identity,
        };
        let mut merged = vec![
            MergedObject::Structure(&st),
            MergedObject::Structure(&st2),
            MergedObject::Structure(&st3),
        ];
        merged.sort_by(|a, b| (a.cy(), a.cx()).cmp(&(b.cy(), b.cx())));
        let order: Vec<&str> = merged
            .iter()
            .map(|m| match m {
                MergedObject::Structure(s) => s.shp_name.as_str(),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(order, vec!["C", "B", "A"]);
    }

    const INI: &str = "\
[Basic]\n\
Name=Render Test\n\
\n\
[Map]\n\
X=0\n\
Y=0\n\
Width=2\n\
Height=2\n\
Theater=temperate\n\
";

    /// A minimal TD-layout tileset: 24x24 icons, 4 cells, 2 stored
    /// images, icon map [0, 1, 0, 1].
    fn td_tileset_fixture() -> Vec<u8> {
        let (w, h) = (24usize, 24usize);
        let count = 4usize;
        let cell = w * h;
        let icons_off = 32usize;
        let map_off = icons_off + cell * 2;
        let total = map_off + count;
        let mut b = vec![0u8; total];
        b[0..2].copy_from_slice(&(w as u16).to_le_bytes());
        b[2..4].copy_from_slice(&(h as u16).to_le_bytes());
        b[4..6].copy_from_slice(&(count as u16).to_le_bytes());
        b[8..12].copy_from_slice(&(total as u32).to_le_bytes());
        b[12..16].copy_from_slice(&(icons_off as u32).to_le_bytes());
        b[24..28].copy_from_slice(&(total as u32).to_le_bytes()); // trans
        b[28..32].copy_from_slice(&(map_off as u32).to_le_bytes());
        for i in 0..cell {
            b[icons_off + i] = 10; // image 0: palette index 10
        }
        for i in 0..cell {
            b[icons_off + cell + i] = 20; // image 1: palette index 20
        }
        b[map_off..map_off + count].copy_from_slice(&[0, 1, 0, 1]);
        b
    }

    /// A temp dir holding the scenario fixture and a synthetic palette.
    fn fixture_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cnc_launcher_render_{tag}_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Data/CNCDATA/TIBERIAN_DAWN/CD1")).unwrap();
        dir
    }

    #[test]
    fn compose_dimensions_and_sampled_cells_match_palette() {
        let tileset = cnc_tileset::decode(&td_tileset_fixture()).expect("fixture decodes");
        assert_eq!((tileset.width, tileset.height), (24, 24));

        let mut palette = [0u8; 768];
        palette[10 * 3] = 63; // index 10 -> red
        palette[10 * 3 + 1] = 20;
        palette[20 * 3 + 2] = 63; // index 20 -> blue

        // 2x2 cells, icon map [0, 1, 0, 1]: checkered red/blue. Icons 0
        // and 1 map to images 0 (index 10, red) and 1 (index 20, blue).
        let out_w = 2 * ICON_W;
        let mut rgba = vec![0u8; out_w * (2 * ICON_H) * 4];
        for (i, &icon) in [0usize, 1, 0, 1].iter().enumerate() {
            draw_cell(&mut rgba, out_w, i % 2, i / 2, &tileset, icon, &palette);
        }
        assert_eq!(rgba.len(), 48 * 48 * 4);

        // Cell (0,0) is image 0 (index 10, red) at its top-left pixel.
        let at = |cx: usize, cy: usize| -> [u8; 4] {
            let o = (cy * ICON_H * out_w + cx * ICON_W) * 4;
            rgba[o..o + 4].try_into().unwrap()
        };
        // Icon map [0, 1, 0, 1]: cells 0/2 -> image 0 (red), 1/3 -> image 1.
        assert_eq!(at(0, 0), [252, 80, 0, 255]);
        assert_eq!(at(1, 0), [0, 0, 252, 255]);
        assert_eq!(at(0, 1), [252, 80, 0, 255]);
        assert_eq!(at(1, 1), [0, 0, 252, 255]);
        // Cell interior pixel matches too.
        let interior = (12 * out_w + 12) * 4;
        assert_eq!(&rgba[interior..interior + 4], &[252, 80, 0, 255]);
    }

    #[test]
    fn truncated_ini_is_err_not_panic() {
        let dir = fixture_dir("truncated");
        let path = dir.join("SCBAD.INI");
        std::fs::write(&path, "[Map]\nWidth=4\n").unwrap();
        let err = render_map_rgba(Game::TiberianDawn, &path, &dir).unwrap_err();
        assert!(err.contains("SCBAD.INI"), "error names the scenario: {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_cell_data_is_named() {
        let dir = fixture_dir("nocells");
        let path = dir.join("SCNC.INI");
        std::fs::write(&path, INI).unwrap();
        let err = render_map_rgba(Game::TiberianDawn, &path, &dir).unwrap_err();
        assert!(
            err.contains("no cell data"),
            "error names the missing cell data: {err}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_palette_is_named() {
        let dir = fixture_dir("nopal");
        std::fs::write(dir.join("SCNP.INI"), INI).unwrap();
        // Cell data present so the failure is the palette, not the cells:
        // a 2x2 map inside a 64x64 BIN grid (8192 bytes).
        let mut bin = vec![0u8; 8192];
        std::fs::write(dir.join("SCNP.BIN"), &bin).unwrap();
        bin[0] = 1;
        let err = render_map_rgba(Game::TiberianDawn, &dir.join("SCNP.INI"), &dir).unwrap_err();
        assert!(
            err.contains("TEMPERAT.PAL"),
            "error names the missing palette: {err}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Real shipped scenario, gated on the install being present.
    /// R0.4: the render must succeed against real assets; the frame
    /// dimensions come from the INI (cells * 24), the map uses at least
    /// 2 distinct template indices, and at least 20 distinct tileset
    /// blobs were decoded through the memo cache.
    #[test]
    fn real_shipped_scenario_reports_honestly() {
        let install = std::path::Path::new(
            "/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered",
        );
        let scenario = install
            .join("Data/CNCDATA/TIBERIAN_DAWN/COMMUNITY/SCMC0EA.INI");
        if !scenario.exists() {
            return; // install absent: skip silently
        }
        let map_file = cnc_map::load(&scenario).expect("scenario parses");
        let map_width = map_file.map.info.width as usize;
        let map_height = map_file.map.info.height as usize;
        let frame = match render_map_rgba(Game::TiberianDawn, &scenario, install) {
            Ok(frame) => frame,
            Err(e) => panic!("real-asset render must succeed on the Ok branch: {e}"),
        };
        // R0.4: dims == cells * 24
        assert_eq!(frame.width, map_width * 24, "frame width mismatch");
        assert_eq!(frame.height, map_height * 24, "frame height mismatch");
        // R0.4: >=2 distinct template indices (low byte = TType, vendor
        // MAP.CPP:675-679 byte order)
        let cells = map_file.bin_cells.as_ref().expect("TD scenario has .BIN");
        let templates_used: std::collections::HashSet<_> =
            cells.iter().map(|c| (c & 0xFF) as usize).collect();
        assert!(
            templates_used.len() >= 2,
            "need >=2 distinct templates for blob-level diversity, found {}",
            templates_used.len()
        );
        // Ground coverage: >=99% of 24x24 cells must have at least one
        // non-zero RGBA byte (theater-masked cells stay black; everything
        // else draws CLEAR1 ground or a real tile).
        let total = map_width * map_height;
        let mut non_black = 0usize;
        for cy in 0..map_height {
            for cx in 0..map_width {
                let mut cell_non_black = false;
                'px: for y in 0..ICON_H {
                    for x in 0..ICON_W {
                        let o = ((cy * ICON_H + y) * frame.width + cx * ICON_W + x) * 4;
                        if frame.rgba[o..o + 4].iter().any(|&b| b != 0) {
                            cell_non_black = true;
                            break 'px;
                        }
                    }
                }
                if cell_non_black {
                    non_black += 1;
                }
            }
        }
        assert!(
            non_black >= total * 99 / 100,
            "ground coverage too low: {non_black}/{total} cells non-black (need >= {})",
            total * 99 / 100
        );
        // R0.4: >=20 distinct tileset blobs decoded through the cache
        assert!(
            frame.blobs_decoded >= 20,
            "expected >=20 distinct tileset blobs decoded, got {}",
            frame.blobs_decoded
        );
        let colors: std::collections::HashSet<_> = frame.rgba.chunks_exact(4)
            .map(|px| (px[0], px[1], px[2]))
            .collect();
        assert!(colors.len() >= 2, "frame has only {} distinct colors", colors.len());
    }
}

