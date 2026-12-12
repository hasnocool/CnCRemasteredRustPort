use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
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
pub type SpeedType = i8;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
pub type OverlayType = i8;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 0;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_GOLD1: OverlayType = 5;
pub const OverlayType_OVERLAY_GOLD2: OverlayType = 6;
pub const OverlayType_OVERLAY_GOLD3: OverlayType = 7;
pub const OverlayType_OVERLAY_GOLD4: OverlayType = 8;
pub const OverlayType_OVERLAY_GEMS1: OverlayType = 9;
pub const OverlayType_OVERLAY_GEMS2: OverlayType = 10;
pub const OverlayType_OVERLAY_GEMS3: OverlayType = 11;
pub const OverlayType_OVERLAY_GEMS4: OverlayType = 12;
pub const OverlayType_OVERLAY_V12: OverlayType = 13;
pub const OverlayType_OVERLAY_V13: OverlayType = 14;
pub const OverlayType_OVERLAY_V14: OverlayType = 15;
pub const OverlayType_OVERLAY_V15: OverlayType = 16;
pub const OverlayType_OVERLAY_V16: OverlayType = 17;
pub const OverlayType_OVERLAY_V17: OverlayType = 18;
pub const OverlayType_OVERLAY_V18: OverlayType = 19;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 20;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 22;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 23;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 24;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 25;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type HousesType = i8;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_COUNT: HousesType = 19;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type GameType = c_char;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 1;
pub const GameType_GAME_COUNT: GameType = 2;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_NONE: WindowNumberType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectTypeClass {
    pub IsFootprint: bool,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub Type: OverlayType,
    pub Land: LandType,
    pub IsWall: bool,
    pub IsCrate: bool,
    pub IsCrushable: bool,
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeHeapClass {
    pub Active: i32,
    pub Cells: [OverlayTypeClass; 256],
}
impl OverlayTypeHeapClass {
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut OverlayTypeClass {
        if ((index) >= (0)) && ((index) < (256)) {
            return (&mut (*this).Cells[(index) as usize] as *mut OverlayTypeClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut OverlayTypeClass {
        return &mut ((*this).Cells[(index) as usize]);
    }
}
impl Default for OverlayTypeHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *mut OverlayTypeClass {
        return &mut (*(unsafe {
            OverlayTypeHeapClass::Ptr(
                &raw mut (*overlay_types_mut()),
                (type_ as i32),
            )
        }));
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
    return (((((128_u32) | ((x) << (8))) | ((128_u32) << (16))) | ((y) << (24))) as u32);
}
pub unsafe fn Coord_Whole_6(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
pub unsafe fn Distance_7(mut c1: u32, mut c2: u32) -> i32 {
    let mut dx: i32 = ((((c1) & (65535_u32)) as i32) - (((c2) & (65535_u32)) as i32));
    let mut dy: i32 =
        (((((c1) >> (16)) & (65535_u32)) as i32) - ((((c2) >> (16)) & (65535_u32)) as i32));
    if ((dx) < (0)) {
        dx = -dx;
    }
    if ((dy) < (0)) {
        dy = -dy;
    }
    let mut lo: i32 = if ((dx) < (dy)) { dx } else { dy };
    let mut hi: i32 = if ((dx) < (dy)) { dy } else { dx };
    return ((hi) + ((lo) >> (1)));
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameType,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub ID: i16,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Owner: HousesType,
    pub Land: LandType,
    pub ClearFoot: u8,
    pub ClearFloat: u8,
    pub RedrawCount: i32,
    pub RecalcCount: i32,
    pub WallUpdateCount: i32,
    pub TiberiumAdjustCount: i32,
}
impl CellClass {
    pub unsafe fn Is_Clear_To_Build(this: *const Self, mut loco: SpeedType) -> bool {
        if ((*scenario_init_mut()) != 0) {
            return (true);
        }
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            return (false);
        }
        if ((loco as i32) == (SpeedType_SPEED_FLOAT as i32)) {
            return (((*this).ClearFloat as i32) != (0));
        }
        return (((*this).ClearFoot as i32) != (0));
    }
    pub unsafe fn Is_Clear_To_Move(
        this: *const Self,
        mut loco: SpeedType,
        mut ignoreinfantry: bool,
        mut ignorevehicles: bool,
        mut zone: i32,
        mut check: MZoneType,
    ) -> bool {
        if ((loco as i32) == (SpeedType_SPEED_WINGED as i32)) {
            return (true);
        }
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            return (false);
        }
        if ((loco as i32) == (SpeedType_SPEED_FLOAT as i32)) {
            return (((*this).ClearFloat as i32) != (0));
        }
        return (((*this).ClearFoot as i32) != (0));
    }
    pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
    }
    pub unsafe fn Wall_Update(this: *mut Self) {
        (*this).WallUpdateCount.postfix_inc();
    }
    pub unsafe fn Tiberium_Adjust(this: *mut Self, mut pregame: bool) -> i32 {
        (*this).TiberiumAdjustCount.postfix_inc();
        return (0);
    }
    pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*this).RecalcCount.postfix_inc();
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            (*this).Land = (*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).Land;
            return;
        }
        (*this).Land = LandType_LAND_CLEAR;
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
    pub ZoneResetCount: i32,
    pub ZoneResetMethod: i32,
    pub OverlapUpCount: i32,
    pub OverlapDownCount: i32,
    pub RemoveCount: i32,
    pub SubmitCount: i32,
    pub FlagToRedraw: i32,
    pub Array: [CellClass; 16384],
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
    pub unsafe fn operator_index_3(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Array[(cell) as usize]);
    }
    pub unsafe fn Zone_Reset(this: *mut Self, mut method: i32) -> bool {
        (*this).ZoneResetCount.postfix_inc();
        (*this).ZoneResetMethod = method;
        return (true);
    }
    pub unsafe fn Overlap_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        (*this).OverlapUpCount.postfix_inc();
    }
    pub unsafe fn Overlap_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        (*this).OverlapDownCount.postfix_inc();
    }
    pub unsafe fn Remove(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        (*this).RemoveCount.postfix_inc();
    }
    pub unsafe fn Submit(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        (*this).SubmitCount.postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*this).FlagToRedraw.postfix_inc();
    }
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
pub struct BuildingClass {
    pub Center: u32,
    pub House: HousesType,
}
impl BuildingClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return ((*this).Center);
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return ((*this).House);
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingHeapClass {
    pub CountValue: i32,
    pub Cells: [BuildingClass; 256],
}
impl BuildingHeapClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).CountValue);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        if ((index) >= (0)) && ((index) < (256)) {
            return (&mut (*this).Cells[(index) as usize] as *mut BuildingClass);
        }
        return std::ptr::null_mut();
    }
}
impl Default for BuildingHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass {
    pub PackLen: i32,
    pub Pack: [c_char; 32000],
    pub EntryCount: i32,
    pub EntryNames: [[c_char; 16]; 16],
    pub EntryTypes: [OverlayType; 16],
    pub SectionPresent: bool,
}
impl CCINIClass {
    pub unsafe fn Clear(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        (*this).PackLen = 0;
        (*this).EntryCount = 0;
        (*this).SectionPresent = false;
        return (true);
    }
    pub unsafe fn Is_Present(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        if !((entry).is_null()) {
            return (false);
        }
        return ((*this).SectionPresent);
    }
    pub unsafe fn Entry_Count(this: *const Self, mut section: *const c_char) -> i32 {
        return ((*this).EntryCount);
    }
    pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut index: i32,
    ) -> *const c_char {
        if ((index) >= (0)) && ((index) < ((*this).EntryCount)) {
            return ((*this).EntryNames[(index) as usize]).as_ptr();
        }
        return std::ptr::null();
    }
    pub unsafe fn Get_OverlayType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: OverlayType,
    ) -> OverlayType {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).EntryCount)) {
                'for_body: {
                    if ((cnc_strcmp((*this).EntryNames[(index) as usize].as_ptr(), entry)) == (0))
                    {
                        return ((*this).EntryTypes[(index) as usize]);
                    }
                }
                index.postfix_inc();
            }
        }
        return (defvalue);
    }
    pub unsafe fn Get_UUBlock(
        this: *const Self,
        mut section: *const c_char,
        mut buffer: *mut c_void,
        mut len: i32,
    ) -> i32 {
        let mut take: i32 = (*this).PackLen;
        if ((take) > (len)) {
            take = len;
        }
        if ((take) > (0)) {
            {
                let mut __tmp_0 = { ((*this).Pack.as_ptr() as *const c_void) };
                let mut __tmp_1 = { (take as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
                }
                buffer
            };
        }
        return (take);
    }
    pub unsafe fn Put_UUBlock(
        this: *mut Self,
        mut section: *const c_char,
        mut block: *const c_void,
        mut len: i32,
    ) -> bool {
        let mut take: i32 = len;
        if ((take) > (::std::mem::size_of::<[c_char; 32000]>() as i32)) {
            take = (::std::mem::size_of::<[c_char; 32000]>() as i32);
        }
        if ((take) > (0)) {
            {
                let mut __tmp_2 = { ((*this).Pack.as_mut_ptr() as *mut c_void) };
                let mut __tmp_3 = { (take as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(block, __tmp_2, __tmp_3)
                }
                __tmp_2
            };
        }
        (*this).PackLen = take;
        return (true);
    }
    pub unsafe fn Add_Entry(
        this: *mut Self,
        mut name: *const c_char,
        mut type_: OverlayType,
    ) {
        if (((*this).EntryCount) < (16)) {
            let mut i: i32 = 0;
            'loop_: while (((*name.offset((i) as isize)) as i32) != (('\0' as c_char) as i32))
                && ((i) < (15))
            {
                (*this).EntryNames[((*this).EntryCount) as usize][(i) as usize] =
                    (*name.offset((i) as isize));
                i.postfix_inc();
            }
            (*this).EntryNames[((*this).EntryCount) as usize][(i) as usize] =
                ('\0' as c_char);
            (*this).EntryTypes[((*this).EntryCount) as usize] = type_;
            (*this).EntryCount.postfix_inc();
            (*this).SectionPresent = true;
        }
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BufferStraw {
    pub ChainTo: *mut BufferStraw,
    pub Buffer: *const c_char,
    pub Pos: i32,
    pub Len: i32,
}
impl BufferStraw {
    pub unsafe fn construct(this: *mut Self, mut buffer: *const c_void, mut len: i32) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer).write((buffer as *const c_char));
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).Len).write(len);
    }
    pub unsafe fn Get_From(this: *mut Self, mut pipe: *mut BufferStraw) {
        (*this).ChainTo = pipe;
    }
    pub unsafe fn Get(this: *mut Self, mut dest: *mut c_void, mut len: i32) -> i32 {
        if !(((*this).ChainTo).is_null()) {
            return (unsafe { BufferStraw::Get(&raw mut (*(*this).ChainTo), dest, len) });
        }
        let mut take: i32 = len;
        if ((take) > (((*this).Len) - ((*this).Pos))) {
            take = (((*this).Len) - ((*this).Pos));
        }
        if ((take) > (0)) {
            {
                let mut __tmp_4 =
                    { ((*this).Buffer.offset(((*this).Pos) as isize) as *const c_void) };
                let mut __tmp_5 = { (take as usize) };
                if __tmp_5 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_4, dest, __tmp_5)
                }
                dest
            };
        }
        (*this).Pos += take;
        return (take);
    }
}
pub type LCWStraw_CompControl = u32;
pub const LCWStraw_CompControl_COMPRESS: LCWStraw_CompControl = 0;
pub const LCWStraw_CompControl_DECOMPRESS: LCWStraw_CompControl = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LCWStraw {
    pub ChainTo: *mut BufferStraw,
    pub Control: LCWStraw_CompControl,
    pub BlockSize: i32,
}
impl LCWStraw {
    pub unsafe fn construct(
        this: *mut Self,
        mut control: LCWStraw_CompControl,
        mut blocksize: i32,
    ) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).BlockSize).write(blocksize);
    }
    pub unsafe fn Get_From(this: *mut Self, mut pipe: *mut BufferStraw) {
        (*this).ChainTo = pipe;
    }
    pub unsafe fn Get(this: *mut Self, mut dest: *mut c_void, mut len: i32) -> i32 {
        if !(((*this).ChainTo).is_null()) {
            return (unsafe { BufferStraw::Get(&raw mut (*(*this).ChainTo), dest, len) });
        }
        return (0);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BufferPipe {
    pub ChainTo: *mut BufferPipe,
    pub Buffer: *mut c_char,
    pub Pos: i32,
    pub Cap: i32,
}
impl BufferPipe {
    pub unsafe fn construct(this: *mut Self, mut buffer: *mut c_void, mut len: i32) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer).write((buffer as *mut c_char));
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).Cap).write(len);
    }
    pub unsafe fn Put_To(this: *mut Self, mut pipe: *mut BufferPipe) {
        (*this).ChainTo = pipe;
    }
    pub unsafe fn Put(this: *mut Self, mut source: *const c_void, mut slen: i32) -> i32 {
        if !(((*this).ChainTo).is_null()) {
            return (unsafe { BufferPipe::Put(&raw mut (*(*this).ChainTo), source, slen) });
        }
        let mut take: i32 = slen;
        if ((take) > (((*this).Cap) - ((*this).Pos))) {
            take = (((*this).Cap) - ((*this).Pos));
        }
        if ((take) > (0)) {
            {
                let mut __tmp_6 =
                    { ((*this).Buffer.offset(((*this).Pos) as isize) as *mut c_void) };
                let mut __tmp_7 = { (take as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_6, __tmp_7)
                }
                __tmp_6
            };
        }
        (*this).Pos += take;
        return (take);
    }
}
pub type LCWPipe_CompControl = u32;
pub const LCWPipe_CompControl_COMPRESS: LCWPipe_CompControl = 0;
pub const LCWPipe_CompControl_DECOMPRESS: LCWPipe_CompControl = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LCWPipe {
    pub ChainTo: *mut BufferPipe,
    pub Control: LCWPipe_CompControl,
    pub BlockSize: i32,
}
impl LCWPipe {
    pub unsafe fn construct(this: *mut Self, mut control: LCWPipe_CompControl, mut blocksize: i32) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).BlockSize).write(blocksize);
    }
    pub unsafe fn Put_To(this: *mut Self, mut pipe: *mut BufferPipe) {
        (*this).ChainTo = pipe;
    }
    pub unsafe fn Put(this: *mut Self, mut source: *const c_void, mut slen: i32) -> i32 {
        if !(((*this).ChainTo).is_null()) {
            return (unsafe { BufferPipe::Put(&raw mut (*(*this).ChainTo), source, slen) });
        }
        return (0);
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
pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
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
            let _object: *const ObjectClass = (this).cast_const();
            let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Remove(
                &raw mut (*map_mut()),
                _object,
                _layer,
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
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (self.IsDown != 0) {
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
            (unsafe { OverlayClass::Mark(&mut *(self as *mut ObjectClass as *mut OverlayClass), MarkType_MARK_UP) });
            (unsafe {
                let _object: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*map_mut()),
                    _object,
                    _layer,
                )
            });
            (unsafe { ObjectClass::Hidden((self as *mut ObjectClass)) });
            self.IsInLimbo = (true as u32);
            self.IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
unsafe fn Unlimbo(&mut self, coord: u32, _a1: i32) -> bool {
        if ((*game_active_mut()) && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*scenario_init_mut()) != 0)
                || (((unsafe { self.Can_Enter_Cell((unsafe { Coord_Cell_4(coord) }), -1_i32) })
                    as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                self.IsInLimbo = (false as u32);
                self.IsToDisplay = (false as u32);
                self.Coord = (unsafe { Coord_Whole_6(coord) });
                if (unsafe { OverlayClass::Mark(&mut *(self as *mut ObjectClass as *mut OverlayClass), MarkType_MARK_DOWN) }) {
                    if (self.IsActive != 0) {
                        if (((unsafe { self.In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _object: *const ObjectClass =
                                    (self as *mut ObjectClass).cast_const();
                                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*map_mut()),
                                    _object,
                                    _layer,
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
#[derive(Copy, Clone)]
pub struct OverlayHeapClass {
    Buffer: *mut c_void,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    FreeFlag: [bool; 512],
}
impl OverlayHeapClass {
    pub unsafe fn Set_Heap(
        this: *mut Self,
        mut buffer: *mut c_void,
        mut count: i32,
        mut size: i32,
    ) {
        (*this).Buffer = buffer;
        (*this).Size = size;
        (*this).TotalCount = if ((count) > (512)) { 512 } else { count };
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (512)) {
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
                (unsafe { OverlayHeapClass::ID((this).cast_const(), (pointer).cast_const()) });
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
            'loop_: while ((i) < (512)) {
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
impl Default for OverlayHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct OverlayClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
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

    pub Class: *mut OverlayTypeClass,
    SaveLoadPadding: [u8; 8],
}
impl OverlayClass {
pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: OverlayType,
        mut pos: i16,
        mut house: HousesType,
    ) {
        (unsafe { ObjectClass::construct_2(&mut *(this as *mut ObjectClass), RTTIType_RTTI_OVERLAY, OverlayHeapClass::ID(&*overlays_mut(), (this as *const c_void))) });
        (&raw mut (*this).Class).write(
            (unsafe {
                OverlayTypeHeapClass::Ptr(
                    &raw mut (*overlay_types_mut()),
                    (type_ as i32),
                )
            }),
        );
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos as i32) != (-1_i32)) {
            (*ToOwn_16_get_mut()) = house;
            (unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), (unsafe { Cell_Coord_5(pos) }), 0) });
            (*ToOwn_16_get_mut()) = HousesType_HOUSE_NONE;
        }
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (unsafe { ObjectClass::construct_1(&mut *(this as *mut ObjectClass), x) });
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
pub unsafe fn to_OverlayType(this: *const Self) -> OverlayType {
        return (*(*this).Class).Type;
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"OVERLAY".as_ptr()).cast_mut();
    }
pub unsafe fn Init() {
        (unsafe {
            OverlayHeapClass::Free_All(
                &raw mut (*overlays_mut()),
            )
        });
    }
pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            OverlayHeapClass::Allocate(
                &raw mut (*overlays_mut()),
            )
        });
        if !(ptr).is_null() {
            (unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut OverlayClass as *mut ObjectClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut OverlayClass)).IsActive = (false as u32);
        }
        (unsafe {
            OverlayHeapClass::Free(
                &raw mut (*overlays_mut()),
                ((ptr as *mut OverlayClass) as *mut c_void),
            )
        });
    }
pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        if ((*new_ini_format_mut()) > (1)) {
            let mut len: i32 = (unsafe {
                let _buffer: *mut c_void =
                    ((*staging_buffer_mut())
                        .as_mut_ptr() as *mut c_void);
                let _len: i32 = (::std::mem::size_of::<[c_char; 32000]>() as i32);
                CCINIClass::Get_UUBlock(&raw const (*ini), c"OverlayPack".as_ptr(), _buffer, _len)
            });
            if ((len) > (0)) {
                let mut bpipe: BufferStraw = std::mem::zeroed();
    BufferStraw::construct(&raw mut bpipe, 
                        ((*staging_buffer_mut())
                            .as_mut_ptr() as *const c_void),
                        len
                    );
                let mut uncomp: LCWStraw = std::mem::zeroed();
    LCWStraw::construct(&raw mut uncomp, LCWStraw_CompControl_DECOMPRESS, ((1024) * (8)));
                (unsafe { LCWStraw::Get_From(&raw mut uncomp, (&mut bpipe as *mut BufferStraw)) });
                {
                    let mut cell: i16 = 0_i16;
                    'loop_: while ((cell as i32) < ((128) * (128))) {
                        'for_body: {
                            let mut classid: OverlayType = 0_i8;
                            (unsafe {
                                let _dest: *mut c_void =
                                    ((&mut classid as *mut OverlayType) as *mut c_void);
                                let _len: i32 = (::std::mem::size_of::<OverlayType>() as i32);
                                LCWStraw::Get(&raw mut uncomp, _dest, _len)
                            });
                            if ((classid as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                                if (((*session_mut())
                                    .Type as i32)
                                    == (GameType_GAME_NORMAL as i32))
                                    || (!((*(unsafe { OverlayTypeClass::As_Reference(classid) }))
                                        .IsCrate))
                                {
                                    if ((cell as i32) >= (128))
                                        && ((cell as i32) <= (((128) * (128)) - (128)))
                                    {
                                        overlay_new_object(classid, cell);
                                        if (*(unsafe { OverlayTypeClass::As_Reference(classid) }))
                                            .IsWall
                                        {
                                            let mut owner: HousesType = HousesType_HOUSE_NONE;
                                            let mut distance: i32 = 2147483647;
                                            {
                                                let mut index: i32 = 0;
                                                'loop__2: while ((index)
                                                    < (unsafe {
                                                        BuildingHeapClass :: Count ( &raw const (*buildings_mut()) , )
                                                    }))
                                                {
                                                    'for_body_2: {
                                                        let mut building: *mut BuildingClass = (unsafe {
                                                            BuildingHeapClass :: Ptr ( &raw mut (*buildings_mut()) , index , )
                                                        });
                                                        let mut newdist: i32 = (unsafe {
                                                            Distance_7(
                                                                (unsafe {
                                                                    BuildingClass::Center_Coord(
                                                                        &raw const (*(building)
                                                                            .cast_const()),
                                                                    )
                                                                }),
                                                                (unsafe { Cell_Coord_5(cell) }),
                                                            )
                                                        });
                                                        if ((newdist) < (distance)) {
                                                            distance = newdist;
                                                            owner = (unsafe {
                                                                BuildingClass::Owner(
                                                                    &raw const (*(building)
                                                                        .cast_const()),
                                                                )
                                                            });
                                                        }
                                                    }
                                                    index.postfix_inc();
                                                }
                                            }
                                            (*(unsafe {
                                                MapClass::operator_index_3(
                                                    &raw mut (*map_mut()),
                                                    cell,
                                                )
                                            }))
                                            .Owner = owner;
                                        }
                                    }
                                }
                            }
                        }
                        cell.postfix_inc();
                    }
                }
            }
        }
        if ((*new_ini_format_mut()) < (2))
            || (unsafe {
                CCINIClass::Is_Present(&raw const (*ini), c"Overlay".as_ptr(), std::ptr::null())
            })
        {
            let mut len: i32 = (unsafe {
                CCINIClass::Entry_Count(
                    &raw const (*ini),
                    (unsafe { OverlayClass::INI_Name() }).cast_const(),
                )
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (len)) {
                    'for_body: {
                        let mut entry: *const c_char = (unsafe {
                            CCINIClass::Get_Entry(
                                &raw const (*ini),
                                (unsafe { OverlayClass::INI_Name() }).cast_const(),
                                index,
                            )
                        });
                        let mut cell: i16 = ((unsafe { cnc_atoi(entry) }) as i16);
                        let mut classid: OverlayType = (unsafe {
                            CCINIClass::Get_OverlayType(
                                &raw const (*ini),
                                (unsafe { OverlayClass::INI_Name() }).cast_const(),
                                entry,
                                OverlayType_OVERLAY_NONE,
                            )
                        });
                        if ((classid as i32) != (OverlayType_OVERLAY_NONE as i32))
                            && ((((*session_mut()).Type
                                as i32)
                                == (GameType_GAME_NORMAL as i32))
                                || (!((*(unsafe { OverlayTypeClass::As_Reference(classid) }))
                                    .IsCrate)))
                        {
                            if ((cell as i32) >= (128))
                                && ((cell as i32) <= (((128) * (128)) - (128)))
                            {
                                overlay_new_object(classid, cell);
                                if (*(unsafe { OverlayTypeClass::As_Reference(classid) })).IsWall {
                                    let mut owner: HousesType = HousesType_HOUSE_NONE;
                                    let mut distance: i32 = 2147483647;
                                    {
                                        let mut index: i32 = 0;
                                        'loop__3: while ((index)
                                            < (unsafe {
                                                BuildingHeapClass::Count(
                                                    &raw const (*buildings_mut()),
                                                )
                                            }))
                                        {
                                            'for_body_3: {
                                                let mut building: *mut BuildingClass = (unsafe {
                                                    BuildingHeapClass::Ptr(
                                                        &raw mut (*buildings_mut()),
                                                        index,
                                                    )
                                                });
                                                let mut newdist: i32 = (unsafe {
                                                    Distance_7(
                                                        (unsafe {
                                                            BuildingClass::Center_Coord(
                                                                &raw const (*(building)
                                                                    .cast_const()),
                                                            )
                                                        }),
                                                        (unsafe { Cell_Coord_5(cell) }),
                                                    )
                                                });
                                                if ((newdist) < (distance)) {
                                                    distance = newdist;
                                                    owner = (unsafe {
                                                        BuildingClass::Owner(
                                                            &raw const (*(building).cast_const()),
                                                        )
                                                    });
                                                }
                                            }
                                            index.postfix_inc();
                                        }
                                    }
                                    (*(unsafe {
                                        MapClass::operator_index_3(
                                            &raw mut (*map_mut()),
                                            cell,
                                        )
                                    }))
                                    .Owner = owner;
                                }
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { OverlayClass::INI_Name() }).cast_const(),
                std::ptr::null(),
            )
        });
        (unsafe { CCINIClass::Clear(&raw mut (*ini), c"OverlayPack".as_ptr(), std::ptr::null()) });
        let mut bpipe: BufferPipe = std::mem::zeroed();
        BufferPipe::construct(&raw mut bpipe,
            ((*staging_buffer_mut())
                .as_mut_ptr() as *mut c_void),
            (::std::mem::size_of::<[c_char; 32000]>() as i32)
        );
        let mut comppipe: LCWPipe = std::mem::zeroed();
    LCWPipe::construct(&raw mut comppipe, LCWPipe_CompControl_COMPRESS, ((1024) * (8)));
        (unsafe { LCWPipe::Put_To(&raw mut comppipe, (&mut bpipe as *mut BufferPipe)) });
        let mut total: i32 = 0;
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_3(
                &raw mut (*map_mut()),
                0_i16,
            )
        })) as *mut CellClass);
        {
            let mut index: i16 = 0_i16;
            'loop_: while ((index as i32) < ((128) * (128))) {
                'for_body: {
                    total += (unsafe {
                        let _source: *const c_void = ((&mut (*cellptr).Overlay
                            as *mut OverlayType)
                            as *const c_void);
                        let _slen: i32 = (::std::mem::size_of::<OverlayType>() as i32);
                        LCWPipe::Put(&raw mut comppipe, _source, _slen)
                    });
                    cellptr.postfix_inc();
                }
                index.postfix_inc();
            }
        }
        if (total != 0) {
            (unsafe {
                CCINIClass::Put_UUBlock(
                    &raw mut (*ini),
                    c"OverlayPack".as_ptr(),
                    ((*staging_buffer_mut())
                        .as_mut_ptr() as *const c_void),
                    total,
                )
            });
        }
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                OverlayHeapClass::ID(
                    &raw const (*overlays_mut()),
                    ((self as *mut OverlayClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (unsafe { ObjectClass::Mark(&mut *(self as *mut OverlayClass as *mut ObjectClass), mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let mut cell: i16 = (unsafe { Coord_Cell_4(self.Coord) });
                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_3(
                        &raw mut (*map_mut()),
                        cell,
                    )
                })) as *mut CellClass);
                if (*self.Class).IsWall {
                    if (unsafe {
                        CellClass::Is_Clear_To_Build(
                            &raw const (*(cellptr).cast_const()),
                            SpeedType_SPEED_TRACK,
                        )
                    }) {
                        (*cellptr).Overlay = (*self.Class).Type;
                        (*cellptr).OverlayData = 0_u8;
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                        (unsafe { CellClass::Wall_Update(&raw mut (*cellptr)) });
                        (unsafe {
                            MapClass::Zone_Reset(
                                &raw mut (*map_mut()),
                                if (*self.Class).IsCrushable {
                                    (MZoneType_MZONE_NORMAL as i32)
                                } else {
                                    ((MZoneType_MZONE_NORMAL as i32)
                                        | (MZoneType_MZONE_CRUSHER as i32))
                                },
                            )
                        });
                        if (((*ToOwn_16_get_mut()) as i32)
                            != (HousesType_HOUSE_NONE as i32))
                        {
                            (*cellptr).Owner =
                                (*ToOwn_16_get_mut());
                        }
                    } else {
                        (unsafe { CNC_Overlay_Delete_This_17((self as *mut OverlayClass)) });
                        return (false);
                    }
                } else {
                    let mut clear: bool = false;
                    if !((*scenario_init_mut()) != 0) {
                        if (((*self.Class).Type as i32) == (OverlayType_OVERLAY_WATER_CRATE as i32))
                        {
                            clear = (unsafe {
                                CellClass::Is_Clear_To_Move(
                                    &raw const (*(cellptr).cast_const()),
                                    SpeedType_SPEED_FLOAT,
                                    false,
                                    false,
                                    -1_i32,
                                    MZoneType_MZONE_NORMAL,
                                )
                            });
                        } else {
                            if (((*self.Class).Type as i32)
                                == (OverlayType_OVERLAY_STEEL_CRATE as i32))
                                || (((*self.Class).Type as i32)
                                    == (OverlayType_OVERLAY_WOOD_CRATE as i32))
                            {
                                clear = (unsafe {
                                    CellClass::Is_Clear_To_Move(
                                        &raw const (*(cellptr).cast_const()),
                                        SpeedType_SPEED_TRACK,
                                        false,
                                        false,
                                        -1_i32,
                                        MZoneType_MZONE_NORMAL,
                                    )
                                });
                            } else {
                                clear = (unsafe {
                                    CellClass::Is_Clear_To_Move(
                                        &raw const (*(cellptr).cast_const()),
                                        SpeedType_SPEED_TRACK,
                                        true,
                                        true,
                                        -1_i32,
                                        MZoneType_MZONE_NORMAL,
                                    )
                                });
                            }
                        }
                    } else {
                        clear = true;
                    }
                    if (((*scenario_init_mut()) != 0)
                        || (((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_NONE as i32)))
                        && (clear)
                    {
                        (*cellptr).Overlay = (*self.Class).Type;
                        (*cellptr).OverlayData = 0_u8;
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                        if (((*self.Class).Land as i32) == (LandType_LAND_TIBERIUM as i32)) {
                            (*cellptr).OverlayData = 1_u8;
                            (unsafe { CellClass::Tiberium_Adjust(&raw mut (*cellptr), false) });
                        }
                    }
                }
                (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_4(self.Coord) });
                    let _object: *mut ObjectClass = (self as *mut OverlayClass as *mut ObjectClass);
                    MapClass::Overlap_Up(
                        &raw mut (*map_mut()),
                        _cell,
                        _object,
                    )
                });
                self.IsDown = (false as u32);
                self.IsInLimbo = (true as u32);
                (unsafe { CNC_Overlay_Delete_This_17((self as *mut OverlayClass)) });
                return (true);
            }
        }
        return (false);
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return (self.Class as *const ObjectTypeClass);
    }
