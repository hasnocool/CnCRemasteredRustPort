//! Save/load pointer coding for the RA map chain --
//! `REDALERT/IOMAP.CPP`, translated.
//!
//! `CellClass::Should_Save/Load/Save/Code_Pointers/Decode_Pointers`,
//! `MouseClass::Load/Save` (theater-first stream format over the cell
//! array), and the `DisplayClass`/`MapClass` pointer-coding chains.
//!
//! The closure is carried by `cpp/extracted/iomap/iomapstub.h`: the
//! cell occupier/overlapper recorders, the `As_Object`/`As_Target`
//! target table, the theater type `Init` recorders, the
//! `Alloc_Cells`/`Free_Cells`/`Init_Cells` recorders (shipped bodies
//! from `MAP.CPP` over the stub vector), and the Pipe/Straw buffers.
//! `iomapstub.cpp` defines them for the C++ harness; the same
//! recorders are mirrored below.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;
use std::ffi::c_void;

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
    use crate::{free_unsafe, malloc_unsafe, As_Object, Reset_Theater_Shapes};
    include!("generated.rs");
}

pub use generated::*;

pub const THEATER_NONE: TheaterType = TheaterType_THEATER_NONE;
pub const THEATER_TEMPERATE: TheaterType = TheaterType_THEATER_TEMPERATE;
pub const THEATER_SNOW: TheaterType = TheaterType_THEATER_SNOW;
pub const THEATER_INTERIOR: TheaterType = TheaterType_THEATER_INTERIOR;
pub const REFRESH_EOL: i32 = 32767;
pub const MAP_CELL_TOTAL: i32 = 16384;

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
static mut TYPE_INIT_COUNTS: [i32; 11] = [0; 11];
static mut TYPE_INIT_LASTS: [i32; 11] = [0; 11];
static mut OBJECT_TABLE: [ObjectClass; 64] = [ObjectClass {
    IsActive: false,
    TargetValue: 0,
    Id: 0,
}; 64];
static mut CURSOR_BUF: [i16; 256] = [0; 256];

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
pub unsafe fn Reset_Theater_Shapes() {
    RESET_SHAPES_COUNT += 1;
}

