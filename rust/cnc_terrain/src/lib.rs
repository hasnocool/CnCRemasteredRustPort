//! `TerrainClass` -- `REDALERT/TERRAIN.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: 253 own live
//! lines reaching `AnimClass`, `CCINIClass`, `ObjectClass`, `StageClass`,
//! `TechnoClass` and `TerrainClass`. The twenty shipped bodies (destructor,
//! Take_Damage, pool new/delete, constructor, Mark, Draw_It, Init,
//! Can_Enter_Cell, Catch_Fire, Fire_Out, AI, Unlimbo, Start_To_Crumble,
//! Limbo, Center_Coord, Radar_Icon, Target_Coord, Read_INI, Write_INI) are
//! translated over the de-virtualised closure in
//! `cpp/extracted/terrain/terrainstub.h`: flattened Object/Stage fields with
//! the shipped Stage bodies, the 16-slot `Terrains` pool, recorder Map/INI/
//! Anim hooks, and the shipped coordinate helpers. The recorder layout
//! mirrors `terrainstub.cpp` field for field.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

const MAP_CELL_TOTAL: usize = 16384;
use std::ffi::{c_char, c_void, CStr};

// ---------------------------------------------------------------------------
// Recorder + fixture state (mirror `terrainstub.cpp`)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Record {
    pub ObjectMark_Calls: i32,
    pub ObjectMark_Return: i32,
    pub ObjectLimbo_Calls: i32,
    pub ObjectLimbo_Return: i32,
    pub ObjectUnlimbo_Calls: i32,
    pub ObjectUnlimbo_LastCoord: u32,
    pub ObjectUnlimbo_LastDir: i32,
    pub ObjectUnlimbo_Return: i32,
    pub ObjectAI_Calls: i32,
    pub DetachAll_Calls: i32,
    pub TakeDamage_Calls: i32,
    pub TakeDamage_LastDamageIn: i32,
    pub TakeDamage_DamageOut: i32,
    pub TakeDamage_LastDistance: i32,
    pub TakeDamage_LastWarhead: i32,
    pub TakeDamage_LastForced: i32,
    pub TakeDamage_SourceNull: i32,
    pub TakeDamage_Return: i32,
    pub MapPickUp_Calls: i32,
    pub MapPickUp_LastCell: i32,
    pub MapPickUp_LastId: i32,
    pub MapPlaceDown_Calls: i32,
    pub MapPlaceDown_LastCell: i32,
    pub MapPlaceDown_LastId: i32,
    pub MapRefresh_Calls: i32,
    pub MapRefresh_LastCell: i32,
    pub MapRefresh_FirstValue: i32,
    pub MapZoneReset_Calls: i32,
    pub MapZoneReset_LastFlags: i32,
    pub CellClear_Calls: i32,
    pub CellClear_LastSpeed: i32,
    pub CellClear_Return: i32,
    pub CellClearFloat_Return: i32,
    pub CellSpread_Calls: i32,
    pub CellSpread_LastCell: i32,
    pub CellSpread_LastFlag: i32,
    pub AnimCtor_Calls: i32,
    pub AnimCtor_LastType: i32,
    pub AnimCtor_LastCoord: u32,
    pub AnimCtor_LastDuration: i32,
    pub AnimAttach_Calls: i32,
    pub AnimAttach_LastType: i32,
    pub ShortenAnims_Calls: i32,
    pub DrawShape_Calls: i32,
    pub DrawShape_LastShapenum: i32,
    pub DrawShape_LastX: i32,
    pub DrawShape_LastY: i32,
    pub DrawShape_LastWindow: i32,
    pub DrawShape_LastFlags: i32,
    pub DrawShape_TheaterAtCall: i32,
    pub DrawShape_FadingIsMap: i32,
    pub DrawShape_GhostIsMap: i32,
    pub DrawShape_ShapeNull: i32,
    pub BuildFrameCount_Calls: i32,
    pub BuildFrameCount_Return: i32,
    pub PoolAllocate_Calls: i32,
    pub PoolFree_Calls: i32,
    pub PoolFreeAll_Calls: i32,
    pub IsSelected_Return: i32,
    pub GetImageData_Null: i32,
    pub GetImageData_Value: u32,
    pub AsCoord_Calls: i32,
    pub AsCoord_Value: u32,
    pub IniClear_Calls: i32,
    pub IniClear_LastSection: [c_char; 16],
    pub IniPut_Calls: i32,
    pub IniPut_LastSection: [c_char; 16],
    pub IniPut_LastEntry: [c_char; 16],
    pub IniPut_LastTerrain: i32,
    pub IniPut_TerrainLog: [i32; 32],
    pub IniPut_EntryLog: [[c_char; 16]; 32],
    pub TypePtr_Calls: i32,
}

