//! `conquer_td` -- `TIBERIANDAWN/CONQUER.CPP`, translated.
//! Closure flattened in `cpp/extracted/conquer_td/`; globals, tables
//! and stub-TU free functions restored by
//! `tools/patch_conquer_td_output.py`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
pub use cnc_support::postfix;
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
    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
use std::ffi::{c_char, c_void};

pub fn init() {
    unsafe { cnc_conquer_td_tables_init() }
}

// -- recorder counters -------------------------------------------------------
// Index order shared with cpp/harness/conquer_td_diff.cpp.
pub const REC_SELECT: i32 = 0;
pub const REC_UNSELECT: i32 = 1;
pub const REC_CENTERMAP: i32 = 2;
pub const REC_FLAGREDRAW: i32 = 3;
pub const REC_OUTLISTADD: i32 = 4;
pub const REC_HELPTEXT: i32 = 5;
pub const REC_THEMESTOP: i32 = 6;
pub const REC_THEMEAI: i32 = 7;
pub const REC_QUEUEAI: i32 = 8;
pub const REC_SPEAKAI: i32 = 9;
pub const REC_RECORDWRITE: i32 = 10;
pub const REC_RECORDREAD: i32 = 11;
pub const REC_PLAYMOVIE: i32 = 12;
pub const REC_DLLDRAW: i32 = 13;
pub const REC_GLYPHDEBUG: i32 = 14;
pub const REC_MOUSEERASE: i32 = 15;
pub const REC_SETTACTICAL: i32 = 16;
pub const REC_PREVNEXT: i32 = 17;
pub const REC_PALETTESET: i32 = 18;
pub const REC_FADEPALETTE: i32 = 19;
pub const REC_BLIT: i32 = 20;
pub const REC_TEXTUREFILL: i32 = 21;
pub const REC_DRAWLINE: i32 = 22;
pub const REC_CCDDEBUG: i32 = 23;
pub const REC_SHUTDOWNNET: i32 = 24;
pub const REC_UNINITGAME: i32 = 25;
pub const REC_FREESCEN: i32 = 26;

