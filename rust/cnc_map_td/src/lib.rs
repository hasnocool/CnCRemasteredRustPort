//! `MapClass` -- `TIBERIANDAWN/MAP.CPP`, translated.
//!
//! The TD map object: cell array allocation, sight radius scans over
//! the shipped `RadiusOffset` table, object place/pick-up and overlap
//! marking, tiberium Logic growth/spread scan, binary template file
//! I/O (`Read_Binary`/`Read_Binary_File`/`Write_Binary` over the
//! in-memory `CCFileClass` store), map validation/cleanup and the
//! editor one-time setup.
//!
//! The closure is carried by `cpp/extracted/map_td/mapstub.h`: the
//! shipped object model de-virtualised as recorders (fixed answers on
//! both sides of the differential harness), with `mapstub.cpp`
//! defining the globals, type tables and recorders; the same
//! recorders are mirrored below on the Rust side. Enum values are the
//! shipped TD `DEFINES.H` values (64x64 map, `TEMPLATE_NONE` 255,
//! `HOUSE_NONE` 7); `FacingType` is spelled as int constants in the
//! stub (TD MAP.CPP assigns `Random_Pick` ints straight into the
//! shipped enum -- an MSVC extension clang rejects).
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]
#![allow(deref_nullptr)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;
use std::ffi::{c_char, c_void};

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void {
    unsafe { malloc(size) }
}
pub unsafe fn free_unsafe(ptr: *mut c_void) {
    unsafe { free(ptr) }
}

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
    use crate::{
        free_unsafe, malloc_unsafe, Add_CRC, As_Target, As_Trigger, Detach_This_From_All,
        Get_Icon_Set_Map, GlyphX_Debug_Print, Is_Target_Trigger, On_Update_Map_Cell, Random_Pick,
        Shake_The_Screen,
    };
    include!("generated.rs");
}

pub use generated::*;

pub const RTTI_NONE: RTTIType = RTTIType_RTTI_NONE;
pub const LAYER_GROUND: LayerType = LayerType_LAYER_GROUND;
pub const ZONE_NONE: ZoneType = ZoneType_ZONE_NONE;
pub const TEMPLATE_NONE: TemplateType = TemplateType_TEMPLATE_NONE;
pub const OVERLAY_NONE: OverlayType = OverlayType_OVERLAY_NONE;
pub const SMUDGE_NONE: SmudgeType = SmudgeType_SMUDGE_NONE;
pub const HOUSE_NONE: HousesType = HousesType_HOUSE_NONE;
pub const LAND_CLEAR: LandType = LandType_LAND_CLEAR;
pub const LAND_NONE: LandType = LandType_LAND_NONE;
pub const GAME_NORMAL: GameType = GameType_GAME_NORMAL;
pub const THEATER_NONE: TheaterType = TheaterType_THEATER_NONE;
pub const MAP_TOTAL_REGIONS: usize = 324;
pub const MAP_CELL_TOTAL: i32 = 4096;
pub const MZONE_COUNT: MZoneType = MZoneType_MZONE_COUNT;
pub const REFRESH_EOL: i32 = 32767;
pub const TEMPLATE_BRIDGE1: TemplateType = TemplateType_TEMPLATE_BRIDGE1;
pub const TEMPLATE_BRIDGE1D: TemplateType = TemplateType_TEMPLATE_BRIDGE1D;
pub const TEMPLATE_BRIDGE2: TemplateType = TemplateType_TEMPLATE_BRIDGE2;
pub const TEMPLATE_BRIDGE2D: TemplateType = TemplateType_TEMPLATE_BRIDGE2D;
pub const TEMPLATE_BRIDGE3: TemplateType = TemplateType_TEMPLATE_BRIDGE3;
pub const TEMPLATE_BRIDGE3D: TemplateType = TemplateType_TEMPLATE_BRIDGE3D;
pub const TEMPLATE_BRIDGE4: TemplateType = TemplateType_TEMPLATE_BRIDGE4;
pub const TEMPLATE_BRIDGE4D: TemplateType = TemplateType_TEMPLATE_BRIDGE4D;
pub const TEMPLATE_COUNT: TemplateType = TemplateType_TEMPLATE_COUNT;
pub const SPEED_TRACK: SpeedType = SpeedType_SPEED_TRACK;
pub const MZONE_NORMAL: MZoneType = MZoneType_MZONE_NORMAL;
pub const MZONEF_NORMAL: i32 = 1;
pub const MZONEF_ALL: i32 = 15;

// ---------------------------------------------------------------------------
// Recorder state (mirrors mapstub.cpp).
// ---------------------------------------------------------------------------

static mut GSCREEN_ONE_TIME_COUNT: i32 = 0;
static mut GSCREEN_INIT_CLEAR_COUNT: i32 = 0;
static mut FLAG_REDRAW_COUNT: i32 = 0;
static mut FLAG_REDRAW_LAST: i32 = 0;
static mut MAP_CELL_COUNT: i32 = 0;
static mut MAP_CELL_CHECKSUM: i64 = 0;
static mut SHROUD_CELL_COUNT: i32 = 0;
static mut SHROUD_CELL_CHECKSUM: i64 = 0;
static mut JAM_CELL_COUNT: i32 = 0;
static mut JAM_CELL_CHECKSUM: i64 = 0;
static mut UNJAM_CELL_COUNT: i32 = 0;
static mut UNJAM_CELL_CHECKSUM: i64 = 0;
static mut CONSTRAINED_LOOK_COUNT: i32 = 0;
static mut CONSTRAINED_LOOK_CHECKSUM: i64 = 0;
static mut ANIM_CTOR_COUNT: i32 = 0;
static mut ANIM_CTOR_LAST_TYPE: i32 = 0;
static mut ANIM_CTOR_LAST_COORD: i64 = 0;
static mut TEMPLATE_CTOR_COUNT: i32 = 0;
static mut TEMPLATE_CTOR_CHECKSUM: i64 = 0;
static mut DETACH_ALL_COUNT: i32 = 0;
static mut DETACH_ALL_CHECKSUM: i64 = 0;
static mut SHAKE_COUNT: i32 = 0;
static mut SHAKE_LAST: i32 = 0;
static mut ON_UPDATE_COUNT: i32 = 0;
static mut ON_UPDATE_CHECKSUM: i64 = 0;
static mut RANDOM_INDEX: i32 = 0;
static mut RANDOM_VALUES: [i32; 1024] = [0; 1024];
static mut RANDOM_VALUE_COUNT: i32 = 0;
static mut IS_TARGET_TRIGGER_FLAG: i32 = 0;
static mut OVERLAY_CTOR_COUNT: i32 = 0;
static mut OVERLAY_CTOR_LAST_TYPE: i32 = 0;
static mut OVERLAY_CTOR_LAST_CELL: i64 = 0;
static mut GLYPHX_PRINT_COUNT: i32 = 0;
static mut GLYPHX_PRINT_HASH: u64 = 0;
static mut ICON_SET_MAP: [u8; 4096] = [0; 4096];

pub static mut TemplateTable: [TemplateTypeClass; 512] = [TemplateTypeClass {
    Width: 0,
    Height: 0,
    IsCrate: false,
}; 512];
pub static mut OverlayTable: [OverlayTypeClass; 64] = [OverlayTypeClass { IsCrate: false }; 64];
static mut TRIGGER_TABLE: [TriggerClass; 64] = [TriggerClass { Id: 0 }; 64];

