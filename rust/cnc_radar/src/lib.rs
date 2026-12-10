//! `RadarClass` -- `REDALERT/RADAR.CPP`, translated.
//!
//! Measured under shipped defines: **1064 own live lines**; the
//! `*Class` set reached is CellClass, DisplayClass, GadgetClass,
//! GraphicBufferClass, GraphicViewPortClass, HouseClass, IconsetClass,
//! InfantryClass, ObjectClass, OverlayTypeClass, RTacticalClass,
//! RadarClass, SidebarClass, TechnoClass, TemplateTypeClass and
//! TerrainClass. `Draw_It`'s legacy body is inside the shipped
//! `#if (0)`, so its live body is the `DisplayClass::Draw_It` call.
//!
//! The unit is the radar minimap: activation state machine
//! (`Radar_Activate`, the `AI` animation counters), geometry
//! (`One_Time` dims, `Zoom_Mode`, `Is_Zoomable`, `Click_In_Radar`,
//! `Click_Cell_Calc`, `Cell_XY_To_Radar_Pixel`, `Mark_Radar`,
//! `Cell_On_Radar`, `Set_Radar_Position`), pixel plotting
//! (`Plot_Radar_Pixel` with the terrain/template/overlay/infantry
//! renderers, `Radar_Pixel`'s stack), jam state (`Jam_Cell`/
//! `UnJam_Cell`, the per-player mask), the tactical button action
//! (`RTacticalClass::Action`), and the player-name/spy plates
//! (`Player_Names`, `Draw_Names`, `Spy_Next_House`, `Draw_House_Info`).
//!
//! `cpp/extracted/radar/radarstub.h` supplies the measured closure:
//! the display base with the shipped coordinate arithmetic, real
//! pixel pages, and the scripted house/session/object pools in
//! `radarstub.cpp` (C++) and in the translated stub. The shipped
//! constants are pinned from the RA headers (`RESFACTOR` 2,
//! `MAP_CELL_TOTAL` 16384, `HOUSE_SPAIN` 0, `GAME_NORMAL` 0,
//! `MOUSE_RADAR_CURSOR` 28, `REFRESH_SIDEBAR` 32766, the `TXT_*` ids).

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    CNC_Radar_Event, CNC_Radar_Record as Record, GraphicBufferClass, GraphicViewPortClass,
    HouseClass, RadarClass,
};

/// `DEFINES.H`.
pub const RESFACTOR: i32 = 2;
pub const MAP_CELL_W: i32 = 128;
pub const MAP_CELL_H: i32 = 128;
pub const MAP_CELL_TOTAL: i32 = 16384;
pub const REFRESH_SIDEBAR: i32 = 32766;
/// `DEFINES.H` houses (`HOUSE_SPAIN` 0 .. `HOUSE_MULTI8` 19).
pub const HOUSE_NONE: i32 = -1;
pub const HOUSE_SPAIN: i32 = 0;
pub const HOUSE_GREECE: i32 = 1;
pub const HOUSE_USSR: i32 = 2;
pub const HOUSE_GOOD: i32 = 8;
pub const HOUSE_BAD: i32 = 9;
pub const HOUSE_MULTI1: i32 = 12;
pub const HOUSE_COUNT: i32 = 20;
pub const HOUSE_FIRST: i32 = 0;
/// `DEFINES.H` RTTI / action / mouse values.
pub const RTTI_INFANTRY: i32 = 13;
pub const RTTI_UNIT: i32 = 28;
pub const RTTI_VESSEL: i32 = 30;
pub const RTTI_AIRCRAFT: i32 = 1;
pub const RTTI_TERRAIN: i32 = 24;
pub const ACTION_NONE: i32 = 0;
pub const ACTION_MOVE: i32 = 1;
pub const ACTION_NOMOVE: i32 = 2;
pub const ACTION_ENTER: i32 = 3;
pub const ACTION_ATTACK: i32 = 5;
pub const ACTION_CAPTURE: i32 = 9;
pub const ACTION_SABOTAGE: i32 = 15;
pub const MOUSE_NORMAL: i32 = 0;
pub const MOUSE_RADAR_CURSOR: i32 = 28;
/// `SESSION.H` game types.
pub const GAME_NORMAL: i32 = 0;
pub const GAME_GLYPHX_MULTIPLAYER: i32 = 8;
/// `DEFINES.H`.
pub const INFANTRY_E1: i32 = 0;
pub const INFANTRY_SPY: i32 = 6;
pub const PCOLOR_GREY: i32 = 6;
pub const TEMPLATE_CLEAR1: i32 = 0;
pub const TEMPLATE_NONE: i32 = 65535;
pub const OVERLAY_NONE: i32 = -1;
/// `WIN32LIB/wwstd.h` colors.
pub const TBLACK: i32 = 0;
pub const LTGREEN: i32 = 4;
pub const BLACK: i32 = 12;
pub const GREY: i32 = 13;
pub const LTGREY: i32 = 14;
pub const WHITE: i32 = 15;
/// `GADGET.H` flags.
pub const LEFTPRESS: u32 = 0x0001;
pub const LEFTHELD: u32 = 0x0002;
pub const LEFTRELEASE: u32 = 0x0004;
pub const LEFTUP: u32 = 0x0008;
pub const RIGHTPRESS: u32 = 0x0010;
pub const RIGHTRELEASE: u32 = 0x0040;
/// `DISPLAY.H`.
pub const ICON_PIXEL_W: i32 = 24;
pub const CELL_LEPTON_W: i32 = 256;