const fn record_default() -> Record {
    Record {
        ObjectMark_Calls: 0,
        ObjectMark_Return: 1,
        ObjectLimbo_Calls: 0,
        ObjectLimbo_Return: 1,
        ObjectUnlimbo_Calls: 0,
        ObjectUnlimbo_LastCoord: 0,
        ObjectUnlimbo_LastDir: 0,
        ObjectUnlimbo_Return: 1,
        ObjectAI_Calls: 0,
        DetachAll_Calls: 0,
        TakeDamage_Calls: 0,
        TakeDamage_LastDamageIn: 0,
        TakeDamage_DamageOut: 0,
        TakeDamage_LastDistance: 0,
        TakeDamage_LastWarhead: 0,
        TakeDamage_LastForced: 0,
        TakeDamage_SourceNull: 0,
        TakeDamage_Return: 0,
        MapPickUp_Calls: 0,
        MapPickUp_LastCell: 0,
        MapPickUp_LastId: 0,
        MapPlaceDown_Calls: 0,
        MapPlaceDown_LastCell: 0,
        MapPlaceDown_LastId: 0,
        MapRefresh_Calls: 0,
        MapRefresh_LastCell: 0,
        MapRefresh_FirstValue: 0,
        MapZoneReset_Calls: 0,
        MapZoneReset_LastFlags: 0,
        CellClear_Calls: 0,
        CellClear_LastSpeed: 0,
        CellClear_Return: 1,
        CellClearFloat_Return: 1,
        CellSpread_Calls: 0,
        CellSpread_LastCell: 0,
        CellSpread_LastFlag: 0,
        AnimCtor_Calls: 0,
        AnimCtor_LastType: 0,
        AnimCtor_LastCoord: 0,
        AnimCtor_LastDuration: 0,
        AnimAttach_Calls: 0,
        AnimAttach_LastType: 0,
        ShortenAnims_Calls: 0,
        DrawShape_Calls: 0,
        DrawShape_LastShapenum: 0,
        DrawShape_LastX: 0,
        DrawShape_LastY: 0,
        DrawShape_LastWindow: 0,
        DrawShape_LastFlags: 0,
        DrawShape_TheaterAtCall: 0,
        DrawShape_FadingIsMap: 0,
        DrawShape_GhostIsMap: 0,
        DrawShape_ShapeNull: 0,
        BuildFrameCount_Calls: 0,
        BuildFrameCount_Return: 3,
        PoolAllocate_Calls: 0,
        PoolFree_Calls: 0,
        PoolFreeAll_Calls: 0,
        IsSelected_Return: 0,
        GetImageData_Null: 0,
        GetImageData_Value: 0,
        AsCoord_Calls: 0,
        AsCoord_Value: 0,
        IniClear_Calls: 0,
        IniClear_LastSection: [0; 16],
        IniPut_Calls: 0,
        IniPut_LastSection: [0; 16],
        IniPut_LastEntry: [0; 16],
        IniPut_LastTerrain: 0,
        IniPut_TerrainLog: [0; 32],
        IniPut_EntryLog: [[0; 16]; 32],
        TypePtr_Calls: 0,
    }
}

static mut RECORD: Record = record_default();
static mut GAME_ACTIVE: bool = true;
static mut DEBUG_MAP: bool = false;
static mut IS_THEATER_SHAPE: bool = false;
static mut FRAME: i32 = 1000; // cnc_long pin: long -> i32
static mut RULE: RuleStub = RuleStub { GrowthRate: 2 };
static mut SCEN: ScenStub = ScenStub { Theater: 0 };
static mut MAP: MapClass = MapClass {
    FadingLight: [0; 256],
    UnitShadow: [0; 256],
};
static mut TERRAINS: TerrainPool = TerrainPool {};
static mut TERRAIN_TYPES: TerrainTypeTable = TerrainTypeTable {};
static mut TYPE_TABLE: [TerrainTypeClass; 64] = [TerrainTypeClass {
    Type: 0,
    CenterBase: 0,
    Theater: 0,
    IsWaterBased: 0,
    IsImmune: 0,
    Armor: 0,
    MaxStrength: 0,
    ImageData: std::ptr::null(),
    RadarData: std::ptr::null(),
}; 64];
static mut CELLS: [CellClass; MAP_CELL_TOTAL as usize] = [CellClass {
    Flag: CellClass_FlagStruct {
        Occupy: CellClass_OccupyFlags { Monolith: false },
    },
}; MAP_CELL_TOTAL as usize];
static mut POOL_USED: [bool; 16] = [false; 16];
static mut POOL_PTRS: [*mut TerrainClass; 16] = [std::ptr::null_mut(); 16];
static mut OVERLAP_BUF: [i16; 32] = [0; 32];
static mut OCCUPY_BUF: [i16; 32] = [0; 32];
static mut IMAGE_BUF: [u8; 64] = [0; 64];
static mut RADAR_BUF: [u8; 128] = [0; 128];

#[repr(C)]
#[derive(Clone, Copy)]
struct IniEntry {
    Terrain: i32,
    Name: [c_char; 16],
}
static mut INI_ENTRIES: [IniEntry; 16] = [IniEntry {
    Terrain: 0,
    Name: [0; 16],
}; 16];
static mut INI_ENTRY_COUNT: i32 = 0;

fn rec_mut() -> &'static mut Record {
    unsafe { &mut *(&raw mut RECORD) }
}
fn rec_ref() -> &'static Record {
    unsafe { &*(&raw const RECORD) }
}