unsafe fn lazy_i32(p: *mut std::cell::LazyCell<i32>) -> i32 {
    *std::cell::LazyCell::force_mut(&mut *p)
}
pub fn rec_get(idx: i32) -> i32 {
    unsafe {
        match idx {
            REC_SELECT => lazy_i32(&raw mut CNC_Rec_Select_91),
            REC_UNSELECT => lazy_i32(&raw mut CNC_Rec_Unselect_92),
            REC_CENTERMAP => lazy_i32(&raw mut CNC_Rec_CenterMap_93),
            REC_FLAGREDRAW => lazy_i32(&raw mut CNC_Rec_FlagRedraw_94),
            REC_OUTLISTADD => lazy_i32(&raw mut CNC_Rec_OutListAdd_95),
            REC_HELPTEXT => lazy_i32(&raw mut CNC_Rec_HelpText_96),
            REC_THEMESTOP => lazy_i32(&raw mut CNC_Rec_ThemeStop_97),
            REC_THEMEAI => lazy_i32(&raw mut CNC_Rec_ThemeAI_98),
            REC_QUEUEAI => CNC_Rec_QueueAI_Plain,
            REC_SPEAKAI => CNC_Rec_SpeakAI_Plain,
            REC_RECORDWRITE => lazy_i32(&raw mut CNC_Rec_RecordWrite_101),
            REC_RECORDREAD => lazy_i32(&raw mut CNC_Rec_RecordRead_102),
            REC_PLAYMOVIE => CNC_Rec_PlayMovieGlyphX_Plain,
            REC_DLLDRAW => CNC_Rec_DLLDraw_Plain,
            REC_GLYPHDEBUG => CNC_Rec_GlyphDebug_Plain,
            REC_MOUSEERASE => lazy_i32(&raw mut CNC_Rec_MouseErase_106),
            REC_SETTACTICAL => lazy_i32(&raw mut CNC_Rec_SetTactical_107),
            REC_PREVNEXT => lazy_i32(&raw mut CNC_Rec_PrevNext_108),
            REC_PALETTESET => CNC_Rec_PaletteSet_Plain,
            REC_FADEPALETTE => CNC_Rec_FadePalette_Plain,
            REC_BLIT => lazy_i32(&raw mut CNC_Rec_Blit_111),
            REC_TEXTUREFILL => lazy_i32(&raw mut CNC_Rec_TextureFill_112),
            REC_DRAWLINE => lazy_i32(&raw mut CNC_Rec_DrawLine_113),
            REC_CCDDEBUG => CNC_Rec_CCDebug_Plain,
            REC_SHUTDOWNNET => CNC_Rec_ShutdownNetwork_Plain,
            REC_UNINITGAME => CNC_Rec_UninitGame_Plain,
            REC_FREESCEN => CNC_Rec_FreeScen_Plain,
            _ => 0,
        }
    }
}
pub fn rec_reset() {
    unsafe {
        for i in 0..=26 {
            match i {
                REC_QUEUEAI => CNC_Rec_QueueAI_Plain = 0,
                REC_SPEAKAI => CNC_Rec_SpeakAI_Plain = 0,
                REC_PLAYMOVIE => CNC_Rec_PlayMovieGlyphX_Plain = 0,
                REC_DLLDRAW => CNC_Rec_DLLDraw_Plain = 0,
                REC_GLYPHDEBUG => CNC_Rec_GlyphDebug_Plain = 0,
                REC_PALETTESET => CNC_Rec_PaletteSet_Plain = 0,
                REC_FADEPALETTE => CNC_Rec_FadePalette_Plain = 0,
                REC_CCDDEBUG => CNC_Rec_CCDebug_Plain = 0,
                REC_SHUTDOWNNET => CNC_Rec_ShutdownNetwork_Plain = 0,
                REC_UNINITGAME => CNC_Rec_UninitGame_Plain = 0,
                REC_FREESCEN => CNC_Rec_FreeScen_Plain = 0,
                _ => {
                    let p: *mut std::cell::LazyCell<i32> = match i {
                        REC_SELECT => &raw mut CNC_Rec_Select_91,
                        REC_UNSELECT => &raw mut CNC_Rec_Unselect_92,
                        REC_CENTERMAP => &raw mut CNC_Rec_CenterMap_93,
                        REC_FLAGREDRAW => &raw mut CNC_Rec_FlagRedraw_94,
                        REC_OUTLISTADD => &raw mut CNC_Rec_OutListAdd_95,
                        REC_HELPTEXT => &raw mut CNC_Rec_HelpText_96,
                        REC_THEMESTOP => &raw mut CNC_Rec_ThemeStop_97,
                        REC_THEMEAI => &raw mut CNC_Rec_ThemeAI_98,
                        REC_RECORDWRITE => &raw mut CNC_Rec_RecordWrite_101,
                        REC_RECORDREAD => &raw mut CNC_Rec_RecordRead_102,
                        REC_MOUSEERASE => &raw mut CNC_Rec_MouseErase_106,
                        REC_SETTACTICAL => &raw mut CNC_Rec_SetTactical_107,
                        REC_PREVNEXT => &raw mut CNC_Rec_PrevNext_108,
                        REC_BLIT => &raw mut CNC_Rec_Blit_111,
                        REC_TEXTUREFILL => &raw mut CNC_Rec_TextureFill_112,
                        REC_DRAWLINE => &raw mut CNC_Rec_DrawLine_113,
                        _ => continue,
                    };
                    *std::cell::LazyCell::force_mut(&mut *p) = 0;
                }
            }
        }
    }
}

