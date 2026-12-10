//! `conquer` -- `REDALERT/CONQUER.CPP`, translated.
//! Closure flattened in `cpp/extracted/conquer/`; globals, tables and
//! stub-TU free functions restored by `tools/patch_conquer_output.py`.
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
    unsafe { cnc_conquer_tables_init() }
}

// -- recorder counters -------------------------------------------------------
// Index order shared with cpp/harness/conquer_diff.cpp.
pub const REC_SELECT: i32 = 0;
pub const REC_UNSELECT: i32 = 1;
pub const REC_CENTERMAP: i32 = 2;
pub const REC_FLAGREDRAW: i32 = 3;
pub const REC_OUTLISTADD: i32 = 4;
pub const REC_HELPTEXT: i32 = 5;
pub const REC_SCROLLMAP: i32 = 6;
pub const REC_PALETTESET: i32 = 7;
pub const REC_THEMESTOP: i32 = 8;
pub const REC_THEMEAI: i32 = 9;
pub const REC_QUEUEAI: i32 = 10;
pub const REC_SOUNDCALLBACK: i32 = 11;
pub const REC_SPEAKAI: i32 = 12;
pub const REC_RECORDWRITE: i32 = 13;
pub const REC_RECORDREAD: i32 = 14;
pub const REC_PLAYMOVIE: i32 = 15;
pub const REC_DLLDRAW: i32 = 16;
pub const REC_GLYPHDEBUG: i32 = 17;
pub const REC_MOUSEERASE: i32 = 18;
pub const REC_SETTACTICAL: i32 = 19;
pub const REC_SELECTTHESE: i32 = 20;
pub const REC_SIDEBARSCROLL: i32 = 21;
pub const REC_PREVNEXT: i32 = 22;
pub const REC_MARK: i32 = 23;
pub const REC_MONOCURSOR: i32 = 24;
pub const REC_BENCH: i32 = 25;