pub fn record_reset() {
    unsafe {
        (&raw mut RECORD).write(record_default());
        POOL_USED = [false; 16];
        INI_ENTRY_COUNT = 0;
        GAME_ACTIVE = true;
        DEBUG_MAP = false;
        IS_THEATER_SHAPE = false;
        FRAME = 1000;
        RULE.GrowthRate = 2;
        SCEN.Theater = 0;
    }
}

pub fn record_ptr() -> *const Record {
    &raw const RECORD
}

pub unsafe fn rec_frame() -> i32 {
    unsafe { *(&raw const FRAME) }
}
pub unsafe fn rec_debug_map() -> bool {
    unsafe { *(&raw const DEBUG_MAP) }
}
pub unsafe fn rec_game_active() -> bool {
    unsafe { *(&raw const GAME_ACTIVE) }
}
pub unsafe fn set_theater_shape(value: bool) {
    unsafe { IS_THEATER_SHAPE = value }
}
pub unsafe fn terrains_ptr() -> *mut TerrainPool {
    &raw mut TERRAINS
}
pub unsafe fn map_ptr() -> *mut MapClass {
    &raw mut MAP
}
pub unsafe fn terrain_types_ptr() -> *mut TerrainTypeTable {
    &raw mut TERRAIN_TYPES
}
pub unsafe fn rule_ptr() -> *mut RuleStub {
    &raw mut RULE
}
pub unsafe fn scen_ptr() -> *mut ScenStub {
    &raw mut SCEN
}

// -- pool -------------------------------------------------------------------

fn pool_slot(index: usize) -> *mut TerrainClass {
    unsafe {
        if (*(&raw const POOL_PTRS))[index].is_null() {
            let slot: *mut TerrainClass = Box::leak(Box::new(std::mem::zeroed()));
            (*(&raw mut POOL_PTRS))[index] = slot;
        }
        (*(&raw const POOL_PTRS))[index]
    }
}

pub unsafe fn rec_pool_id(ptr: *const TerrainClass) -> i32 {
    unsafe {
        for i in 0..16 {
            if (*(&raw const POOL_PTRS))[i] == ptr as *mut TerrainClass && !ptr.is_null() {
                return i as i32;
            }
        }
        -1
    }
}

pub unsafe fn rec_pool_allocate() -> *mut c_void {
    unsafe {
        rec_mut().PoolAllocate_Calls += 1;
        for i in 0..16 {
            if !(*(&raw const POOL_USED))[i] {
                (*(&raw mut POOL_USED))[i] = true;
                return pool_slot(i) as *mut c_void;
            }
        }
        std::ptr::null_mut()
    }
}

pub unsafe fn rec_pool_free(ptr: *mut TerrainClass) {
    unsafe {
        rec_mut().PoolFree_Calls += 1;
        let idx = rec_pool_id(ptr.cast_const());
        if idx >= 0 {
            (*(&raw mut POOL_USED))[idx as usize] = false;
        }
    }
}

pub unsafe fn rec_pool_free_all() {
    unsafe {
        rec_mut().PoolFreeAll_Calls += 1;
        POOL_USED = [false; 16];
    }
}

pub unsafe fn rec_pool_ptr(index: i32) -> *mut TerrainClass {
    unsafe {
        if index < 0 || index >= 16 {
            return std::ptr::null_mut();
        }
        if (*(&raw const POOL_USED))[index as usize] {
            (*(&raw const POOL_PTRS))[index as usize]
        } else {
            std::ptr::null_mut()
        }
    }
}

// -- object/map/cell recorders ----------------------------------------------