// ---------------------------------------------------------------------------
// The recorder and the scripted environment (the translated stub).
// ---------------------------------------------------------------------------

/// The recorder's current value.
pub fn record() -> Record {
    unsafe { std::ptr::read(generated::CNC_Radar_Record_Get_90()) }
}

/// Clear the recorder and reinstall the scripted pools.
pub fn reset() {
    unsafe {
        generated::cnc_radar_init_player();
        generated::CNC_Radar_Record_Reset_91();
        generated::cnc_radar_init_player();
    }
}

/// Full ctor-state reset (the harness BeginCase entry).
pub fn reset_state() {
    reset();
}

/// Set the seen page width `One_Time` reads.
pub fn set_seen_width(width: i32) {
    unsafe { generated::CNC_Radar_Set_Seen_Width_92(width) }
}

/// Set the tactical map cell rectangle.
pub fn set_map_dims(x: i32, y: i32, w: i32, h: i32) {
    unsafe { generated::CNC_Radar_Set_Map_Dims_93(x, y, w, h) }
}

/// Set the tactical lepton dimensions.
pub fn set_tac_leptons(w: i32, h: i32) {
    unsafe { generated::CNC_Radar_Set_Tac_Leptons_94(w, h) }
}

/// Set the tactical pixel origin.
pub fn set_tac_pixel(x: i32, y: i32) {
    unsafe { generated::CNC_Radar_Set_Tac_Pixel_95(x, y) }
}

/// Set `TacticalCoord` from a cell.
pub fn set_tactical_cell(cell: i32) {
    unsafe { generated::CNC_Radar_Set_Tactical_Cell_96(cell) }
}

/// Set `DesiredTacticalCoord` from a cell.
pub fn set_desired_cell(cell: i32) {
    unsafe { generated::CNC_Radar_Set_Desired_Cell_97(cell) }
}

/// Set `Map.IsSidebarActive`.
pub fn set_sidebar_active(active: bool) {
    unsafe { generated::CNC_Radar_Set_Sidebar_Active_98(active as i32) }
}

/// Set `Debug_Unshroud`.
pub fn set_debug_unshroud(value: bool) {
    unsafe { generated::CNC_Radar_Set_Debug_Unshroud_99(value as i32) }
}

/// Set the scripted `DisplayClass::Map_Cell` result.
pub fn set_display_map_result(value: bool) {
    unsafe { generated::CNC_Radar_Set_Display_Map_Result_100(value as i32) }
}

/// Put the scripted mouse at `x, y`.
pub fn set_mouse(x: i32, y: i32) {
    unsafe { generated::CNC_Radar_Set_Mouse_101(x, y) }
}

/// Set the queued mouse position.
pub fn set_mouse_q(x: i32, y: i32) {
    unsafe { generated::CNC_Radar_Set_Mouse_Q_102(x, y) }
}

/// Set the logic page origin offsets.
pub fn set_logic_pos(x: i32, y: i32) {
    unsafe { generated::CNC_Radar_Set_Logic_Pos_103(x, y) }
}

/// Set `Session.Type`.
pub fn set_session_type(game_type: i32) {
    unsafe { generated::CNC_Radar_Set_Session_Type_104(game_type) }
}

/// Set `Session.MaxPlayers`.
pub fn set_max_players(count: i32) {
    unsafe { generated::CNC_Radar_Set_Max_Players_105(count) }
}

/// Add a session player by house id.
pub fn add_session_player(house: i32) {
    unsafe { generated::CNC_Radar_Add_Session_Player_106(house) }
}

/// Add a house to the `Houses` list `Get_Jammed` walks.
pub fn add_house_list(house: i32) {
    unsafe { generated::CNC_Radar_Add_House_List_107(house) }
}

/// Point `PlayerPtr` at a house (and its `ActLike`).
pub fn set_player(house: i32) {
    unsafe {
        generated::cnc_radar_wire_statics();
        generated::CNC_Radar_Set_Player_108(house);
    }
}

/// Set a house's `RemapColor` index.
pub fn set_house_remap(house: i32, index: i32) {
    unsafe { generated::CNC_Radar_Set_House_Remap_143(house, index) }
}

/// Set a house's `IsActive`.
pub fn set_house_active(house: i32, value: bool) {
    unsafe { generated::CNC_Radar_Set_House_Active_109(house, value as i32) }
}

/// Set a house's `RadarSpied` mask.
pub fn set_house_spied(house: i32, mask: i32) {
    unsafe { generated::CNC_Radar_Set_House_Spied_110(house, mask) }
}

/// Set a house's `IniName`.
pub fn set_house_name(house: i32, name: &str) {
    let cname = std::ffi::CString::new(name).unwrap_or_default();
    unsafe { generated::CNC_Radar_Set_House_Name_111(house, cname.as_ptr()) }
}

/// Set a house's building/unit/infantry counts.
pub fn set_house_counts(house: i32, buildings: i32, units: i32, infantry: i32) {
    unsafe { generated::CNC_Radar_Set_House_Counts_113(house, buildings, units, infantry) }
}

/// Set a house's kills against another house.
pub fn set_house_kills(house: i32, other: i32, units: i32, buildings: i32) {
    unsafe { generated::CNC_Radar_Set_House_Kills_114(house, other, units, buildings) }
}

/// Set a house's human/defeated/GPS flags.
pub fn set_house_flags(house: i32, human: bool, defeated: bool, gps: bool) {
    unsafe {
        generated::CNC_Radar_Set_House_Flags_115(house, human as i32, defeated as i32, gps as i32)
    }
}

