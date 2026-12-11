extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type GameType = libc::c_char;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 1;
pub const GameType_GAME_COUNT: GameType = 2;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_NONE: WindowNumberType = 0;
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
    pub IsFootprint: bool,
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFootprint).write(false);
    }
}
impl DestructibleUnsafe for ObjectTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct OverlayTypeClass {
    pub Type: OverlayType,
    pub Land: LandType,
    pub IsWall: bool,
    pub IsCrate: bool,
    pub IsCrushable: bool,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).IsWall).write(false);
        (&raw mut (*this).IsCrate).write(false);
        (&raw mut (*this).IsCrushable).write(false);
    }
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
impl DefaultConstructibleUnsafe for OverlayTypeHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Active).write(0);
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for OverlayTypeHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeHeapClass = <OverlayTypeHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *mut OverlayTypeClass {
        return &mut (*(unsafe {
            OverlayTypeHeapClass::Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_0)),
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameType,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_9)) != 0) {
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
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0_i16);
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).ClearFoot).write(1_u8);
        (&raw mut (*this).ClearFloat).write(1_u8);
        (&raw mut (*this).RedrawCount).write(0);
        (&raw mut (*this).RecalcCount).write(0);
        (&raw mut (*this).WallUpdateCount).write(0);
        (&raw mut (*this).TiberiumAdjustCount).write(0);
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
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(128);
        (&raw mut (*this).MapCellHeight).write(128);
        (&raw mut (*this).ZoneResetCount).write(0);
        (&raw mut (*this).ZoneResetMethod).write(0);
        (&raw mut (*this).OverlapUpCount).write(0);
        (&raw mut (*this).OverlapDownCount).write(0);
        (&raw mut (*this).RemoveCount).write(0);
        (&raw mut (*this).SubmitCount).write(0);
        (&raw mut (*this).FlagToRedraw).write(0);
        (&raw mut (*this).Array).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((128) * (128))) {
                'for_body: {
                    (*this).Array[(i) as usize].ID = (i as i16);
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
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Center).write(0_u32);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = <BuildingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for BuildingHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CountValue).write(0);
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: BuildingClass = <BuildingClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for BuildingHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingHeapClass = <BuildingHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCINIClass {
    pub PackLen: i32,
    pub Pack: [libc::c_char; 32000],
    pub EntryCount: i32,
    pub EntryNames: [[libc::c_char; 16]; 16],
    pub EntryTypes: [OverlayType; 16],
    pub SectionPresent: bool,
}
impl CCINIClass {
    pub unsafe fn Clear(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> bool {
        (*this).PackLen = 0;
        (*this).EntryCount = 0;
        (*this).SectionPresent = false;
        return (true);
    }
    pub unsafe fn Is_Present(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> bool {
        if !((entry).is_null()) {
            return (false);
        }
        return ((*this).SectionPresent);
    }
    pub unsafe fn Entry_Count(this: *const Self, mut section: *const libc::c_char) -> i32 {
        return ((*this).EntryCount);
    }
    pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut index: i32,
    ) -> *const libc::c_char {
        if ((index) >= (0)) && ((index) < ((*this).EntryCount)) {
            return ((*this).EntryNames[(index) as usize]).as_ptr();
        }
        return std::ptr::null();
    }
    pub unsafe fn Get_OverlayType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: OverlayType,
    ) -> OverlayType {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).EntryCount)) {
                'for_body: {
                    if ((libc::strcmp((*this).EntryNames[(index) as usize].as_ptr(), entry)) == (0))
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
        mut section: *const libc::c_char,
        mut buffer: *mut ::libc::c_void,
        mut len: i32,
    ) -> i32 {
        let mut take: i32 = (*this).PackLen;
        if ((take) > (len)) {
            take = len;
        }
        if ((take) > (0)) {
            {
                let mut __tmp_0 = { ((*this).Pack.as_ptr() as *const ::libc::c_void) };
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
        mut section: *const libc::c_char,
        mut block: *const ::libc::c_void,
        mut len: i32,
    ) -> bool {
        let mut take: i32 = len;
        if ((take) > (::std::mem::size_of::<[libc::c_char; 32000]>() as i32)) {
            take = (::std::mem::size_of::<[libc::c_char; 32000]>() as i32);
        }
        if ((take) > (0)) {
            {
                let mut __tmp_2 = { ((*this).Pack.as_mut_ptr() as *mut ::libc::c_void) };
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
        mut name: *const libc::c_char,
        mut type_: OverlayType,
    ) {
        if (((*this).EntryCount) < (16)) {
            let mut i: i32 = 0;
            'loop_: while (((*name.offset((i) as isize)) as i32) != (('\0' as libc::c_char) as i32))
                && ((i) < (15))
            {
                (*this).EntryNames[((*this).EntryCount) as usize][(i) as usize] =
                    (*name.offset((i) as isize));
                i.postfix_inc();
            }
            (*this).EntryNames[((*this).EntryCount) as usize][(i) as usize] =
                ('\0' as libc::c_char);
            (*this).EntryTypes[((*this).EntryCount) as usize] = type_;
            (*this).EntryCount.postfix_inc();
            (*this).SectionPresent = true;
        }
    }
}
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PackLen).write(0);
        (&raw mut (*this).Pack).write([(0 as libc::c_char); 32000]);
        (&raw mut (*this).EntryCount).write(0);
        (&raw mut (*this).EntryNames).write([[(0 as libc::c_char); 16]; 16]);
        (&raw mut (*this).EntryTypes).write([0_i8; 16]);
        (&raw mut (*this).SectionPresent).write(false);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).EntryNames[(i) as usize][(0) as usize] = ('\0' as libc::c_char);
                    (*this).EntryTypes[(i) as usize] = OverlayType_OVERLAY_NONE;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = <CCINIClass>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BufferStraw {
    pub ChainTo: *mut BufferStraw,
    pub Buffer: *const libc::c_char,
    pub Pos: i32,
    pub Len: i32,
}
impl BufferStraw {
    pub unsafe fn construct(this: *mut Self, mut buffer: *const ::libc::c_void, mut len: i32) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer).write((buffer as *const libc::c_char));
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).Len).write(len);
    }
    pub unsafe fn Get_From(this: *mut Self, mut pipe: *mut BufferStraw) {
        (*this).ChainTo = pipe;
    }
    pub unsafe fn Get(this: *mut Self, mut dest: *mut ::libc::c_void, mut len: i32) -> i32 {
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
                    { ((*this).Buffer.offset(((*this).Pos) as isize) as *const ::libc::c_void) };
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
    pub unsafe fn Get(this: *mut Self, mut dest: *mut ::libc::c_void, mut len: i32) -> i32 {
        if !(((*this).ChainTo).is_null()) {
            return (unsafe { BufferStraw::Get(&raw mut (*(*this).ChainTo), dest, len) });
        }
        return (0);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BufferPipe {
    pub ChainTo: *mut BufferPipe,
    pub Buffer: *mut libc::c_char,
    pub Pos: i32,
    pub Cap: i32,
}
impl BufferPipe {
    pub unsafe fn construct(this: *mut Self, mut buffer: *mut ::libc::c_void, mut len: i32) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer).write((buffer as *mut libc::c_char));
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).Cap).write(len);
    }
    pub unsafe fn Put_To(this: *mut Self, mut pipe: *mut BufferPipe) {
        (*this).ChainTo = pipe;
    }
    pub unsafe fn Put(this: *mut Self, mut source: *const ::libc::c_void, mut slen: i32) -> i32 {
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
                    { ((*this).Buffer.offset(((*this).Pos) as isize) as *mut ::libc::c_void) };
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
    pub unsafe fn Put(this: *mut Self, mut source: *const ::libc::c_void, mut slen: i32) -> i32 {
        if !(((*this).ChainTo).is_null()) {
            return (unsafe { BufferPipe::Put(&raw mut (*(*this).ChainTo), source, slen) });
        }
        return (0);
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
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).Next = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayHeapClass {
    Buffer: *mut ::libc::c_void,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    FreeFlag: [bool; 512],
}
impl OverlayHeapClass {
    pub unsafe fn Set_Heap(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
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
impl DefaultConstructibleUnsafe for OverlayHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).TotalCount).write(0);
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).FreeFlag).write([false; 512]);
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
}
impl Default for OverlayHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayHeapClass = <OverlayHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl ObjectClass {}
impl ObjectClass {}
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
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
            let _object: *const ObjectClass = (this).cast_const();
            let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Remove(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
                _object,
                _layer,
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
}
impl ObjectClass {
    unsafe fn Limbo(&mut self) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_8))
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players((self as *mut ObjectClass)) });
            (unsafe { ObjectClass::Detach_All((self as *mut ObjectClass), true) });
            (unsafe { self.Mark(MarkType_MARK_UP) });
            (unsafe {
                let _object: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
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
}
impl ObjectClass {
    unsafe fn Unlimbo(&mut self, coord: u32, _a1: i32) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_8)) && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_9)) != 0)
                || (((unsafe { self.Can_Enter_Cell((unsafe { Coord_Cell_4(coord) }), -1_i32) })
                    as i32)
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
                                let _object: *const ObjectClass =
                                    (self as *mut ObjectClass).cast_const();
                                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_13,
                                    )),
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
#[cpp_into(OverlayType, to_OverlayType)]
pub struct OverlayClass {
    pub Class: *mut OverlayTypeClass,
    SaveLoadPadding: [u8; 8],
}
impl OverlayClass {
    pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: OverlayType,
        mut pos: i16,
        mut house: HousesType,
    ) {
        (&raw mut (*this).Class).write(
            (unsafe {
                OverlayTypeHeapClass::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_0)),
                    (type_ as i32),
                )
            }),
        );
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos as i32) != (-1_i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_16)) = house;
            (unsafe { (*this).Unlimbo((unsafe { Cell_Coord_5(pos) }), 0) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_16)) = HousesType_HOUSE_NONE;
        }
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
    pub unsafe fn to_OverlayType(this: *const Self) -> OverlayType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"OVERLAY".as_ptr()).cast_mut();
    }
}
impl DestructibleUnsafe for OverlayClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_8)) {
            (unsafe { (*this).Limbo() });
        }
        (*this).Class = std::ptr::null_mut();
    }
}
static mut ToOwn_16: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
impl OverlayClass {
    pub unsafe fn Init() {
        (unsafe {
            OverlayHeapClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_15)),
            )
        });
    }
}
impl OverlayClass {
    pub unsafe fn operator_new_1(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            OverlayHeapClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_15)),
            )
        });
        if !(ptr).is_null() {
            (unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut OverlayClass))) });
        }
        return (ptr);
    }
}
impl OverlayClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut OverlayClass)).IsActive = (false as u32);
        }
        (unsafe {
            OverlayHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_15)),
                ((ptr as *mut OverlayClass) as *mut ::libc::c_void),
            )
        });
    }
}
impl OverlayClass {}
impl OverlayClass {
    pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_10)) > (1)) {
            let mut len: i32 = (unsafe {
                let _buffer: *mut ::libc::c_void =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_11))
                        .as_mut_ptr() as *mut ::libc::c_void);
                let _len: i32 = (::std::mem::size_of::<[libc::c_char; 32000]>() as i32);
                CCINIClass::Get_UUBlock(&raw const (*ini), c"OverlayPack".as_ptr(), _buffer, _len)
            });
            if ((len) > (0)) {
                object_unsafe!(
                    bpipe,
                    BufferStraw(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_11))
                            .as_mut_ptr() as *const ::libc::c_void),
                        len
                    )
                );
                object_unsafe!(
                    uncomp,
                    LCWStraw(LCWStraw_CompControl_DECOMPRESS, ((1024) * (8)))
                );
                (unsafe { LCWStraw::Get_From(&raw mut uncomp, (&mut bpipe as *mut BufferStraw)) });
                {
                    let mut cell: i16 = 0_i16;
                    'loop_: while ((cell as i32) < ((128) * (128))) {
                        'for_body: {
                            let mut classid: OverlayType = 0_i8;
                            (unsafe {
                                let _dest: *mut ::libc::c_void =
                                    ((&mut classid as *mut OverlayType) as *mut ::libc::c_void);
                                let _len: i32 = (::std::mem::size_of::<OverlayType>() as i32);
                                LCWStraw::Get(&raw mut uncomp, _dest, _len)
                            });
                            if ((classid as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_12))
                                    .Type as i32)
                                    == (GameType_GAME_NORMAL as i32))
                                    || (!((*(unsafe { OverlayTypeClass::As_Reference(classid) }))
                                        .IsCrate))
                                {
                                    if ((cell as i32) >= (128))
                                        && ((cell as i32) <= (((128) * (128)) - (128)))
                                    {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_3(
                                                __p,
                                                classid,
                                                cell,
                                                HousesType_HOUSE_NONE,
                                            );
                                            __p
                                        };
                                        if (*(unsafe { OverlayTypeClass::As_Reference(classid) }))
                                            .IsWall
                                        {
                                            let mut owner: HousesType = HousesType_HOUSE_NONE;
                                            let mut distance: i32 = 2147483647;
                                            {
                                                let mut index: i32 = 0;
                                                'loop_: while ((index)
                                                    < (unsafe {
                                                        BuildingHeapClass :: Count ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_14)) , )
                                                    }))
                                                {
                                                    'for_body: {
                                                        let mut building: *mut BuildingClass = (unsafe {
                                                            BuildingHeapClass :: Ptr ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_14)) , index , )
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
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_13,
                                                    )),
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_10)) < (2))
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
                        let mut entry: *const libc::c_char = (unsafe {
                            CCINIClass::Get_Entry(
                                &raw const (*ini),
                                (unsafe { OverlayClass::INI_Name() }).cast_const(),
                                index,
                            )
                        });
                        let mut cell: i16 = ((unsafe { atoi_18(entry) }) as i16);
                        let mut classid: OverlayType = (unsafe {
                            CCINIClass::Get_OverlayType(
                                &raw const (*ini),
                                (unsafe { OverlayClass::INI_Name() }).cast_const(),
                                entry,
                                OverlayType_OVERLAY_NONE,
                            )
                        });
                        if ((classid as i32) != (OverlayType_OVERLAY_NONE as i32))
                            && ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_12)).Type
                                as i32)
                                == (GameType_GAME_NORMAL as i32))
                                || (!((*(unsafe { OverlayTypeClass::As_Reference(classid) }))
                                    .IsCrate)))
                        {
                            if ((cell as i32) >= (128))
                                && ((cell as i32) <= (((128) * (128)) - (128)))
                            {
                                {
                                    let __p: *mut OverlayClass =
                                        Box::leak(Box::new(<OverlayClass>::zero_init()));
                                    OverlayClass::construct_3(
                                        __p,
                                        classid,
                                        cell,
                                        HousesType_HOUSE_NONE,
                                    );
                                    __p
                                };
                                if (*(unsafe { OverlayTypeClass::As_Reference(classid) })).IsWall {
                                    let mut owner: HousesType = HousesType_HOUSE_NONE;
                                    let mut distance: i32 = 2147483647;
                                    {
                                        let mut index: i32 = 0;
                                        'loop_: while ((index)
                                            < (unsafe {
                                                BuildingHeapClass::Count(
                                                    &raw const (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Buildings_14,
                                                    )),
                                                )
                                            }))
                                        {
                                            'for_body: {
                                                let mut building: *mut BuildingClass = (unsafe {
                                                    BuildingHeapClass::Ptr(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Buildings_14,
                                                        )),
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
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_13,
                                            )),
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
}
impl OverlayClass {
    pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { OverlayClass::INI_Name() }).cast_const(),
                std::ptr::null(),
            )
        });
        (unsafe { CCINIClass::Clear(&raw mut (*ini), c"OverlayPack".as_ptr(), std::ptr::null()) });
        object_unsafe!(
            bpipe,
            BufferPipe(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_11)).as_mut_ptr()
                    as *mut ::libc::c_void),
                (::std::mem::size_of::<[libc::c_char; 32000]>() as i32)
            )
        );
        object_unsafe!(
            comppipe,
            LCWPipe(LCWPipe_CompControl_COMPRESS, ((1024) * (8)))
        );
        (unsafe { LCWPipe::Put_To(&raw mut comppipe, (&mut bpipe as *mut BufferPipe)) });
        let mut total: i32 = 0;
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
                0_i16,
            )
        })) as *mut CellClass);
        {
            let mut index: i16 = 0_i16;
            'loop_: while ((index as i32) < ((128) * (128))) {
                'for_body: {
                    total += (unsafe {
                        let _source: *const ::libc::c_void = ((&mut (*cellptr).Overlay
                            as *mut OverlayType)
                            as *const ::libc::c_void);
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
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_11))
                        .as_mut_ptr() as *const ::libc::c_void),
                    total,
                )
            });
        }
    }
}
unsafe impl ObjectClass for OverlayClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                OverlayHeapClass::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_15)),
                    ((self as *mut OverlayClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (unsafe { self.Mark(mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let cell: i16 = (unsafe { Coord_Cell_4(self.Coord) });
                let cellptr: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
                                if (*self.Class).IsCrushable {
                                    (MZoneType_MZONE_NORMAL as i32)
                                } else {
                                    ((MZoneType_MZONE_NORMAL as i32)
                                        | (MZoneType_MZONE_CRUSHER as i32))
                                },
                            )
                        });
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_16)) as i32)
                            != (HousesType_HOUSE_NONE as i32))
                        {
                            (*cellptr).Owner =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_16));
                        }
                    } else {
                        (unsafe { CNC_Overlay_Delete_This_17((self as *mut OverlayClass)) });
                        return (false);
                    }
                } else {
                    let clear: bool = false;
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_9)) != 0) {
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
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_9)) != 0)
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
                    let _object: *mut ObjectClass = (self as *mut OverlayClass);
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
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
        return &(*self.Class);
    }
    unsafe fn Draw_It(&self, _a0: i32, _a1: i32, _a2: WindowNumberType) {}
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                OverlayHeapClass::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_15)),
                    ((self as *mut OverlayClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (unsafe { self.Mark(mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let cell: i16 = (unsafe { Coord_Cell_4(self.Coord) });
                let cellptr: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
                                if (*self.Class).IsCrushable {
                                    (MZoneType_MZONE_NORMAL as i32)
                                } else {
                                    ((MZoneType_MZONE_NORMAL as i32)
                                        | (MZoneType_MZONE_CRUSHER as i32))
                                },
                            )
                        });
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_16)) as i32)
                            != (HousesType_HOUSE_NONE as i32))
                        {
                            (*cellptr).Owner =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_16));
                        }
                    } else {
                        (unsafe { CNC_Overlay_Delete_This_17((self as *mut OverlayClass)) });
                        return (false);
                    }
                } else {
                    let clear: bool = false;
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_9)) != 0) {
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
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_9)) != 0)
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
                    let _object: *mut ObjectClass = (self as *mut OverlayClass);
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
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
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ToOwn_16);
}