pub unsafe fn rec_object_mark(_mark: MarkType) -> bool {
    let r = rec_mut();
    r.ObjectMark_Calls += 1;
    r.ObjectMark_Return != 0
}
pub unsafe fn rec_object_limbo() -> bool {
    let r = rec_mut();
    r.ObjectLimbo_Calls += 1;
    r.ObjectLimbo_Return != 0
}
pub unsafe fn rec_object_unlimbo(coord: u32, dir: DirType) -> bool {
    let r = rec_mut();
    r.ObjectUnlimbo_Calls += 1;
    r.ObjectUnlimbo_LastCoord = coord;
    r.ObjectUnlimbo_LastDir = dir as i32;
    r.ObjectUnlimbo_Return != 0
}
pub unsafe fn rec_object_ai() {
    rec_mut().ObjectAI_Calls += 1;
}
pub unsafe fn rec_object_detach_all() {
    rec_mut().DetachAll_Calls += 1;
}
pub unsafe fn rec_object_take_damage(
    damage: *mut i32,
    distance: i32,
    warhead: WarheadType,
    source: *mut TechnoClass,
    forced: bool,
) -> ResultType {
    unsafe {
        let r = rec_mut();
        r.TakeDamage_Calls += 1;
        r.TakeDamage_LastDamageIn = *damage;
        r.TakeDamage_LastDistance = distance;
        r.TakeDamage_LastWarhead = warhead as i32;
        r.TakeDamage_LastForced = forced as i32;
        r.TakeDamage_SourceNull = source.is_null() as i32;
        *damage = r.TakeDamage_DamageOut;
        r.TakeDamage_Return as ResultType
    }
}
pub unsafe fn rec_get_image_data() -> *const c_void {
    unsafe {
        if (*(&raw const RECORD)).GetImageData_Null != 0 {
            std::ptr::null()
        } else {
            (&raw const IMAGE_BUF) as *const c_void
        }
    }
}
pub unsafe fn rec_is_selected() -> bool {
    rec_ref().IsSelected_Return != 0
}
pub unsafe fn rec_overlap_list() -> *const i16 {
    (&raw const OVERLAP_BUF) as *const i16
}
pub unsafe fn rec_occupy_list() -> *const i16 {
    (&raw const OCCUPY_BUF) as *const i16
}
pub unsafe fn rec_as_coord(_target: u32) -> u32 {
    let r = rec_mut();
    r.AsCoord_Calls += 1;
    r.AsCoord_Value
}
pub unsafe fn rec_map_cell(cell: i16) -> *mut CellClass {
    unsafe {
        let mut c = cell as i32;
        if c < 0 || c >= MAP_CELL_TOTAL as i32 {
            c = 0;
        }
        &raw mut (*(&raw mut CELLS))[c as usize]
    }
}
pub unsafe fn rec_map_pick_up(cell: i16, object: *mut ObjectClass) {
    let r = rec_mut();
    r.MapPickUp_Calls += 1;
    r.MapPickUp_LastCell = cell as i32;
    r.MapPickUp_LastId = if object.is_null() {
        -1
    } else {
        unsafe { (*object).ID }
    };
}
pub unsafe fn rec_map_place_down(cell: i16, object: *mut ObjectClass) {
    let r = rec_mut();
    r.MapPlaceDown_Calls += 1;
    r.MapPlaceDown_LastCell = cell as i32;
    r.MapPlaceDown_LastId = if object.is_null() {
        -1
    } else {
        unsafe { (*object).ID }
    };
}
pub unsafe fn rec_map_refresh_cells(cell: i16, list: *const i16) {
    let r = rec_mut();
    r.MapRefresh_Calls += 1;
    r.MapRefresh_LastCell = cell as i32;
    r.MapRefresh_FirstValue = if list.is_null() {
        -999
    } else {
        unsafe { *list as i32 }
    };
}
pub unsafe fn rec_map_zone_reset(flags: i32) {
    let r = rec_mut();
    r.MapZoneReset_Calls += 1;
    r.MapZoneReset_LastFlags = flags;
}
pub unsafe fn rec_cell_clear() -> bool {
    let r = rec_mut();
    r.CellClear_Calls += 1;
    r.CellClear_LastSpeed = -2;
    r.CellClear_Return != 0
}
pub unsafe fn rec_cell_clear_float(speed: SpeedType) -> bool {
    let r = rec_mut();
    r.CellClear_Calls += 1;
    r.CellClear_LastSpeed = speed as i32;
    r.CellClearFloat_Return != 0
}
pub unsafe fn rec_cell_spread(this: *mut CellClass, flag: bool) {
    let base = (&raw mut CELLS) as *mut CellClass;
    let idx = ((this as usize) - (base as usize)) / std::mem::size_of::<CellClass>();
    let r = rec_mut();
    r.CellSpread_Calls += 1;
    r.CellSpread_LastCell = idx as i32;
    r.CellSpread_LastFlag = flag as i32;
}
pub unsafe fn rec_type_ptr(index: i32) -> *const TerrainTypeClass {
    unsafe {
        rec_mut().TypePtr_Calls += 1;
        if index < 0 || index >= 64 {
            return std::ptr::null();
        }
        &raw const (*(&raw const TYPE_TABLE))[index as usize]
    }
}
pub unsafe fn rec_anim_construct(type_: i32, coord: u32, duration: i32) {
    let r = rec_mut();
    r.AnimCtor_Calls += 1;
    r.AnimCtor_LastType = type_;
    r.AnimCtor_LastCoord = coord;
    r.AnimCtor_LastDuration = duration;
}
pub unsafe fn rec_anim_attach(type_: i32) {
    let r = rec_mut();
    r.AnimAttach_Calls += 1;
    r.AnimAttach_LastType = type_;
}
pub unsafe fn rec_shorten_anims(_terrain: *mut TerrainClass) {
    rec_mut().ShortenAnims_Calls += 1;
}
pub unsafe fn rec_draw_shape(
    _object: *const TerrainClass,
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    window: WindowNumberType,
    flags: ShapeFlags_Type,
    fading: *const c_void,
    ghost: *const c_void,
) {
    unsafe {
        let r = rec_mut();
        r.DrawShape_Calls += 1;
        r.DrawShape_LastShapenum = shapenum;
        r.DrawShape_LastX = x;
        r.DrawShape_LastY = y;
        r.DrawShape_LastWindow = window as i32;
        r.DrawShape_LastFlags = flags as i32;
        r.DrawShape_TheaterAtCall = (*(&raw const IS_THEATER_SHAPE)) as i32;
        r.DrawShape_FadingIsMap =
            (fading == ((*(&raw const MAP)).FadingLight.as_ptr() as *const c_void)) as i32;
        r.DrawShape_GhostIsMap =
            (ghost == ((*(&raw const MAP)).UnitShadow.as_ptr() as *const c_void)) as i32;
        r.DrawShape_ShapeNull = shapefile.is_null() as i32;
    }
}
pub unsafe fn rec_build_frame_count(_ptr: *const c_void) -> u16 {
    let r = rec_mut();
    r.BuildFrameCount_Calls += 1;
    r.BuildFrameCount_Return as u16
}