unsafe fn lazy_i32(p: *mut std::cell::LazyCell<i32>) -> i32 {
    *std::cell::LazyCell::force_mut(&mut *p)
}
pub fn rec_get(idx: i32) -> i32 {
    unsafe {
        match idx {
            REC_SELECT => lazy_i32(&raw mut CNC_Rec_Select_29),
            REC_UNSELECT => lazy_i32(&raw mut CNC_Rec_Unselect_30),
            REC_CENTERMAP => lazy_i32(&raw mut CNC_Rec_CenterMap_31),
            REC_FLAGREDRAW => lazy_i32(&raw mut CNC_Rec_FlagRedraw_32),
            REC_OUTLISTADD => lazy_i32(&raw mut CNC_Rec_OutListAdd_33),
            REC_HELPTEXT => lazy_i32(&raw mut CNC_Rec_HelpText_34),
            REC_SCROLLMAP => lazy_i32(&raw mut CNC_Rec_ScrollMap_35),
            REC_PALETTESET => lazy_i32(&raw mut CNC_Rec_PaletteSet_36),
            REC_THEMESTOP => lazy_i32(&raw mut CNC_Rec_ThemeStop_37),
            REC_THEMEAI => lazy_i32(&raw mut CNC_Rec_ThemeAI_38),
            REC_QUEUEAI => CNC_Rec_QueueAI_Plain,
            REC_SOUNDCALLBACK => CNC_Rec_SoundCallback_Plain,
            REC_SPEAKAI => CNC_Rec_SpeakAI_Plain,
            REC_RECORDWRITE => lazy_i32(&raw mut CNC_Rec_RecordWrite_42),
            REC_RECORDREAD => lazy_i32(&raw mut CNC_Rec_RecordRead_43),
            REC_PLAYMOVIE => CNC_Rec_PlayMovieGlyphX_Plain,
            REC_DLLDRAW => CNC_Rec_DLLDraw_Plain,
            REC_GLYPHDEBUG => CNC_Rec_GlyphDebug_Plain,
            REC_MOUSEERASE => lazy_i32(&raw mut CNC_Rec_MouseErase_47),
            REC_SETTACTICAL => lazy_i32(&raw mut CNC_Rec_SetTactical_48),
            REC_SELECTTHESE => lazy_i32(&raw mut CNC_Rec_SelectThese_49),
            REC_SIDEBARSCROLL => lazy_i32(&raw mut CNC_Rec_SidebarScroll_50),
            REC_PREVNEXT => lazy_i32(&raw mut CNC_Rec_PrevNext_51),
            REC_MARK => lazy_i32(&raw mut CNC_Rec_Mark_52),
            REC_MONOCURSOR => CNC_Rec_MonoCursor_Plain,
            REC_BENCH => CNC_Rec_Bench_Plain,
            _ => 0,
        }
    }
}
pub fn rec_reset() {
    unsafe {
        for i in 0..=25 {
            match i {
                REC_QUEUEAI => CNC_Rec_QueueAI_Plain = 0,
                REC_SOUNDCALLBACK => CNC_Rec_SoundCallback_Plain = 0,
                REC_SPEAKAI => CNC_Rec_SpeakAI_Plain = 0,
                REC_PLAYMOVIE => CNC_Rec_PlayMovieGlyphX_Plain = 0,
                REC_DLLDRAW => CNC_Rec_DLLDraw_Plain = 0,
                REC_GLYPHDEBUG => CNC_Rec_GlyphDebug_Plain = 0,
                REC_MONOCURSOR => CNC_Rec_MonoCursor_Plain = 0,
                REC_BENCH => CNC_Rec_Bench_Plain = 0,
                _ => {
                    let p: *mut std::cell::LazyCell<i32> = match i {
                        REC_SELECT => &raw mut CNC_Rec_Select_29,
                        REC_UNSELECT => &raw mut CNC_Rec_Unselect_30,
                        REC_CENTERMAP => &raw mut CNC_Rec_CenterMap_31,
                        REC_FLAGREDRAW => &raw mut CNC_Rec_FlagRedraw_32,
                        REC_OUTLISTADD => &raw mut CNC_Rec_OutListAdd_33,
                        REC_HELPTEXT => &raw mut CNC_Rec_HelpText_34,
                        REC_SCROLLMAP => &raw mut CNC_Rec_ScrollMap_35,
                        REC_PALETTESET => &raw mut CNC_Rec_PaletteSet_36,
                        REC_THEMESTOP => &raw mut CNC_Rec_ThemeStop_37,
                        REC_THEMEAI => &raw mut CNC_Rec_ThemeAI_38,
                        REC_RECORDWRITE => &raw mut CNC_Rec_RecordWrite_42,
                        REC_RECORDREAD => &raw mut CNC_Rec_RecordRead_43,
                        REC_MOUSEERASE => &raw mut CNC_Rec_MouseErase_47,
                        REC_SETTACTICAL => &raw mut CNC_Rec_SetTactical_48,
                        REC_SELECTTHESE => &raw mut CNC_Rec_SelectThese_49,
                        REC_SIDEBARSCROLL => &raw mut CNC_Rec_SidebarScroll_50,
                        REC_PREVNEXT => &raw mut CNC_Rec_PrevNext_51,
                        REC_MARK => &raw mut CNC_Rec_Mark_52,
                        _ => continue,
                    };
                    *std::cell::LazyCell::force_mut(&mut *p) = 0;
                }
            }
        }
    }
}