/// Set a house's ally mask.
pub fn set_house_ally_mask(house: i32, mask: i32) {
    unsafe { generated::CNC_Radar_Set_House_Ally_Mask_116(house, mask) }
}

/// Set a remap entry's `Bar` color.
pub fn set_remap_bar(index: i32, value: i32) {
    unsafe { generated::CNC_Radar_Set_Remap_Bar_117(index, value) }
}

/// Set a cell's scripted `Cell_Color(true/false)` results.
pub fn set_cell_color(cell: i32, true_color: i32, false_color: i32) {
    unsafe { generated::CNC_Radar_Set_Cell_Color_118(cell, true_color, false_color) }
}

/// Set a cell's `IsMapped`.
pub fn set_cell_mapped(cell: i32, value: bool) {
    unsafe { generated::CNC_Radar_Set_Cell_Mapped_119(cell, value as i32) }
}

/// Set a cell's `Jammed` mask.
pub fn set_cell_jammed(cell: i32, mask: i32) {
    unsafe { generated::CNC_Radar_Set_Cell_Jammed_120(cell, mask) }
}

/// Set a cell's overlay type and data.
pub fn set_cell_overlay(cell: i32, overlay: i32, data: i32) {
    unsafe { generated::CNC_Radar_Set_Cell_Overlay_121(cell, overlay, data) }
}

/// Set a cell's template type and icon.
pub fn set_cell_ttype(cell: i32, ttype: i32, icon: i32) {
    unsafe { generated::CNC_Radar_Set_Cell_TType_122(cell, ttype, icon) }
}

/// Set a cell's clear-template icon.
pub fn set_cell_clear_icon(cell: i32, icon: i32) {
    unsafe { generated::CNC_Radar_Set_Cell_Clear_Icon_123(cell, icon) }
}

/// Set a cell's occupier.
pub fn set_occupier(cell: i32, object: *mut c_void) {
    unsafe { generated::CNC_Radar_Set_Occupier_124(cell, object) }
}

/// Set a cell's overlapper slot.
pub fn set_overlapper(cell: i32, slot: i32, object: *mut c_void) {
    unsafe { generated::CNC_Radar_Set_Overlapper_125(cell, slot, object) }
}

/// Set the scripted `Cell_Object` result.
pub fn set_cell_object(object: *mut c_void) {
    unsafe { generated::CNC_Radar_Set_Cell_Object_126(object) }
}

/// Make a terrain pool object.
pub fn make_terrain(sort_y: i32, icon_id: i32) -> *mut c_void {
    unsafe { generated::CNC_Radar_Make_Terrain_127(sort_y, icon_id) }
}

/// Make an infantry pool object.
pub fn make_infantry(ty: i32, house: i32, coord: u32, visible: bool) -> *mut c_void {
    unsafe { generated::CNC_Radar_Make_Infantry_128(ty, house, coord as i32, visible as i32) }
}

/// Make a techno pool object.
pub fn make_techno(rtti: i32, coord: u32, visible: bool, selected: bool) -> *mut c_void {
    unsafe {
        generated::CNC_Radar_Make_Techno_129(rtti, coord as i32, visible as i32, selected as i32)
    }
}

/// Link an object's `Next`.
pub fn set_next(object: *mut c_void, next: *mut c_void) {
    unsafe { generated::CNC_Radar_Set_Next_130(object, next) }
}

/// Set an object's scripted `What_Action` result.
pub fn set_object_action(object: *mut c_void, action: i32) {
    unsafe { generated::CNC_Radar_Set_Object_Action_131(object, action) }
}

/// Set the current selection (element zero), or clear it with null.
pub fn set_current_object(object: *mut c_void) {
    unsafe { generated::CNC_Radar_Set_Current_Object_132(object) }
}

/// Set an overlay type's radar icon id (-1 for none).
pub fn set_overlay_icon(overlay: i32, icon_id: i32) {
    unsafe { generated::CNC_Radar_Set_Overlay_Icon_133(overlay, icon_id) }
}

/// Set an overlay type's radar-visible / tiberium flags.
pub fn set_overlay_flags(overlay: i32, visible: bool, tiberium: bool) {
    unsafe { generated::CNC_Radar_Set_Overlay_Flags_134(overlay, visible as i32, tiberium as i32) }
}

/// Set a template type's iconset id (-1 for no image data).
pub fn set_template_iconset(ttype: i32, icon_id: i32) {
    unsafe { generated::CNC_Radar_Set_Template_Iconset_135(ttype, icon_id) }
}

/// Set one template iconset map-table entry.
pub fn set_template_map(ttype: i32, icon: i32, value: i32) {
    unsafe { generated::CNC_Radar_Set_Template_Map_136(ttype, icon, value) }
}

/// Zero the logic page pixels.
pub fn clear_logic() {
    unsafe { generated::CNC_Radar_Clear_Logic_137() }
}

/// Read one logic-page pixel.
pub fn logic_pixel(x: i32, y: i32) -> i32 {
    unsafe { generated::CNC_Radar_Logic_Pixel_138(x, y) }
}

/// A cell's `Jammed` mask.
pub fn cell_jammed(cell: i32) -> i32 {
    unsafe { generated::CNC_Radar_Cell_Jammed_139(cell) }
}

/// A cell's `IsPlot`.
pub fn cell_is_plot(cell: i32) -> bool {
    unsafe { generated::CNC_Radar_Cell_Is_Plot_140(cell) != 0 }
}