fn house_table() -> &'static mut [HouseClass; 32] {
    static mut TABLE: *mut [HouseClass; 32] = std::ptr::null_mut();
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| unsafe {
        let boxed = Box::new(std::array::from_fn::<_, 32, _>(|_| {
            let mut h: HouseClass = std::mem::zeroed();
            HouseClass::construct(&raw mut h);
            h
        }));
        TABLE = Box::leak(boxed);
    });
    unsafe { &mut *TABLE }
}

unsafe fn house_id_of(house: *mut HouseClass) -> i32 {
    if house.is_null() {
        -1
    } else {
        (*house).Id
    }
}
unsafe fn house_mask(house: *mut HouseClass) -> u32 {
    let id = house_id_of(house);
    if id < 0 || id >= 31 {
        0
    } else {
        1u32 << id
    }
}
unsafe fn house_mask_type(house: HousesType) -> u32 {
    let id = house as i32 + 1;
    if id < 0 || id >= 31 {
        0
    } else {
        1u32 << id
    }
}

// ---------------------------------------------------------------------------
// Free recorder functions (mirrors mapstub.cpp).
// ---------------------------------------------------------------------------

pub unsafe fn Random_Pick(low: i32, high: i32) -> i32 {
    let mut value = low;
    if RANDOM_INDEX < RANDOM_VALUE_COUNT {
        value = RANDOM_VALUES[RANDOM_INDEX as usize];
        RANDOM_INDEX += 1;
    }
    if value < low {
        value = low;
    }
    if value > high {
        value = high;
    }
    value
}
pub unsafe fn As_Target(cell: i16) -> i64 {
    cell as i64
}
pub unsafe fn As_Trigger(target: i64) -> *mut TriggerClass {
    let mut idx = target % 64;
    if idx < 0 {
        idx += 64;
    }
    &raw mut TRIGGER_TABLE[idx as usize]
}
pub unsafe fn Detach_This_From_All(target: i64, _all: bool) {
    DETACH_ALL_COUNT += 1;
    DETACH_ALL_CHECKSUM = DETACH_ALL_CHECKSUM.wrapping_mul(31).wrapping_add(target);
}
pub unsafe fn Is_Target_Trigger(_target: i64) -> bool {
    IS_TARGET_TRIGGER_FLAG != 0
}
pub unsafe fn Shake_The_Screen(shakes: i32) {
    SHAKE_COUNT += 1;
    SHAKE_LAST = shakes;
}
pub unsafe fn On_Update_Map_Cell(cell_x: i32, cell_y: i32, template_type_name: *const c_char) {
    ON_UPDATE_COUNT += 1;
    ON_UPDATE_CHECKSUM = ON_UPDATE_CHECKSUM
        .wrapping_mul(31)
        .wrapping_add(cell_x as i64);
    ON_UPDATE_CHECKSUM = ON_UPDATE_CHECKSUM
        .wrapping_mul(31)
        .wrapping_add(cell_y as i64);
    if !template_type_name.is_null() {
        let mut p = template_type_name;
        while *p != 0 {
            ON_UPDATE_CHECKSUM = ON_UPDATE_CHECKSUM
                .wrapping_mul(31)
                .wrapping_add((*p as u8) as i64);
            p = p.add(1);
        }
    }
}
pub unsafe fn Get_Icon_Set_Map(_image_data: *const c_void) -> *mut u8 {
    ICON_SET_MAP.as_mut_ptr()
}
pub unsafe fn Add_CRC(crc: *mut u64, value: u64) {
    if crc.is_null() {
        return;
    }
    *crc = (*crc).wrapping_mul(31).wrapping_add(value).wrapping_add(1);
}
pub unsafe fn GlyphX_Debug_Print(text: *const c_char) {
    GLYPHX_PRINT_COUNT += 1;
    let mut h: u64 = 5381;
    if !text.is_null() {
        let mut p = text;
        while *p != 0 {
            h = h.wrapping_mul(33).wrapping_add((*p as u8) as u64);
            p = p.add(1);
        }
    }
    GLYPHX_PRINT_HASH = h;
}

#[derive(Clone, Copy)]
struct MemFile {
    Name: [u8; 64],
    Data: [u8; 32768],
    Len: i64,
    Used: bool,
}
const MEM_FILE_EMPTY: MemFile = MemFile {
    Name: [0; 64],
    Data: [0; 32768],
    Len: 0,
    Used: false,
};
static mut MEM_FILES: [MemFile; 16] = [MEM_FILE_EMPTY; 16];

unsafe fn mem_find_file(name: *const c_char, create: bool) -> *mut MemFile {
    let mut buf = [0u8; 64];
    let mut n = 0usize;
    if !name.is_null() {
        while n < 63 && *name.add(n) != 0 {
            buf[n] = *name.add(n) as u8;
            n += 1;
        }
    }
    for f in MEM_FILES.iter_mut() {
        if f.Used && f.Name == buf {
            return f;
        }
    }
    if !create {
        return std::ptr::null_mut();
    }
    for f in MEM_FILES.iter_mut() {
        if !f.Used {
            f.Used = true;
            f.Len = 0;
            f.Name = buf;
            return f;
        }
    }
    std::ptr::null_mut()
}
unsafe fn mem_file_put(name: *const c_char, data: *const u8, len: i32) {
    let f = mem_find_file(name, true);
    if f.is_null() {
        return;
    }
    let mut n = len;
    if n > 32768 {
        n = 32768;
    }
    if n > 0 {
        std::ptr::copy_nonoverlapping(data, (*f).Data.as_mut_ptr(), n as usize);
    }
    (*f).Len = n as i64;
}
unsafe fn mem_file_get(name: *const c_char, buf: *mut u8, cap: i32) -> i32 {
    let f = mem_find_file(name, false);
    if f.is_null() {
        return -1;
    }
    let mut n = (*f).Len;
    if n > cap as i64 {
        n = cap as i64;
    }
    if n > 0 {
        std::ptr::copy_nonoverlapping((*f).Data.as_ptr(), buf, n as usize);
    }
    (*f).Len as i32
}

impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, name: *const c_char) {
        (*this).Pos = 0;
        (*this).Mode = 0;
        let mut i = 0usize;
        while i < 63 && !name.is_null() && *name.add(i) != 0 {
            (*this).Name[i] = *name.add(i);
            i += 1;
        }
        (*this).Name[i] = 0;
    }
    pub unsafe fn Set_Name(this: *mut Self, name: *const c_char) {
        let mut i = 0usize;
        while i < 63 && !name.is_null() && *name.add(i) != 0 {
            (*this).Name[i] = *name.add(i);
            i += 1;
        }
        (*this).Name[i] = 0;
        (*this).Pos = 0;
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        !mem_find_file((*this).Name.as_ptr(), false).is_null()
    }
    pub unsafe fn Open(this: *mut Self, mode: FileMode) -> i32 {
        (*this).Mode = mode as i32;
        (*this).Pos = 0;
        if mode == FileMode_WRITE {
            let f = mem_find_file((*this).Name.as_ptr(), true);
            if f.is_null() {
                return 0;
            }
            (*f).Len = 0;
        }
        1
    }
    pub unsafe fn Read(this: *mut Self, buffer: *mut c_void, size: i32) -> i32 {
        let f = mem_find_file((*this).Name.as_ptr(), false);
        if f.is_null() || buffer.is_null() || size <= 0 {
            return 0;
        }
        let mut avail = (*f).Len - (*this).Pos;
        if avail < 0 {
            avail = 0;
        }
        let n = if (size as i64) < avail {
            size as i64
        } else {
            avail
        };
        std::ptr::copy_nonoverlapping(
            (*f).Data.as_ptr().add((*this).Pos as usize),
            buffer as *mut u8,
            n as usize,
        );
        (*this).Pos += n;
        n as i32
    }
    pub unsafe fn Write(this: *mut Self, buffer: *const c_void, size: i32) -> i32 {
        let f = mem_find_file((*this).Name.as_ptr(), true);
        if f.is_null() || buffer.is_null() || size <= 0 {
            return 0;
        }
        let mut n = size as i64;
        if (*this).Pos + n > 32768 {
            n = 32768 - (*this).Pos;
        }
        if n <= 0 {
            return 0;
        }
        std::ptr::copy_nonoverlapping(
            buffer as *const u8,
            (*f).Data.as_mut_ptr().add((*this).Pos as usize),
            n as usize,
        );
        (*this).Pos += n;
        if (*this).Pos > (*f).Len {
            (*f).Len = (*this).Pos;
        }
        n as i32
    }
    pub unsafe fn Close(this: *mut Self) {
        (*this).Pos = 0;
    }
}
impl OverlayClass {
    pub unsafe fn construct(_this: *mut Self, type_: i32, cell: i16) {
        OVERLAY_CTOR_COUNT += 1;
        OVERLAY_CTOR_LAST_TYPE = type_;
        OVERLAY_CTOR_LAST_CELL = cell as i64;
    }
}

// ---------------------------------------------------------------------------
// Foreign collaborator mirrors (mirrors mapstub.cpp).
// ---------------------------------------------------------------------------

impl Pipe {
    pub unsafe fn construct(this: *mut Self) {
        (*this).Length = 0;
        (*this).Buffer[0] = 0;
    }
    pub unsafe fn Put(this: *mut Self, source: *const c_void, size: i32) -> i32 {
        let mut size = size;
        if size < 0 {
            size = 0;
        }
        if (*this).Length + size > 65536 {
            size = 65536 - (*this).Length;
        }
        if size > 0 {
            std::ptr::copy_nonoverlapping(
                source as *const u8,
                (*this).Buffer.as_mut_ptr().add((*this).Length as usize),
                size as usize,
            );
        }
        (*this).Length += size;
        size
    }
}
impl Straw {
    pub unsafe fn construct(this: *mut Self) {
        (*this).Length = 0;
        (*this).Pos = 0;
        (*this).Buffer[0] = 0;
    }
    pub unsafe fn Get(this: *mut Self, dest: *mut c_void, size: i32) -> i32 {
        let avail = (*this).Length - (*this).Pos;
        let mut n = if size < avail { size } else { avail };
        if n < 0 {
            n = 0;
        }
        if n > 0 {
            std::ptr::copy_nonoverlapping(
                (*this).Buffer.as_ptr().add((*this).Pos as usize),
                dest as *mut u8,
                n as usize,
            );
        }
        (*this).Pos += n;
        n
    }
}
impl LCWPipe {
    pub unsafe fn construct(this: *mut Self, mode: i32) {
        (*this).Target = std::ptr::null_mut();
        (*this).Mode = mode;
    }
    pub unsafe fn Put_To(this: *mut Self, pipe: *mut Pipe) {
        (*this).Target = pipe;
    }
    pub unsafe fn Put(this: *mut Self, source: *const c_void, size: i32) -> i32 {
        if (*this).Target.is_null() {
            size
        } else {
            Pipe::Put((*this).Target, source, size)
        }
    }
}
impl LCWStraw {
    pub unsafe fn construct(this: *mut Self, mode: i32) {
        (*this).Source = std::ptr::null_mut();
        (*this).Mode = mode;
    }
    pub unsafe fn Get_From(this: *mut Self, straw: *mut Straw) {
        (*this).Source = straw;
    }
    pub unsafe fn Get(this: *mut Self, dest: *mut c_void, size: i32) -> i32 {
        if (*this).Source.is_null() {
            0
        } else {
            Straw::Get((*this).Source, dest, size)
        }
    }
}