// -- global accessors --------------------------------------------------------
pub fn session_ptr() -> *mut SessionClass {
    unsafe { &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)) }
}
pub fn map_ptr() -> *mut DisplayClass {
    unsafe { &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)) }
}
pub fn scen_ptr() -> *mut ScenarioClass {
    unsafe { &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_83)) }
}
pub fn options_ptr() -> *mut OptionsClass {
    unsafe { &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)) }
}
pub fn set_player_ptr(p: *mut HouseClass) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94) = p }
}
pub fn player_ptr() -> *mut HouseClass {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94) }
}
pub fn set_allow_voice(v: bool) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111) = v }
}
pub fn allow_voice() -> bool {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111) }
}
pub fn set_init_game_result(v: i32) {
    unsafe { CNC_InitGame_Result = v }
}
pub fn set_select_game_count(v: i32) {
    unsafe { CNC_SelectGame_Count = v }
}

// -- heaps / lists -----------------------------------------------------------
pub fn units_set(i: i32, p: *mut UnitClass) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Units_69);
        if i >= 0 && i < 64 {
            (*h).P[i as usize] = p;
            if i >= (*h).ActiveCount {
                (*h).ActiveCount = i + 1;
            }
        }
    }
}
pub fn vessels_set(i: i32, p: *mut VesselClass) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_70);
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
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_71);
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
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_72);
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
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68);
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
        std::cell::LazyCell::force_mut(&mut *&raw mut Units_69).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_70).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_71).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_72).ActiveCount = 0;
        std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68).ActiveCount = 0;
    }
}
pub fn current_add(p: *mut ObjectClass) {
    unsafe {
        let v = std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67);
        ObjectVector::Add(v, p);
    }
}
pub fn current_clear() {
    unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67).N = 0;
    }
}
pub fn current_count() -> i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67).N }
}
pub fn outlist_clear() {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut OutList_73).N = 0 }
}
pub fn outlist_count() -> i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut OutList_73).N }
}
pub fn outlist_get(i: i32) -> (i32, i64, i32, i32) {
    unsafe {
        let v = std::cell::LazyCell::force_mut(&mut *&raw mut OutList_73);
        let e = &(*v).P[i as usize];
        (e.Type as i32, e.Target, e.Mission, e.House as i32)
    }
}

// -- object / house fixtures -------------------------------------------------
pub fn obj_new(kind: i32) -> *mut c_void {
    match kind {
        1 => Box::leak(Box::new(BuildingClass::default())) as *mut _ as *mut c_void,
        2 => Box::leak(Box::new(UnitClass::default())) as *mut _ as *mut c_void,
        3 => Box::leak(Box::new(VesselClass::default())) as *mut _ as *mut c_void,
        4 => Box::leak(Box::new(InfantryClass::default())) as *mut _ as *mut c_void,
        5 => Box::leak(Box::new(AircraftClass::default())) as *mut _ as *mut c_void,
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
    (*(p as *mut ObjectClass)).TargetValue = v;
}
pub unsafe fn obj_set_coord(p: *mut c_void, v: u64) {
    (*(p as *mut ObjectClass)).Coord = v;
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
pub unsafe fn obj_get_xform(p: *const c_void) -> i32 {
    (*(p as *const ObjectClass)).XFormOffset
}
pub unsafe fn obj_get_yform(p: *const c_void) -> i32 {
    (*(p as *const ObjectClass)).YFormOffset
}
pub unsafe fn obj_set_selected(p: *mut c_void, v: bool) {
    (*(p as *mut ObjectClass)).IsSelected = v;
}
pub unsafe fn obj_get_selected(p: *const c_void) -> bool {
    (*(p as *const ObjectClass)).IsSelected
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
pub unsafe fn house_set_player_control(p: *mut HouseClass, v: bool) {
    (*p).IsPlayerControl = v;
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
pub unsafe fn house_set_cur_buildings(p: *mut HouseClass, v: bool) {
    (*p).CurBuildings = v;
}
pub unsafe fn house_set_cur_units(p: *mut HouseClass, v: bool) {
    (*p).CurUnits = v;
}
pub unsafe fn house_set_center(p: *mut HouseClass, v: u64) {
    (*p).Center = v;
}
pub unsafe fn house_set_difficulty(p: *mut HouseClass, v: DiffType) {
    (*p).Difficulty = v;
}
pub unsafe fn house_get_shake(p: *const HouseClass) -> i32 {
    (*p).ScreenShakeTime.Value
}
pub fn house_table_ptr(h: i32) -> *mut HouseClass {
    unsafe {
        if h < 0 || h >= 20 {
            return std::ptr::null_mut();
        }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_60);
        &raw mut (*houses)[h as usize]
    }
}
pub fn unit_type_ptr(i: i32) -> *mut UnitTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_61);
        &raw mut (*t)[i as usize]
    }
}
pub fn vessel_type_ptr(i: i32) -> *mut VesselTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_VesselTypeTable_62);
        &raw mut (*t)[i as usize]
    }
}
pub fn building_type_ptr(i: i32) -> *mut BuildingTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_63);
        &raw mut (*t)[i as usize]
    }
}
pub fn infantry_type_ptr(i: i32) -> *mut InfantryTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_64);
        &raw mut (*t)[i as usize]
    }
}
pub fn aircraft_type_ptr(i: i32) -> *mut AircraftTypeClass {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_65);
        &raw mut (*t)[i as usize]
    }
}
pub unsafe fn techno_set_speeds(p: *mut c_void, speed: SpeedType, max_speed: MPHType) {
    (*(p as *mut TechnoTypeClass)).Speed = speed;
    (*(p as *mut TechnoTypeClass)).MaxSpeed = max_speed;
}
pub unsafe fn techno_get_itype(p: *const c_void) -> i32 {
    (*(p as *const TechnoTypeClass)).IType
}
pub unsafe fn techno_get_rtti(p: *const c_void) -> i32 {
    (*(p as *const TechnoTypeClass)).IRTTI as i32
}