/// A cell's `IsRadarCursor`.
pub fn cell_is_cursor(cell: i32) -> bool {
    unsafe { generated::CNC_Radar_Cell_Is_Cursor_141(cell) != 0 }
}

/// A cell's `IsMapped`.
pub fn cell_is_mapped(cell: i32) -> bool {
    unsafe { generated::CNC_Radar_Cell_Is_Mapped_142(cell) != 0 }
}

// ---------------------------------------------------------------------------
// Coordinate helpers (shipped INLINE.H arithmetic in the stub).
// ---------------------------------------------------------------------------

/// `XY_Cell(x, y)`: X in bits 0-6, Y in bits 7-13.
pub fn xy_cell(x: i32, y: i32) -> i32 {
    unsafe { generated::XY_Cell_26(x, y) }
}

/// `Cell_X(cell)`.
pub fn cell_x(cell: i32) -> i32 {
    unsafe { generated::Cell_X_23(cell) }
}

/// `Cell_Y(cell)`.
pub fn cell_y(cell: i32) -> i32 {
    unsafe { generated::Cell_Y_24(cell) }
}

/// `Coord_Cell(coord)`.
pub fn coord_cell(coord: u32) -> i32 {
    unsafe { generated::Coord_Cell_28(coord) }
}

/// `Cell_Coord(cell)`.
pub fn cell_coord(cell: i32) -> u32 {
    unsafe { generated::Cell_Coord_27(cell) }
}

/// `Lepton_To_Cell(lepton)`.
pub fn lepton_to_cell(lepton: i32) -> i32 {
    unsafe { generated::Lepton_To_Cell_25(lepton) }
}

// ---------------------------------------------------------------------------
// The radar object (the global Map, as RadarClass).
// ---------------------------------------------------------------------------

fn map_ptr() -> *mut RadarClass {
    unsafe { generated::cnc_radar_map_ptr() }
}

fn house_ptr(house: i32) -> *mut HouseClass {
    unsafe {
        generated::CNC_Houses_74_get_mut()
            .as_mut_ptr()
            .add(house as usize)
    }
}

/// The radar view fields the geometry cases drive.
pub fn set_radar_view(
    x: u32,
    y: u32,
    cell_w: u32,
    cell_h: u32,
    cell: u32,
    zoom: i32,
    base_x: u32,
    base_y: u32,
    width: u32,
    height: u32,
    zoomed: bool,
) {
    unsafe {
        generated::cnc_radar_set_radar_view(
            x, y, cell_w, cell_h, cell, zoom, base_x, base_y, width, height, zoomed,
        )
    }
}

/// `RadX` (pixel origin of the radar plate).
pub fn rad_x() -> i32 {
    unsafe { (*map_ptr()).RadX }
}

/// `RadY`.
pub fn rad_y() -> i32 {
    unsafe { (*map_ptr()).RadY }
}

/// `RadWidth`.
pub fn rad_width() -> i32 {
    unsafe { (*map_ptr()).RadWidth }
}

/// `RadHeight`.
pub fn rad_height() -> i32 {
    unsafe { (*map_ptr()).RadHeight }
}

/// `RadIWidth`.
pub fn rad_iwidth() -> i32 {
    unsafe { (*map_ptr()).RadIWidth }
}

/// `RadIHeight`.
pub fn rad_iheight() -> i32 {
    unsafe { (*map_ptr()).RadIHeight }
}

/// `RadOffX`.
pub fn rad_off_x() -> i32 {
    unsafe { (*map_ptr()).RadOffX }
}

/// `RadOffY`.
pub fn rad_off_y() -> i32 {
    unsafe { (*map_ptr()).RadOffY }
}

/// `RadarX`.
pub fn radar_x() -> u32 {
    unsafe { generated::cnc_radar_radar_x() }
}

/// `RadarY`.
pub fn radar_y() -> u32 {
    unsafe { generated::cnc_radar_radar_y() }
}

/// `RadarCell`.
pub fn radar_cell() -> u32 {
    unsafe { generated::cnc_radar_radar_cell() }
}

/// `BaseX`.
pub fn base_x() -> u32 {
    unsafe { generated::cnc_radar_base_x() }
}

/// `BaseY`.
pub fn base_y() -> u32 {
    unsafe { generated::cnc_radar_base_y() }
}

/// `ZoomFactor`.
pub fn zoom_factor() -> i32 {
    unsafe { generated::cnc_radar_zoom_factor() }
}

/// `IsZoomed` as 0/1.
pub fn is_zoomed() -> i32 {
    unsafe { generated::cnc_radar_is_zoomed() }
}

/// `IsPlayerNames` as 0/1.
pub fn is_player_names() -> i32 {
    unsafe { generated::cnc_radar_is_player_names() }
}

/// `IsHouseSpy` as 0/1.
pub fn is_house_spy() -> i32 {
    unsafe { generated::cnc_radar_is_house_spy() }
}

/// `SpyingOn`.
pub fn spying_on() -> i32 {
    unsafe { generated::cnc_radar_spying_on() }
}

/// `PixelPtr`.
pub fn pixel_ptr() -> u32 {
    unsafe { generated::cnc_radar_pixel_ptr() }
}

/// `SpecialRadarFrame`.
pub fn special_frame() -> i32 {
    unsafe { generated::cnc_radar_special_frame() }
}

/// `RadarAnimFrame`.
pub fn anim_frame() -> i32 {
    unsafe { generated::cnc_radar_anim_frame() }
}