unsafe fn Draw_It(&self, _a0: i32, _a1: i32, _a2: WindowNumberType) {}
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ToOwn_16_SyncCell<T>(T);
impl<T> std::ops::Deref for ToOwn_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ToOwn_16_SyncCell<T> {}
unsafe impl<T> Send for ToOwn_16_SyncCell<T> {}

unsafe fn __static_init_ToOwn_16() -> ToOwn_16_SyncCell<HousesType> {
    ToOwn_16_SyncCell(unsafe {  HousesType_HOUSE_NONE 
    })
}

/// The static, initialised exactly once.
pub static ToOwn_16: std::sync::OnceLock<ToOwn_16_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ToOwn_16_get() -> &'static HousesType {
    &ToOwn_16.get_or_init(|| unsafe { __static_init_ToOwn_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ToOwn_16_get_mut() -> &'static mut HousesType {
    let cell = ToOwn_16.get_or_init(|| unsafe { __static_init_ToOwn_16() });
    &mut (*(cell as *const ToOwn_16_SyncCell<HousesType> as *mut ToOwn_16_SyncCell<HousesType>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *ToOwn_16_get();
}

// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
//
// `OVERLAY.CPP` names `Overlays`, `OverlayTypes`, `Map`, `Buildings`,
// `Session`, `NewINIFormat`, `ScenarioInit`, `GameActive` and
// `_staging_buffer`, and `GLOBALS.CPP` supplies them in the shipped tree. They
// are defined here so the shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/overlay/overlaystub.cpp`.
// ---------------------------------------------------------------------------

const OVERLAY_TYPE_CAP: usize = 256;

fn overlay_default_type() -> OverlayTypeClass {
    OverlayTypeClass {
        Type: OverlayType_OVERLAY_NONE,
        Land: LandType_LAND_CLEAR,
        IsWall: false,
        IsCrate: false,
        IsCrushable: false,
    }
}

fn overlay_default_types() -> OverlayTypeHeapClass {
    OverlayTypeHeapClass {
        Active: 0,
        Cells: [overlay_default_type(); 256],
    }
}

fn overlay_default_cell(index: i32) -> CellClass {
    CellClass {
        ID: index as i16,
        Overlay: OverlayType_OVERLAY_NONE,
        OverlayData: 0,
        Owner: HousesType_HOUSE_NONE,
        Land: LandType_LAND_CLEAR,
        ClearFoot: 1,
        ClearFloat: 1,
        RedrawCount: 0,
        RecalcCount: 0,
        WallUpdateCount: 0,
        TiberiumAdjustCount: 0,
    }
}

fn overlay_default_map() -> MapClass {
    let mut cells: [CellClass; 16384] = [overlay_default_cell(0); 16384];
    for index in 0..16384 {
        cells[index] = overlay_default_cell(index as i32);
    }
    MapClass {
        MapCellX: 0,
        MapCellY: 0,
        MapCellWidth: 128,
        MapCellHeight: 128,
        ZoneResetCount: 0,
        ZoneResetMethod: 0,
        OverlapUpCount: 0,
        OverlapDownCount: 0,
        RemoveCount: 0,
        SubmitCount: 0,
        FlagToRedraw: 0,
        Array: cells,
    }
}

fn overlay_default_building() -> BuildingClass {
    BuildingClass {
        Center: 0,
        House: HousesType_HOUSE_NONE,
    }
}

fn overlay_default_buildings() -> BuildingHeapClass {
    BuildingHeapClass {
        CountValue: 0,
        Cells: [overlay_default_building(); 256],
    }
}

static mut OVERLAY_MAP: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(overlay_default_map);
static mut OVERLAY_POOL: std::cell::LazyCell<OverlayHeapClass> =
    std::cell::LazyCell::new(|| OverlayHeapClass::default());
static mut OVERLAY_TYPES: std::cell::LazyCell<OverlayTypeHeapClass> =
    std::cell::LazyCell::new(overlay_default_types);
static mut OVERLAY_BUILDINGS: std::cell::LazyCell<BuildingHeapClass> =
    std::cell::LazyCell::new(overlay_default_buildings);
static mut OVERLAY_SESSION: SessionClass = SessionClass { Type: GameType_GAME_NORMAL };
static mut OVERLAY_NEW_INI_FORMAT: i32 = 0;
static mut OVERLAY_SCENARIO_INIT: i32 = 0;
static mut OVERLAY_GAME_ACTIVE: bool = false;
static mut OVERLAY_STAGING: [c_char; 32000] = [0; 32000];

/// `EXTERNS.H`'s map, with every cell starting `OVERLAY_NONE`.
pub unsafe fn map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_MAP)
}

/// `EXTERNS.H:213`'s overlay pool.
pub unsafe fn overlays_mut() -> &'static mut OverlayHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_POOL)
}