// -- palette -----------------------------------------------------------------
pub unsafe fn palette_set_rgb(which: i32, idx: i32, r: i32, g: i32, b: i32) {
    let pal = match which {
        1 => std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_56),
        2 => std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_57),
        _ => std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_55),
    };
    (*pal).Color[(idx & 0xFF) as usize] = RGBClass {
        R: r as u8,
        G: g as u8,
        B: b as u8,
    };
}
pub unsafe fn palette_get_rgb(which: i32, idx: i32) -> i32 {
    let pal = match which {
        1 => std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_56),
        2 => std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_57),
        _ => std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_55),
    };
    let c = (*pal).Color[(idx & 0xFF) as usize];
    (c.R as i32) | ((c.G as i32) << 8) | ((c.B as i32) << 16)
}

// -- options keys ------------------------------------------------------------
pub fn options_set_key(idx: i32, v: KeyNumType) {
    unsafe {
        let o = options_ptr();
        match idx {
            0 => (*o).KeyNext = v,
            1 => (*o).KeyPrevious = v,
            2 => (*o).KeyStop = v,
            3 => (*o).KeyGuard = v,
            4 => (*o).KeyScatter = v,
            5 => (*o).KeyHome1 = v,
            6 => (*o).KeyHome2 = v,
            7 => (*o).KeyBase = v,
            8 => (*o).KeyFormation = v,
            9 => (*o).KeyAlliance = v,
            10 => (*o).KeySelectView = v,
            11 => (*o).KeyRepair = v,
            12 => (*o).KeySell = v,
            13 => (*o).KeyMap = v,
            14 => (*o).KeySidebarUp = v,
            15 => (*o).KeySidebarDown = v,
            16 => (*o).KeyOption1 = v,
            17 => (*o).KeyOption2 = v,
            18 => (*o).KeyScrollLeft = v,
            19 => (*o).KeyScrollRight = v,
            20 => (*o).KeyScrollUp = v,
            21 => (*o).KeyScrollDown = v,
            22 => (*o).KeyTeam1 = v,
            23 => (*o).KeyTeam2 = v,
            24 => (*o).KeyTeam3 = v,
            25 => (*o).KeyTeam4 = v,
            26 => (*o).KeyTeam5 = v,
            27 => (*o).KeyTeam6 = v,
            28 => (*o).KeyTeam7 = v,
            29 => (*o).KeyTeam8 = v,
            30 => (*o).KeyTeam9 = v,
            31 => (*o).KeyTeam10 = v,
            32 => (*o).KeyBookmark1 = v,
            33 => (*o).KeyBookmark2 = v,
            34 => (*o).KeyBookmark3 = v,
            _ => (*o).KeyBookmark4 = v,
        }
    }
}
pub fn options_get_key(idx: i32) -> KeyNumType {
    unsafe {
        let o = options_ptr();
        match idx {
            0 => (*o).KeyNext,
            1 => (*o).KeyPrevious,
            2 => (*o).KeyStop,
            3 => (*o).KeyGuard,
            4 => (*o).KeyScatter,
            5 => (*o).KeyHome1,
            6 => (*o).KeyHome2,
            7 => (*o).KeyBase,
            8 => (*o).KeyFormation,
            9 => (*o).KeyAlliance,
            10 => (*o).KeySelectView,
            11 => (*o).KeyRepair,
            12 => (*o).KeySell,
            13 => (*o).KeyMap,
            14 => (*o).KeySidebarUp,
            15 => (*o).KeySidebarDown,
            16 => (*o).KeyOption1,
            17 => (*o).KeyOption2,
            18 => (*o).KeyScrollLeft,
            19 => (*o).KeyScrollRight,
            20 => (*o).KeyScrollUp,
            21 => (*o).KeyScrollDown,
            22 => (*o).KeyTeam1,
            23 => (*o).KeyTeam2,
            24 => (*o).KeyTeam3,
            25 => (*o).KeyTeam4,
            26 => (*o).KeyTeam5,
            27 => (*o).KeyTeam6,
            28 => (*o).KeyTeam7,
            29 => (*o).KeyTeam8,
            30 => (*o).KeyTeam9,
            31 => (*o).KeyTeam10,
            32 => (*o).KeyBookmark1,
            33 => (*o).KeyBookmark2,
            _ => (*o).KeyBookmark4,
        }
    }
}

