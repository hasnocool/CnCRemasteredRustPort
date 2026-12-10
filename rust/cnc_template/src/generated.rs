use std::ffi::{c_char, c_void};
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
pub type LayerType = c_char;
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
pub type LandType = c_char;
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
pub type TheaterType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectTypeClass {
    pub IsSentient: bool,
    pub IsFootprint: bool,
    pub ImageData: *const c_void,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateTypeClass {
    pub IsSentient: bool,
    pub IsFootprint: bool,
    pub ImageData: *const c_void,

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
unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {
        return (unsafe { Coord_Whole_0(coord) });
    }
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = std::mem::zeroed();
                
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
#[derive(Copy, Clone, Default)]
pub struct IconControlStub {
    pub Map: i32,
}
pub unsafe fn Get_Icon_Set_Map_6(mut iconset: *const c_void) -> *mut c_void {
    if !(!(iconset).is_null()) {
        return std::ptr::null_mut();
    }
    return (((iconset as *const c_char)
        .offset(((*(iconset as *const IconControlStub)).Map) as isize))
        as *mut c_void);
}
#[repr(C)]
#[derive(Copy, Clone)]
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
        if (((*last_theater_mut()) as i32)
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
pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
        if (unsafe {
            MapClass::In_View(
                &raw const (*map_mut()),
                ((*this).CellIndex as i16),
            )
        }) && ((forced)
            || (!(unsafe {
                MapClass::Is_Cell_Flagged(
                    &raw const (*map_mut()),
                    ((*this).CellIndex as i16),
                )
            })))
        {
            (unsafe {
                MapClass::Flag_Cell(
                    &raw mut (*map_mut()),
                    ((*this).CellIndex as i16),
                )
            });
        }
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn Remove(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: LayerType) {
        (*this).RemoveCount.postfix_inc();
    }
pub unsafe fn Submit(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: LayerType) {
        (*this).SubmitCount.postfix_inc();
    }
pub unsafe fn Overlap_Up(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {}
pub unsafe fn Overlap_Down(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {}
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateHeapClass {
    Buffer: *mut c_void,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    FreeFlag: [bool; 256],
}
impl TemplateHeapClass {
    pub unsafe fn Set_Heap(
        this: *mut Self,
        mut buffer: *mut c_void,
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
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        if (((*this).ActiveCount) < ((*this).TotalCount)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).TotalCount)) {
                    'for_body: {
                        if !((*this).FreeFlag[(index) as usize]) {
                            (*this).ActiveCount.postfix_inc();
                            (*this).FreeFlag[(index) as usize] = true;
                            let mut ptr: *mut c_void = ((((*this).Buffer
                                as *mut c_char)
                                .offset(((index) * ((*this).Size)) as isize))
                                as *mut c_void);
                            {
                                let mut byte_0 = ptr as *mut u8;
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
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut c_void) -> i32 {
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
    pub unsafe fn ID(this: *const Self, mut pointer: *const c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *const c_char) as usize
                - ((*this).Buffer as *const c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64)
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
impl Default for TemplateHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for TemplateTypeHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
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
unsafe fn Get_Image_Data(&self) -> *const c_void {
        return (unsafe { (*(unsafe { self.Class_Of() })).Get_Image_Data() });
    }
unsafe fn In_Which_Layer(&self) -> LayerType {
        if ((self.Height) < ((100) - ((100) / (3)))) {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_TOP);
    }
pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).IsToDisplay != 0) {
            (*this).IsToDisplay = (true as u32);
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*map_mut()),
                    false,
                )
            });
        }
    }
pub unsafe fn Unselect_All_Players(this: *mut Self) {
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u32;
    }
pub unsafe fn Detach_All(this: *mut Self, mut all: bool) {
        (unsafe { ObjectClass::Unselect_All_Players(this) });
        (unsafe {
            let _arg0: *const ObjectClass = (this).cast_const();
            let _arg1: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Remove(
                &raw mut (*map_mut()),
                _arg0,
                _arg1,
            )
        });
    }
pub unsafe fn Hidden(this: *mut Self) {}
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
                                &raw mut (*map_mut()),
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
                                &raw mut (*map_mut()),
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
                            &raw mut (*map_mut()),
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
unsafe fn Limbo(&mut self) -> bool {
        if (*game_active_mut())
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players((self as *mut ObjectClass)) });
            (unsafe { ObjectClass::Detach_All((self as *mut ObjectClass), true) });
            (unsafe { TemplateClass::Mark(&mut *(self as *mut ObjectClass as *mut TemplateClass), MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*map_mut()),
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
unsafe fn Unlimbo(&mut self, coord: u32, _a1: c_char) -> bool {
        if ((*game_active_mut()) && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*scenario_init_mut()) != 0)
                || (((unsafe {
                    self.Can_Enter_Cell((unsafe { Coord_Cell_4(coord) }), (-1_i32 as c_char))
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                self.IsInLimbo = (false as u32);
                self.IsToDisplay = (false as u32);
                self.Coord = (unsafe { Coord_Whole_0(coord) });
                if (unsafe { TemplateClass::Mark(&mut *(self as *mut ObjectClass as *mut TemplateClass), MarkType_MARK_DOWN) }) {
                    if (self.IsActive != 0) {
                        if (((unsafe { self.In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _arg0: *const ObjectClass =
                                    (self as *mut ObjectClass).cast_const();
                                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*map_mut()),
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

#[repr(C)]
#[derive(Clone)]
pub struct TemplateClass {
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

    pub Class: *mut TemplateTypeClass,
    pub SaveLoadPadding: [u8; 8],
}
impl TemplateClass {
pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn construct_2(this: *mut Self, mut type_: TemplateType, mut pos: i16) {
        (unsafe { ObjectClass::construct_2(&mut *(this as *mut ObjectClass), RTTIType_RTTI_TEMPLATE, TemplateHeapClass::ID(&*templates_mut(), (this as *const c_void))) });
        (&raw mut (*this).Class).write(
            (unsafe {
                TemplateTypeHeapClass::Ptr(
                    &raw mut (*template_types_mut()),
                    (type_ as i32),
                )
            }),
        );
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos as i32) != (-1_i32)) {
            (unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), (unsafe { Cell_Coord_5(pos) }), (0 as c_char)) });
        }
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (unsafe { ObjectClass::construct_1(&mut *(this as *mut ObjectClass), x) });
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
pub unsafe fn to_TemplateType(this: *const Self) -> TemplateType {
        return (*(*this).Class).Type;
    }
pub unsafe fn Init() {
        (unsafe {
            TemplateHeapClass::Free_All(
                &raw mut (*templates_mut()),
            )
        });
    }
pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TemplateHeapClass::Allocate(
                &raw mut (*templates_mut()),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TemplateClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TemplateClass)).IsActive = (false as u32);
        }
        (unsafe {
            TemplateHeapClass::Free(
                &raw mut (*templates_mut()),
                ((ptr as *mut TemplateClass) as *mut c_void),
            )
        });
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return (self.Class as *const ObjectTypeClass);
    }
unsafe fn Draw_It(&self, _a0: i32, _a1: i32, _a2: WindowNumberType) {}
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                TemplateHeapClass::ID(
                    &raw const (*templates_mut()),
                    ((self as *mut TemplateClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let iset: *const c_void = (unsafe { ObjectClass::Get_Image_Data(&*((self as *mut TemplateClass) as *mut ObjectClass)) });
        if (!(iset).is_null()) && (unsafe { ObjectClass::Mark(&mut *((self as *mut TemplateClass) as *mut ObjectClass), mark) }) {
            let map: *mut c_void = (unsafe { Get_Icon_Set_Map_6(iset) });
            {
                let mut y: i32 = 0;
                'loop_: while ((y) < ((*self.Class).Height as i32)) {
                    'for_body: {
                        {
                            let mut x: i32 = 0;
                            'loop__2: while ((x) < ((*self.Class).Width as i32)) {
                                'for_body_2: {
                                    let cell: i16 =
                                        (((((unsafe { Coord_Cell_4(self.Coord) }) as i32)
                                            + ((y) * (128)))
                                            + (x)) as i16);
                                    if (unsafe {
                                        MapClass::In_Radar(
                                            &raw const (*map_mut()),
                                            cell,
                                        )
                                    }) {
                                        let cellptr: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index_4(
                                                &raw mut (*map_mut()),
                                                cell,
                                            )
                                        }))
                                            as *mut CellClass);
                                        let number: i32 =
                                            (((y) * ((*self.Class).Width as i32)) + (x));
                                        let mapptr: *mut c_char = (map as *mut c_char);
                                        let real: bool = (((*mapptr.offset((number) as isize))
                                            as i32)
                                            != (-1_i32));
                                        if real {
                                            if ((mark as i32) == (MarkType_MARK_UP as i32))
                                                && (!(*noup_13_get_mut()))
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
                (*noup_13_get_mut()) = true;
                (unsafe { CNC_Template_Delete_This_14((self as *mut TemplateClass)) });
                (*noup_13_get_mut()) = false;
            }
            return (true);
        }
        return (false);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct noup_13_SyncCell<T>(T);
impl<T> std::ops::Deref for noup_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for noup_13_SyncCell<T> {}
unsafe impl<T> Send for noup_13_SyncCell<T> {}

unsafe fn __static_init_noup_13() -> noup_13_SyncCell<bool> {
    noup_13_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static noup_13: std::sync::OnceLock<noup_13_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn noup_13_get() -> &'static bool {
    &noup_13.get_or_init(|| unsafe { __static_init_noup_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn noup_13_get_mut() -> &'static mut bool {
    let cell = noup_13.get_or_init(|| unsafe { __static_init_noup_13() });
    &mut (*(cell as *const noup_13_SyncCell<bool> as *mut noup_13_SyncCell<bool>)).0
}

pub unsafe fn __cpp2rust_init_globals() {}

// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
//
// `TEMPLATE.CPP` names `Templates`, `TemplateTypes`, `Map`, `GameActive`,
// `ScenarioInit` and `LastTheater`, and `GLOBALS.CPP` supplies them in the
// shipped tree. They are defined here so the five shipped bodies keep their
// spelling; `lib.rs` drives them through the accessors below, and the C++
// harness drives its own definitions from `cpp/extracted/template/templatestub.cpp`.
// ---------------------------------------------------------------------------

const TICK_POOL_CAP: usize = 256;

fn template_default_cell(index: i32) -> CellClass {
    CellClass {
        TType: TemplateType_TEMPLATE_NONE,
        TIcon: 0,
        Overlay: OverlayType_OVERLAY_NONE,
        OverlayData: 0,
        Smudge: SmudgeType_SMUDGE_NONE,
        SmudgeData: 0,
        Land: LandType_LAND_CLEAR,
        CellIndex: index,
        RedrawCount: 0,
        RecalcCount: 0,
    }
}

fn template_default_map() -> MapClass {
    let mut cells: [CellClass; 16384] = [template_default_cell(0); 16384];
    for index in 0..16384 {
        cells[index] = template_default_cell(index as i32);
    }
    MapClass {
        MapCellX: 0,
        MapCellY: 0,
        MapCellWidth: 128,
        MapCellHeight: 128,
        FlagToRedraw: 0,
        SubmitCount: 0,
        RemoveCount: 0,
        Array: cells,
        Flagged: [false; 16384],
    }
}

fn template_default_types() -> TemplateTypeHeapClass {
    let mut types: TemplateTypeHeapClass = unsafe { std::mem::zeroed() };
    types.Active = 0;
    for index in 0..TICK_POOL_CAP {
        let cell = &mut types.Cells[index];
        cell.IsSentient = false;
        cell.IsFootprint = false;
        cell.ImageData = std::ptr::null();
        cell.Type = TemplateType_TEMPLATE_CLEAR1;
        cell.Theater = 0;
        cell.Width = 0;
        cell.Height = 0;
    }
    types
}

static mut TEMPLATE_MAP: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(template_default_map);
static mut TEMPLATE_OBJECTS: std::cell::LazyCell<TemplateHeapClass> =
    std::cell::LazyCell::new(|| TemplateHeapClass::default());
static mut TEMPLATE_TYPES: std::cell::LazyCell<TemplateTypeHeapClass> =
    std::cell::LazyCell::new(template_default_types);
static mut TEMPLATE_GAME_ACTIVE: bool = false;
static mut TEMPLATE_SCENARIO_INIT: i32 = 0;
static mut TEMPLATE_LAST_THEATER: TheaterType = TheaterType_THEATER_TEMPERATE;

/// `EXTERNS.H`'s map, with every cell starting `TEMPLATE_NONE`.
pub unsafe fn map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut TEMPLATE_MAP)
}

/// `EXTERNS.H:...`'s template pool.
pub unsafe fn templates_mut() -> &'static mut TemplateHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut TEMPLATE_OBJECTS)
}

/// `EXTERNS.H:232`'s template-type heap.
pub unsafe fn template_types_mut() -> &'static mut TemplateTypeHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut TEMPLATE_TYPES)
}

/// `EXTERNS.H:313`'s `GameActive`.
pub unsafe fn game_active_mut() -> &'static mut bool {
    &mut *&raw mut TEMPLATE_GAME_ACTIVE
}

/// `EXTERNS.H:315`'s `ScenarioInit`.
pub unsafe fn scenario_init_mut() -> &'static mut i32 {
    &mut *&raw mut TEMPLATE_SCENARIO_INIT
}

/// `GLOBALS.CPP`'s `LastTheater`.
pub unsafe fn last_theater_mut() -> &'static mut TheaterType {
    &mut *&raw mut TEMPLATE_LAST_THEATER
}

/// The shipped `delete this` of `TemplateClass::Mark`: the inline destructor
/// (`if (GameActive) Limbo(); Class = 0;`) followed by the pool operator
/// delete. The pool's memory is static, so the object is never freed with the
/// Rust allocator.
pub unsafe fn CNC_Template_Delete_This_14(object: *mut TemplateClass) {
    if !object.is_null() {
        if *game_active_mut() {
            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));
        }
        (*object).Class = std::ptr::null_mut();
        TemplateClass::operator_delete((object as *mut c_void));
    }
}