// -- global accessors --------------------------------------------------------
pub fn map_ptr() -> *mut DisplayClass {
    unsafe { &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)) }
}
pub fn options_ptr() -> *mut OptionsClass {
    unsafe { &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_150)) }
}
pub fn messages_ptr() -> *mut MessageClass {
    unsafe { &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)) }
}
pub fn recordfile_ptr() -> *mut CCFileClass {
    unsafe { &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)) }
}
pub fn set_player_ptr(p: *mut HouseClass) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157) = p }
}
pub fn player_ptr() -> *mut HouseClass {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157) }
}
pub fn set_allow_voice(v: bool) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175) = v }
}
pub fn allow_voice() -> bool {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175) }
}
pub fn set_init_game_result(v: i32) {
    unsafe { CNC_InitGame_Result = v }
}
pub fn set_select_game_count(v: i32) {
    unsafe { CNC_SelectGame_Count = v }
}
pub fn set_game_to_play(v: GameType) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190) = v }
}
pub fn game_to_play() -> GameType {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190) }
}
pub fn set_seen_width(v: i32) {
    unsafe {
        let s = std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161);
        (*s).W = v;
    }
}

// -- heaps / lists -----------------------------------------------------------
pub fn units_set(i: i32, p: *mut UnitClass) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Units_127);
        if i >= 0 && i < 64 {
            (*h).P[i as usize] = p;
            if i >= (*h).ActiveCount {
                (*h).ActiveCount = i + 1;
            }
        }
    }
}
pub fn infantry_set(i: i32, p: *mut InfantryClass) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_128);
        if i >= 0 && i < 64 {
            (*h).P[i as usize] = p;
            if i >= (*h).ActiveCount {
                (*h).ActiveCount = i + 1;
            }
        }
    }
}
pub fn aircraft_set(i: i32, p: *mut AircraftClass) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_129);
        if i >= 0 && i < 64 {
            (*h).P[i as usize] = p;
            if i >= (*h).ActiveCount {
                (*h).ActiveCount = i + 1;
            }
        }
    }
}
pub fn buildings_set(i: i32, p: *mut BuildingClass) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_126);
        if i >= 0 && i < 64 {
            (*h).P[i as usize] = p;
            if i >= (*h).ActiveCount {
                (*h).ActiveCount = i + 1;
            }
        }
    }
}
pub fn anims_set(i: i32, p: *mut AnimClass) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Anims_130);
        if i >= 0 && i < 64 {
            (*h).P[i as usize] = p;
            if i >= (*h).ActiveCount {
                (*h).ActiveCount = i + 1;
            }
        }
    }
}
pub fn bullets_set(i: i32, p: *mut BulletClass) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_131);
        if i >= 0 && i < 64 {
            (*h).P[i as usize] = p;
            if i >= (*h).ActiveCount {
                (*h).ActiveCount = i + 1;
            }
        }
    }
}
pub fn heap_clear_all() {
    unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut Units_127).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_128).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_129).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_126).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Anims_130).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_131).ActiveCount = 0;
    }
}
pub fn current_add(p: *mut ObjectClass) {
    unsafe {
        let v = std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125);
        ObjectVector::Add(v, p);
    }
}
pub fn current_clear() {
    unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125).N = 0;
    }
}
pub fn current_count() -> i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125).N }
}
pub fn outlist_clear() {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut OutList_136).N = 0 }
}
pub fn outlist_count() -> i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut OutList_136).N }
}
pub fn outlist_get(i: i32) -> (i32, i64, i32, i32) {
    unsafe {
        let v = std::cell::LazyCell::force_mut(&mut *&raw mut OutList_136);
        let e = &(*v).P[i as usize];
        (e.Type as i32, e.Target as i64, e.Mission, e.House)
    }
}