// -- team formation data -----------------------------------------------------
pub fn teamform_set(house: i32, team: i32, max_speed: MPHType, speed: SpeedType) {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_93);
        (*t)[house as usize].TeamMaxSpeed[team as usize] = max_speed;
        (*t)[house as usize].TeamSpeed[team as usize] = speed;
    }
}
pub fn teamform_get_maxspeed(house: i32, team: i32) -> i32 {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_93);
        (*t)[house as usize].TeamMaxSpeed[team as usize] as i32
    }
}
pub fn teamform_get_speed(house: i32, team: i32) -> i32 {
    unsafe {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_93);
        (*t)[house as usize].TeamSpeed[team as usize] as i32
    }
}

// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn cnc_conquer_init() {
    init()
}
#[no_mangle]
pub extern "C" fn cnc_conquer_rec_get(idx: i32) -> i32 {
    rec_get(idx)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_rec_reset() {
    rec_reset()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_kn_to_facing(input: i32) -> i32 {
    KN_To_Facing_183(input) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_source_from_name(name: *const c_char) -> i32 {
    Source_From_Name_180(name) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_name_from_source(source: i32) -> *const c_char {
    Name_From_Source_181(source as SourceType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_theater_from_name(name: *const c_char) -> i32 {
    Theater_From_Name_182(name) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_language_name(basename: *const c_char) -> *const c_char {
    Language_Name_178(basename)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_fading_table_name(
    base: *const c_char,
    theater: i32,
) -> *const c_char {
    Fading_Table_Name_205(base, theater as TheaterType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_crate_from_name(name: *const c_char) -> i32 {
    Crate_From_Name_242(name) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_owner_from_name(text: *const c_char) -> i32 {
    Owner_From_Name_243(text)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_fetch_techno_type(t: i32, id: i32) -> *const c_void {
    Fetch_Techno_Type_227(t as RTTIType, id) as *const c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_disk_space_available() -> u64 {
    Disk_Space_Available_239()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_game_registry_key() -> *const c_char {
    Game_Registry_Key_246()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_is_counterstrike_installed() -> i32 {
    Is_Counterstrike_Installed_248() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_list_copy(src: *const i16, len: i32, dst: *mut i16) {
    List_Copy_245(src, len, dst)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_rebuild_palette(interpal: *mut u8) {
    Rebuild_Interpolated_Palette_194(interpal)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_load_palettes(filename: *const c_char, add: i32) -> i32 {
    Load_Interpolated_Palettes_198(filename, (add != 0) as i32)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_free_palettes() {
    Free_Interpolated_Palettes_199()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_hires_load(name: *mut c_char) -> *mut c_void {
    Hires_Load_241(name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_get_cd_index(drive: i32, timeout: i32) -> i32 {
    Get_CD_Index_232(drive, timeout)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_force_cd_available(cd: i32) -> i32 {
    Force_CD_Available_237(cd) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_shake_screen(shakes: i32, house: i32) {
    Shake_The_Screen_244(shakes, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_play_movie_named(
    name: *const c_char,
    theme: i32,
    clrscrn: i32,
    immediate: i32,
) {
    Play_Movie_200(name, theme as ThemeType, clrscrn != 0, immediate != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_play_movie_vq(
    name: i32,
    theme: i32,
    clrscrn: i32,
    immediate: i32,
) {
    Play_Movie_202(
        name as VQType,
        theme as ThemeType,
        clrscrn != 0,
        immediate != 0,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_unselect_all() {
    Unselect_All_159()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_unselect_all_except(obj: *mut c_void) {
    Unselect_All_Except_204(obj as *mut ObjectClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_handle_team(team: i32, action: i32) {
    Handle_Team_162(team, action)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_handle_view(view: i32, action: i32) {
    Handle_View_163(view, action)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_keyboard_process(input: *mut i32) {
    Keyboard_Process_157(input as *mut KeyNumType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_color_cycle() {
    Color_Cycle_167()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_toggle_formation() {
    Toggle_Formation_160()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_main_game(argc: i32, argv: *mut *mut c_char) {
    Main_Game_145(argc, argv)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_session_set(
    play: i32,
    record: i32,
    ty: i32,
    max_players: i32,
    obiwan: i32,
) {
    let s = session_ptr();
    (*s).Play = play != 0;
    (*s).Record = record != 0;
    (*s).Type = ty as GameType;
    (*s).MaxPlayers = max_players;
    (*s).ObiWan = obiwan != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_session_set2(
    comm_protocol: i32,
    desired_frame_rate: i32,
    modem_service: i32,
    color_idx: i32,
    trap_frame: u64,
) {
    let s = session_ptr();
    (*s).CommProtocol = comm_protocol;
    (*s).DesiredFrameRate = desired_frame_rate;
    (*s).ModemService = modem_service != 0;
    (*s).ColorIdx = color_idx;
    (*s).TrapFrame = trap_frame;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_messages_set(input_result: i32, edit: i32) {
    let s = session_ptr();
    (*s).Messages.InputResult = input_result;
    (*s).Messages.EditFlag = edit != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_recordfile_set_available(v: i32) {
    let s = session_ptr();
    (*s).RecordFile.Available = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_options_set(scroll: i32, game_speed: i32) {
    let o = options_ptr();
    (*o).IsPaletteScroll = scroll != 0;
    (*o).GameSpeed = game_speed;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_options_set_key(idx: i32, v: u32) {
    options_set_key(idx, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_map_set_tactical(v: u64) {
    let m = map_ptr();
    (*m).TacticalCoord = v;
    (*m).DesiredTacticalCoord = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_map_get_tactical() -> u64 {
    let m = map_ptr();
    (*m).TacticalCoord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_map_get_desired() -> u64 {
    let m = map_ptr();
    (*m).DesiredTacticalCoord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_scen_set_view(i: i32, v: u64) {
    let s = scen_ptr();
    (*s).Views[i as usize] = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_scen_get_view(i: i32) -> u64 {
    let s = scen_ptr();
    (*s).Views[i as usize]
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_set_player_ptr(p: *mut c_void) {
    set_player_ptr(p as *mut HouseClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_set_allow_voice(v: i32) {
    set_allow_voice(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_get_allow_voice() -> i32 {
    allow_voice() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_set_init_game_result(v: i32) {
    set_init_game_result(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_set_select_game_count(v: i32) {
    set_select_game_count(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_frame_set(v: u64) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_123) = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_framerate_globals_set(
    frametimer: i32,
    tickcount: u64,
    sample_type: i32,
    special_dialog: i32,
) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_125) = frametimer;
        *std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_124) = tickcount;
        *std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_122) = sample_type;
        *std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_127) =
            special_dialog as SpecialDialogType;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_debug_set(flag: i32, map: i32, check_map: i32, rotate: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_112) = flag != 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_113) = map != 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Check_Map_114) = check_map != 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Rotate_115) = rotate != 0;
    }
}
#[no_mangle]
pub extern "C" fn cnc_conquer_obj_new(kind: i32) -> *mut c_void {
    obj_new(kind)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_set_group(p: *mut c_void, v: i32) {
    obj_set_group(p, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_get_group(p: *const c_void) -> i32 {
    obj_get_group(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_set_target(p: *mut c_void, v: i64) {
    obj_set_target(p, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_set_coord(p: *mut c_void, v: u64) {
    obj_set_coord(p, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_set_house(p: *mut c_void, h: *mut c_void) {
    obj_set_house(p, h as *mut HouseClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_set_class(p: *mut c_void, c: *mut c_void) {
    obj_set_class(p, c as *mut TechnoTypeClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_set_inlimbo(p: *mut c_void, v: i32) {
    obj_set_inlimbo(p, v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_get_xform(p: *const c_void) -> i32 {
    obj_get_xform(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_get_yform(p: *const c_void) -> i32 {
    obj_get_yform(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_set_selected(p: *mut c_void, v: i32) {
    obj_set_selected(p, v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_obj_get_selected(p: *const c_void) -> i32 {
    obj_get_selected(p) as i32
}
#[no_mangle]
pub extern "C" fn cnc_conquer_house_new() -> *mut c_void {
    house_new() as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_house_type_new(h: i32) -> *mut c_void {
    house_type_new(h as HousesType) as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_house_set_class(p: *mut c_void, c: *mut c_void) {
    house_set_class(p as *mut HouseClass, c as *mut HouseTypeClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_house_set_flags(
    p: *mut c_void,
    player_control: i32,
    defeated: i32,
    active: i32,
    human: i32,
    cur_buildings: i32,
    cur_units: i32,
) {
    house_set_player_control(p as *mut HouseClass, player_control != 0);
    house_set_defeated(p as *mut HouseClass, defeated != 0);
    house_set_active(p as *mut HouseClass, active != 0);
    house_set_human(p as *mut HouseClass, human != 0);
    house_set_cur_buildings(p as *mut HouseClass, cur_buildings != 0);
    house_set_cur_units(p as *mut HouseClass, cur_units != 0);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_house_set_center(p: *mut c_void, v: u64) {
    house_set_center(p as *mut HouseClass, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_house_set_difficulty(p: *mut c_void, v: i32) {
    house_set_difficulty(p as *mut HouseClass, v as DiffType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_house_get_shake(p: *const c_void) -> i32 {
    house_get_shake(p as *const HouseClass)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_house_table_ptr(h: i32) -> *mut c_void {
    house_table_ptr(h) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_unit_type_ptr(i: i32) -> *mut c_void {
    unit_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_vessel_type_ptr(i: i32) -> *mut c_void {
    vessel_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_building_type_ptr(i: i32) -> *mut c_void {
    building_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_infantry_type_ptr(i: i32) -> *mut c_void {
    infantry_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_conquer_aircraft_type_ptr(i: i32) -> *mut c_void {
    aircraft_type_ptr(i) as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_techno_set_speeds(p: *mut c_void, speed: i32, max_speed: i32) {
    techno_set_speeds(p, speed as SpeedType, max_speed as MPHType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_techno_get_itype(p: *const c_void) -> i32 {
    techno_get_itype(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_techno_get_rtti(p: *const c_void) -> i32 {
    techno_get_rtti(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_palette_set(which: i32, idx: i32, r: i32, g: i32, b: i32) {
    palette_set_rgb(which, idx, r, g, b)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_palette_get(which: i32, idx: i32) -> i32 {
    palette_get_rgb(which, idx)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_units_set(i: i32, p: *mut c_void) {
    units_set(i, p as *mut UnitClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_vessels_set(i: i32, p: *mut c_void) {
    vessels_set(i, p as *mut VesselClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_infantry_set(i: i32, p: *mut c_void) {
    infantry_set(i, p as *mut InfantryClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_aircraft_set(i: i32, p: *mut c_void) {
    aircraft_set(i, p as *mut AircraftClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_buildings_set(i: i32, p: *mut c_void) {
    buildings_set(i, p as *mut BuildingClass)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_heap_clear_all() {
    heap_clear_all()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_current_add(p: *mut c_void) {
    current_add(p as *mut ObjectClass)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_current_clear() {
    current_clear()
}
#[no_mangle]
pub extern "C" fn cnc_conquer_current_count() -> i32 {
    current_count()
}
#[no_mangle]
pub extern "C" fn cnc_conquer_outlist_clear() {
    outlist_clear()
}
#[no_mangle]
pub extern "C" fn cnc_conquer_outlist_count() -> i32 {
    outlist_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_outlist_get(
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
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_teamform_set(
    house: i32,
    team: i32,
    max_speed: i32,
    speed: i32,
) {
    teamform_set(house, team, max_speed as MPHType, speed as SpeedType)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_teamform_get_maxspeed(house: i32, team: i32) -> i32 {
    teamform_get_maxspeed(house, team)
}
#[no_mangle]
pub extern "C" fn cnc_conquer_teamform_get_speed(house: i32, team: i32) -> i32 {
    teamform_get_speed(house, team)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_cc_draw_shape_virtual(
    obj: *const c_void,
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    flags: i32,
    rotation: i32,
    scale: i64,
    width: i32,
    height: i32,
) {
    CC_Draw_Shape_215(
        obj as *const ObjectClass,
        shapefile,
        shapenum,
        x,
        y,
        WindowNumberType_WINDOW_VIRTUAL,
        flags,
        std::ptr::null(),
        std::ptr::null(),
        rotation as DirType,
        scale,
        width,
        height,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_get_radar_icon(
    shapefile: *const c_void,
    shapenum: i32,
    frames: i32,
    zoom: i32,
) -> *const c_void {
    Get_Radar_Icon_207(shapefile, shapenum, frames, zoom)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_shape_dimensions(
    shapedata: *const c_void,
    shapenum: i32,
    out: *mut i32,
) {
    if out.is_null() {
        return;
    }
    let r = Shape_Dimensions_226(shapedata, shapenum);
    *out = r.X;
    *out.add(1) = r.Y;
    *out.add(2) = r.Width;
    *out.add(3) = r.Height;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_conquer_palettes_read() -> i32 {
    unsafe { *PalettesRead_196_get() }
}