// ---------------------------------------------------------------------------
// Foreign collaborator mirrors (mirrors iomapstub.cpp).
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
impl CellClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).ID = 0;
        (*this).OccupierPtr = std::ptr::null_mut();
        for o in (*this).Overlapper.iter_mut() {
            *o = std::ptr::null_mut();
        }
        (*this).CTFFlag = std::ptr::null_mut();
        (*this).FlagDestroyCount = 0;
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
        VectorClass_CellClass_::Resize(&raw mut (*this).Array, (*this).Size);
    }
    pub unsafe fn Init_Cells(this: *mut Self) {
        INIT_CELLS_COUNT += 1;
        (*this).TotalValue = 0;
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
type_init!(VesselTypeClass, 9);
type_init!(SmudgeTypeClass, 10);

// ---------------------------------------------------------------------------
// Recorder reset / snapshot (mirrors stub_iomap_reset / stub_iomap_snapshot).
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_stub_reset() {
    FREE_CELLS_COUNT = 0;
    ALLOC_CELLS_COUNT = 0;
    INIT_CELLS_COUNT = 0;
    INIT_THEATER_COUNT = 0;
    INIT_THEATER_LAST = 0;
    RESET_SHAPES_COUNT = 0;
    AS_OBJECT_COUNT = 0;
    AS_OBJECT_CHECKSUM = 0;
    TYPE_INIT_COUNTS = [0; 11];
    TYPE_INIT_LASTS = [0; 11];
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_stub_snapshot(out: *mut i64, len: i32) -> i32 {
    let mut values = [0i64; 32];
    values[0] = FREE_CELLS_COUNT as i64;
    values[1] = ALLOC_CELLS_COUNT as i64;
    values[2] = INIT_CELLS_COUNT as i64;
    values[3] = INIT_THEATER_COUNT as i64;
    values[4] = INIT_THEATER_LAST as i64;
    values[5] = RESET_SHAPES_COUNT as i64;
    values[6] = AS_OBJECT_COUNT as i64;
    values[7] = AS_OBJECT_CHECKSUM;
    values[8] = *LastTheater_get_mut() as i64;
    values[9] = (*Scen_get_mut()).Theater as i64;
    for i in 0..11 {
        values[10 + i] = TYPE_INIT_COUNTS[i] as i64;
        values[21 + i] = TYPE_INIT_LASTS[i] as i64;
    }
    let n = if len < 32 { len } else { 32 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_object(index: i32) -> *mut ObjectClass {
    let mut idx = (index as i64) % 64;
    if idx < 0 {
        idx += 64;
    }
    &raw mut OBJECT_TABLE[idx as usize]
}

// ---------------------------------------------------------------------------
// C ABI over the global Map.
// ---------------------------------------------------------------------------

pub static mut Map: MouseClass = unsafe { std::mem::zeroed() };

unsafe fn map_global() -> *mut MouseClass {
    &raw mut Map
}
unsafe fn map_as_map() -> *mut MapClass {
    map_global() as *mut MapClass
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_reset_global() {
    let m = map_global();
    if !(*m).Array.Data.is_null() {
        free_unsafe((*m).Array.Data as *mut c_void);
    }
    std::ptr::write_bytes(m as *mut u8, 0, std::mem::size_of::<MouseClass>());
    *LastTheater_get_mut() = THEATER_NONE;
    (*Scen_get_mut()).Theater = THEATER_NONE;
    for o in OBJECT_TABLE.iter_mut() {
        *o = ObjectClass {
            IsActive: false,
            TargetValue: 0,
            Id: 0,
        };
    }
    CURSOR_BUF = [0; 256];
    cnc_iomap_stub_reset();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_alloc_cells() {
    MapClass::Alloc_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_free_cells() {
    MapClass::Free_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_init_cells() {
    MapClass::Init_Cells(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_mouse_load(file: *mut Straw) -> i32 {
    if MouseClass::Load(map_global(), file) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_mouse_save(file: *mut Pipe) -> i32 {
    if MouseClass::Save(map_global() as *const MouseClass, file) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_display_code_pointers() {
    DisplayClass::Code_Pointers(map_global() as *mut DisplayClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_display_decode_pointers() {
    DisplayClass::Decode_Pointers(map_global() as *mut DisplayClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_map_code_pointers() {
    MapClass::Code_Pointers(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_map_decode_pointers() {
    MapClass::Decode_Pointers(map_as_map())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_code_pointers(cell: i16) {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    CellClass::Code_Pointers(c)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_decode_pointers(cell: i16) {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    CellClass::Decode_Pointers(c)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_should_save(cell: i16) -> i32 {
    let c = MapClass::operator_index_4(map_as_map() as *const MapClass, cell as i32);
    if CellClass::Should_Save(c) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_set_scen_theater(value: i32) {
    (*Scen_get_mut()).Theater = value as TheaterType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_set_map_field(field: i32, value: i64) {
    let m = map_as_map();
    match field {
        0 => (*m).MapCellX = value as i32,
        1 => (*m).MapCellY = value as i32,
        2 => (*m).MapCellWidth = value as i32,
        3 => (*m).MapCellHeight = value as i32,
        4 => (*m).TotalValue = value as i32,
        5 => (*m).XSize = value as i32,
        6 => (*m).YSize = value as i32,
        7 => (*m).Size = value as i32,
        8 => (*(map_global() as *mut DisplayClass)).PendingObjectPtr = value as *mut ObjectClass,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_set_cursor_size(values: *const i16, len: i32) {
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
pub unsafe extern "C" fn cnc_iomap_clear_cursor_size() {
    (*(map_global() as *mut DisplayClass)).CursorSize = std::ptr::null();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cursor_values(out: *mut i16, len: i32) -> i32 {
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
pub unsafe extern "C" fn cnc_iomap_new_object() -> *mut ObjectClass {
    let ptr = Box::leak(Box::new(std::mem::zeroed::<ObjectClass>()));
    ObjectClass::construct(ptr);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_object_set(obj: *mut ObjectClass, field: i32, value: i64) {
    match field {
        0 => (*obj).IsActive = value != 0,
        1 => (*obj).TargetValue = value as i32,
        2 => (*obj).Id = value as i32,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_object_get(obj: *mut ObjectClass, field: i32) -> i64 {
    match field {
        0 => (*obj).IsActive as i64,
        1 => (*obj).TargetValue as i64,
        2 => (*obj).Id as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_set(cell: i16, field: i32, value: i64) {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    match field {
        0 => (*c).ID = value as i16,
        1 => (*c).OccupierPtr = value as *mut ObjectClass,
        2 => (*c).CTFFlag = value as *mut AnimClass,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_set_overlapper(
    cell: i16,
    index: i32,
    obj: *mut ObjectClass,
) {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    if index >= 0 && index < 6 {
        (*c).Overlapper[index as usize] = obj;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_snapshot(cell: i16, out: *mut i64, len: i32) -> i32 {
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
    let mut values = [0i64; 16];
    values[0] = (*c).ID as i64;
    values[1] = identity((*c).OccupierPtr);
    for i in 0..6 {
        values[2 + i] = identity((*c).Overlapper[i]);
    }
    values[8] = (*c).CTFFlag as i64;
    values[9] = (*c).FlagDestroyCount as i64;
    // Occupier/overlapper target values through the pointers (0 if null
    // is represented by the raw numeric slot above; harness compares
    // target identities through object_get instead).
    let n = if len < 16 { len } else { 16 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_map_snapshot(out: *mut i64, len: i32) -> i32 {
    let m = map_as_map();
    let d = map_global() as *mut DisplayClass;
    let mut values = [0i64; 16];
    values[0] = (*m).MapCellX as i64;
    values[1] = (*m).MapCellY as i64;
    values[2] = (*m).MapCellWidth as i64;
    values[3] = (*m).MapCellHeight as i64;
    values[4] = (*m).TotalValue as i64;
    values[5] = (*m).XSize as i64;
    values[6] = (*m).YSize as i64;
    values[7] = (*m).Size as i64;
    values[8] = if (*d).PendingObjectPtr.is_null() {
        -1
    } else if ((*d).PendingObjectPtr as usize) < 65536 {
        (*d).PendingObjectPtr as i64
    } else {
        (*(*d).PendingObjectPtr).TargetValue as i64
    };
    values[9] = if (*d).CursorSize.is_null() { -1 } else { 1 };
    values[10] = (*d).CursorShapeSave[0] as i64;
    values[11] = (*d).CursorShapeSave[1] as i64;
    values[12] = (*d).CursorShapeSave[2] as i64;
    values[13] = (*d).CursorShapeSave[3] as i64;
    values[14] = (*d).CursorShapeSave[4] as i64;
    values[15] = (*d).CursorShapeSave[255] as i64;
    let n = if len < 16 { len } else { 16 };
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_new_pipe() -> *mut Pipe {
    let ptr = Box::leak(Box::new(std::mem::zeroed::<Pipe>()));
    Pipe::construct(ptr);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_new_straw() -> *mut Straw {
    let ptr = Box::leak(Box::new(std::mem::zeroed::<Straw>()));
    Straw::construct(ptr);
    ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_pipe_len(pipe: *mut Pipe) -> i32 {
    (*pipe).Length
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_pipe_bytes(pipe: *mut Pipe, out: *mut u8, len: i32) -> i32 {
    let n = if len < (*pipe).Length {
        len
    } else {
        (*pipe).Length
    };
    std::ptr::copy_nonoverlapping((*pipe).Buffer.as_ptr(), out, n as usize);
    n
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_straw_load(straw: *mut Straw, data: *const u8, len: i32) {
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
pub unsafe extern "C" fn cnc_iomap_straw_pos(straw: *mut Straw) -> i32 {
    (*straw).Pos
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_mouse_size() -> i32 {
    std::mem::size_of::<MouseClass>() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_size() -> i32 {
    std::mem::size_of::<CellClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cursor_size_to_save() {
    let d = map_global() as *mut DisplayClass;
    (*d).CursorSize = (*d).CursorShapeSave.as_ptr();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_load(cell: i16, file: *mut Straw) -> i32 {
    let c = MapClass::operator_index_3(map_as_map(), cell as i32);
    if CellClass::Load(c, file) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_iomap_cell_save(cell: i16, file: *mut Pipe) -> i32 {
    let c = MapClass::operator_index_4(map_as_map() as *const MapClass, cell as i32);
    if CellClass::Save(c, file) {
        1
    } else {
        0
    }
}