/// `RadarPulseFrame`.
pub fn pulse_frame() -> i32 {
    unsafe { generated::cnc_radar_pulse_frame() }
}

/// `IsRadarJammedByPlayerMask`.
pub fn jammed_mask() -> u32 {
    unsafe { generated::cnc_radar_jammed_mask() }
}

/// The DisplayClass base `IsToRedraw` (the unit's `Flag_To_Redraw` flag).
pub fn display_is_to_redraw() -> u32 {
    unsafe { generated::cnc_radar_display_is_to_redraw() }
}

/// Set `RadarAnimFrame`.
pub fn set_anim_frame(frame: i32) {
    unsafe { generated::cnc_radar_set_anim_frame(frame) }
}

/// Set `SpecialRadarFrame`.
pub fn set_special_frame(frame: i32) {
    unsafe { generated::cnc_radar_set_special_frame(frame) }
}

/// `One_Time` -- `RADAR.CPP:148`.
pub fn one_time() {
    unsafe { (*map_ptr()).One_Time() }
}

/// `Init_Clear` -- `RADAR.CPP:198`.
pub fn init_clear() {
    unsafe { (*map_ptr()).Init_Clear() }
}

/// `Draw_It` -- `RADAR.CPP:363` (live body: the base call).
pub fn draw_it(forced: bool) {
    unsafe { (*map_ptr()).Draw_It(forced) }
}

/// `Radar_Activate` -- `RADAR.CPP:244`. Returns the previous active state.
pub fn radar_activate(control: i32) -> bool {
    unsafe { generated::RadarClass::Radar_Activate(map_ptr(), control) }
}

/// `Zoom_Mode` -- `RADAR.CPP:870`.
pub fn zoom_mode(cell: i32) {
    unsafe { generated::RadarClass::Zoom_Mode(map_ptr(), cell) }
}

/// `Is_Zoomable` -- `RADAR.CPP:986`.
pub fn is_zoomable() -> bool {
    unsafe { generated::RadarClass::Is_Zoomable(map_ptr() as *const RadarClass) }
}

/// `Plot_Radar_Pixel` -- `RADAR.CPP:1022`.
pub fn plot_radar_pixel(cell: i32) {
    unsafe { generated::RadarClass::Plot_Radar_Pixel(map_ptr(), cell) }
}

/// `Radar_Pixel` -- `RADAR.CPP:1152`.
pub fn radar_pixel(cell: i32) {
    unsafe { generated::RadarClass::Radar_Pixel(map_ptr(), cell) }
}

/// `Click_In_Radar` -- `RADAR.CPP:1185`.
pub fn click_in_radar(x: &mut i32, y: &mut i32, change: bool) -> i32 {
    unsafe { generated::RadarClass::Click_In_Radar(map_ptr() as *const RadarClass, x, y, change) }
}

/// `Click_Cell_Calc` -- `RADAR.CPP:1234`.
pub fn click_cell_calc(x: i32, y: i32) -> i32 {
    unsafe { (*map_ptr()).Click_Cell_Calc(x, y) }
}

/// `Map_Cell` -- `RADAR.CPP:1267`.
pub fn map_cell(cell: i32, house: i32, check_radar_spied: bool, and_for_allies: bool) -> bool {
    unsafe { (*map_ptr()).Map_Cell(cell, house_ptr(house), check_radar_spied, and_for_allies) }
}

/// `Cursor_Cell` -- `RADAR.CPP:1278`.
pub fn cursor_cell(cell: i32, value: i32) {
    unsafe { generated::RadarClass::Cursor_Cell(map_ptr(), cell, value) }
}

/// `Mark_Radar` -- `RADAR.CPP:1305`.
pub fn mark_radar(x1: i32, y1: i32, x2: i32, y2: i32, value: i32, barlen: i32) {
    unsafe { generated::RadarClass::Mark_Radar(map_ptr(), x1, y1, x2, y2, value, barlen) }
}

/// `Cell_XY_To_Radar_Pixel` -- `RADAR.CPP:1374`.
pub fn cell_xy_to_radar_pixel(cellx: i32, celly: i32, x: &mut i32, y: &mut i32) {
    unsafe { generated::RadarClass::Cell_XY_To_Radar_Pixel(map_ptr(), cellx, celly, x, y) }
}

/// `Jam_Cell` -- `RADAR.CPP:1397`.
pub fn jam_cell(cell: i32, house: i32) -> bool {
    unsafe { (*map_ptr()).Jam_Cell(cell, house_ptr(house)) }
}

/// `UnJam_Cell` -- `RADAR.CPP:1439`.
pub fn unjam_cell(cell: i32, house: i32) -> bool {
    unsafe { (*map_ptr()).UnJam_Cell(cell, house_ptr(house)) }
}

/// `Radar_Cursor` -- `RADAR.CPP:1469`.
pub fn radar_cursor(forced: i32) {
    unsafe { generated::RadarClass::Radar_Cursor(map_ptr(), forced) }
}

/// `Radar_Anim` -- `RADAR.CPP:1592`.
pub fn radar_anim() {
    unsafe { generated::RadarClass::Radar_Anim(map_ptr()) }
}

/// `AI` -- `RADAR.CPP:1649`.
pub fn ai(input: &mut i32, x: i32, y: i32) {
    unsafe { (*map_ptr()).AI(input, x, y) }
}