// -- INI --------------------------------------------------------------------

fn copy_cstr(dst: &mut [c_char; 16], src: *const c_char) {
    if src.is_null() {
        *dst = [0; 16];
        return;
    }
    unsafe {
        let bytes = CStr::from_ptr(src).to_bytes();
        let n = bytes.len().min(15);
        for i in 0..16 {
            dst[i] = 0;
        }
        for i in 0..n {
            dst[i] = bytes[i] as c_char;
        }
    }
}

pub unsafe fn rec_ini_entry_count() -> i32 {
    unsafe { *(&raw const INI_ENTRY_COUNT) }
}
pub unsafe fn rec_ini_get_entry(index: i32) -> *const c_char {
    unsafe {
        if index < 0 || index >= *(&raw const INI_ENTRY_COUNT) {
            return c"".as_ptr();
        }
        (*(&raw const INI_ENTRIES))[index as usize].Name.as_ptr()
    }
}
pub unsafe fn rec_ini_get_terrain_type(entry: *const c_char, def: TerrainType) -> TerrainType {
    unsafe {
        let count = *(&raw const INI_ENTRY_COUNT);
        for i in 0..count {
            let e = &(*(&raw const INI_ENTRIES))[i as usize];
            if CStr::from_ptr(e.Name.as_ptr()) == CStr::from_ptr(entry) {
                return e.Terrain as TerrainType;
            }
        }
        def
    }
}
pub unsafe fn rec_ini_clear(section: *const c_char) {
    let r = rec_mut();
    r.IniClear_Calls += 1;
    copy_cstr(&mut r.IniClear_LastSection, section);
}
pub unsafe fn rec_ini_put(section: *const c_char, entry: *const c_char, type_: TerrainType) {
    let r = rec_mut();
    let slot = r.IniPut_Calls;
    if slot < 32 {
        r.IniPut_TerrainLog[slot as usize] = type_ as i32;
        copy_cstr(&mut r.IniPut_EntryLog[slot as usize], entry);
    }
    r.IniPut_Calls += 1;
    copy_cstr(&mut r.IniPut_LastSection, section);
    copy_cstr(&mut r.IniPut_LastEntry, entry);
    r.IniPut_LastTerrain = type_ as i32;
}

// -- fixture setters ----------------------------------------------------------

pub fn set_game_active(value: bool) {
    unsafe { GAME_ACTIVE = value }
}
pub fn set_debug_map(value: bool) {
    unsafe { DEBUG_MAP = value }
}
pub fn set_frame(value: i32) {
    unsafe { FRAME = value }
}
pub fn set_growth_rate(value: i32) {
    unsafe { RULE.GrowthRate = value }
}
pub fn set_theater(value: i32) {
    unsafe { SCEN.Theater = value }
}
pub fn set_type(
    index: usize,
    type_: TerrainType,
    center_base: u32,
    theater: i32,
    water: u32,
    immune: u32,
    armor: ArmorType,
    max_strength: u16,
) {
    unsafe {
        let t = &mut (*(&raw mut TYPE_TABLE))[index];
        t.Type = type_;
        t.CenterBase = center_base;
        t.Theater = theater;
        t.IsWaterBased = water;
        t.IsImmune = immune;
        t.Armor = armor;
        t.MaxStrength = max_strength;
        t.ImageData = (&raw const IMAGE_BUF) as *const c_void;
        t.RadarData = (&raw const RADAR_BUF) as *const c_void;
    }
}
pub fn set_image_null(value: i32) {
    rec_mut().GetImageData_Null = value;
}
pub fn set_radar_icon(width: u8, height: u8) {
    unsafe {
        RADAR_BUF = [0; 128];
        RADAR_BUF[0] = width;
        RADAR_BUF[1] = height;
        for i in 0..126 {
            RADAR_BUF[2 + i] = (i + 1) as u8;
        }
    }
}
pub fn set_cell_clear_return(value: i32) {
    rec_mut().CellClear_Return = value;
}
pub fn set_cell_clear_float_return(value: i32) {
    rec_mut().CellClearFloat_Return = value;
}
pub fn set_cell_monolith(cell: i16, value: bool) {
    unsafe { (*rec_map_cell(cell)).Flag.Occupy.Monolith = value }
}
pub fn get_cell_monolith(cell: i16) -> bool {
    unsafe { (*rec_map_cell(cell)).Flag.Occupy.Monolith }
}
pub fn set_overlap(index: usize, value: i16) {
    unsafe { (*(&raw mut OVERLAP_BUF))[index] = value }
}
pub fn set_occupy(index: usize, value: i16) {
    unsafe { (*(&raw mut OCCUPY_BUF))[index] = value }
}
pub fn set_object_mark_return(value: i32) {
    rec_mut().ObjectMark_Return = value;
}
pub fn set_object_limbo_return(value: i32) {
    rec_mut().ObjectLimbo_Return = value;
}
pub fn set_object_unlimbo_return(value: i32) {
    rec_mut().ObjectUnlimbo_Return = value;
}
pub fn set_take_damage_return(value: i32) {
    rec_mut().TakeDamage_Return = value;
}
pub fn set_take_damage_damage_out(value: i32) {
    rec_mut().TakeDamage_DamageOut = value;
}
pub fn set_build_frame_count_return(value: i32) {
    rec_mut().BuildFrameCount_Return = value;
}
pub fn set_is_selected_return(value: i32) {
    rec_mut().IsSelected_Return = value;
}
pub fn set_as_coord_value(value: u32) {
    rec_mut().AsCoord_Value = value;
}
pub fn set_ini_entry(index: usize, terrain: i32, name: &[u8]) {
    unsafe {
        let e = &mut (*(&raw mut INI_ENTRIES))[index];
        e.Terrain = terrain;
        e.Name = [0; 16];
        let n = name.len().min(15);
        for i in 0..n {
            e.Name[i] = name[i] as c_char;
        }
        if (index as i32) + 1 > INI_ENTRY_COUNT {
            INI_ENTRY_COUNT = (index as i32) + 1;
        }
    }
}
pub fn pool_used(index: usize) -> bool {
    unsafe { (*(&raw const POOL_USED))[index] }
}