/// `EXTERNS.H:234`'s overlay-type heap.
pub unsafe fn overlay_types_mut() -> &'static mut OverlayTypeHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_TYPES)
}

/// `GLOBALS.CPP`'s building pool.
pub unsafe fn buildings_mut() -> &'static mut BuildingHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_BUILDINGS)
}

/// `EXTERNS.H:343`'s session.
pub unsafe fn session_mut() -> &'static mut SessionClass {
    &mut *&raw mut OVERLAY_SESSION
}

/// `EXTERNS.H:92`'s INI format selector.
pub unsafe fn new_ini_format_mut() -> &'static mut i32 {
    &mut *&raw mut OVERLAY_NEW_INI_FORMAT
}

/// `EXTERNS.H:315`'s `ScenarioInit`.
pub unsafe fn scenario_init_mut() -> &'static mut i32 {
    &mut *&raw mut OVERLAY_SCENARIO_INIT
}

/// `EXTERNS.H:313`'s `GameActive`.
pub unsafe fn game_active_mut() -> &'static mut bool {
    &mut *&raw mut OVERLAY_GAME_ACTIVE
}

/// `GLOBALS.CPP:139`'s 32000-byte staging buffer.
pub unsafe fn staging_buffer_mut() -> &'static mut [c_char; 32000] {
    &mut *&raw mut OVERLAY_STAGING
}