// -- object / house fixtures -------------------------------------------------
pub fn obj_new(kind: i32) -> *mut c_void {
    match kind {
        1 => Box::leak(Box::new(BuildingClass::default())) as *mut _ as *mut c_void,
        2 => Box::leak(Box::new(UnitClass::default())) as *mut _ as *mut c_void,
        3 => Box::leak(Box::new(InfantryClass::default())) as *mut _ as *mut c_void,
        4 => Box::leak(Box::new(AircraftClass::default())) as *mut _ as *mut c_void,
        5 => Box::leak(Box::new(AnimClass::default())) as *mut _ as *mut c_void,
        6 => Box::leak(Box::new(BulletClass::default())) as *mut _ as *mut c_void,
        _ => Box::leak(Box::new(ObjectClass::default())) as *mut _ as *mut c_void,
    }
}
pub unsafe fn obj_set_group(p: *mut c_void, v: i32) {
    (*(p as *mut ObjectClass)).Group = v;
}
pub unsafe fn obj_get_group(p: *const c_void) -> i32 {
    (*(p as *const ObjectClass)).Group
}
pub unsafe fn obj_set_target(p: *mut c_void, v: i64) {
    (*(p as *mut ObjectClass)).TargetValue = v as i32;
}
pub unsafe fn obj_set_coord(p: *mut c_void, v: u64) {
    (*(p as *mut ObjectClass)).Coord = v as u32;
}
pub unsafe fn obj_set_house(p: *mut c_void, h: *mut HouseClass) {
    (*(p as *mut ObjectClass)).House = h;
}
pub unsafe fn obj_set_class(p: *mut c_void, c: *mut TechnoTypeClass) {
    (*(p as *mut ObjectClass)).Class = c;
}
pub unsafe fn obj_set_inlimbo(p: *mut c_void, v: bool) {
    (*(p as *mut ObjectClass)).IsInLimbo = v;
}
pub unsafe fn obj_set_selected(p: *mut c_void, v: bool) {
    (*(p as *mut ObjectClass)).IsSelected = v;
}
pub unsafe fn obj_get_selected(p: *const c_void) -> bool {
    (*(p as *const ObjectClass)).IsSelected
}
pub unsafe fn obj_set_rtti(p: *mut c_void, v: RTTIType) {
    (*(p as *mut ObjectClass)).RTTIValue = v;
}
pub fn house_new() -> *mut HouseClass {
    Box::leak(Box::new(HouseClass::default()))
}
pub fn house_type_new(h: HousesType) -> *mut HouseTypeClass {
    let mut t = HouseTypeClass::default();
    t.House = h;
    Box::leak(Box::new(t))
}
pub unsafe fn house_set_class(p: *mut HouseClass, c: *mut HouseTypeClass) {
    (*p).Class = c;
}
pub unsafe fn house_set_blockage(p: *mut HouseClass, v: bool) {
    (*p).Blockage = v;
}
pub unsafe fn house_set_defeated(p: *mut HouseClass, v: bool) {
    (*p).IsDefeated = v;
}
pub unsafe fn house_set_active(p: *mut HouseClass, v: bool) {
    (*p).IsActive = v;
}
pub unsafe fn house_set_human(p: *mut HouseClass, v: bool) {
    (*p).IsHuman = v;
}
pub unsafe fn house_get_shake(p: *const HouseClass) -> i32 {
    (*p).ScreenShakeTime
}
pub fn house_table_ptr(h: i32) -> *mut HouseClass {
    unsafe {
        if h < 0 || h >= 10 {
            return std::ptr::null_mut();
        }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_124);
        &raw mut (*houses)[h as usize]
    }
}
pub fn unit_type_ptr(i: i32) -> *mut UnitTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_120);
        &raw mut (*t)[i as usize]
    }
}
pub fn building_type_ptr(i: i32) -> *mut BuildingTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_121);
        &raw mut (*t)[i as usize]
    }
}
pub fn infantry_type_ptr(i: i32) -> *mut InfantryTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_122);
        &raw mut (*t)[i as usize]
    }
}
pub fn aircraft_type_ptr(i: i32) -> *mut AircraftTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_123);
        &raw mut (*t)[i as usize]
    }
}
pub unsafe fn techno_get_itype(p: *const c_void) -> i32 {
    (*(p as *const TechnoTypeClass)).IType
}
pub unsafe fn techno_get_rtti(p: *const c_void) -> i32 {
    (*(p as *const TechnoTypeClass)).IRTTI as i32
}