// ---------------------------------------------------------------------------
// Safe wrapper
// ---------------------------------------------------------------------------

pub struct Terrain {
    ptr: *mut TerrainClass,
}

impl Terrain {
    pub fn new(type_: TerrainType, cell: i16) -> Self {
        unsafe {
            let ptr = TerrainClass::operator_new_1(std::mem::size_of::<TerrainClass>())
                as *mut TerrainClass;
            if !ptr.is_null() {
                TerrainClass::construct(ptr, type_, cell);
            }
            Terrain { ptr }
        }
    }

    pub fn ptr(&self) -> *mut TerrainClass {
        self.ptr
    }

    pub fn destroy(&mut self) {
        unsafe {
            if !self.ptr.is_null() {
                TerrainClass::destroy(self.ptr);
                TerrainClass::operator_delete(self.ptr as *mut c_void);
                self.ptr = std::ptr::null_mut();
            }
        }
    }

    pub fn set_coord(&mut self, coord: u32) {
        unsafe { (*self.ptr).Coord = coord }
    }
    pub fn set_strength(&mut self, strength: i16) {
        unsafe { (*self.ptr).Strength = strength }
    }
    pub fn set_height(&mut self, height: i32) {
        unsafe { (*self.ptr).Height = height }
    }
    pub fn set_is_active(&mut self, value: u32) {
        unsafe { (*self.ptr).IsActive = value }
    }
    pub fn set_is_in_limbo(&mut self, value: u32) {
        unsafe { (*self.ptr).IsInLimbo = value }
    }
    pub fn set_stage(&mut self, stage: u32) {
        unsafe { (*self.ptr).Stage = stage }
    }
    pub fn set_rate(&mut self, rate: i32) {
        unsafe { (*self.ptr).Rate = rate }
    }
    pub fn set_timer(&mut self, started: i32, delay: i32) {
        unsafe {
            (*self.ptr).TimerStarted = started;
            (*self.ptr).TimerDelay = delay;
        }
    }
    pub fn set_is_on_fire(&mut self, value: u32) {
        unsafe { (*self.ptr).IsOnFire = value }
    }
    pub fn set_is_crumbling(&mut self, value: u32) {
        unsafe { (*self.ptr).IsCrumbling = value }
    }

    pub fn get_id(&self) -> i32 {
        unsafe { (*self.ptr).ID }
    }
    pub fn get_coord(&self) -> u32 {
        unsafe { (*self.ptr).Coord }
    }
    pub fn get_strength(&self) -> i16 {
        unsafe { (*self.ptr).Strength }
    }
    pub fn get_is_active(&self) -> u32 {
        unsafe { (*self.ptr).IsActive }
    }
    pub fn get_is_in_limbo(&self) -> u32 {
        unsafe { (*self.ptr).IsInLimbo }
    }
    pub fn get_stage(&self) -> u32 {
        unsafe { (*self.ptr).Stage }
    }
    pub fn get_is_on_fire(&self) -> u32 {
        unsafe { (*self.ptr).IsOnFire }
    }
    pub fn get_is_crumbling(&self) -> u32 {
        unsafe { (*self.ptr).IsCrumbling }
    }
    pub fn class_type(&self) -> TerrainType {
        unsafe { TerrainClass::to_TerrainType(self.ptr.cast_const()) }
    }