/// `RTacticalClass::Action` -- `RADAR.CPP:1744`.
pub fn rtactical_action(flags: u32, key: &mut i32) -> i32 {
    unsafe {
        let button = generated::cnc_radar_button_ptr();
        (*button).Action(flags, key)
    }
}

/// `Refresh_Cells` -- `RADAR.CPP:1947`.
pub fn refresh_cells(cell: i32, list: *const i16) {
    unsafe { (*map_ptr()).Refresh_Cells(cell, list) }
}

/// `Set_Radar_Position` -- `RADAR.CPP:1971`.
pub fn set_radar_position(cell: i32) {
    unsafe { generated::RadarClass::Set_Radar_Position(map_ptr(), cell) }
}

/// `Radar_Position` -- `RADAR.CPP:2172`.
pub fn radar_position() -> i32 {
    unsafe { generated::RadarClass::Radar_Position(map_ptr()) }
}

/// `Set_Map_Dimensions` -- `RADAR.CPP:2195`.
pub fn set_map_dimensions(x: i32, y: i32, w: i32, h: i32) {
    unsafe { (*map_ptr()).Set_Map_Dimensions(x, y, w, h) }
}

/// `Set_Tactical_Position` -- `RADAR.CPP:2218`.
pub fn set_tactical_position(coord: u32) {
    unsafe { (*map_ptr()).Set_Tactical_Position(coord) }
}

/// `Cell_On_Radar` -- `RADAR.CPP:2240`.
pub fn cell_on_radar(cell: i32) -> bool {
    unsafe { generated::RadarClass::Cell_On_Radar(map_ptr(), cell) }
}

/// `Player_Names` -- `RADAR.CPP:2267`.
pub fn player_names(on: bool) {
    unsafe { generated::RadarClass::Player_Names(map_ptr(), on) }
}

/// `Spy_Next_House` -- `RADAR.CPP:2294`.
pub fn spy_next_house() -> bool {
    unsafe { generated::RadarClass::Spy_Next_House(map_ptr()) }
}

/// `Draw_House_Info` -- `RADAR.CPP:2356`.
pub fn draw_house_info() -> bool {
    unsafe { generated::RadarClass::Draw_House_Info(map_ptr()) }
}

/// `Draw_Names` -- `RADAR.CPP:2462`.
pub fn draw_names() {
    unsafe { generated::RadarClass::Draw_Names(map_ptr()) }
}

/// `Activate_Pulse` -- `RADAR.CPP:2557`.
pub fn activate_pulse() {
    unsafe { generated::RadarClass::Activate_Pulse(map_ptr()) }
}

/// `Is_Radar_Active` -- `RADAR.CPP:2580`.
pub fn is_radar_active() -> bool {
    unsafe { generated::RadarClass::Is_Radar_Active(map_ptr()) }
}

/// `Is_Radar_Activating` -- `RADAR.CPP:2601`.
pub fn is_radar_activating() -> bool {
    unsafe { generated::RadarClass::Is_Radar_Activating(map_ptr()) }
}

/// `Is_Radar_Existing` -- `RADAR.CPP:2622`.
pub fn is_radar_existing() -> bool {
    unsafe { generated::RadarClass::Is_Radar_Existing(map_ptr()) }
}

/// `Get_Jammed(HousesType)` -- `RADAR.CPP:2642`.
pub fn get_jammed_house(house: i32) -> bool {
    unsafe { generated::RadarClass::Get_Jammed_42(map_ptr() as *const RadarClass, house) }
}

/// `Get_Jammed(HouseClass*)` -- `RADAR.CPP:2653`.
pub fn get_jammed_player(house: i32) -> bool {
    unsafe {
        generated::RadarClass::Get_Jammed_43(map_ptr() as *const RadarClass, house_ptr(house))
    }
}

/// `Set_Jammed(HousesType, bool)` -- `RADAR.CPP:2661`.
pub fn set_jammed_house(house: i32, jam: bool) {
    unsafe { generated::RadarClass::Set_Jammed_44(map_ptr(), house, jam) }
}

/// `Set_Jammed(HouseClass*, bool)` -- `RADAR.CPP:2672`.
pub fn set_jammed_player(house: i32, jam: bool) {
    unsafe { generated::RadarClass::Set_Jammed_45(map_ptr(), house_ptr(house), jam) }
}

/// `Flag_Cell` -- `RADAR.CPP:2679`.
pub fn flag_cell(cell: i32) {
    unsafe { (*map_ptr()).Flag_Cell(cell) }
}

/// `Render_Terrain` -- `RADAR.CPP:646`.
pub fn render_terrain(cell: i32, x: i32, y: i32, size: i32) {
    unsafe { generated::RadarClass::Render_Terrain(map_ptr(), cell, x, y, size) }
}

/// `Render_Infantry` -- `RADAR.CPP:743`.
pub fn render_infantry(cell: i32, x: i32, y: i32, size: i32) {
    unsafe { generated::RadarClass::Render_Infantry(map_ptr(), cell, x, y, size) }
}