// -- byte palette / views / trap ---------------------------------------------
pub unsafe fn palette_byte_set(which: i32, idx: i32, v: u8) {
    let pal = if which == 1 {
        std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_119)
    } else {
        std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118)
    };
    (*pal)[idx as usize] = v;
}
pub unsafe fn palette_byte_get(which: i32, idx: i32) -> i32 {
    let pal = if which == 1 {
        std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_119)
    } else {
        std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118)
    };
    (*pal)[idx as usize] as i32
}
pub fn views_set(i: i32, v: u64) {
    unsafe {
        let views = std::cell::LazyCell::force_mut(&mut *&raw mut Views_167);
        (*views)[i as usize] = v as u32;
    }
}
pub fn views_get(i: i32) -> u64 {
    unsafe {
        let views = std::cell::LazyCell::force_mut(&mut *&raw mut Views_167);
        (*views)[i as usize] as u64
    }
}
pub unsafe fn trap_set(ty: RTTIType, coord: u64, this: *mut ObjectClass) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133) = ty;
    *std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134) = coord as u32;
    *std::cell::LazyCell::force_mut(&mut *&raw mut TrapThis_135) = this;
}
pub fn trap_ptr_aircraft() -> *mut c_void {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132);
        (*t).Ptr.Aircraft as *mut c_void
    }
}
pub fn trap_ptr_anim() -> *mut c_void {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132);
        (*t).Ptr.Anim as *mut c_void
    }
}
pub fn trap_ptr_building() -> *mut c_void {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132);
        (*t).Ptr.Building as *mut c_void
    }
}
pub fn trap_ptr_bullet() -> *mut c_void {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132);
        (*t).Ptr.Bullet as *mut c_void
    }
}
pub fn trap_ptr_infantry() -> *mut c_void {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132);
        (*t).Ptr.Infantry as *mut c_void
    }
}
pub fn trap_ptr_unit() -> *mut c_void {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132);
        (*t).Ptr.Unit as *mut c_void
    }
}

// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn cnc_conquer_td_init() {
    init()
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_rec_get(idx: i32) -> i32 {
    rec_get(idx)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_rec_reset() {
    rec_reset()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_kn_to_facing(input: i32) -> i32 {
    KN_To_Facing_262(input) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_kn_to_vk(input: i32) -> i32 {
    KN_To_VK_73(input)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_source_from_name(name: *const c_char) -> i32 {
    Source_From_Name_259(name) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_name_from_source(source: i32) -> *const c_char {
    Name_From_Source_260(source as SourceType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_theater_from_name(name: *const c_char) -> i32 {
    Theater_From_Name_261(name) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_language_name(basename: *const c_char) -> *const c_char {
    Language_Name_257(basename)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_fading_table_name(
    base: *const c_char,
    theater: i32,
) -> *const c_char {
    Fading_Table_Name_289(base, theater as TheaterType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_fetch_techno_type(t: i32, id: i32) -> *const c_void {
    Fetch_Techno_Type_315(t as RTTIType, id) as *const c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_disk_space_available() -> u64 {
    Disk_Space_Available_327() as u64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_get_cd_index(drive: i32, timeout: i32) -> i32 {
    Get_CD_Index_318(drive, timeout)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_force_cd_available(cd: i32) -> i32 {
    Force_CD_Available_325(cd) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_shake_screen(shakes: i32, house: i32) {
    Shake_The_Screen_333(shakes, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_play_movie_named(
    name: *const c_char,
    theme: i32,
    clrscrn: i32,
) {
    Play_Movie_285(name, theme as ThemeType, clrscrn != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_unselect_all() {
    Unselect_All_239()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_unselect_all_except(obj: *mut c_void) {
    Unselect_All_Except_288(obj as *mut ObjectClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_handle_team(team: i32, action: i32) {
    Handle_Team_241(team, action)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_handle_view(view: i32, action: i32) {
    Handle_View_240(view, action)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_keyboard_process(input: *mut i32) {
    Keyboard_Process_236(input)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_color_cycle() -> i32 {
    Color_Cycle_245() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_main_game(argc: i32, argv: *mut *mut c_char) {
    Main_Game_221(argc, argv)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_rebuild_palette(interpal: *mut u8) {
    Rebuild_Interpolated_Palette_277(interpal)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_load_palettes(filename: *const c_char, add: i32) -> i32 {
    Load_Interpolated_Palettes_281(filename, add)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_free_palettes() {
    Free_Interpolated_Palettes_282()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_hires_retrieve(name: *mut c_char) -> *const c_void {
    Hires_Retrieve_330(name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_get_resolution_factor() -> i32 {
    Get_Resolution_Factor_331()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_blit_hid_page() {
    Blit_Hid_Page_To_Seen_Buff_332()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_validate_error(name: *mut c_char) {
    Validate_Error_328(name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_mixfile_handler(
    vqa: *mut c_void,
    action: i64,
    buffer: *mut c_void,
    nbytes: i64,
) -> i64 {
    MixFileHandler_276(
        vqa as *mut *mut c_void,
        action as i32,
        buffer,
        nbytes as i32,
    ) as i64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_trap_object() {
    Trap_Object_267()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_get_radar_icon(
    shapefile: *const c_void,
    shapenum: i32,
    frames: i32,
    zoom: i32,
) -> *const c_void {
    Get_Radar_Icon_291(shapefile, shapenum, frames, zoom)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_cc_draw_virtual(
    obj: *mut c_void,
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    flags: i32,
    scale: i32,
    width: i32,
    height: i32,
) {
    CC_Draw_Shape_303(
        obj as *mut ObjectClass,
        shapefile,
        shapenum,
        x,
        y,
        WindowNumberType_WINDOW_VIRTUAL,
        flags,
        std::ptr::null(),
        std::ptr::null(),
        scale,
        width,
        height,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_cc_draw_line_virtual(
    x: i32,
    y: i32,
    x1: i32,
    y1: i32,
    color: i32,
    frame: i32,
) {
    CC_Draw_Line_309(
        x,
        y,
        x1,
        y1,
        color as u8,
        frame,
        WindowNumberType_WINDOW_VIRTUAL,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_cc_texture_fill(
    shapefile: *const c_void,
    shapenum: i32,
    xpos: i32,
    ypos: i32,
    width: i32,
    height: i32,
) {
    CC_Texture_Fill_299(shapefile, shapenum, xpos, ypos, width, height)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_palettes_read() -> i32 {
    unsafe { *PalettesRead_279_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_set_game_to_play(v: i32) {
    set_game_to_play(v as GameType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_messages_set(result: i32, edit: i32, manage: i32) {
    let m = messages_ptr();
    (*m).InputResult = result;
    (*m).EditFlag = edit != 0;
    (*m).ManageFlag = manage != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_recordfile_set_available(v: i32) {
    let r = recordfile_ptr();
    (*r).Available = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_options_set_game_speed(v: i32) {
    let o = options_ptr();
    (*o).GameSpeed = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_map_set_tactical(v: u64) {
    let m = map_ptr();
    (*m).TacticalCoord = v as u32;
    (*m).DesiredTacticalCoord = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_map_get_tactical() -> u64 {
    let m = map_ptr();
    (*m).TacticalCoord as u64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_views_set(i: i32, v: u64) {
    views_set(i, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_views_get(i: i32) -> u64 {
    views_get(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_set_player_ptr(p: *mut c_void) {
    set_player_ptr(p as *mut HouseClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_set_allow_voice(v: i32) {
    set_allow_voice(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_get_allow_voice() -> i32 {
    allow_voice() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_set_init_game_result(v: i32) {
    set_init_game_result(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_set_select_game_count(v: i32) {
    set_select_game_count(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_frame_set(v: u64) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_187) = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_debug_set(flag: i32, map: i32, check_map: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_176) = flag != 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_177) = map != 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Check_Map_178) = check_map != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_sample_special_set(sample: i32, dialog: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_186) = sample;
        *std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189) =
            dialog as SpecialDialogType;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_seen_width_set(v: i32) {
    set_seen_width(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_palette_byte_set(which: i32, idx: i32, v: i32) {
    palette_byte_set(which, idx, v as u8)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_palette_byte_get(which: i32, idx: i32) -> i32 {
    palette_byte_get(which, idx)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_trap_set(ty: i32, coord: u64, this: *mut c_void) {
    trap_set(ty as RTTIType, coord, this as *mut ObjectClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_trap_get(kind: i32) -> *mut c_void {
    match kind {
        0 => trap_ptr_aircraft(),
        1 => trap_ptr_anim(),
        2 => trap_ptr_building(),
        3 => trap_ptr_bullet(),
        4 => trap_ptr_infantry(),
        _ => trap_ptr_unit(),
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_trap_type_get() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_obj_new(kind: i32) -> *mut c_void {
    obj_new(kind)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_set_group(p: *mut c_void, v: i32) {
    obj_set_group(p, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_get_group(p: *const c_void) -> i32 {
    obj_get_group(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_set_target(p: *mut c_void, v: i64) {
    obj_set_target(p, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_set_coord(p: *mut c_void, v: u64) {
    obj_set_coord(p, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_set_house(p: *mut c_void, h: *mut c_void) {
    obj_set_house(p, h as *mut HouseClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_set_class(p: *mut c_void, c: *mut c_void) {
    obj_set_class(p, c as *mut TechnoTypeClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_set_inlimbo(p: *mut c_void, v: i32) {
    obj_set_inlimbo(p, v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_set_selected(p: *mut c_void, v: i32) {
    obj_set_selected(p, v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_get_selected(p: *const c_void) -> i32 {
    obj_get_selected(p) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_obj_set_rtti(p: *mut c_void, v: i32) {
    obj_set_rtti(p, v as RTTIType)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_house_new() -> *mut c_void {
    house_new() as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_house_type_new(h: i32) -> *mut c_void {
    house_type_new(h as HousesType) as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_house_set_class(p: *mut c_void, c: *mut c_void) {
    house_set_class(p as *mut HouseClass, c as *mut HouseTypeClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_house_set_flags(
    p: *mut c_void,
    blockage: i32,
    defeated: i32,
    active: i32,
    human: i32,
) {
    house_set_blockage(p as *mut HouseClass, blockage != 0);
    house_set_defeated(p as *mut HouseClass, defeated != 0);
    house_set_active(p as *mut HouseClass, active != 0);
    house_set_human(p as *mut HouseClass, human != 0);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_house_get_shake(p: *const c_void) -> i32 {
    house_get_shake(p as *const HouseClass)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_house_table_ptr(h: i32) -> *mut c_void {
    house_table_ptr(h) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_unit_type_ptr(i: i32) -> *mut c_void {
    unit_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_building_type_ptr(i: i32) -> *mut c_void {
    building_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_infantry_type_ptr(i: i32) -> *mut c_void {
    infantry_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_aircraft_type_ptr(i: i32) -> *mut c_void {
    aircraft_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_techno_get_itype(p: *const c_void) -> i32 {
    techno_get_itype(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_techno_get_rtti(p: *const c_void) -> i32 {
    techno_get_rtti(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_units_set(i: i32, p: *mut c_void) {
    units_set(i, p as *mut UnitClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_infantry_set(i: i32, p: *mut c_void) {
    infantry_set(i, p as *mut InfantryClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_aircraft_set(i: i32, p: *mut c_void) {
    aircraft_set(i, p as *mut AircraftClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_buildings_set(i: i32, p: *mut c_void) {
    buildings_set(i, p as *mut BuildingClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_anims_set(i: i32, p: *mut c_void) {
    anims_set(i, p as *mut AnimClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_bullets_set(i: i32, p: *mut c_void) {
    bullets_set(i, p as *mut BulletClass)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_heap_clear_all() {
    heap_clear_all()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_current_add(p: *mut c_void) {
    current_add(p as *mut ObjectClass)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_current_clear() {
    current_clear()
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_current_count() -> i32 {
    current_count()
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_outlist_clear() {
    outlist_clear()
}
#[no_mangle]
pub extern "C" fn cnc_conquer_td_outlist_count() -> i32 {
    outlist_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_td_outlist_get(
    i: i32,
    ty: *mut i32,
    target: *mut i64,
    mission: *mut i32,
    house: *mut i32,
) {
    let (t, tg, m, h) = outlist_get(i);
    *ty = t;
    *target = tg;
    *mission = m;
    *house = h;
}