    pub fn take_damage(
        &mut self,
        damage: &mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
        forced: bool,
    ) -> ResultType {
        unsafe {
            TerrainClass::Take_Damage(&mut *self.ptr, damage, distance, warhead, source, forced)
        }
    }
    pub fn mark(&mut self, mark: MarkType) -> bool {
        unsafe { TerrainClass::Mark(&mut *self.ptr, mark) }
    }
    pub fn draw_it(&self, x: i32, y: i32, window: WindowNumberType) {
        unsafe { TerrainClass::Draw_It(&*self.ptr, x, y, window) }
    }
    pub fn can_enter_cell(&self, cell: i16, facing: FacingType) -> MoveType {
        unsafe { TerrainClass::Can_Enter_Cell(&*self.ptr, cell, facing) }
    }
    pub fn catch_fire(&mut self) -> bool {
        unsafe { TerrainClass::Catch_Fire(&mut *self.ptr) }
    }
    pub fn fire_out(&mut self) {
        unsafe { TerrainClass::Fire_Out(&mut *self.ptr) }
    }
    pub fn ai(&mut self) {
        unsafe { TerrainClass::AI(&mut *self.ptr) }
    }
    pub fn unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        unsafe { TerrainClass::Unlimbo(&mut *self.ptr, coord, dir) }
    }
    pub fn limbo(&mut self) -> bool {
        unsafe { TerrainClass::Limbo(&mut *self.ptr) }
    }
    pub fn start_to_crumble(&mut self) {
        unsafe { TerrainClass::Start_To_Crumble(self.ptr) }
    }
    pub fn center_coord(&self) -> u32 {
        unsafe { TerrainClass::Center_Coord(&*self.ptr) }
    }
    pub fn sort_y(&self) -> u32 {
        unsafe { TerrainClass::Sort_Y(&*self.ptr) }
    }
    pub fn target_coord(&self) -> u32 {
        unsafe { TerrainClass::Target_Coord(&*self.ptr) }
    }
    pub fn radar_icon(&mut self, cell: i16) -> *mut u8 {
        unsafe { TerrainClass::Radar_Icon(self.ptr, cell) }
    }
}

pub type TerrainHandle = Terrain;

pub struct Ini {
    inner: CCINIClass,
}