/// `TYPE.H`'s two reached virtuals. cpp2rust drops a base method that the
/// derived class overrides; `TemplateTypeClass::Coord_Fixup` is the unit's
/// reached `Coord_Whole`, and the image pointer is the shipped member.
impl ObjectTypeClass {
    #[allow(dead_code)]
    pub unsafe fn Get_Image_Data(&self) -> *const c_void {
        return self.ImageData;
    }
    #[allow(dead_code)]
    pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {
        return coord;
    }
}

impl ObjectClass {
    /// `ABSTRACT.H:129`: the base default the shipped `Unlimbo` calls.
    #[allow(dead_code)]
    pub unsafe fn Can_Enter_Cell(&self, _a0: i16, _facing: c_char) -> MoveType {
        return MoveType_MOVE_OK;
    }

    /// The single-derivative de-virtualisation of `ObjectClass::Class_Of`: the
    /// closure has exactly one concrete object, `TemplateClass`, so the base
    /// accessor reads that object's `Class` pointer.
    #[allow(dead_code)]
    pub unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return (((*((self as *const ObjectClass) as *const TemplateClass)).Class) as *const ObjectTypeClass);
    }
}

/// The derived accessor has the same single cast.
impl TemplateClass {
    pub unsafe fn Class_Of_public(&self) -> *const ObjectTypeClass {
        return (self.Class as *const ObjectTypeClass);
    }
}