/// The shipped `new OverlayClass(type, cell)`: the pool operator new followed
/// by the constructor. The constructor may mark itself down and delete itself,
/// exactly as the shipped `new` expression does; the pointer is then only an
/// observation of the allocation that was made.
unsafe fn overlay_new_object(type_: OverlayType, cell: i16) -> *mut OverlayClass {
    let p = OverlayClass::operator_new_1(std::mem::size_of::<OverlayClass>())
        as *mut OverlayClass;
    if !p.is_null() {
        OverlayClass::construct_2(p, type_, cell, HousesType_HOUSE_NONE);
    }
    p
}

/// The shipped `delete this` of `OverlayClass::Mark`: the inline destructor
/// (`if (GameActive) Limbo(); Class = 0;`) followed by the pool operator
/// delete. The pool's memory is static, so the object is never freed with the
/// Rust allocator.
pub unsafe fn CNC_Overlay_Delete_This_17(object: *mut OverlayClass) {
    if !object.is_null() {
        if *game_active_mut() {
            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));
        }
        (*object).Class = std::ptr::null_mut();
        OverlayClass::operator_delete(object as *mut c_void);
    }
}

impl ObjectClass {
    /// `ABSTRACT.H:129`: the base default the shipped `Unlimbo` calls.
    #[allow(dead_code)]
    pub unsafe fn Can_Enter_Cell(&self, _a0: i16, _facing: i32) -> MoveType {
        return MoveType_MOVE_OK;
    }
}
