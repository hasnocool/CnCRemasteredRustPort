extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 4;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 5;
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_NONE: WindowNumberType = 0;
pub type LandType = libc::c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type TemplateType = u16;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 65535;
pub type OverlayType = i8;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 0;
pub type SmudgeType = i8;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 0;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ObjectTypeClass {
    pub IsSentient: bool,
    pub IsFootprint: bool,
    pub ImageData: *const ::libc::c_void,
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsSentient).write(false);
        (&raw mut (*this).IsFootprint).write(false);
        (&raw mut (*this).ImageData).write(std::ptr::null());
    }
}
impl DestructibleUnsafe for ObjectTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct TemplateTypeClass {
    pub Type: TemplateType,
    pub Theater: u8,
    pub Width: u8,
    pub Height: u8,
}
impl TemplateTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Type).write(TemplateType_TEMPLATE_CLEAR1);
        (&raw mut (*this).Theater).write(0_u8);
        (&raw mut (*this).Width).write(0_u8);
        (&raw mut (*this).Height).write(0_u8);
    }
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(TemplateType_TEMPLATE_CLEAR1);
        (&raw mut (*this).Theater).write(0_u8);
        (&raw mut (*this).Width).write(0_u8);
        (&raw mut (*this).Height).write(0_u8);
    }
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Cell_X_1(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_2(mut cell: i16) -> i32 {
    return ((((((cell as u16) as i32) >> (7)) as u32) & (127_u32)) as i32);
}
pub unsafe fn XY_Cell_3(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Coord_Cell_4(mut coord: u32) -> i16 {
    let mut xcell: u32 = (((coord as u32) >> (8)) & (255_u32));
    let mut ycell: u32 = (((coord as u32) >> (24)) & (255_u32));
    return ((((xcell) & (127_u32)) | (((ycell) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_5(mut cell: i16) -> u32 {
    let mut x: u32 = (((cell as u16) as u32) & (127_u32));
    let mut y: u32 = (((((cell as u16) as i32) >> (7)) as u32) & (127_u32));
    return (((((((256) / (2)) as u32) | ((x) << (8))) | ((((256) / (2)) << (16)) as u32))
        | ((y) << (24))) as u32);
}
pub unsafe fn Coord_Whole_0(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct IconControlStub {
    pub Map: i32,
}
pub unsafe fn Get_Icon_Set_Map_6(mut iconset: *const ::libc::c_void) -> *mut ::libc::c_void {
    if !(!(iconset).is_null()) {
        return std::ptr::null_mut();
    }
    return (((iconset as *const libc::c_char)
        .offset(((*(iconset as *const IconControlStub)).Map) as isize))
        as *mut ::libc::c_void);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: TemplateType,
    pub TIcon: u8,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Land: LandType,
    pub CellIndex: i32,
    pub RedrawCount: i32,
    pub RecalcCount: i32,
}
impl CellClass {
    pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*this).RecalcCount.postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_9)) as i32)
            == (TheaterType_THEATER_INTERIOR as i32))
        {
            if (((*this).TType as i32) == (TemplateType_TEMPLATE_NONE as i32))
                || (((*this).TType as i32) == (TemplateType_TEMPLATE_CLEAR1 as i32))
            {
                (*this).Land = LandType_LAND_ROCK;
                return;
            }
        }
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            (*this).Land = LandType_LAND_WALL;
            return;
        }
        if (((*this).TType as i32) != (TemplateType_TEMPLATE_NONE as i32))
            && (((*this).TType as i32) != (255))
        {
            (*this).Land = if (((*this).TType as i32) == (TemplateType_TEMPLATE_CLEAR1 as i32)) {
                LandType_LAND_CLEAR
            } else {
                LandType_LAND_ROUGH
            };
            return;
        }
        (*this).Land = LandType_LAND_CLEAR;
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(TemplateType_TEMPLATE_NONE);
        (&raw mut (*this).TIcon).write(0_u8);
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Smudge).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).SmudgeData).write(0_u8);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).CellIndex).write(0);
        (&raw mut (*this).RedrawCount).write(0);
        (&raw mut (*this).RecalcCount).write(0);
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub FlagToRedraw: i32,
    pub SubmitCount: i32,
    pub RemoveCount: i32,
    pub Array: [CellClass; 16384],
    pub Flagged: [bool; 16384],
}
impl MapClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if ((cell as u32) > (((128) * (128)) as u32)) {
            return (false);
        }
        if ((((unsafe { Cell_X_1(cell) }) - ((*this).MapCellX)) as u32)
            >= ((*this).MapCellWidth as u32))
        {
            return (false);
        }
        if ((((unsafe { Cell_Y_2(cell) }) - ((*this).MapCellY)) as u32)
            >= ((*this).MapCellHeight as u32))
        {
            return (false);
        }
        return (true);
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*this).Array[(unsafe { Coord_Cell_4(coord) }) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Array[(unsafe { Coord_Cell_4(coord) }) as usize]);
    }
    pub unsafe fn operator_index_6(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Array[(cell) as usize]);
    }
    pub unsafe fn In_View(this: *const Self, mut _a0: i16) -> bool {
        return (true);
    }
    pub unsafe fn Is_Cell_Flagged(this: *const Self, mut cell: i16) -> bool {
        return ((*this).Flagged[(cell) as usize]);
    }
    pub unsafe fn Flag_Cell(this: *mut Self, mut cell: i16) {
        (*this).Flagged[(cell) as usize] = true;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*this).FlagToRedraw.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(128);
        (&raw mut (*this).MapCellHeight).write(128);
        (&raw mut (*this).FlagToRedraw).write(0);
        (&raw mut (*this).SubmitCount).write(0);
        (&raw mut (*this).RemoveCount).write(0);
        (&raw mut (*this).Array).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Flagged).write([false; 16384]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((128) * (128))) {
                'for_body: {
                    (*this).Flagged[(i) as usize] = false;
                    (*this).Array[(i) as usize].CellIndex = i;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateHeapClass {
    Buffer: *mut ::libc::c_void,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    FreeFlag: [bool; 256],
}
impl TemplateHeapClass {
    pub unsafe fn Set_Heap(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        mut count: i32,
        mut size: i32,
    ) {
        (*this).Buffer = buffer;
        (*this).Size = size;
        (*this).TotalCount = if ((count) > (256)) { 256 } else { count };
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).FreeFlag[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut ::libc::c_void {
        if (((*this).ActiveCount) < ((*this).TotalCount)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).TotalCount)) {
                    'for_body: {
                        if !((*this).FreeFlag[(index) as usize]) {
                            (*this).ActiveCount.postfix_inc();
                            (*this).FreeFlag[(index) as usize] = true;
                            let mut ptr: *mut ::libc::c_void = ((((*this).Buffer
                                as *mut libc::c_char)
                                .offset(((index) * ((*this).Size)) as isize))
                                as *mut ::libc::c_void);
                            {
                                let byte_0 = ptr as *mut u8;
                                for offset in 0..((*this).Size as usize) {
                                    *byte_0.offset(offset as isize) = 0 as u8;
                                }
                                ptr
                            };
                            return (ptr);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut ::libc::c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 =
                (unsafe { TemplateHeapClass::ID((this).cast_const(), (pointer).cast_const()) });
            if ((index) >= (0)) && ((index) < ((*this).TotalCount)) {
                if (*this).FreeFlag[(index) as usize] {
                    (*this).ActiveCount.postfix_dec();
                    (*this).FreeFlag[(index) as usize] = false;
                    return ((true) as i32);
                }
            }
        }
        return ((false) as i32);
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *const ::libc::c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *const libc::c_char) as usize
                - ((*this).Buffer as *const libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64)
                / ((*this).Size as i64)) as i32);
        }
        return (-1_i32);
    }
    pub unsafe fn Free_All(this: *mut Self) -> i32 {
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).FreeFlag[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
        return ((true) as i32);
    }
    pub unsafe fn Active_Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl DefaultConstructibleUnsafe for TemplateHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).TotalCount).write(0);
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).FreeFlag).write([false; 256]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).FreeFlag[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TemplateHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateHeapClass = <TemplateHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
pub struct TemplateTypeHeapClass {
    pub Active: i32,
    pub Cells: [TemplateTypeClass; 256],
}
impl TemplateTypeHeapClass {
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut TemplateTypeClass {
        if ((index) >= (0)) && ((index) < (256)) {
            return (&mut (*this).Cells[(index) as usize] as *mut TemplateTypeClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut TemplateTypeClass {
        return &mut ((*this).Cells[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for TemplateTypeHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Active).write(0);
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for TemplateTypeHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeHeapClass = <TemplateTypeHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Next: *mut ObjectClass,
    pub Strength: i16,
    pub SaveLoadPadding: [u8; 16],
}
impl ObjectClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).IsDown).write((false as u32));
        (&raw mut (*this).IsToDamage).write((false as u32));
        (&raw mut (*this).IsToDisplay).write((false as u32));
        (&raw mut (*this).IsInLimbo).write((true as u32));
        (&raw mut (*this).IsSelected).write((false as u32));
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).IsAnimAttached).write((false as u32));
        (&raw mut (*this).IsFalling).write((false as u32));
        (&raw mut (*this).Riser).write(0);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).IsFalling).write(0_u32);
        (&raw mut (*this).Riser).write(0_i32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).Next = std::ptr::null_mut();
    }
}
impl MapClass {
    pub unsafe fn Remove(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: LayerType) {
        (*this).RemoveCount.postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Submit(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: LayerType) {
        (*this).SubmitCount.postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
        if (unsafe {
            MapClass::In_View(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                ((*this).CellIndex as i16),
            )
        }) && ((forced)
            || (!(unsafe {
                MapClass::Is_Cell_Flagged(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                    ((*this).CellIndex as i16),
                )
            })))
        {
            (unsafe {
                MapClass::Flag_Cell(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                    ((*this).CellIndex as i16),
                )
            });
        }
    }
}
impl ObjectClass {}
impl ObjectClass {}
impl ObjectClass {
    unsafe fn Get_Image_Data(&self) -> *const ::libc::c_void {
        return (unsafe { (*(unsafe { self.Class_Of() })).Get_Image_Data() });
    }
}
impl ObjectClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
        if ((self.Height) < ((100) - ((100) / (3)))) {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_TOP);
    }
}
impl ObjectClass {
    pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).IsToDisplay != 0) {
            (*this).IsToDisplay = (true as u32);
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                    false,
                )
            });
        }
    }
}
impl ObjectClass {
    pub unsafe fn Unselect_All_Players(this: *mut Self) {
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u32;
    }
}
impl ObjectClass {
    pub unsafe fn Detach_All(this: *mut Self, mut all: bool) {
        (unsafe { ObjectClass::Unselect_All_Players(this) });
        (unsafe {
            let _arg0: *const ObjectClass = (this).cast_const();
            let _arg1: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Remove(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                _arg0,
                _arg1,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Hidden(this: *mut Self) {}
}
impl ObjectClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (!(self.IsInLimbo != 0)) && (self.IsActive != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32))
                || ((mark as i32) == (MarkType_MARK_CHANGE_REDRAW as i32))
            {
                if (self.IsToDisplay != 0)
                    && ((mark as i32) != (MarkType_MARK_CHANGE_REDRAW as i32))
                {
                    return (false);
                }
                if (self.IsDown != 0) {
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_UP as i32)) {
                if (self.IsDown != 0) {
                    if (*(unsafe { self.Class_Of() })).IsFootprint {
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_4(self.Coord) });
                            let _object: *const ObjectClass =
                                (self as *mut ObjectClass).cast_const();
                            MapClass::Overlap_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                                _cell,
                                _object,
                            )
                        });
                    }
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (self.IsDown != 0) {
                    if (*(unsafe { self.Class_Of() })).IsFootprint {
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_4(self.Coord) });
                            let _object: *const ObjectClass =
                                (self as *mut ObjectClass).cast_const();
                            MapClass::Overlap_Down(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                                _cell,
                                _object,
                            )
                        });
                    }
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!(self.IsDown != 0)) {
                self.IsDown = (true as u32);
                (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                return (true);
            }
            if ((mark as i32) == (MarkType_MARK_UP as i32)) && (self.IsDown != 0) {
                if (*(unsafe { self.Class_Of() })).IsFootprint {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_4(self.Coord) });
                        let _object: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                            _cell,
                            _object,
                        )
                    });
                }
                self.IsDown = (false as u32);
                return (true);
            }
        }
        return (false);
    }
}
impl ObjectClass {
    unsafe fn Limbo(&mut self) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_7))
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players((self as *mut ObjectClass)) });
            (unsafe { ObjectClass::Detach_All((self as *mut ObjectClass), true) });
            (unsafe { self.Mark(MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_10)),
                    _arg0,
                    _arg1,
                )
            });
            (unsafe { ObjectClass::Hidden((self as *mut ObjectClass)) });
            self.IsInLimbo = (true as u32);
            self.IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
}
impl ObjectClass {
    unsafe fn Unlimbo(&mut self, coord: u32, _a1: libc::c_char) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_7)) && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_8)) != 0)
                || (((unsafe {
                    self.Can_Enter_Cell((unsafe { Coord_Cell_4(coord) }), (-1_i32 as libc::c_char))
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                self.IsInLimbo = (false as u32);
                self.IsToDisplay = (false as u32);
                self.Coord = (unsafe { (*(unsafe { self.Class_Of() })).Coord_Fixup(coord) });
                if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {
                    if (self.IsActive != 0) {
                        if (((unsafe { self.In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _arg0: *const ObjectClass =
                                    (self as *mut ObjectClass).cast_const();
                                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_10,
                                    )),
                                    _arg0,
                                    _arg1,
                                )
                            });
                        }
                    }
                    return (true);
                }
            }
        }
        return (false);
    }
}
impl MapClass {
    pub unsafe fn Overlap_Up(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {}
}
impl MapClass {
    pub unsafe fn Overlap_Down(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {}
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_into(TemplateType, to_TemplateType)]
pub struct TemplateClass {
    pub Class: *mut TemplateTypeClass,
    pub SaveLoadPadding: [u8; 8],
}
impl TemplateClass {
    pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: TemplateType, mut pos: i16) {
        (&raw mut (*this).Class).write(
            (unsafe {
                TemplateTypeHeapClass::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_12)),
                    (type_ as i32),
                )
            }),
        );
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos as i32) != (-1_i32)) {
            (unsafe { (*this).Unlimbo((unsafe { Cell_Coord_5(pos) }), (0 as libc::c_char)) });
        }
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
    pub unsafe fn to_TemplateType(this: *const Self) -> TemplateType {
        return (*(*this).Class).Type;
    }
}
impl DestructibleUnsafe for TemplateClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_7)) {
            (unsafe { (*this).Limbo() });
        }
        (*this).Class = std::ptr::null_mut();
    }
}
static mut noup_13: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
impl TemplateClass {
    pub unsafe fn Init() {
        (unsafe {
            TemplateHeapClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_11)),
            )
        });
    }
}
impl TemplateClass {
    pub unsafe fn operator_new_1(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            TemplateHeapClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_11)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TemplateClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
}
impl TemplateClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TemplateClass)).IsActive = (false as u32);
        }
        (unsafe {
            TemplateHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_11)),
                ((ptr as *mut TemplateClass) as *mut ::libc::c_void),
            )
        });
    }
}
impl TemplateClass {}
unsafe impl ObjectClass for TemplateClass {
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn Draw_It(&self, _a0: i32, _a1: i32, _a2: WindowNumberType) {}
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                TemplateHeapClass::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_11)),
                    ((self as *mut TemplateClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let iset: *const ::libc::c_void = (unsafe { self.Get_Image_Data() });
        if (!(iset).is_null()) && (unsafe { self.Mark(mark) }) {
            let map: *mut ::libc::c_void = (unsafe { Get_Icon_Set_Map_6(iset) });
            {
                let y: i32 = 0;
                'loop_: while ((y) < ((*self.Class).Height as i32)) {
                    'for_body: {
                        {
                            let x: i32 = 0;
                            'loop_: while ((x) < ((*self.Class).Width as i32)) {
                                'for_body: {
                                    let cell: i16 =
                                        (((((unsafe { Coord_Cell_4(self.Coord) }) as i32)
                                            + ((y) * (128)))
                                            + (x)) as i16);
                                    if (unsafe {
                                        MapClass::In_Radar(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_10,
                                            )),
                                            cell,
                                        )
                                    }) {
                                        let cellptr: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index_4(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_10,
                                                )),
                                                cell,
                                            )
                                        }))
                                            as *mut CellClass);
                                        let number: i32 =
                                            (((y) * ((*self.Class).Width as i32)) + (x));
                                        let mapptr: *mut libc::c_char = (map as *mut libc::c_char);
                                        let real: bool = (((*mapptr.offset((number) as isize))
                                            as i32)
                                            != (-1_i32));
                                        if real {
                                            if ((mark as i32) == (MarkType_MARK_UP as i32))
                                                && (!(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut noup_13,
                                                )))
                                            {
                                                if (((*cellptr).TType as i32)
                                                    == ((*self.Class).Type as i32))
                                                    && (((*cellptr).TIcon as i32) == (number))
                                                {
                                                    (*cellptr).TType = TemplateType_TEMPLATE_NONE;
                                                    (*cellptr).TIcon = 0_u8;
                                                }
                                            }
                                            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                                                if (((unsafe {
                                                    TemplateClass::to_TemplateType(
                                                        &raw const (*(self as *mut TemplateClass)),
                                                    )
                                                })
                                                    as i32)
                                                    == (TemplateType_TEMPLATE_CLEAR1 as i32))
                                                {
                                                    (*cellptr).TType = TemplateType_TEMPLATE_NONE;
                                                    (*cellptr).TIcon = 0_u8;
                                                } else {
                                                    (*cellptr).TType = (*self.Class).Type;
                                                    (*cellptr).TIcon = (number as u8);
                                                }
                                                (*cellptr).Smudge = SmudgeType_SMUDGE_NONE;
                                                (*cellptr).SmudgeData = 0_u8;
                                                (*cellptr).Overlay = OverlayType_OVERLAY_NONE;
                                                (*cellptr).OverlayData = 0_u8;
                                            }
                                            (unsafe {
                                                CellClass::Redraw_Objects(
                                                    &raw mut (*cellptr),
                                                    false,
                                                )
                                            });
                                            (unsafe {
                                                CellClass::Recalc_Attributes(&raw mut (*cellptr))
                                            });
                                        }
                                    }
                                }
                                x.postfix_inc();
                            }
                        }
                    }
                    y.postfix_inc();
                }
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut noup_13)) = true;
                (unsafe { CNC_Template_Delete_This_14((self as *mut TemplateClass)) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut noup_13)) = false;
            }
            return (true);
        }
        return (false);
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                TemplateHeapClass::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_11)),
                    ((self as *mut TemplateClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let iset: *const ::libc::c_void = (unsafe { self.Get_Image_Data() });
        if (!(iset).is_null()) && (unsafe { self.Mark(mark) }) {
            let map: *mut ::libc::c_void = (unsafe { Get_Icon_Set_Map_6(iset) });
            {
                let y: i32 = 0;
                'loop_: while ((y) < ((*self.Class).Height as i32)) {
                    'for_body: {
                        {
                            let x: i32 = 0;
                            'loop_: while ((x) < ((*self.Class).Width as i32)) {
                                'for_body: {
                                    let cell: i16 =
                                        (((((unsafe { Coord_Cell_4(self.Coord) }) as i32)
                                            + ((y) * (128)))
                                            + (x)) as i16);
                                    if (unsafe {
                                        MapClass::In_Radar(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_10,
                                            )),
                                            cell,
                                        )
                                    }) {
                                        let cellptr: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index_4(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_10,
                                                )),
                                                cell,
                                            )
                                        }))
                                            as *mut CellClass);
                                        let number: i32 =
                                            (((y) * ((*self.Class).Width as i32)) + (x));
                                        let mapptr: *mut libc::c_char = (map as *mut libc::c_char);
                                        let real: bool = (((*mapptr.offset((number) as isize))
                                            as i32)
                                            != (-1_i32));
                                        if real {
                                            if ((mark as i32) == (MarkType_MARK_UP as i32))
                                                && (!(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut noup_13,
                                                )))
                                            {
                                                if (((*cellptr).TType as i32)
                                                    == ((*self.Class).Type as i32))
                                                    && (((*cellptr).TIcon as i32) == (number))
                                                {
                                                    (*cellptr).TType = TemplateType_TEMPLATE_NONE;
                                                    (*cellptr).TIcon = 0_u8;
                                                }
                                            }
                                            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                                                if (((unsafe {
                                                    TemplateClass::to_TemplateType(
                                                        &raw const (*(self as *mut TemplateClass)),
                                                    )
                                                })
                                                    as i32)
                                                    == (TemplateType_TEMPLATE_CLEAR1 as i32))
                                                {
                                                    (*cellptr).TType = TemplateType_TEMPLATE_NONE;
                                                    (*cellptr).TIcon = 0_u8;
                                                } else {
                                                    (*cellptr).TType = (*self.Class).Type;
                                                    (*cellptr).TIcon = (number as u8);
                                                }
                                                (*cellptr).Smudge = SmudgeType_SMUDGE_NONE;
                                                (*cellptr).SmudgeData = 0_u8;
                                                (*cellptr).Overlay = OverlayType_OVERLAY_NONE;
                                                (*cellptr).OverlayData = 0_u8;
                                            }
                                            (unsafe {
                                                CellClass::Redraw_Objects(
                                                    &raw mut (*cellptr),
                                                    false,
                                                )
                                            });
                                            (unsafe {
                                                CellClass::Recalc_Attributes(&raw mut (*cellptr))
                                            });
                                        }
                                    }
                                }
                                x.postfix_inc();
                            }
                        }
                    }
                    y.postfix_inc();
                }
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut noup_13)) = true;
                (unsafe { CNC_Template_Delete_This_14((self as *mut TemplateClass)) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut noup_13)) = false;
            }
            return (true);
        }
        return (false);
    }
}
unsafe impl ObjectTypeClass for TemplateTypeClass {
    unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {
        return (unsafe { Coord_Whole_0(coord) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