impl ObjectClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).Next = std::ptr::null_mut();
        (*this).IsInLimbo = false;
        (*this).Coord = 0;
        (*this).Strength = 0;
        (*this).Height = 0;
        (*this).Id = 0;
        (*this).IsTechnoFlag = false;
        (*this).Rtti = RTTI_NONE;
        (*this).CenterCoord = 0;
        (*this).Layer = LAYER_GROUND;
        (*this).TargetValue = 0;
        (*this).IsActive = false;
        (*this).DamageTaken = 0;
        (*this).TakeDamageCount = 0;
        (*this).LookCount = 0;
        (*this).TypeObj.IsFootprint = false;
        for c in (*this).TypeObj.IniName.iter_mut() {
            *c = 0;
        }
        for i in 0..32 {
            (*this).OccupyList[i] = REFRESH_EOL as i16;
            (*this).OverlapList[i] = REFRESH_EOL as i16;
        }
        (*this).CloakedFlag = false;
    }
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        (*this).IsTechnoFlag
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        (*this).Rtti
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).CenterCoord
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        &raw const (*this).TypeObj
    }
    pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        (*this).OccupyList.as_ptr()
    }
    pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        (*this).OverlapList.as_ptr()
    }
    pub unsafe fn In_Which_Layer(this: *const Self) -> LayerType {
        (*this).Layer
    }
    pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: i32,
        _distance: i32,
        _warhead: WarheadType,
        _source: *mut c_void,
        _force: bool,
    ) {
        (*this).DamageTaken += damage;
        (*this).TakeDamageCount += 1;
    }
    pub unsafe fn Look(this: *mut Self) {
        (*this).LookCount += 1;
    }
    pub unsafe fn As_Target(this: *const Self) -> i64 {
        (*this).TargetValue
    }
}
impl TechnoClass {
    pub unsafe fn Is_Cloaked(this: *const Self, _house: *mut HouseClass) -> bool {
        (*this).CloakedFlag
    }
}
impl TemplateTypeClass {
    pub unsafe fn As_Reference(type_: TemplateType) -> *const Self {
        &raw const TemplateTable[(type_ as i32 & 511) as usize]
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        this as *const c_void
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(type_: OverlayType) -> *const Self {
        &raw const OverlayTable[((type_ as i32 + 1) & 63) as usize]
    }
}
impl TemplateTypeList {
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut TemplateTypeClass {
        let _ = this;
        &raw mut TemplateTable[(index & 511) as usize]
    }
}
impl AnimClass {
    pub unsafe fn construct(_this: *mut Self, type_: AnimType, coord: u32) {
        ANIM_CTOR_COUNT += 1;
        ANIM_CTOR_LAST_TYPE = type_ as i32;
        ANIM_CTOR_LAST_COORD = coord as i64;
    }
}
impl TemplateClass {
    pub unsafe fn construct(_this: *mut Self, type_: TemplateType, cell: i16) {
        TEMPLATE_CTOR_COUNT += 1;
        TEMPLATE_CTOR_CHECKSUM = TEMPLATE_CTOR_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(type_ as i64);
        TEMPLATE_CTOR_CHECKSUM = TEMPLATE_CTOR_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(cell as i64);
    }
}
impl HouseRegion {
    pub unsafe fn Threat_Value(this: *const Self) -> i32 {
        (*this).Threat
    }
}
impl HouseClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).IsPlayerControl = false;
        (*this).IsActive = false;
        (*this).IsDefeated = false;
        (*this).Center = 0;
        (*this).Id = 0;
        (*this).IsHuman = false;
        (*this).ZoneResult = ZONE_NONE;
        for i in 0..MAP_TOTAL_REGIONS {
            (*this).Regions[i].Threat = 0;
        }
    }
    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        let idx = house as i32;
        if idx < 0 || idx >= 32 {
            return std::ptr::null_mut();
        }
        &raw mut house_table()[idx as usize]
    }
    pub unsafe fn Which_Zone(this: *const Self, _cell: i16) -> ZoneType {
        (*this).ZoneResult
    }
}
impl CrateClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).Cell = -1;
        (*this).ExpiredFlag = false;
        (*this).CreateResult = false;
        (*this).RemoveResult = true;
        (*this).InitCount = 0;
        (*this).CreateCount = 0;
        (*this).RemoveCount = 0;
        (*this).LastCreateCell = -1;
    }
    pub unsafe fn Init(this: *mut Self) {
        (*this).Cell = -1;
        (*this).InitCount += 1;
    }
    pub unsafe fn Create_Crate(this: *mut Self, cell: i16) -> bool {
        (*this).CreateCount += 1;
        (*this).LastCreateCell = cell as i32;
        if (*this).CreateResult {
            (*this).Cell = cell;
        }
        (*this).CreateResult
    }
    pub unsafe fn Is_Here(this: *const Self, cell: i16) -> bool {
        CrateClass::Is_Valid(this) && cell == (*this).Cell
    }
    pub unsafe fn Remove_It(this: *mut Self) -> bool {
        (*this).RemoveCount += 1;
        if (*this).RemoveResult {
            (*this).Cell = -1;
        }
        (*this).RemoveResult
    }
    pub unsafe fn Is_Expired(this: *const Self) -> bool {
        CrateClass::Is_Valid(this) && (*this).ExpiredFlag
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        (*this).Cell != -1
    }
}
impl CellClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).ID = 0;
        for z in (*this).Zones.iter_mut() {
            *z = 0;
        }
        (*this).Jammed = 0;
        (*this).Trigger = std::ptr::null_mut();
        (*this).TType = TEMPLATE_NONE;
        (*this).TIcon = 0;
        (*this).Overlay = OVERLAY_NONE;
        (*this).OverlayData = 0;
        (*this).Smudge = SMUDGE_NONE;
        (*this).SmudgeData = 0;
        (*this).Owner = HOUSE_NONE;
        (*this).InfType = HOUSE_NONE;
        (*this).OccupierPtr = std::ptr::null_mut();
        for o in (*this).Overlapper.iter_mut() {
            *o = std::ptr::null_mut();
        }
        (*this).IsMappedByPlayerMask = 0;
        (*this).IsVisibleByPlayerMask = 0;
        (*this).Land = LAND_CLEAR;
        (*this).OverrideLand = LAND_NONE;
        (*this).CTFFlag = std::ptr::null_mut();
        (*this).IsFlagged = false;
        (*this).ClearToMove = 1;
        (*this).CanGrowFlag = 0;
        (*this).CanSpreadFlag = 0;
        (*this).TiberiumValue = 0;
        (*this).RecalcCount = 0;
        (*this).RedrawCount = 0;
        (*this).GrowCount = 0;
        (*this).SpreadCount = 0;
        (*this).OccupyDownCount = 0;
        (*this).OccupyUpCount = 0;
        (*this).OverlapDownCount = 0;
        (*this).OverlapUpCount = 0;
        for c in (*this).TemplateName.iter_mut() {
            *c = 0;
        }
        (*this).TemplateNameSet = 0;
        (*this).TemplateImageData = std::ptr::null_mut();
        (*this).HasTerrain = false;
        (*this).TerrainObj.Class = std::ptr::null_mut();
    }
    pub unsafe fn Is_Clear_To_Move_26(
        this: *const Self,
        _ignoreinfantry: bool,
        _ignorevehicles: bool,
    ) -> bool {
        (*this).ClearToMove != 0
    }
    pub unsafe fn Is_Generally_Clear(this: *const Self) -> bool {
        (*this).ClearToMove != 0
    }
    pub unsafe fn Cell_Terrain(this: *const Self) -> *mut TerrainClass {
        if (*this).HasTerrain {
            (&raw const (*this).TerrainObj) as *mut TerrainClass
        } else {
            std::ptr::null_mut()
        }
    }
    pub unsafe fn Cell_Object(this: *const Self) -> *mut ObjectClass {
        (*this).OccupierPtr
    }
    pub unsafe fn Adjacent_Cell(this: *const Self, dir: i32) -> *mut CellClass {
        const DX: [i32; 8] = [0, 1, 1, 1, 0, -1, -1, -1];
        const DY: [i32; 8] = [-1, -1, 0, 1, 1, 1, 0, -1];
        let d = dir as i32;
        if d < 0 || d > 7 {
            return std::ptr::null_mut();
        }
        let x = (((*this).ID as i32) & 0x3F) + DX[d as usize];
        let y = ((((*this).ID as i32) >> 6) & 0x3F) + DY[d as usize];
        if x < 0 || x >= 64 || y < 0 || y >= 64 {
            return std::ptr::null_mut();
        }
        let cell = ((x & 0x3F) | ((y & 0x3F) << 6)) as i16;
        VectorClass_CellClass_::operator_index_6(
            &raw mut *Map_get_mut() as *mut VectorClass_CellClass_,
            cell as i32,
        )
    }
    pub unsafe fn Land_Type(this: *const Self) -> LandType {
        if (*this).OverrideLand != LAND_NONE {
            (*this).OverrideLand
        } else {
            (*this).Land
        }
    }
    pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        (*this).OccupierPtr
    }
    pub unsafe fn Cell_Number(this: *const Self) -> i16 {
        (*this).ID
    }
    pub unsafe fn Occupy_Down(this: *mut Self, object: *mut ObjectClass) {
        (*this).OccupierPtr = object;
        (*this).OccupyDownCount += 1;
    }
    pub unsafe fn Occupy_Up(this: *mut Self, object: *mut ObjectClass) {
        (*this).OccupyUpCount += 1;
        if (*this).OccupierPtr == object {
            (*this).OccupierPtr = std::ptr::null_mut();
        }
    }
    pub unsafe fn Overlap_Down(this: *mut Self, object: *mut ObjectClass) {
        (*this).OverlapDownCount += 1;
        for slot in (*this).Overlapper.iter_mut() {
            if slot.is_null() {
                *slot = object;
                break;
            }
        }
    }
    pub unsafe fn Overlap_Up(this: *mut Self, object: *mut ObjectClass) {
        (*this).OverlapUpCount += 1;
        for slot in (*this).Overlapper.iter_mut() {
            if *slot == object {
                *slot = std::ptr::null_mut();
            }
        }
    }
    pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*this).RecalcCount += 1;
    }
    pub unsafe fn Redraw_Objects(this: *mut Self) {
        (*this).RedrawCount += 1;
    }
    pub unsafe fn Tiberium_Adjust(this: *mut Self, _pregame: bool) -> i64 {
        (*this).TiberiumValue as i64
    }
    pub unsafe fn Can_Tiberium_Grow(this: *const Self) -> bool {
        (*this).CanGrowFlag != 0
    }
    pub unsafe fn Can_Tiberium_Spread(this: *const Self) -> bool {
        (*this).CanSpreadFlag != 0
    }
    pub unsafe fn Grow_Tiberium(this: *mut Self) -> bool {
        (*this).GrowCount += 1;
        true
    }
    pub unsafe fn Spread_Tiberium(this: *mut Self, _forced: bool) -> bool {
        (*this).SpreadCount += 1;
        true
    }
    pub unsafe fn Is_Mapped_house(this: *const Self, house: *mut HouseClass) -> bool {
        ((*this).IsMappedByPlayerMask & house_mask(house)) != 0
    }
    pub unsafe fn Is_Mapped_type(this: *const Self, house: HousesType) -> bool {
        ((*this).IsMappedByPlayerMask & house_mask_type(house)) != 0
    }
    pub unsafe fn Is_Visible_house(this: *const Self, house: *mut HouseClass) -> bool {
        ((*this).IsVisibleByPlayerMask & house_mask(house)) != 0
    }
    pub unsafe fn Is_Visible_20(this: *const Self, house: HousesType) -> bool {
        ((*this).IsVisibleByPlayerMask & house_mask_type(house)) != 0
    }
    pub unsafe fn Set_Mapped(this: *mut Self, house: *mut HouseClass, set: bool) {
        let mask = house_mask(house);
        if set {
            (*this).IsMappedByPlayerMask |= mask;
        } else {
            (*this).IsMappedByPlayerMask &= !mask;
        }
    }
    pub unsafe fn Set_Mapped_type(this: *mut Self, house: HousesType, set: bool) {
        let mask = house_mask_type(house);
        if set {
            (*this).IsMappedByPlayerMask |= mask;
        } else {
            (*this).IsMappedByPlayerMask &= !mask;
        }
    }
    pub unsafe fn Set_Visible_type(this: *mut Self, house: HousesType, set: bool) {
        let mask = house_mask_type(house);
        if set {
            (*this).IsVisibleByPlayerMask |= mask;
        } else {
            (*this).IsVisibleByPlayerMask &= !mask;
        }
    }
    pub unsafe fn Set_Visible(this: *mut Self, house: *mut HouseClass, set: bool) {
        let mask = house_mask(house);
        if set {
            (*this).IsVisibleByPlayerMask |= mask;
        } else {
            (*this).IsVisibleByPlayerMask &= !mask;
        }
    }
    pub unsafe fn Get_Template_Info(
        this: *mut Self,
        template_name: *mut c_char,
        icon: *mut i32,
        image_data: *mut *mut c_void,
    ) -> bool {
        if (*this).TemplateNameSet == 0 {
            return false;
        }
        let mut i = 0usize;
        while i < 64 && (*this).TemplateName[i] != 0 {
            *template_name.add(i) = (*this).TemplateName[i];
            i += 1;
        }
        *template_name.add(i) = 0;
        *icon = (*this).TIcon as i32;
        *image_data = (*this).TemplateImageData;
        true
    }
}
impl GScreenClass {
    pub unsafe fn One_Time(_this: *mut Self) {
        GSCREEN_ONE_TIME_COUNT += 1;
    }
    pub unsafe fn Init_Clear(_this: *mut Self) {
        GSCREEN_INIT_CLEAR_COUNT += 1;
    }
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, complete: bool) {
        FLAG_REDRAW_COUNT += 1;
        FLAG_REDRAW_LAST = if complete { 1 } else { 0 };
    }
}
impl DisplayClass {
    pub unsafe fn Map_Cell(
        _this: *mut Self,
        cell: i16,
        house: *mut HouseClass,
        _check_radar_spied: bool,
        _and_for_allies: bool,
    ) -> bool {
        MAP_CELL_COUNT += 1;
        MAP_CELL_CHECKSUM = MAP_CELL_CHECKSUM.wrapping_mul(31).wrapping_add(cell as i64);
        MAP_CELL_CHECKSUM = MAP_CELL_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(house_id_of(house) as i64);
        true
    }
    pub unsafe fn Shroud_Cell(_this: *mut Self, cell: i16, house: *mut HouseClass) -> bool {
        SHROUD_CELL_COUNT += 1;
        SHROUD_CELL_CHECKSUM = SHROUD_CELL_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(cell as i64);
        SHROUD_CELL_CHECKSUM = SHROUD_CELL_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(house_id_of(house) as i64);
        true
    }
    pub unsafe fn Jam_Cell(_this: *mut Self, cell: i16, house: *mut HouseClass) -> bool {
        JAM_CELL_COUNT += 1;
        JAM_CELL_CHECKSUM = JAM_CELL_CHECKSUM.wrapping_mul(31).wrapping_add(cell as i64);
        JAM_CELL_CHECKSUM = JAM_CELL_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(house_id_of(house) as i64);
        true
    }
    pub unsafe fn UnJam_Cell(_this: *mut Self, cell: i16, house: *mut HouseClass) -> bool {
        UNJAM_CELL_COUNT += 1;
        UNJAM_CELL_CHECKSUM = UNJAM_CELL_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(cell as i64);
        UNJAM_CELL_CHECKSUM = UNJAM_CELL_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(house_id_of(house) as i64);
        true
    }
    pub unsafe fn Constrained_Look(
        _this: *mut Self,
        coord: u32,
        distance: u16,
        house: *mut HouseClass,
    ) {
        CONSTRAINED_LOOK_COUNT += 1;
        CONSTRAINED_LOOK_CHECKSUM = CONSTRAINED_LOOK_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(coord as i64);
        CONSTRAINED_LOOK_CHECKSUM = CONSTRAINED_LOOK_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(distance as i64);
        CONSTRAINED_LOOK_CHECKSUM = CONSTRAINED_LOOK_CHECKSUM
            .wrapping_mul(31)
            .wrapping_add(house_id_of(house) as i64);
    }
}