impl Ini {
    pub fn new() -> Self {
        Ini {
            inner: unsafe { std::mem::zeroed() },
        }
    }
    pub fn read(&mut self) {
        unsafe { TerrainClass::Read_INI(&raw mut self.inner) }
    }
    pub fn write(&mut self) {
        unsafe { TerrainClass::Write_INI(&raw mut self.inner) }
    }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_create(type_: i8, cell: i16) -> *mut TerrainHandle {
    Box::into_raw(Box::new(Terrain::new(type_ as TerrainType, cell)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_destroy(terrain: *mut TerrainHandle) {
    if !terrain.is_null() {
        let mut boxed = Box::from_raw(terrain);
        boxed.destroy();
        drop(boxed);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_take_damage(
    terrain: *mut TerrainHandle,
    damage: *mut i32,
    distance: i32,
    warhead: i8,
    source_null: i32,
    forced: i32,
) -> u8 {
    let source = if source_null != 0 {
        std::ptr::null_mut()
    } else {
        &raw mut TECHNO_DUMMY
    };
    (*terrain).take_damage(
        &mut *damage,
        distance,
        warhead as WarheadType,
        source,
        forced != 0,
    )
}

static mut TECHNO_DUMMY: TechnoClass = TechnoClass {};

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_mark(terrain: *mut TerrainHandle, mark: u8) -> u32 {
    (*terrain).mark(mark) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_draw_it(
    terrain: *const TerrainHandle,
    x: i32,
    y: i32,
    window: u8,
) {
    (*terrain).draw_it(x, y, window)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_can_enter_cell(
    terrain: *const TerrainHandle,
    cell: i16,
    facing: i8,
) -> u8 {
    (*terrain).can_enter_cell(cell, facing as FacingType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_catch_fire(terrain: *mut TerrainHandle) -> u32 {
    (*terrain).catch_fire() as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_fire_out(terrain: *mut TerrainHandle) {
    (*terrain).fire_out()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_ai(terrain: *mut TerrainHandle) {
    (*terrain).ai()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_unlimbo(
    terrain: *mut TerrainHandle,
    coord: u32,
    dir: i32,
) -> u32 {
    (*terrain).unlimbo(coord, dir as DirType) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_limbo(terrain: *mut TerrainHandle) -> u32 {
    (*terrain).limbo() as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_start_to_crumble(terrain: *mut TerrainHandle) {
    (*terrain).start_to_crumble()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_center_coord(terrain: *const TerrainHandle) -> u32 {
    (*terrain).center_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_sort_y(terrain: *const TerrainHandle) -> u32 {
    (*terrain).sort_y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_target_coord(terrain: *const TerrainHandle) -> u32 {
    (*terrain).target_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_radar_icon(terrain: *mut TerrainHandle, cell: i16) -> *mut u8 {
    (*terrain).radar_icon(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_init() {
    TerrainClass::Init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_ini_create() -> *mut Ini {
    Box::into_raw(Box::new(Ini::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_ini_destroy(ini: *mut Ini) {
    if !ini.is_null() {
        drop(Box::from_raw(ini));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_read_ini(ini: *mut Ini) {
    (*ini).read()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_write_ini(ini: *mut Ini) {
    (*ini).write()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_coord(terrain: *mut TerrainHandle, coord: u32) {
    (*terrain).set_coord(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_strength(terrain: *mut TerrainHandle, strength: i16) {
    (*terrain).set_strength(strength)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_height(terrain: *mut TerrainHandle, height: i32) {
    (*terrain).set_height(height)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_is_active(terrain: *mut TerrainHandle, value: u32) {
    (*terrain).set_is_active(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_is_in_limbo(terrain: *mut TerrainHandle, value: u32) {
    (*terrain).set_is_in_limbo(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_stage(terrain: *mut TerrainHandle, stage: u32) {
    (*terrain).set_stage(stage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_rate(terrain: *mut TerrainHandle, rate: i32) {
    (*terrain).set_rate(rate)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_timer(
    terrain: *mut TerrainHandle,
    started: i32,
    delay: i32,
) {
    (*terrain).set_timer(started, delay)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_is_on_fire(terrain: *mut TerrainHandle, value: u32) {
    (*terrain).set_is_on_fire(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_set_is_crumbling(terrain: *mut TerrainHandle, value: u32) {
    (*terrain).set_is_crumbling(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_id(terrain: *const TerrainHandle) -> i32 {
    (*terrain).get_id()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_coord(terrain: *const TerrainHandle) -> u32 {
    (*terrain).get_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_strength(terrain: *const TerrainHandle) -> i16 {
    (*terrain).get_strength()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_is_active(terrain: *const TerrainHandle) -> u32 {
    (*terrain).get_is_active()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_is_in_limbo(terrain: *const TerrainHandle) -> u32 {
    (*terrain).get_is_in_limbo()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_stage(terrain: *const TerrainHandle) -> u32 {
    (*terrain).get_stage()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_is_on_fire(terrain: *const TerrainHandle) -> u32 {
    (*terrain).get_is_on_fire()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_is_crumbling(terrain: *const TerrainHandle) -> u32 {
    (*terrain).get_is_crumbling()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_terrain_get_class_type(terrain: *const TerrainHandle) -> i8 {
    (*terrain).class_type()
}

#[no_mangle]
pub extern "C" fn cnc_terrain_record_reset() {
    record_reset()
}

#[no_mangle]
pub extern "C" fn cnc_terrain_record_get() -> *const Record {
    record_ptr()
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_game_active(value: i32) {
    set_game_active(value != 0)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_debug_map(value: i32) {
    set_debug_map(value != 0)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_frame(value: i32) {
    set_frame(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_growth_rate(value: i32) {
    set_growth_rate(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_theater(value: i32) {
    set_theater(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_type(
    index: i32,
    type_: i8,
    center_base: u32,
    theater: i32,
    water: i32,
    immune: i32,
    armor: u8,
    max_strength: i32,
) {
    set_type(
        index as usize,
        type_ as TerrainType,
        center_base,
        theater,
        water as u32,
        immune as u32,
        armor,
        max_strength as u16,
    )
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_image_null(value: i32) {
    set_image_null(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_radar_icon(width: i32, height: i32) {
    set_radar_icon(width as u8, height as u8)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_cell_clear_return(value: i32) {
    set_cell_clear_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_cell_clear_float_return(value: i32) {
    set_cell_clear_float_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_cell_monolith(cell: i16, value: i32) {
    set_cell_monolith(cell, value != 0)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_get_cell_monolith(cell: i16) -> i32 {
    get_cell_monolith(cell) as i32
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_overlap(index: i32, value: i32) {
    set_overlap(index as usize, value as i16)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_occupy(index: i32, value: i32) {
    set_occupy(index as usize, value as i16)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_object_mark_return(value: i32) {
    set_object_mark_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_object_limbo_return(value: i32) {
    set_object_limbo_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_object_unlimbo_return(value: i32) {
    set_object_unlimbo_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_take_damage_return(value: i32) {
    set_take_damage_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_take_damage_damage_out(value: i32) {
    set_take_damage_damage_out(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_build_frame_count_return(value: i32) {
    set_build_frame_count_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_is_selected_return(value: i32) {
    set_is_selected_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_as_coord_value(value: u32) {
    set_as_coord_value(value)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_set_ini_entry(index: i32, terrain: i32, name: *const c_char) {
    let bytes = if name.is_null() {
        &[][..]
    } else {
        unsafe { CStr::from_ptr(name).to_bytes() }
    };
    set_ini_entry(index as usize, terrain, bytes)
}

#[no_mangle]
pub extern "C" fn cnc_terrain_pool_used(index: i32) -> i32 {
    pool_used(index as usize) as i32
}

#[no_mangle]
pub extern "C" fn cnc_terrain_struct_size() -> usize {
    std::mem::size_of::<TerrainClass>()
}