/// `Render_Overlay` -- `RADAR.CPP:803`.
pub fn render_overlay(cell: i32, x: i32, y: i32, size: i32) {
    unsafe { generated::RadarClass::Render_Overlay(map_ptr(), cell, x, y, size) }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness calls.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_record() -> *const Record {
    generated::CNC_Radar_Record_Get_90()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_record_reset() {
    unsafe {
        generated::cnc_radar_wire_statics();
        generated::CNC_Radar_Record_Reset_91();
        generated::cnc_radar_wire_statics();
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_reset_state() {
    reset_state();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_house_remap(house: i32, index: i32) {
    set_house_remap(house, index);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_one_time() {
    one_time();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_init_clear() {
    init_clear();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_draw_it(forced: i32) {
    draw_it(forced != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_radar_activate(control: i32) -> i32 {
    radar_activate(control) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_zoom_mode(cell: i32) {
    zoom_mode(cell);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_is_zoomable() -> i32 {
    is_zoomable() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_plot_radar_pixel(cell: i32) {
    plot_radar_pixel(cell);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_radar_pixel(cell: i32) {
    radar_pixel(cell);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_click_in_radar(x: *mut i32, y: *mut i32, change: i32) -> i32 {
    if x.is_null() || y.is_null() {
        return 0;
    }
    click_in_radar(&mut *x, &mut *y, change != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_click_cell_calc(x: i32, y: i32) -> i32 {
    click_cell_calc(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_on_radar(cell: i32) -> i32 {
    cell_on_radar(cell) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_xy_to_radar_pixel(
    cellx: i32,
    celly: i32,
    x: *mut i32,
    y: *mut i32,
) {
    if !x.is_null() && !y.is_null() {
        cell_xy_to_radar_pixel(cellx, celly, &mut *x, &mut *y);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_mark_radar(
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    value: i32,
    barlen: i32,
) {
    mark_radar(x1, y1, x2, y2, value, barlen);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cursor_cell(cell: i32, value: i32) {
    cursor_cell(cell, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_jam_cell(cell: i32, house: i32) -> i32 {
    jam_cell(cell, house) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_unjam_cell(cell: i32, house: i32) -> i32 {
    unjam_cell(cell, house) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_map_cell(
    cell: i32,
    house: i32,
    check_radar_spied: i32,
    and_for_allies: i32,
) -> i32 {
    map_cell(cell, house, check_radar_spied != 0, and_for_allies != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_radar_cursor(forced: i32) {
    radar_cursor(forced);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_radar_anim() {
    radar_anim();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_ai(input: *mut i32, x: i32, y: i32) {
    if !input.is_null() {
        ai(&mut *input, x, y);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rtactical_action(flags: u32, key: *mut i32) -> i32 {
    if key.is_null() {
        return 0;
    }
    rtactical_action(flags, &mut *key)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_refresh_cells(cell: i32, list: *const i16) {
    refresh_cells(cell, list);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_radar_position(cell: i32) {
    set_radar_position(cell);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_radar_position() -> i32 {
    radar_position()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_map_dimensions(x: i32, y: i32, w: i32, h: i32) {
    set_map_dimensions(x, y, w, h);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_tactical_position(coord: u32) {
    set_tactical_position(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_render_terrain(cell: i32, x: i32, y: i32, size: i32) {
    render_terrain(cell, x, y, size);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_render_infantry(cell: i32, x: i32, y: i32, size: i32) {
    render_infantry(cell, x, y, size);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_render_overlay(cell: i32, x: i32, y: i32, size: i32) {
    render_overlay(cell, x, y, size);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_player_names(on: i32) {
    player_names(on != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_spy_next_house() -> i32 {
    spy_next_house() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_draw_house_info() -> i32 {
    draw_house_info() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_draw_names() {
    draw_names();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_activate_pulse() {
    activate_pulse();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_is_radar_active() -> i32 {
    is_radar_active() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_is_radar_activating() -> i32 {
    is_radar_activating() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_is_radar_existing() -> i32 {
    is_radar_existing() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_get_jammed_house(house: i32) -> i32 {
    get_jammed_house(house) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_get_jammed_player(house: i32) -> i32 {
    get_jammed_player(house) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_jammed_house(house: i32, jam: i32) {
    set_jammed_house(house, jam != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_jammed_player(house: i32, jam: i32) {
    set_jammed_player(house, jam != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_flag_cell(cell: i32) {
    flag_cell(cell);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_seen_width(width: i32) {
    set_seen_width(width);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_map_dims(x: i32, y: i32, w: i32, h: i32) {
    set_map_dims(x, y, w, h);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_tac_leptons(w: i32, h: i32) {
    set_tac_leptons(w, h);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_tac_pixel(x: i32, y: i32) {
    set_tac_pixel(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_tactical_cell(cell: i32) {
    set_tactical_cell(cell);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_desired_cell(cell: i32) {
    set_desired_cell(cell);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_sidebar_active(active: i32) {
    set_sidebar_active(active != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_debug_unshroud(value: i32) {
    set_debug_unshroud(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_display_map_result(value: i32) {
    set_display_map_result(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_mouse_q(x: i32, y: i32) {
    set_mouse_q(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_logic_pos(x: i32, y: i32) {
    set_logic_pos(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_session_type(game_type: i32) {
    set_session_type(game_type);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_max_players(count: i32) {
    set_max_players(count);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_add_session_player(house: i32) {
    add_session_player(house);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_add_house_list(house: i32) {
    add_house_list(house);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_player(house: i32) {
    set_player(house);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_house_active(house: i32, value: i32) {
    set_house_active(house, value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_house_spied(house: i32, mask: i32) {
    set_house_spied(house, mask);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_house_name(house: i32, name: *const c_char) {
    if !name.is_null() {
        let text = unsafe { std::ffi::CStr::from_ptr(name) }
            .to_string_lossy()
            .into_owned();
        set_house_name(house, &text);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_house_counts(
    house: i32,
    buildings: i32,
    units: i32,
    infantry: i32,
) {
    set_house_counts(house, buildings, units, infantry);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_house_kills(
    house: i32,
    other: i32,
    units: i32,
    buildings: i32,
) {
    set_house_kills(house, other, units, buildings);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_house_flags(
    house: i32,
    human: i32,
    defeated: i32,
    gps: i32,
) {
    set_house_flags(house, human != 0, defeated != 0, gps != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_house_ally_mask(house: i32, mask: i32) {
    set_house_ally_mask(house, mask);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_remap_bar(index: i32, value: i32) {
    set_remap_bar(index, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_cell_color(cell: i32, true_color: i32, false_color: i32) {
    set_cell_color(cell, true_color, false_color);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_cell_mapped(cell: i32, value: i32) {
    set_cell_mapped(cell, value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_cell_jammed(cell: i32, mask: i32) {
    set_cell_jammed(cell, mask);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_cell_overlay(cell: i32, overlay: i32, data: i32) {
    set_cell_overlay(cell, overlay, data);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_cell_ttype(cell: i32, ttype: i32, icon: i32) {
    set_cell_ttype(cell, ttype, icon);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_cell_clear_icon(cell: i32, icon: i32) {
    set_cell_clear_icon(cell, icon);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_occupier(cell: i32, object: *mut c_void) {
    set_occupier(cell, object);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_overlapper(cell: i32, slot: i32, object: *mut c_void) {
    set_overlapper(cell, slot, object);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_cell_object(object: *mut c_void) {
    set_cell_object(object);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_make_terrain(sort_y: i32, icon_id: i32) -> *mut c_void {
    make_terrain(sort_y, icon_id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_make_infantry(
    ty: i32,
    house: i32,
    coord: u32,
    visible: i32,
) -> *mut c_void {
    make_infantry(ty, house, coord, visible != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_make_techno(
    rtti: i32,
    coord: u32,
    visible: i32,
    selected: i32,
) -> *mut c_void {
    make_techno(rtti, coord, visible != 0, selected != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_next(object: *mut c_void, next: *mut c_void) {
    set_next(object, next);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_object_action(object: *mut c_void, action: i32) {
    set_object_action(object, action);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_current_object(object: *mut c_void) {
    set_current_object(object);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_overlay_icon(overlay: i32, icon_id: i32) {
    set_overlay_icon(overlay, icon_id);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_overlay_flags(overlay: i32, visible: i32, tiberium: i32) {
    set_overlay_flags(overlay, visible != 0, tiberium != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_template_iconset(ttype: i32, icon_id: i32) {
    set_template_iconset(ttype, icon_id);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_template_map(ttype: i32, icon: i32, value: i32) {
    set_template_map(ttype, icon, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_clear_logic() {
    clear_logic();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_logic_pixel(x: i32, y: i32) -> i32 {
    logic_pixel(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_jammed(cell: i32) -> i32 {
    cell_jammed(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_is_plot(cell: i32) -> i32 {
    cell_is_plot(cell) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_is_cursor(cell: i32) -> i32 {
    cell_is_cursor(cell) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_is_mapped(cell: i32) -> i32 {
    cell_is_mapped(cell) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_radar_view(
    x: u32,
    y: u32,
    cell_w: u32,
    cell_h: u32,
    cell: u32,
    zoom: i32,
    base_x: u32,
    base_y: u32,
    width: u32,
    height: u32,
    zoomed: i32,
) {
    set_radar_view(
        x,
        y,
        cell_w,
        cell_h,
        cell,
        zoom,
        base_x,
        base_y,
        width,
        height,
        zoomed != 0,
    );
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_radar_x() -> u32 {
    radar_x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_radar_y() -> u32 {
    radar_y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_radar_cell() -> u32 {
    radar_cell()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_base_x() -> u32 {
    base_x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_base_y() -> u32 {
    base_y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_zoom_factor() -> i32 {
    zoom_factor()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_is_zoomed() -> i32 {
    is_zoomed()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_is_player_names() -> i32 {
    is_player_names()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_is_house_spy() -> i32 {
    is_house_spy()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_spying_on() -> i32 {
    spying_on()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_pixel_ptr() -> u32 {
    pixel_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_special_frame() -> i32 {
    special_frame()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_anim_frame() -> i32 {
    anim_frame()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_pulse_frame() -> i32 {
    pulse_frame()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_jammed_mask() -> u32 {
    jammed_mask()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_display_is_to_redraw() -> u32 {
    display_is_to_redraw()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_anim_frame(frame: i32) {
    set_anim_frame(frame);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_set_special_frame(frame: i32) {
    set_special_frame(frame);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_xy_cell(x: i32, y: i32) -> i32 {
    xy_cell(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_x(cell: i32) -> i32 {
    cell_x(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_y(cell: i32) -> i32 {
    cell_y(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_coord_cell(coord: u32) -> i32 {
    coord_cell(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_cell_coord(cell: i32) -> u32 {
    cell_coord(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_lepton_to_cell(lepton: i32) -> i32 {
    lepton_to_cell(lepton)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rad_x() -> i32 {
    rad_x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rad_y() -> i32 {
    rad_y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rad_width() -> i32 {
    rad_width()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rad_height() -> i32 {
    rad_height()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rad_iwidth() -> i32 {
    rad_iwidth()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rad_iheight() -> i32 {
    rad_iheight()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rad_off_x() -> i32 {
    rad_off_x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_radar_rad_off_y() -> i32 {
    rad_off_y()
}
