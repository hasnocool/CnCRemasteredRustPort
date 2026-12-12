//! Save/load pointer coding for the TD map chain --
//! `TIBERIANDAWN/IOMAP.CPP`, translated.
//!
//! `CellClass::Should_Save/Load/Save/Code_Pointers/Decode_Pointers`,
//! `MouseClass::Load/Save` (theater-first stream format over the cell
//! array), and the pointer-coding chains from `GScreenClass` through
//! `MapClass`/`DisplayClass`/`RadarClass`/`PowerClass`/`SidebarClass`/
//! `TabClass`/`HelpClass`/`ScrollClass`.
//!
//! The closure is carried by `cpp/extracted/iomap_td/iomapstub.h`: the
//! cell occupier/overlapper/trigger recorders, the
//! `As_Object`/`As_Trigger` target tables, the theater type `Init`
//! recorders, the `Alloc_Cells`/`Free_Cells`/`Init_Cells` recorders
//! (shipped bodies from `MAP.CPP` over the stub vector), and the
//! `FileClass` byte store behind `Read_Object`/`Write_Object`.
//! `iomapstub.cpp` defines them for the C++ harness; the same
//! recorders are mirrored below. The TD map is 64x64 cells.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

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
        free_unsafe, malloc_unsafe, As_Object, As_Trigger, GlyphX_Debug_Print, Read_Object,
        Reset_Theater_Shapes, Write_Object,
    };
    include!("generated.rs");
}

pub use generated::*;

pub const THEATER_NONE: TheaterType = TheaterType_THEATER_NONE;
pub const THEATER_DESERT: TheaterType = TheaterType_THEATER_DESERT;
pub const THEATER_JUNGLE: TheaterType = TheaterType_THEATER_JUNGLE;
pub const THEATER_TEMPERATE: TheaterType = TheaterType_THEATER_TEMPERATE;
pub const THEATER_WINTER: TheaterType = TheaterType_THEATER_WINTER;
pub const REFRESH_EOL: i32 = 32767;
pub const MAP_CELL_TOTAL: i32 = 4096;

// ---------------------------------------------------------------------------
// Recorder state (mirrors iomapstub.cpp).
// ---------------------------------------------------------------------------

static mut FREE_CELLS_COUNT: i32 = 0;
static mut ALLOC_CELLS_COUNT: i32 = 0;
static mut INIT_CELLS_COUNT: i32 = 0;
static mut INIT_THEATER_COUNT: i32 = 0;
static mut INIT_THEATER_LAST: i32 = 0;
static mut RESET_SHAPES_COUNT: i32 = 0;
static mut AS_OBJECT_COUNT: i32 = 0;
static mut AS_OBJECT_CHECKSUM: i64 = 0;
static mut AS_TRIGGER_COUNT: i32 = 0;
static mut AS_TRIGGER_CHECKSUM: i64 = 0;
static mut READ_OBJECT_COUNT: i32 = 0;
static mut WRITE_OBJECT_COUNT: i32 = 0;
static mut TYPE_INIT_COUNTS: [i32; 10] = [0; 10];
static mut TYPE_INIT_LASTS: [i32; 10] = [0; 10];
static mut OBJECT_TABLE: [ObjectClass; 64] = [ObjectClass {
    IsActive: false,
    TargetValue: 0,
    Id: 0,
}; 64];
static mut CURSOR_BUF: [i16; 256] = [0; 256];
static mut TRIGGER_TABLE: [TriggerClass; 64] = [TriggerClass { TargetValue: 0 }; 64];
static mut CELL_TRIGGER_TABLE: [*mut TriggerClass; 4096] = [std::ptr::null_mut(); 4096];