// ---------------------------------------------------------------------------
// Recorder reset / snapshot (mirrors stub_map_reset / stub_map_snapshot).
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_stub_reset() {
    GSCREEN_ONE_TIME_COUNT = 0;
    GSCREEN_INIT_CLEAR_COUNT = 0;
    FLAG_REDRAW_COUNT = 0;
    FLAG_REDRAW_LAST = 0;
    MAP_CELL_COUNT = 0;
    MAP_CELL_CHECKSUM = 0;
    SHROUD_CELL_COUNT = 0;
    SHROUD_CELL_CHECKSUM = 0;
    JAM_CELL_COUNT = 0;
    JAM_CELL_CHECKSUM = 0;
    UNJAM_CELL_COUNT = 0;
    UNJAM_CELL_CHECKSUM = 0;
    CONSTRAINED_LOOK_COUNT = 0;
    CONSTRAINED_LOOK_CHECKSUM = 0;
    ANIM_CTOR_COUNT = 0;
    ANIM_CTOR_LAST_TYPE = 0;
    ANIM_CTOR_LAST_COORD = 0;
    TEMPLATE_CTOR_COUNT = 0;
    TEMPLATE_CTOR_CHECKSUM = 0;
    DETACH_ALL_COUNT = 0;
    DETACH_ALL_CHECKSUM = 0;
    SHAKE_COUNT = 0;
    SHAKE_LAST = 0;
    ON_UPDATE_COUNT = 0;
    ON_UPDATE_CHECKSUM = 0;
    RANDOM_INDEX = 0;
    RANDOM_VALUE_COUNT = 0;
    IS_TARGET_TRIGGER_FLAG = 0;
    OVERLAY_CTOR_COUNT = 0;
    OVERLAY_CTOR_LAST_TYPE = 0;
    OVERLAY_CTOR_LAST_CELL = 0;
    GLYPHX_PRINT_COUNT = 0;
    GLYPHX_PRINT_HASH = 0;
    RANDOM_VALUES = [0; 1024];
    ICON_SET_MAP = [0; 4096];
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_stub_snapshot(out: *mut i64, len: i32) -> i32 {
    let values: [i64; 32] = [
        GSCREEN_ONE_TIME_COUNT as i64,
        GSCREEN_INIT_CLEAR_COUNT as i64,
        FLAG_REDRAW_COUNT as i64,
        FLAG_REDRAW_LAST as i64,
        MAP_CELL_COUNT as i64,
        MAP_CELL_CHECKSUM,
        SHROUD_CELL_COUNT as i64,
        SHROUD_CELL_CHECKSUM,
        JAM_CELL_COUNT as i64,
        JAM_CELL_CHECKSUM,
        UNJAM_CELL_COUNT as i64,
        UNJAM_CELL_CHECKSUM,
        CONSTRAINED_LOOK_COUNT as i64,
        CONSTRAINED_LOOK_CHECKSUM,
        ANIM_CTOR_COUNT as i64,
        ANIM_CTOR_LAST_TYPE as i64,
        ANIM_CTOR_LAST_COORD,
        TEMPLATE_CTOR_COUNT as i64,
        TEMPLATE_CTOR_CHECKSUM,
        DETACH_ALL_COUNT as i64,
        DETACH_ALL_CHECKSUM,
        SHAKE_COUNT as i64,
        SHAKE_LAST as i64,
        ON_UPDATE_COUNT as i64,
        ON_UPDATE_CHECKSUM,
        RANDOM_INDEX as i64,
        IS_TARGET_TRIGGER_FLAG as i64,
        OVERLAY_CTOR_COUNT as i64,
        OVERLAY_CTOR_LAST_TYPE as i64,
        OVERLAY_CTOR_LAST_CELL,
        GLYPHX_PRINT_COUNT as i64,
        GLYPHX_PRINT_HASH as i64,
    ];
    let n = if len < 32 { len } else { 32 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_stub_set_random(values: *const i32, count: i32) {
    RANDOM_INDEX = 0;
    RANDOM_VALUE_COUNT = if count > 1024 { 1024 } else { count };
    for i in 0..RANDOM_VALUE_COUNT {
        RANDOM_VALUES[i as usize] = *values.add(i as usize);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_stub_random_index() -> i32 {
    RANDOM_INDEX
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_stub_set_target_trigger(flag: i32) {
    IS_TARGET_TRIGGER_FLAG = flag;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_stub_set_icon_byte(index: i32, value: i32) {
    if index >= 0 && index < 4096 {
        ICON_SET_MAP[index as usize] = value as u8;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_house(index: i32) -> *mut HouseClass {
    if index < 0 || index >= 32 {
        return std::ptr::null_mut();
    }
    &raw mut house_table()[index as usize]
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_trigger_ptr(index: i32) -> *mut TriggerClass {
    let mut idx = (index as i64) % 64;
    if idx < 0 {
        idx += 64;
    }
    &raw mut TRIGGER_TABLE[idx as usize]
}

// ---------------------------------------------------------------------------
// C ABI over the global Map (mirrors the C++ harness driving ::Map).
// ---------------------------------------------------------------------------

unsafe fn map_global() -> *mut MouseClass {
    Map_get_mut()
}
unsafe fn map_as_map() -> *mut MapClass {
    map_global() as *mut MapClass
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_reset_global() {
    let m = map_global();
    if !(*m).Vector.is_null() {
        free_unsafe((*m).Vector as *mut c_void);
    }
    std::ptr::write_bytes(m as *mut u8, 0, std::mem::size_of::<MouseClass>());
    (*m).XSize = 64;
    (*m).YSize = 64;
    (*m).Size = 4096;
    (*m).PendingHouse = HOUSE_NONE;
    cnc_map_td_stub_reset();
    *Special_get_mut() = SpecialClass {
        IsCaptureTheFlag: false,
        IsTGrowth: false,
        IsTSpread: false,
        IsTFast: false,
    };
    *PlayerPtr_get_mut() = std::ptr::null_mut();
    *Frame_get_mut() = 0;
    *Debug_Force_Crash_get_mut() = false;
    *ShareAllyVisibility_get_mut() = false;
    *MPlayerTiberium_get_mut() = 0;
    *ScenarioInit_get_mut() = 0;
    *GameToPlay_get_mut() = GAME_NORMAL;
    (*Aircraft_get_mut()).ActiveCount = 0;
    {
        let ct = CellTriggers_get_mut();
        if !(*ct).Vector.is_null() {
            free_unsafe((*ct).Vector as *mut c_void);
        }
        std::ptr::write_bytes(
            &raw mut *ct as *mut u8,
            0,
            std::mem::size_of::<VectorClass_TriggerClass_ptr_>(),
        );
    }
    for t in TemplateTable.iter_mut() {
        *t = TemplateTypeClass {
            Width: 0,
            Height: 0,
            IsCrate: false,
        };
    }
    for t in OverlayTable.iter_mut() {
        *t = OverlayTypeClass { IsCrate: false };
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_one_time() {
    MapClass::One_Time(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_init_clear() {
    MapClass::Init_Clear(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_alloc_cells() {
    MapClass::Alloc_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_free_cells() {
    MapClass::Free_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_init_cells() {
    MapClass::Init_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_map_dimensions(x: i32, y: i32, w: i32, h: i32) {
    MapClass::Set_Map_Dimensions(map_as_map(), x, y, w, h)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_sight_from(
    house: *mut HouseClass,
    cell: i16,
    range: i32,
    incremental: bool,
) {
    MapClass::Sight_From(map_as_map(), house, cell, range, incremental)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_in_radar(cell: i16) -> i32 {
    if MapClass::In_Radar(map_as_map() as *const MapClass, cell) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_place_down(cell: i16, object: *mut ObjectClass) {
    MapClass::Place_Down(map_as_map(), cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_pick_up(cell: i16, object: *mut ObjectClass) {
    MapClass::Pick_Up(map_as_map(), cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_overlap_down(cell: i16, object: *mut ObjectClass) {
    MapClass::Overlap_Down(map_as_map(), cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_overlap_up(cell: i16, object: *mut ObjectClass) {
    MapClass::Overlap_Up(map_as_map(), cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_overpass() -> i64 {
    MapClass::Overpass(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_write_binary(root: *const c_char) -> i32 {
    if MapClass::Write_Binary(map_as_map(), root) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_read_binary(root: *const c_char, crc: *mut u64) -> i32 {
    if MapClass::Read_Binary(map_as_map(), root, crc) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_read_binary_file(fname: *const c_char, crc: *mut u64) -> i32 {
    if MapClass::Read_Binary_File(map_as_map(), fname, crc) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_logic() {
    MapClass::Logic(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_region(cell: i16) -> i32 {
    MapClass::Cell_Region(map_as_map(), cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_threat(cell: i16, house: HousesType) -> i32 {
    MapClass::Cell_Threat(map_as_map(), cell, house)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_place_random_crate() -> i32 {
    if MapClass::Place_Random_Crate(map_as_map()) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_validate() -> i32 {
    MapClass::Validate(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_close_object(coord: u32) -> *mut ObjectClass {
    MapClass::Close_Object(map_as_map() as *const MapClass, coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_nearby_location(cell: i16) -> i32 {
    MapClass::Nearby_Location(map_as_map() as *const MapClass, cell) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_one_time_editor() {
    MapClass::One_Time_Editor(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_distance(cell1: i16, cell2: i16) -> i32 {
    MapClass::Cell_Distance(map_as_map(), cell1, cell2)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_clean() {
    MapClass::Clean(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_file_put(name: *const c_char, data: *const u8, len: i32) {
    mem_file_put(name, data, len);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_file_get(name: *const c_char, buf: *mut u8, cap: i32) -> i32 {
    mem_file_get(name, buf, cap)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_file_clear_all() {
    for f in MEM_FILES.iter_mut() {
        f.Used = false;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_file_exists(name: *const c_char) -> i32 {
    if mem_find_file(name, false).is_null() {
        0
    } else {
        1
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_logic_on_global() {
    MapClass::Logic(map_as_map())
}

// --- global field setters ---------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_special(
    is_ctf: i32,
    is_tgrowth: i32,
    is_tspread: i32,
    is_tfast: i32,
) {
    let s = Special_get_mut();
    (*s).IsCaptureTheFlag = is_ctf != 0;
    (*s).IsTGrowth = is_tgrowth != 0;
    (*s).IsTSpread = is_tspread != 0;
    (*s).IsTFast = is_tfast != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_share_ally_visibility(value: i32) {
    *ShareAllyVisibility_get_mut() = value != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_mplayer_tiberium(value: i32) {
    *MPlayerTiberium_get_mut() = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_scenario_init(value: i32) {
    *ScenarioInit_get_mut() = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_game_to_play(value: i32) {
    *GameToPlay_get_mut() = value as GameType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_scenario_init() -> i32 {
    *ScenarioInit_get_mut()
}
pub unsafe extern "C" fn cnc_map_td_game_to_play() -> i32 {
    *GameToPlay_get_mut() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_player_ptr(house: *mut HouseClass) {
    *PlayerPtr_get_mut() = house;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_frame(value: i64) {
    *Frame_get_mut() = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_template(
    type_id: i32,
    width: i32,
    height: i32,
    is_crate: i32,
) {
    let t = &mut TemplateTable[(type_id & 511) as usize];
    t.Width = width;
    t.Height = height;
    t.IsCrate = is_crate != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_overlay(type_id: i32, is_crate: i32) {
    OverlayTable[((type_id + 1) & 63) as usize].IsCrate = is_crate != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_aircraft_add(aircraft: *mut AircraftClass) -> i32 {
    let list = Aircraft_get_mut();
    if (*list).ActiveCount >= 64 {
        return -1;
    }
    let idx = (*list).ActiveCount;
    (*list).Items[idx as usize] = aircraft;
    (*list).ActiveCount += 1;
    idx
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_aircraft_clear() {
    (*Aircraft_get_mut()).ActiveCount = 0;
}

// --- house setters ------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_house(
    house: *mut HouseClass,
    is_player_control: i32,
    is_active: i32,
    is_defeated: i32,
    center: u32,
    id: i32,
    is_human: i32,
    zone_result: i32,
) {
    (*house).IsPlayerControl = is_player_control != 0;
    (*house).IsActive = is_active != 0;
    (*house).IsDefeated = is_defeated != 0;
    (*house).Center = center;
    (*house).Id = id;
    (*house).IsHuman = is_human != 0;
    (*house).ZoneResult = zone_result as ZoneType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_set_house_threat(
    house: *mut HouseClass,
    region: i32,
    threat: i32,
) {
    if region >= 0 && region < MAP_TOTAL_REGIONS as i32 {
        (*house).Regions[region as usize].Threat = threat;
    }
}

// --- object construction / setters -------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_new_object() -> *mut ObjectClass {
    let boxed = Box::new(std::mem::zeroed::<ObjectClass>());
    let ptr = Box::leak(boxed);
    ObjectClass::construct(ptr);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_new_techno() -> *mut TechnoClass {
    let boxed = Box::new(std::mem::zeroed::<TechnoClass>());
    let ptr = Box::leak(boxed);
    ObjectClass::construct(ptr as *mut TechnoClass as *mut ObjectClass);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_new_aircraft() -> *mut AircraftClass {
    let boxed = Box::new(std::mem::zeroed::<AircraftClass>());
    let ptr = Box::leak(boxed);
    ObjectClass::construct(ptr as *mut AircraftClass as *mut ObjectClass);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_object_set(obj: *mut ObjectClass, field: i32, value: i64) {
    match field {
        0 => (*obj).Next = value as *mut ObjectClass,
        1 => (*obj).IsInLimbo = value != 0,
        2 => (*obj).Coord = value as u32,
        3 => (*obj).Strength = value as i32,
        4 => (*obj).Height = value as i32,
        5 => (*obj).Id = value as i32,
        6 => (*obj).IsTechnoFlag = value != 0,
        7 => (*obj).Rtti = value as RTTIType,
        8 => (*obj).CenterCoord = value as u32,
        9 => (*obj).Layer = value as LayerType,
        10 => (*obj).TargetValue = value,
        11 => (*obj).IsActive = value != 0,
        12 => (*obj).CloakedFlag = value != 0,
        13 => (*obj).TypeObj.IsFootprint = value != 0,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_object_set_list(
    obj: *mut ObjectClass,
    which: i32,
    index: i32,
    value: i32,
) {
    if index < 0 || index >= 32 {
        return;
    }
    if which == 0 {
        (*obj).OccupyList[index as usize] = value as i16;
    } else {
        (*obj).OverlapList[index as usize] = value as i16;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_techno_set_house(
    techno: *mut TechnoClass,
    house: *mut HouseClass,
) {
    (*techno).House = house;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_object_get(obj: *mut ObjectClass, field: i32) -> i64 {
    match field {
        5 => (*obj).Id as i64,
        17 => (*obj).DamageTaken as i64,
        18 => (*obj).TakeDamageCount as i64,
        19 => (*obj).LookCount as i64,
        _ => 0,
    }
}

// --- cell accessors -----------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_ptr(cell: i16) -> *mut CellClass {
    VectorClass_CellClass_::operator_index_6(
        map_as_map() as *mut VectorClass_CellClass_,
        cell as i32,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_set(cell: i16, field: i32, value: i64) {
    let c = VectorClass_CellClass_::operator_index_6(
        map_as_map() as *mut VectorClass_CellClass_,
        cell as i32,
    );
    match field {
        0 => (*c).ID = value as i16,
        1 => (*c).TType = value as TemplateType,
        2 => (*c).TIcon = value as u8,
        3 => (*c).Overlay = value as OverlayType,
        4 => (*c).OverlayData = value as u8,
        5 => (*c).Smudge = value as SmudgeType,
        6 => (*c).SmudgeData = value as u8,
        7 => (*c).Owner = value as HousesType,
        8 => (*c).InfType = value as HousesType,
        9 => (*c).Land = value as LandType,
        10 => (*c).OverrideLand = value as LandType,
        11 => (*c).IsFlagged = value != 0,
        12 => (*c).ClearToMove = value as i32,
        13 => (*c).CanGrowFlag = value as i32,
        14 => (*c).CanSpreadFlag = value as i32,
        15 => (*c).TiberiumValue = value as i32,
        16 => (*c).IsMappedByPlayerMask = value as u32,
        17 => (*c).IsVisibleByPlayerMask = value as u32,
        18 => (*c).Jammed = value as u16,
        19 => (*c).HasTerrain = value != 0,
        20 => {
            if (*c).TerrainObj.Class.is_null() {
                let boxed = Box::new(std::mem::zeroed::<TerrainTypeClass>());
                (*c).TerrainObj.Class = Box::leak(boxed);
            }
            (*(*c).TerrainObj.Class).IsTiberiumSpawn = value != 0;
        }
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_set_zone(cell: i16, index: i32, value: i32) {
    let c = VectorClass_CellClass_::operator_index_6(
        map_as_map() as *mut VectorClass_CellClass_,
        cell as i32,
    );
    if index >= 0 && index < MZONE_COUNT as i32 {
        (*c).Zones[index as usize] = value as u8;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_set_occupier(cell: i16, obj: *mut ObjectClass) {
    let c = VectorClass_CellClass_::operator_index_6(
        map_as_map() as *mut VectorClass_CellClass_,
        cell as i32,
    );
    (*c).OccupierPtr = obj;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_set_overlapper(
    cell: i16,
    index: i32,
    obj: *mut ObjectClass,
) {
    let c = VectorClass_CellClass_::operator_index_6(
        map_as_map() as *mut VectorClass_CellClass_,
        cell as i32,
    );
    if index >= 0 && index < 6 {
        (*c).Overlapper[index as usize] = obj;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_set_trigger(cell: i16, trigger: *mut TriggerClass) {
    let c = VectorClass_CellClass_::operator_index_6(
        map_as_map() as *mut VectorClass_CellClass_,
        cell as i32,
    );
    (*c).Trigger = trigger;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_set_template_name(
    cell: i16,
    name: *const c_char,
    image_data: usize,
) {
    let c = VectorClass_CellClass_::operator_index_6(
        map_as_map() as *mut VectorClass_CellClass_,
        cell as i32,
    );
    let mut i = 0usize;
    if !name.is_null() {
        while i < 63 && *name.add(i) != 0 {
            (*c).TemplateName[i] = *name.add(i);
            i += 1;
        }
    }
    (*c).TemplateName[i] = 0;
    (*c).TemplateNameSet = 1;
    (*c).TemplateImageData = image_data as *mut c_void;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_cell_snapshot(cell: i16, out: *mut i64, len: i32) -> i32 {
    let c = VectorClass_CellClass_::operator_index_6(
        map_as_map() as *mut VectorClass_CellClass_,
        cell as i32,
    );
    let occupier_id = if (*c).OccupierPtr.is_null() {
        -1
    } else {
        (*(*c).OccupierPtr).Id as i64
    };
    let mut values = [0i64; 42];
    values[0] = (*c).ID as i64;
    values[1] = (*c).TType as i64;
    values[2] = (*c).TIcon as i64;
    values[3] = (*c).Overlay as i64;
    values[4] = (*c).OverlayData as i64;
    values[5] = (*c).Smudge as i64;
    values[6] = (*c).SmudgeData as i64;
    values[7] = (*c).Owner as i64;
    values[8] = (*c).InfType as i64;
    values[9] = (*c).Land as i64;
    values[10] = (*c).OverrideLand as i64;
    values[11] = if (*c).IsFlagged { 1 } else { 0 };
    values[12] = occupier_id;
    for i in 0..6 {
        let o = (*c).Overlapper[i];
        values[13 + i] = if o.is_null() { -1 } else { (*o).Id as i64 };
    }
    values[19] = (*c).IsMappedByPlayerMask as i64;
    values[20] = (*c).IsVisibleByPlayerMask as i64;
    values[21] = (*c).ClearToMove as i64;
    values[22] = (*c).CanGrowFlag as i64;
    values[23] = (*c).CanSpreadFlag as i64;
    values[24] = (*c).TiberiumValue as i64;
    values[25] = (*c).RecalcCount as i64;
    values[26] = (*c).RedrawCount as i64;
    values[27] = (*c).GrowCount as i64;
    values[28] = (*c).SpreadCount as i64;
    values[29] = (*c).OccupyDownCount as i64;
    values[30] = (*c).OccupyUpCount as i64;
    values[31] = (*c).OverlapDownCount as i64;
    values[32] = (*c).OverlapUpCount as i64;
    values[33] = (*c).Jammed as i64;
    for i in 0..4 {
        values[34 + i] = (*c).Zones[i] as i64;
    }
    values[38] = if (*c).Trigger.is_null() {
        -1
    } else {
        (*(*c).Trigger).Id as i64
    };
    values[39] = (*c).TemplateNameSet as i64;
    values[40] = if (*c).HasTerrain { 1 } else { 0 };
    values[41] = if (*c).TerrainObj.Class.is_null() {
        -1
    } else if (*(*c).TerrainObj.Class).IsTiberiumSpawn {
        1
    } else {
        0
    };
    let n = if len < 42 { len } else { 42 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_snapshot(out: *mut i64, len: i32) -> i32 {
    let m = map_as_map();
    let values: [i64; 16] = [
        (*m).MapCellX as i64,
        (*m).MapCellY as i64,
        (*m).MapCellWidth as i64,
        (*m).MapCellHeight as i64,
        (*m).XSize as i64,
        (*m).YSize as i64,
        (*m).Size as i64,
        (*m).TotalValue,
        (*m).TiberiumScan as i64,
        (*m).TiberiumGrowthCount as i64,
        (*m).TiberiumSpreadCount as i64,
        (*m).IsForwardScan as i64,
        (*m).TiberiumGrowth[0] as i64,
        (*m).TiberiumSpread[0] as i64,
        (*m).VectorMax as i64,
        (*m).IsAllocated as i64,
    ];
    let n = if len < 16 { len } else { 16 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}

// --- pipe / straw ---------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_new_pipe() -> *mut Pipe {
    let ptr = Box::leak(Box::new(std::mem::zeroed::<Pipe>()));
    Pipe::construct(ptr);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_new_straw() -> *mut Straw {
    let ptr = Box::leak(Box::new(std::mem::zeroed::<Straw>()));
    Straw::construct(ptr);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_pipe_len(pipe: *mut Pipe) -> i32 {
    (*pipe).Length
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_pipe_bytes(pipe: *mut Pipe, out: *mut u8, len: i32) -> i32 {
    let n = if len < (*pipe).Length {
        len
    } else {
        (*pipe).Length
    };
    std::ptr::copy_nonoverlapping((*pipe).Buffer.as_ptr(), out, n as usize);
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_straw_load(straw: *mut Straw, data: *const u8, len: i32) {
    let mut n = len;
    if n > 65536 {
        n = 65536;
    }
    if n > 0 {
        std::ptr::copy_nonoverlapping(data, (*straw).Buffer.as_mut_ptr(), n as usize);
    }
    (*straw).Length = n;
    (*straw).Pos = 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_straw_pos(straw: *mut Straw) -> i32 {
    (*straw).Pos
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_aircraft_count() -> i32 {
    (*Aircraft_get_mut()).ActiveCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_map_td_trigger_set_id(index: i32, id: i32) {
    let mut idx = (index as i64) % 64;
    if idx < 0 {
        idx += 64;
    }
    TRIGGER_TABLE[idx as usize].Id = id;
}