pub unsafe fn As_Object(target: i32, _check_active: bool) -> *mut ObjectClass {
    AS_OBJECT_COUNT += 1;
    AS_OBJECT_CHECKSUM = AS_OBJECT_CHECKSUM
        .wrapping_mul(31)
        .wrapping_add(target as i64);
    let mut idx = target % 64;
    if idx < 0 {
        idx += 64;
    }
    &raw mut OBJECT_TABLE[idx as usize]
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_trigger(index: i32) -> *mut TriggerClass {
    let mut idx = (index as i64) % 64;
    if idx < 0 {
        idx += 64;
    }
    &raw mut TRIGGER_TABLE[idx as usize]
}
pub unsafe fn Reset_Theater_Shapes() {
    RESET_SHAPES_COUNT += 1;
}
pub unsafe fn As_Trigger(target: i32, _check_active: bool) -> *mut TriggerClass {
    AS_TRIGGER_COUNT += 1;
    AS_TRIGGER_CHECKSUM = AS_TRIGGER_CHECKSUM
        .wrapping_mul(31)
        .wrapping_add(target as i64);
    let mut idx = target % 64;
    if idx < 0 {
        idx += 64;
    }
    &raw mut TRIGGER_TABLE[idx as usize]
}
pub unsafe fn Read_Object(
    obj: *mut c_void,
    size: i32,
    file: *mut FileClass,
    _unused: bool,
) -> bool {
    READ_OBJECT_COUNT += 1;
    FileClass::Read(file, obj, size) == size
}
pub unsafe fn Write_Object(obj: *const c_void, size: i32, file: *mut FileClass) -> bool {
    WRITE_OBJECT_COUNT += 1;
    FileClass::Write(file, obj, size) == size
}
pub unsafe fn GlyphX_Debug_Print(_text: *const c_char) {}

// ---------------------------------------------------------------------------
// Foreign collaborator mirrors (mirrors iomapstub.cpp).
// ---------------------------------------------------------------------------

impl FileClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).Length = 0;
        (*this).Pos = 0;
        (*this).Buffer[0] = 0;
    }
    pub unsafe fn Read(this: *mut Self, dest: *mut c_void, size: i32) -> i32 {
        let mut size = size;
        if size < 0 {
            size = 0;
        }
        let avail = (*this).Length - (*this).Pos;
        let mut n = if size < avail { size } else { avail };
        if n < 0 {
            n = 0;
        }
        if n > 0 && !dest.is_null() {
            std::ptr::copy_nonoverlapping(
                (*this).Buffer.as_ptr().add((*this).Pos as usize),
                dest as *mut u8,
                n as usize,
            );
        }
        (*this).Pos += n;
        n
    }
    pub unsafe fn Write(this: *mut Self, source: *const c_void, size: i32) -> i32 {
        let mut size = size;
        if size < 0 {
            size = 0;
        }
        if (*this).Pos + size > 65536 {
            size = 65536 - (*this).Pos;
        }
        if size > 0 && !source.is_null() {
            std::ptr::copy_nonoverlapping(
                source as *const u8,
                (*this).Buffer.as_mut_ptr().add((*this).Pos as usize),
                size as usize,
            );
        }
        (*this).Pos += size;
        if (*this).Pos > (*this).Length {
            (*this).Length = (*this).Pos;
        }
        size
    }
    pub unsafe fn Seek(this: *mut Self, offset: i32, origin: i32) -> i32 {
        // SEEK_SET=0, SEEK_CUR=1, SEEK_END=2 (stdio values).
        let base = if origin == 0 {
            0
        } else if origin == 2 {
            (*this).Length
        } else {
            (*this).Pos
        };
        (*this).Pos = base + offset;
        if (*this).Pos < 0 {
            (*this).Pos = 0;
        }
        if (*this).Pos > 65536 {
            (*this).Pos = 65536;
        }
        (*this).Pos
    }
}
impl ObjectClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).IsActive = false;
        (*this).TargetValue = 0;
        (*this).Id = 0;
    }
    pub unsafe fn As_Target(this: *const Self) -> i64 {
        (*this).TargetValue as i64
    }
}
impl TriggerClass {
    pub unsafe fn As_Target(this: *const Self) -> i64 {
        (*this).TargetValue as i64
    }
}
impl CellClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).Smudge = SmudgeType_SMUDGE_NONE;
        (*this).TType = 255;
        (*this).Overlay = OverlayType_OVERLAY_NONE;
        (*this).IsMapped = 0;
        (*this).IsVisible = 0;
        (*this).IsTrigger = 0;
        (*this).IsMappedByPlayerMask = 0;
        (*this).IsVisibleByPlayerMask = 0;
        (*this).Flag.Composite = 0;
        (*this).OccupierPtr = std::ptr::null_mut();
        for o in (*this).Overlapper.iter_mut() {
            *o = std::ptr::null_mut();
        }
        (*this).CTFFlag = std::ptr::null_mut();
        (*this).FlagDestroyCount = 0;
    }
    pub unsafe fn Cell_Number(this: *const Self) -> i32 {
        let map = Map_get_mut();
        if (*map).Array.Data.is_null() {
            return -1;
        }
        let base = (*map).Array.Data as usize;
        let here = this as usize;
        let stride = std::mem::size_of::<CellClass>();
        ((here - base) / stride) as i32
    }
    pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        (*this).OccupierPtr
    }
    pub unsafe fn Flag_Destroy(this: *mut Self) {
        (*this).FlagDestroyCount += 1;
    }
}
impl VectorClass_CellClass_ {
    pub unsafe fn Resize(this: *mut Self, count: i32) {
        if !(*this).Data.is_null() {
            free_unsafe((*this).Data as *mut c_void);
        }
        (*this).Data = malloc_unsafe(
            (std::mem::size_of::<CellClass>() as usize)
                .wrapping_mul((if count > 0 { count } else { 1 }) as usize),
        ) as *mut CellClass;
        (*this).Count_ = count;
        (*this).Capacity_ = count;
        for i in 0..count {
            CellClass::construct(&raw mut *((*this).Data.offset(i as isize)));
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        free_unsafe((*this).Data as *mut c_void);
        (*this).Data = std::ptr::null_mut();
        (*this).Count_ = 0;
        (*this).Capacity_ = 0;
    }
}
impl MapClass {
    pub unsafe fn Free_Cells(this: *mut Self) {
        FREE_CELLS_COUNT += 1;
        VectorClass_CellClass_::Clear(&raw mut (*this).Array);
    }
    pub unsafe fn Alloc_Cells(this: *mut Self) {
        ALLOC_CELLS_COUNT += 1;
        VectorClass_CellClass_::construct_1(&raw mut (*this).Array, std::ptr::null());
        VectorClass_CellClass_::Resize(&raw mut (*this).Array, MAP_CELL_TOTAL);
    }
    pub unsafe fn Init_Cells(this: *mut Self) {
        INIT_CELLS_COUNT += 1;
        for index in 0..MAP_CELL_TOTAL {
            CellClass::construct(&raw mut (*MapClass::operator_index_3(this, index)));
        }
    }
}
impl DisplayClass {
    pub unsafe fn Init_Theater(_this: *mut Self, theater: TheaterType) {
        INIT_THEATER_COUNT += 1;
        INIT_THEATER_LAST = theater as i32;
    }
}

macro_rules! type_init {
    ($name:ident, $slot:expr) => {
        impl $name {
            pub unsafe fn Init(theater: TheaterType) {
                TYPE_INIT_COUNTS[$slot] += 1;
                TYPE_INIT_LASTS[$slot] = theater as i32;
            }
        }
    };
}
type_init!(TerrainTypeClass, 0);
type_init!(TemplateTypeClass, 1);
type_init!(OverlayTypeClass, 2);
type_init!(UnitTypeClass, 3);
type_init!(InfantryTypeClass, 4);
type_init!(BuildingTypeClass, 5);
type_init!(BulletTypeClass, 6);
type_init!(AnimTypeClass, 7);
type_init!(AircraftTypeClass, 8);
type_init!(SmudgeTypeClass, 9);

// ---------------------------------------------------------------------------
// Recorder reset / snapshot (mirrors stub_iomap_reset / stub_iomap_snapshot).
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_stub_reset() {
    FREE_CELLS_COUNT = 0;
    ALLOC_CELLS_COUNT = 0;
    INIT_CELLS_COUNT = 0;
    INIT_THEATER_COUNT = 0;
    INIT_THEATER_LAST = 0;
    RESET_SHAPES_COUNT = 0;
    AS_OBJECT_COUNT = 0;
    AS_OBJECT_CHECKSUM = 0;
    AS_TRIGGER_COUNT = 0;
    AS_TRIGGER_CHECKSUM = 0;
    READ_OBJECT_COUNT = 0;
    WRITE_OBJECT_COUNT = 0;
    TYPE_INIT_COUNTS = [0; 10];
    TYPE_INIT_LASTS = [0; 10];
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_stub_snapshot(out: *mut i64, len: i32) -> i32 {
    let mut values = [0i64; 33];
    values[0] = FREE_CELLS_COUNT as i64;
    values[1] = ALLOC_CELLS_COUNT as i64;
    values[2] = INIT_CELLS_COUNT as i64;
    values[3] = INIT_THEATER_COUNT as i64;
    values[4] = INIT_THEATER_LAST as i64;
    values[5] = RESET_SHAPES_COUNT as i64;
    values[6] = AS_OBJECT_COUNT as i64;
    values[7] = AS_OBJECT_CHECKSUM;
    values[8] = AS_TRIGGER_COUNT as i64;
    values[9] = AS_TRIGGER_CHECKSUM;
    values[10] = READ_OBJECT_COUNT as i64;
    values[11] = WRITE_OBJECT_COUNT as i64;
    values[12] = *LastTheater_get_mut() as i64;
    for i in 0..10 {
        values[13 + i] = TYPE_INIT_COUNTS[i] as i64;
        values[23 + i] = TYPE_INIT_LASTS[i] as i64;
    }
    let n = if len < 33 { len } else { 33 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_object(index: i32) -> *mut ObjectClass {
    let mut idx = (index as i64) % 64;
    if idx < 0 {
        idx += 64;
    }
    &raw mut OBJECT_TABLE[idx as usize]
}

// ---------------------------------------------------------------------------
// C ABI over the global Map.
// ---------------------------------------------------------------------------

unsafe fn map_global() -> *mut MouseClass {
    Map_get_mut()
}
unsafe fn map_as_map() -> *mut MapClass {
    map_global() as *mut MapClass
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_reset_global() {
    let m = map_global();
    if !(*m).Array.Data.is_null() {
        free_unsafe((*m).Array.Data as *mut c_void);
    }
    std::ptr::write_bytes(m as *mut u8, 0, std::mem::size_of::<MouseClass>());
    *LastTheater_get_mut() = THEATER_NONE;
    (*(m as *mut DisplayClass)).Theater = THEATER_NONE;
    *CellTriggers_get_mut() = CELL_TRIGGER_TABLE.as_mut_ptr();
    for o in OBJECT_TABLE.iter_mut() {
        *o = ObjectClass {
            IsActive: false,
            TargetValue: 0,
            Id: 0,
        };
    }
    for o in TRIGGER_TABLE.iter_mut() {
        *o = TriggerClass { TargetValue: 0 };
    }
    CELL_TRIGGER_TABLE = [std::ptr::null_mut(); 4096];
    CURSOR_BUF = [0; 256];
    cnc_iomap_td_stub_reset();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_alloc_cells() {
    MapClass::Alloc_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_free_cells() {
    MapClass::Free_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_init_cells() {
    MapClass::Init_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_mouse_load(file: *mut FileClass) -> i32 {
    if MouseClass::Load(map_global(), file) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_mouse_save(file: *mut FileClass) -> i32 {
    if MouseClass::Save(map_global(), file) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_display_code_pointers() {
    DisplayClass::Code_Pointers(map_global() as *mut DisplayClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_display_decode_pointers() {
    DisplayClass::Decode_Pointers(map_global() as *mut DisplayClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_map_code_pointers() {
    MapClass::Code_Pointers(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_map_decode_pointers() {
    MapClass::Decode_Pointers(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_code_pointers(cell: i16) {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    CellClass::Code_Pointers(c)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_decode_pointers(cell: i16) {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    CellClass::Decode_Pointers(c)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_should_save(cell: i16) -> i32 {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    if CellClass::Should_Save(c) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_set_map_field(field: i32, value: i64) {
    let _ = field;
    (*(map_global() as *mut DisplayClass)).PendingObjectPtr = value as *mut ObjectClass;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_set_cursor_size(values: *const i16, len: i32) {
    let mut n = len;
    if n > 256 {
        n = 256;
    }
    if n < 0 {
        n = 0;
    }
    for i in 0..n {
        CURSOR_BUF[i as usize] = *values.add(i as usize);
    }
    (*(map_global() as *mut DisplayClass)).CursorSize = CURSOR_BUF.as_ptr();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_clear_cursor_size() {
    (*(map_global() as *mut DisplayClass)).CursorSize = std::ptr::null();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cursor_values(out: *mut i16, len: i32) -> i32 {
    let p = (*(map_global() as *mut DisplayClass)).CursorSize;
    if p.is_null() {
        return -1;
    }
    let mut n = len;
    if n > 256 {
        n = 256;
    }
    for i in 0..n {
        *out.add(i as usize) = *p.add(i as usize);
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_new_object() -> *mut ObjectClass {
    let ptr = Box::leak(Box::new(std::mem::zeroed::<ObjectClass>()));
    ObjectClass::construct(ptr);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_object_set(obj: *mut ObjectClass, field: i32, value: i64) {
    match field {
        0 => (*obj).IsActive = value != 0,
        1 => (*obj).TargetValue = value as i32,
        2 => (*obj).Id = value as i32,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_object_get(obj: *mut ObjectClass, field: i32) -> i64 {
    match field {
        0 => (*obj).IsActive as i64,
        1 => (*obj).TargetValue as i64,
        2 => (*obj).Id as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_set(cell: i16, field: i32, value: i64) {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    match field {
        0 => (*c).Smudge = value as SmudgeType,
        1 => (*c).TType = value as TemplateType,
        2 => (*c).Overlay = value as OverlayType,
        3 => (*c).IsMapped = value as u32,
        4 => (*c).IsVisible = value as u32,
        5 => (*c).IsTrigger = value as u32,
        6 => (*c).IsMappedByPlayerMask = value as u32,
        7 => (*c).IsVisibleByPlayerMask = value as u32,
        8 => (*c).Flag.Composite = value as u8,
        9 => (*c).OccupierPtr = value as *mut ObjectClass,
        10 => (*c).CTFFlag = value as *mut AnimClass,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_set_overlapper(
    cell: i16,
    index: i32,
    obj: *mut ObjectClass,
) {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    if index >= 0 && index < 3 {
        (*c).Overlapper[index as usize] = obj;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_snapshot(cell: i16, out: *mut i64, len: i32) -> i32 {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    let identity = |ptr: *mut ObjectClass| -> i64 {
        if ptr.is_null() {
            -1
        } else if (ptr as usize) < 65536 {
            ptr as i64
        } else {
            (*ptr).TargetValue as i64
        }
    };
    let trig_id = {
        let tp = *CELL_TRIGGER_TABLE
            .as_ptr()
            .add(CellClass::Cell_Number(c as *const CellClass) as usize);
        if tp.is_null() {
            -1
        } else if (tp as usize) < 65536 {
            tp as i64
        } else {
            (*tp).TargetValue as i64
        }
    };
    let mut values = [0i64; 16];
    values[0] = (*c).Smudge as i64;
    values[1] = (*c).TType as i64;
    values[2] = (*c).Overlay as i64;
    values[3] = (*c).IsMapped as i64;
    values[4] = (*c).IsVisible as i64;
    values[5] = (*c).IsTrigger as i64;
    values[6] = (*c).IsMappedByPlayerMask as i64;
    values[7] = (*c).IsVisibleByPlayerMask as i64;
    values[8] = (*c).Flag.Composite as i64;
    values[9] = identity((*c).OccupierPtr);
    values[10] = identity((*c).Overlapper[0]);
    values[11] = identity((*c).Overlapper[1]);
    values[12] = identity((*c).Overlapper[2]);
    values[13] = if (*c).CTFFlag.is_null() { -1 } else { 1 };
    values[14] = (*c).FlagDestroyCount as i64;
    values[15] = trig_id;
    let n = if len < 16 { len } else { 16 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_map_snapshot(out: *mut i64, len: i32) -> i32 {
    let d = map_global() as *mut DisplayClass;
    let mut values = [0i64; 8];
    values[0] = (*d).Theater as i64;
    values[1] = if (*d).PendingObjectPtr.is_null() {
        -1
    } else if ((*d).PendingObjectPtr as usize) < 65536 {
        (*d).PendingObjectPtr as i64
    } else {
        (*(*d).PendingObjectPtr).TargetValue as i64
    };
    values[2] = if (*d).CursorSize.is_null() { -1 } else { 1 };
    values[3] = (*d).CursorShapeSave[0] as i64;
    values[4] = (*d).CursorShapeSave[1] as i64;
    values[5] = (*d).CursorShapeSave[2] as i64;
    values[6] = (*d).CursorShapeSave[3] as i64;
    values[7] = (*d).CursorShapeSave[255] as i64;
    let n = if len < 8 { len } else { 8 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_new_file() -> *mut FileClass {
    let ptr = Box::leak(Box::new(std::mem::zeroed::<FileClass>()));
    FileClass::construct(ptr);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_file_len(file: *mut FileClass) -> i32 {
    (*file).Length as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_file_bytes(
    file: *mut FileClass,
    out: *mut u8,
    len: i32,
) -> i32 {
    let n = if len < (*file).Length {
        len
    } else {
        (*file).Length as i32
    };
    if n > 0 {
        std::ptr::copy_nonoverlapping((*file).Buffer.as_ptr(), out, n as usize);
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_file_load(file: *mut FileClass, data: *const u8, len: i32) {
    let mut n = len;
    if n > 65536 {
        n = 65536;
    }
    if n > 0 {
        std::ptr::copy_nonoverlapping(data, (*file).Buffer.as_mut_ptr(), n as usize);
    }
    (*file).Length = n;
    (*file).Pos = 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_file_pos(file: *mut FileClass) -> i32 {
    (*file).Pos as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_mouse_size() -> i32 {
    std::mem::size_of::<MouseClass>() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_size() -> i32 {
    std::mem::size_of::<CellClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cursor_size_to_save() {
    let d = map_global() as *mut DisplayClass;
    (*d).CursorSize = (*d).CursorShapeSave.as_ptr();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_load(cell: i16, file: *mut FileClass) -> i32 {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    if CellClass::Load(c, file) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_cell_save(cell: i16, file: *mut FileClass) -> i32 {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    if CellClass::Save(c, file) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_set_theater(value: i32) {
    (*(map_global() as *mut DisplayClass)).Theater = value as TheaterType;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_new_trigger() -> *mut TriggerClass {
    let ptr = Box::leak(Box::new(std::mem::zeroed::<TriggerClass>()));
    (*ptr).TargetValue = 0;
    ptr
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_trigger_set(trig: *mut TriggerClass, value: i64) {
    (*trig).TargetValue = value as i32;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_trigger_get(trig: *mut TriggerClass) -> i64 {
    (*trig).TargetValue as i64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_td_set_cell_trigger(cell: i16, trig: *mut TriggerClass) {
    if cell >= 0 && (cell as i32) < 4096 {
        CELL_TRIGGER_TABLE[cell as usize] = trig;
    }
}
