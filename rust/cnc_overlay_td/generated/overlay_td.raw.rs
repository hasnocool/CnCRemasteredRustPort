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
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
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
pub const LandType_LAND_COUNT: LandType = 7;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type OverlayType = i8;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_CONCRETE: OverlayType = 0;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 5;
pub const OverlayType_OVERLAY_TIBERIUM1: OverlayType = 6;
pub const OverlayType_OVERLAY_TIBERIUM2: OverlayType = 7;
pub const OverlayType_OVERLAY_TIBERIUM3: OverlayType = 8;
pub const OverlayType_OVERLAY_TIBERIUM4: OverlayType = 9;
pub const OverlayType_OVERLAY_TIBERIUM5: OverlayType = 10;
pub const OverlayType_OVERLAY_TIBERIUM6: OverlayType = 11;
pub const OverlayType_OVERLAY_TIBERIUM7: OverlayType = 12;
pub const OverlayType_OVERLAY_TIBERIUM8: OverlayType = 13;
pub const OverlayType_OVERLAY_TIBERIUM9: OverlayType = 14;
pub const OverlayType_OVERLAY_TIBERIUM10: OverlayType = 15;
pub const OverlayType_OVERLAY_TIBERIUM11: OverlayType = 16;
pub const OverlayType_OVERLAY_TIBERIUM12: OverlayType = 17;
pub const OverlayType_OVERLAY_ROAD: OverlayType = 18;
pub const OverlayType_OVERLAY_SQUISH: OverlayType = 19;
pub const OverlayType_OVERLAY_V12: OverlayType = 20;
pub const OverlayType_OVERLAY_V13: OverlayType = 21;
pub const OverlayType_OVERLAY_V14: OverlayType = 22;
pub const OverlayType_OVERLAY_V15: OverlayType = 23;
pub const OverlayType_OVERLAY_V16: OverlayType = 24;
pub const OverlayType_OVERLAY_V17: OverlayType = 25;
pub const OverlayType_OVERLAY_V18: OverlayType = 26;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 27;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 28;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 29;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 30;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type HousesType = i8;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type DirType = u8;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 1;
pub const DirType_DIR_E: DirType = 2;
pub const DirType_DIR_SE: DirType = 3;
pub const DirType_DIR_S: DirType = 4;
pub const DirType_DIR_SW: DirType = 5;
pub const DirType_DIR_W: DirType = 6;
pub const DirType_DIR_NW: DirType = 7;
pub const DirType_DIR_COUNT: DirType = 8;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub type GameType = libc::c_char;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 1;
pub const GameType_GAME_COUNT: GameType = 2;
pub type SmudgeType = i8;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 0;
pub type TemplateType = u8;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub unsafe fn Cell_X_0(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_1(mut cell: i16) -> i32 {
    return ((((((cell as u16) as i32) >> (7)) as u32) & (127_u32)) as i32);
}
pub unsafe fn XY_Cell_2(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Coord_Cell_3(mut coord: u32) -> i16 {
    let mut xcell: u32 = (((coord as u32) >> (8)) & (255_u32));
    let mut ycell: u32 = (((coord as u32) >> (24)) & (255_u32));
    return ((((xcell) & (127_u32)) | (((ycell) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_4(mut cell: i16) -> u32 {
    let mut x: u32 = (((cell as u16) as u32) & (127_u32));
    let mut y: u32 = (((((cell as u16) as i32) >> (7)) as u32) & (127_u32));
    return (((((((256) / (2)) as u32) | ((x) << (8))) | ((((256) / (2)) << (16)) as u32))
        | ((y) << (24))) as u32);
}
pub unsafe fn Coord_Whole_5(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
pub unsafe fn Adjacent_Cell_6(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_7))[(dir) as usize] as i32))
        as i16);
}
static mut AdjacentCell_7: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
    [
        (-(128) as i16),
        (-((128) - (1)) as i16),
        1_i16,
        (((128) + (1)) as i16),
        128_i16,
        (((128) - (1)) as i16),
        (-1_i32 as i16),
        (-((128) + (1)) as i16),
    ]
});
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
pub struct GroundType {
    pub Color: i32,
    pub Cost: [u8; 7],
    pub Build: bool,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsGross: u32,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsGross).write((false as u32));
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = <SpecialClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn overlay_is_delim_16(mut c: libc::c_char, mut delim: *const libc::c_char) -> bool {
    {
        let mut i: i32 = 0;
        'loop_: while (((*delim.offset((i) as isize)) as i32) != (('\0' as libc::c_char) as i32)) {
            'for_body: {
                if (((*delim.offset((i) as isize)) as i32) == (c as i32)) {
                    return (true);
                }
            }
            i.postfix_inc();
        }
    }
    return (false);
}
pub unsafe fn overlay_strtok_17(
    mut s: *mut libc::c_char,
    mut delim: *const libc::c_char,
) -> *mut libc::c_char {
    let mut p: *mut libc::c_char = if (!((s).is_null())) {
        s
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayStrtokState_15))
    };
    if (p).is_null() {
        return std::ptr::null_mut();
    }
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (unsafe { overlay_is_delim_16((*p), delim) })
    {
        p.postfix_inc();
    }
    if (((*p) as i32) == (('\0' as libc::c_char) as i32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayStrtokState_15)) =
            std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut start: *mut libc::c_char = p;
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (!(unsafe { overlay_is_delim_16((*p), delim) }))
    {
        p.postfix_inc();
    }
    if (((*p) as i32) != (('\0' as libc::c_char) as i32)) {
        (*p) = ('\0' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayStrtokState_15)) =
            p.offset((1) as isize);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayStrtokState_15)) =
            std::ptr::null_mut();
    }
    return (start);
}
pub unsafe fn overlay_strcat_18(
    mut dst: *mut libc::c_char,
    mut src: *const libc::c_char,
) -> *mut libc::c_char {
    let mut p: *mut libc::c_char = dst;
    'loop_: while ((*p) != 0) {
        p.postfix_inc();
    }
    'loop_: while (((match ({ (*src.postfix_inc()) }, &mut (*p.postfix_inc())) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = __tmp_0;
            (*__tmp_1)
        }
    }) as i32)
        != (('\0' as libc::c_char) as i32))
    {}
    return (dst);
}
pub unsafe fn overlay_strcspn_19(
    mut s: *const libc::c_char,
    mut reject: *const libc::c_char,
) -> i32 {
    let mut count: i32 = 0;
    'loop_: while (((*s.offset((count) as isize)) as i32) != (('\0' as libc::c_char) as i32)) {
        'for_body: {
            {
                let mut i: i32 = 0;
                'loop_: while (((*reject.offset((i) as isize)) as i32)
                    != (('\0' as libc::c_char) as i32))
                {
                    'for_body: {
                        if (((*s.offset((count) as isize)) as i32)
                            == ((*reject.offset((i) as isize)) as i32))
                        {
                            return (count);
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        count.postfix_inc();
    }
    return (count);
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
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl ObjectTypeClass {
    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const libc::c_char) {
        let mut i: i32 = 0;
        'loop_: while ((!((buf).is_null()))
            && (((*buf.offset((i) as isize)) as i32) != (('\0' as libc::c_char) as i32)))
            && ((i) < ((::std::mem::size_of::<[libc::c_char; 9]>() as i32) - (1)))
        {
            'for_body: {
                (*this).IniName[(i) as usize] = (*buf.offset((i) as isize));
            }
            i.postfix_inc();
        }
        (*this).IniName[(i) as usize] = ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
    pub FullName: i32,
    pub Land: LandType,
    pub IsWall: bool,
    pub IsCrate: bool,
    pub IsCrushable: bool,
}
impl OverlayTypeClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: OverlayType,
        mut name: *const libc::c_char,
        mut land: LandType,
        mut iswall: bool,
        mut iscrate: bool,
        mut iscrushable: bool,
    ) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Land).write(land);
        (&raw mut (*this).IsWall).write(iswall);
        (&raw mut (*this).IsCrate).write(iscrate);
        (&raw mut (*this).IsCrushable).write(iscrushable);
        (unsafe { ObjectTypeClass::Set_Name(this, name) });
    }
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).FullName).write(0);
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AbstractClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Owner: HousesType,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Land: LandType,
    pub CellIndex: i32,
    pub RedrawCount: i32,
    pub RecalcCount: i32,
    pub WallUpdateCount: i32,
    pub TiberiumAdjustCount: i32,
    pub ConcreteCalcCount: i32,
}
impl CellClass {
    pub unsafe fn Cell_Terrain(this: *const Self) -> *mut TerrainClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return ((*this).Land);
    }
    pub unsafe fn Cell_Number(this: *const Self) -> i16 {
        return ((*this).CellIndex as i16);
    }
    pub unsafe fn Adjacent_Cell_12(this: *mut Self, mut face: FacingType) -> *mut CellClass {
        return ((unsafe {
            CellClass::Adjacent_Cell_11(&raw const (*(this as *const CellClass)), face)
        }) as *mut CellClass);
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Smudge).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).SmudgeData).write(0_u8);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).CellIndex).write(0);
        (&raw mut (*this).RedrawCount).write(0);
        (&raw mut (*this).RecalcCount).write(0);
        (&raw mut (*this).WallUpdateCount).write(0);
        (&raw mut (*this).TiberiumAdjustCount).write(0);
        (&raw mut (*this).ConcreteCalcCount).write(0);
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
    pub OverlapUpCount: i32,
    pub OverlapDownCount: i32,
    pub Array: [CellClass; 16384],
}
impl MapClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if (((cell as u32) & (61440_u32)) != 0) {
            return (false);
        }
        return (((((unsafe { Cell_X_0(cell) }) - ((*this).MapCellX)) as u32)
            < ((*this).MapCellWidth as u32))
            && ((((unsafe { Cell_Y_1(cell) }) - ((*this).MapCellY)) as u32)
                < ((*this).MapCellHeight as u32)));
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_6(this: *const Self, mut cell: i32) -> *const CellClass {
        return &((*this).Array[(cell) as usize]);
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
    pub unsafe fn Overlap_Up(this: *mut Self, mut _a0: i16, mut _a1: *mut ObjectClass) {
        (*this).OverlapUpCount.postfix_inc();
    }
    pub unsafe fn Overlap_Down(this: *mut Self, mut _a0: i16, mut _a1: *mut ObjectClass) {
        (*this).OverlapDownCount.postfix_inc();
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
        (&raw mut (*this).OverlapUpCount).write(0);
        (&raw mut (*this).OverlapDownCount).write(0);
        (&raw mut (*this).Array).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((128) * (128))) {
                'for_body: {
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
pub struct ObjectClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut ::libc::c_void,
    pub Strength: i16,
    pub ObjectPadding: [u8; 16],
}
impl ObjectClass {
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).ObjectPadding).write([0_u8; 16]);
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayHeapClass {
    pub ActiveCount: i32,
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
    pub TotalCount: i32,
    pub FreeFlag: [bool; 512],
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
            if (((index) >= (0)) && ((index) < ((*this).TotalCount)))
                && ((*this).FreeFlag[(index) as usize])
            {
                (*this).ActiveCount.postfix_dec();
                (*this).FreeFlag[(index) as usize] = false;
                return ((true) as i32);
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
}
impl DefaultConstructibleUnsafe for OverlayHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).TotalCount).write(0);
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
impl CellClass {
    pub unsafe fn Is_Generally_Clear(this: *const Self, mut ignore_cloaked: bool) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_10)) != 0) {
            return (true);
        }
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
            && ((((*this).Overlay as i32) == (OverlayType_OVERLAY_FLAG_SPOT as i32))
                || ((*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).IsWall))
        {
            return (false);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_8))
            [(unsafe { CellClass::Land_Type(this) }) as usize]
            .Build);
    }
}
impl CellClass {
    pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Wall_Update(this: *mut Self) {
        (*this).WallUpdateCount.postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Tiberium_Adjust(this: *mut Self, mut pregame: bool) -> i32 {
        (*this).TiberiumAdjustCount.postfix_inc();
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            if (((*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).Land as i32)
                == (LandType_LAND_TIBERIUM as i32))
            {
                let mut count: i32 = 0;
                {
                    let mut f: i32 = 0;
                    'loop_: while ((f) < (FacingType_FACING_COUNT as i32)) {
                        'for_body: {
                            let mut adj: *mut CellClass =
                                (unsafe { CellClass::Adjacent_Cell_12(this, ((f) as FacingType)) });
                            if ((!(adj).is_null())
                                && (((*adj).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)))
                                && (((*(unsafe { OverlayTypeClass::As_Reference((*adj).Overlay) }))
                                    .Land as i32)
                                    == (LandType_LAND_TIBERIUM as i32))
                            {
                                count.postfix_inc();
                            }
                        }
                        f.postfix_inc();
                    }
                }
                (*this).OverlayData = ((*std::cell::LazyCell::force_mut(&mut *&raw mut _adj_23))
                    [(count) as usize] as u8);
                return (((((*this).OverlayData as i32) + (1)) * (25)) as i32);
            }
        }
        return (0);
    }
}
static mut _adj_23: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 4, 6, 7, 8, 10, 11] });
impl CellClass {
    pub unsafe fn Concrete_Calc(this: *mut Self) {
        (*this).ConcreteCalcCount.postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*this).RecalcCount.postfix_inc();
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            (*this).Land = (*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).Land;
            return;
        }
        (*this).Land = LandType_LAND_CLEAR;
    }
}
impl CellClass {
    pub unsafe fn Adjacent_Cell_11(this: *const Self, mut face: FacingType) -> *const CellClass {
        if ((face as i32) == (FacingType_FACING_NONE as i32)) {
            return (this);
        }
        if ((face as u32) >= (FacingType_FACING_COUNT as u32)) {
            return std::ptr::null();
        }
        let mut newcell: i16 =
            (unsafe { Adjacent_Cell_6((unsafe { CellClass::Cell_Number(this) }), face) });
        if ((newcell as u32) >= (((128) * (128)) as u32)) {
            return std::ptr::null();
        }
        return (&mut (*(unsafe {
            MapClass::operator_index_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                newcell,
            )
        })) as *mut CellClass)
            .cast_const();
    }
}
impl ObjectClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (!(self.IsInLimbo != 0)) && (self.IsActive != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32)) {
                if (self.IsToDisplay != 0) {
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
                    (unsafe {
                        let _arg0: i16 = (unsafe { Coord_Cell_3(self.Coord) });
                        let _arg1: *mut ObjectClass = (self as *mut ObjectClass);
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                            _arg0,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (self.IsDown != 0) {
                    (unsafe {
                        let _arg0: i16 = (unsafe { Coord_Cell_3(self.Coord) });
                        let _arg1: *mut ObjectClass = (self as *mut ObjectClass);
                        MapClass::Overlap_Down(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                            _arg0,
                            _arg1,
                        )
                    });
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
                (unsafe {
                    let _arg0: i16 = (unsafe { Coord_Cell_3(self.Coord) });
                    let _arg1: *mut ObjectClass = (self as *mut ObjectClass);
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                        _arg0,
                        _arg1,
                    )
                });
                self.IsDown = (false as u32);
                return (true);
            }
        }
        return (false);
    }
}
impl ObjectClass {
    unsafe fn Limbo(&mut self) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_9))
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players((self as *mut ObjectClass)) });
            (unsafe { ObjectClass::Detach_All((self as *mut ObjectClass), true) });
            (unsafe { self.Mark(MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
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
    unsafe fn Unlimbo(&mut self, coord: u32, _a1: DirType) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_9)) && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_10)) != 0)
                || (((unsafe {
                    self.Can_Enter_Cell((unsafe { Coord_Cell_3(coord) }), FacingType_FACING_NONE)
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
                                        &mut *&raw mut Map_21,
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
impl ObjectClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
        return (LayerType_LAYER_GROUND);
    }
}
impl ObjectClass {
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_24));
    }
}
static mut dummy_24: std::cell::LazyCell<ObjectTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut dummy_24))
        });
        __static
    }
});
impl ObjectClass {
    pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).IsToDisplay != 0) {
            (*this).IsToDisplay = (true as u32);
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                    false,
                )
            });
        }
    }
}
impl ObjectClass {
    pub unsafe fn Unselect_All_Players(this: *mut Self) {
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u16;
    }
}
impl ObjectClass {
    pub unsafe fn Detach_All(this: *mut Self, mut _a0: bool) {
        (unsafe {
            let _arg0: *const ObjectClass = (this).cast_const();
            let _arg1: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Remove(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                _arg0,
                _arg1,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Hidden(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_into(OverlayType, to_OverlayType)]
pub struct OverlayClass {
    Class: *const OverlayTypeClass,
    SaveLoadPadding: [u8; 8],
}
impl OverlayClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: OverlayType,
        mut pos: i16,
        mut house: HousesType,
    ) {
        (&raw mut (*this).Class).write((unsafe { OverlayTypeClass::As_Reference(type_) }));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos as i32) != (-1_i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25)) = house;
            (unsafe { (*this).Unlimbo((unsafe { Cell_Coord_4(pos) }), DirType_DIR_N) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25)) = HousesType_HOUSE_NONE;
        }
    }
    pub unsafe fn to_OverlayType(this: *const Self) -> OverlayType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"OVERLAY".as_ptr()).cast_mut();
    }
}
impl DefaultConstructibleUnsafe for OverlayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25)) = HousesType_HOUSE_NONE;
    }
}
impl DestructibleUnsafe for OverlayClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_9)) {
            (unsafe { (*this).Limbo() });
        }
    }
}
static mut _face_28: std::cell::LazyCell<[FacingType; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        FacingType_FACING_N,
        FacingType_FACING_E,
        FacingType_FACING_S,
        FacingType_FACING_W,
    ]
});
static mut VTable_26: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut ToOwn_25: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
impl OverlayClass {
    pub unsafe fn Init() {
        let mut ptr: *mut OverlayClass = std::ptr::null_mut();
        (unsafe {
            OverlayHeapClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_22)),
            )
        });
        ptr = {
            let __p: *mut OverlayClass = Box::leak(Box::new(<OverlayClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_26)) =
            (*(((ptr as *mut libc::c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut ::libc::c_void)
                .offset((0) as isize));
        {
            let __p = ptr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl OverlayClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            OverlayHeapClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_22)),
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_22)),
                ((ptr as *mut OverlayClass) as *mut ::libc::c_void),
            )
        });
    }
}
impl OverlayClass {}
impl OverlayClass {
    pub unsafe fn Read_INI(mut buffer: *mut libc::c_char) {
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        len = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_29(
                (unsafe { OverlayClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_11)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            let mut cell: i16 = 0_i16;
            let mut classid: OverlayType = 0_i8;
            cell = ((unsafe { atoi_30((tbuffer).cast_const()) }) as i16);
            (unsafe {
                let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_29(
                    (unsafe { OverlayClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            classid = (unsafe {
                OverlayTypeClass::From_Name(
                    (unsafe { overlay_strtok_17(buf.as_mut_ptr(), c",\n\r".as_ptr()) })
                        .cast_const(),
                )
            });
            if ((classid as i32) != (OverlayType_OVERLAY_NONE as i32))
                && ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_12)) as i32)
                    == (GameType_GAME_NORMAL as i32))
                    || (!((*(unsafe { OverlayTypeClass::As_Reference(classid) })).IsCrate)))
            {
                if ((cell as i32) >= (128)) && ((cell as i32) <= (((128) * (128)) - (128))) {
                    {
                        let __p: *mut OverlayClass =
                            Box::leak(Box::new(<OverlayClass>::zero_init()));
                        OverlayClass::construct_2(__p, classid, cell, HousesType_HOUSE_NONE);
                        __p
                    };
                }
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
}
impl OverlayClass {
    pub unsafe fn Write_INI(mut buffer: *mut libc::c_char) {
        let mut index: i32 = 0_i32;
        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((libc::strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_11)) as usize)
                    .wrapping_sub(libc::strlen((buffer).cast_const()))) as i32);
            let _profile: *mut libc::c_char = buffer;
            WWGetPrivateProfileString_29(
                (unsafe { OverlayClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            (unsafe {
                WWWritePrivateProfileString_31(
                    (unsafe { OverlayClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    buffer,
                )
            });
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        index = 0;
        'loop_: while ((index) < ((128) * (128))) {
            'for_body: {
                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_5(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                        index,
                    )
                })) as *mut CellClass);
                if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                    (unsafe {
                        sprintf_32(
                            uname.as_mut_ptr(),
                            c"%03d".as_ptr(),
                            Box::new([(index).into()]),
                        )
                    });
                    (unsafe {
                        sprintf_32(
                            buf.as_mut_ptr(),
                            c"%s".as_ptr(),
                            Box::new([((*(unsafe {
                                OverlayTypeClass::As_Reference((*cellptr).Overlay)
                            }))
                            .IniName
                            .as_ptr())
                            .into()]),
                        )
                    });
                    (unsafe {
                        WWWritePrivateProfileString_31(
                            (unsafe { OverlayClass::INI_Name() }).cast_const(),
                            (uname.as_mut_ptr()).cast_const(),
                            (buf.as_mut_ptr()).cast_const(),
                            buffer,
                        )
                    });
                }
            }
            index.postfix_inc();
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn stub_strupr_33(mut s: *mut libc::c_char) -> *mut libc::c_char {
    {
        let mut p: *mut libc::c_char = s;
        'loop_: while (!(p).is_null()) && ((*p) != 0) {
            'for_body: {
                if (((*p) as i32) >= (('a' as libc::c_char) as i32))
                    && (((*p) as i32) <= (('z' as libc::c_char) as i32))
                {
                    (*p) = (((((*p) as i32) - (('a' as libc::c_char) as i32))
                        + (('A' as libc::c_char) as i32))
                        as libc::c_char);
                }
            }
            p.postfix_inc();
        }
    }
    return (s);
}
pub unsafe fn stub_memicmp_34(
    mut a: *const libc::c_char,
    mut b: *const libc::c_char,
    mut n: i32,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                let mut ca: libc::c_char = (*a.offset((i) as isize));
                let mut cb: libc::c_char = (*b.offset((i) as isize));
                if ((ca as i32) >= (('A' as libc::c_char) as i32))
                    && ((ca as i32) <= (('Z' as libc::c_char) as i32))
                {
                    ca = ((((ca as i32) - (('A' as libc::c_char) as i32))
                        + (('a' as libc::c_char) as i32))
                        as libc::c_char);
                }
                if ((cb as i32) >= (('A' as libc::c_char) as i32))
                    && ((cb as i32) <= (('Z' as libc::c_char) as i32))
                {
                    cb = ((((cb as i32) - (('A' as libc::c_char) as i32))
                        + (('a' as libc::c_char) as i32))
                        as libc::c_char);
                }
                if ((ca as i32) != (cb as i32)) {
                    return (((ca as u8) as i32) - ((cb as u8) as i32));
                }
                if ((ca as i32) == (('\0' as libc::c_char) as i32)) {
                    return (0);
                }
            }
            i.postfix_inc();
        }
    }
    return (0);
}
pub unsafe fn stub_isspace_35(mut c: libc::c_char) -> i32 {
    return ((((((((c as i32) == ((' ' as libc::c_char) as i32))
        || ((c as i32) == (('\t' as libc::c_char) as i32)))
        || ((c as i32) == (('\n' as libc::c_char) as i32)))
        || ((c as i32) == (('\r' as libc::c_char) as i32)))
        || ((c as i32) == (('\x0c' as libc::c_char) as i32)))
        || ((c as i32) == (('\x0b' as libc::c_char) as i32))) as i32);
}
pub unsafe fn stub_strtrim_36(mut s: *mut libc::c_char) -> *mut libc::c_char {
    if !(!(s).is_null()) {
        return (s);
    }
    let mut start: *mut libc::c_char = s;
    'loop_: while ((*start) != 0) && ((unsafe { stub_isspace_35((*start)) }) != 0) {
        start.postfix_inc();
    }
    let mut end: *mut libc::c_char = start;
    'loop_: while ((*end) != 0) {
        end.postfix_inc();
    }
    'loop_: while ((end) > (start))
        && ((unsafe { stub_isspace_35((*end.offset((-1_i32) as isize))) }) != 0)
    {
        end.postfix_dec();
    }
    let mut len: i32 =
        ((((end as usize - start as usize) / ::std::mem::size_of::<libc::c_char>()) as i64) as i32);
    if ((start) != (s)) {
        {
            let mut __tmp_0 = { (s as *mut ::libc::c_void) };
            let mut __tmp_1 = { (start as *const ::libc::c_void) };
            let mut __tmp_2 = { (len as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
    }
    (*s.offset((len) as isize)) = ('\0' as libc::c_char);
    return (s);
}
pub unsafe fn stub_stricmp_37(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while true {
            'for_body: {
                let mut ca: libc::c_char = (*a.offset((i) as isize));
                let mut cb: libc::c_char = (*b.offset((i) as isize));
                if ((ca as i32) >= (('A' as libc::c_char) as i32))
                    && ((ca as i32) <= (('Z' as libc::c_char) as i32))
                {
                    ca = ((((ca as i32) - (('A' as libc::c_char) as i32))
                        + (('a' as libc::c_char) as i32))
                        as libc::c_char);
                }
                if ((cb as i32) >= (('A' as libc::c_char) as i32))
                    && ((cb as i32) <= (('Z' as libc::c_char) as i32))
                {
                    cb = ((((cb as i32) - (('A' as libc::c_char) as i32))
                        + (('a' as libc::c_char) as i32))
                        as libc::c_char);
                }
                if ((ca as i32) != (cb as i32)) {
                    return (((ca as u8) as i32) - ((cb as u8) as i32));
                }
                if ((ca as i32) == (('\0' as libc::c_char) as i32)) {
                    return (0);
                }
            }
            i.postfix_inc();
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn WWGetPrivateProfileString_29(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: *const libc::c_char,
    mut retbuffer: *mut libc::c_char,
    mut retlen: i32,
    mut profile: *mut libc::c_char,
) -> *mut libc::c_char {
    let mut workptr: *mut libc::c_char = std::ptr::null_mut();
    let mut altworkptr: *mut libc::c_char = std::ptr::null_mut();
    let mut sec: [libc::c_char; 50] = [(0 as libc::c_char); 50];
    let mut retval: *mut libc::c_char = std::ptr::null_mut();
    let mut next: *mut libc::c_char = std::ptr::null_mut();
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut c2: libc::c_char = (0 as libc::c_char);
    let mut len: i32 = 0_i32;
    let mut entrylen: i32 = 0_i32;
    let mut orig_retbuf: *mut libc::c_char = std::ptr::null_mut();
    if !(retbuffer).is_null() {
        if !(def).is_null() {
            (unsafe { strncpy_38(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as libc::c_char);
        orig_retbuf = retbuffer;
    }
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (retbuffer);
    }
    (unsafe {
        sprintf_32(
            sec.as_mut_ptr(),
            c"[%s]".as_ptr(),
            Box::new([(section).into()]),
        )
    });
    (unsafe { stub_strupr_33(sec.as_mut_ptr()) });
    len = ((libc::strlen((sec.as_mut_ptr()).cast_const())) as i32);
    retval = profile;
    workptr = profile;
    'loop_: while true {
        workptr = (unsafe { strchr_39(workptr, (('[' as libc::c_char) as i32)) });
        if !(!(workptr).is_null()) {
            return std::ptr::null_mut();
        }
        if ((workptr) == (profile)) {
            c = ('\n' as libc::c_char);
        } else {
            c = (*(workptr.offset(-((1) as isize))));
        }
        if ((unsafe {
            stub_memicmp_34((workptr).cast_const(), (sec.as_mut_ptr()).cast_const(), len)
        }) == (0))
            && ((c as i32) == (('\n' as libc::c_char) as i32))
        {
            workptr = (workptr).wrapping_add(len as usize);
            'loop_: while ((unsafe { stub_isspace_35((*workptr)) }) != 0) {
                workptr.postfix_inc();
            }
            if ((((workptr as usize - profile as usize) / ::std::mem::size_of::<libc::c_char>())
                as i64)
                > (4_i64))
            {
                if (((*(workptr.offset(-((1) as isize)))) as i32)
                    == (('\n' as libc::c_char) as i32))
                    && (((*(workptr.offset(-((3) as isize)))) as i32)
                        == (('\n' as libc::c_char) as i32))
                {
                    workptr = (workptr).wrapping_sub((2 as i32) as usize);
                }
            }
            next = (unsafe { strchr_39(workptr, (('[' as libc::c_char) as i32)) });
            'loop_: while true {
                if !(next).is_null() {
                    c = (*(next.offset(-((1) as isize))));
                    if ((c as i32) == (('\n' as libc::c_char) as i32)) {
                        if (((*(next.offset(-((1) as isize)))) as i32)
                            == (('\n' as libc::c_char) as i32))
                            && (((*(next.offset(-((3) as isize)))) as i32)
                                == (('\n' as libc::c_char) as i32))
                        {
                            next = (next).wrapping_sub((2 as i32) as usize);
                        }
                        break;
                    }
                    next = (unsafe {
                        strchr_39(next.offset((1) as isize), (('[' as libc::c_char) as i32))
                    });
                } else {
                    next = workptr
                        .offset((libc::strlen((workptr).cast_const())) as isize)
                        .offset(-((1) as isize));
                    break;
                };
            }
            if !(entry).is_null() {
                retval = workptr;
                entrylen = ((libc::strlen(entry)) as i32);
                'loop_: while true {
                    workptr = (unsafe { strchr_39(workptr, ((*entry) as i32)) });
                    if (!(!(workptr).is_null())) || ((workptr) >= (next)) {
                        return std::ptr::null_mut();
                    }
                    c = (*(workptr.offset(-((1) as isize))));
                    c2 = (*(workptr.offset((entrylen) as isize)));
                    if (((unsafe { stub_memicmp_34((workptr).cast_const(), entry, entrylen) })
                        == (0))
                        && ((c as i32) == (('\n' as libc::c_char) as i32)))
                        && (((c2 as i32) == (('=' as libc::c_char) as i32))
                            || ((unsafe { stub_isspace_35(c2) }) != 0))
                    {
                        retval = workptr;
                        workptr = (workptr).wrapping_add(entrylen as usize);
                        workptr = (unsafe { strchr_39(workptr, (('=' as libc::c_char) as i32)) });
                        if !(workptr).is_null() {
                            altworkptr =
                                (unsafe { strchr_39(workptr, (('\r' as libc::c_char) as i32)) });
                        }
                        if ((workptr).is_null()) || ((altworkptr) < (workptr)) {
                            return (retval);
                        }
                        workptr.postfix_inc();
                        'loop_: while ((unsafe { stub_isspace_35((*workptr)) }) != 0) {
                            if ((workptr) >= (altworkptr)) {
                                return (retval);
                            }
                            workptr.postfix_inc();
                        }
                        len = ((((altworkptr as usize - workptr as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as i32);
                        if ((len) > ((retlen) - (1))) {
                            len = ((retlen) - (1));
                        }
                        if !(retbuffer).is_null() {
                            {
                                let mut __tmp_3 = { (retbuffer as *mut ::libc::c_void) };
                                let mut __tmp_4 = { (workptr as *const ::libc::c_void) };
                                let mut __tmp_5 = { (len as usize) };
                                if __tmp_5 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                                }
                                __tmp_3
                            };
                            (*(retbuffer.offset((len) as isize))) = ('\0' as libc::c_char);
                            (unsafe { stub_strtrim_36(retbuffer) });
                        }
                        return (retval);
                    }
                    workptr.postfix_inc();
                }
            } else {
                retval = workptr;
                if !(retbuffer).is_null() {
                    'loop_: while (!(workptr).is_null()) && ((workptr) < (next)) {
                        altworkptr =
                            (unsafe { strchr_39(workptr, (('=' as libc::c_char) as i32)) });
                        if (!(altworkptr).is_null()) && ((altworkptr) < (next)) {
                            let mut length: i32 = ((((altworkptr as usize - workptr as usize)
                                / ::std::mem::size_of::<libc::c_char>())
                                as i64) as i32);
                            if ((((((retbuffer as usize - orig_retbuf as usize)
                                / ::std::mem::size_of::<libc::c_char>())
                                as i64)
                                + (length as i64))
                                + (3_i64))
                                < (retlen as i64))
                            {
                                {
                                    let mut __tmp_6 = { (retbuffer as *mut ::libc::c_void) };
                                    let mut __tmp_7 = { (workptr as *const ::libc::c_void) };
                                    let mut __tmp_8 = { (length as usize) };
                                    if __tmp_8 != 0 {
                                        ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, __tmp_8)
                                    }
                                    __tmp_6
                                };
                                (*(retbuffer.offset((length) as isize))) = ('\0' as libc::c_char);
                                (unsafe { stub_strtrim_36(retbuffer) });
                                retbuffer = (retbuffer).wrapping_add(
                                    (libc::strlen((retbuffer).cast_const())).wrapping_add(1_usize)
                                        as usize,
                                );
                            } else {
                                break;
                            }
                            workptr =
                                (unsafe { strchr_39(altworkptr, (('\n' as libc::c_char) as i32)) });
                            if !(!(workptr).is_null()) {
                                break;
                            }
                            workptr.postfix_inc();
                        } else {
                            break;
                        }
                    }
                    (*retbuffer.postfix_inc()) = ('\0' as libc::c_char);
                    (*retbuffer.postfix_inc()) = ('\0' as libc::c_char);
                }
                break;
            }
        } else {
            workptr.postfix_inc();
        };
    }
    return (retval);
}
pub unsafe fn WWWritePrivateProfileString_31(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut string: *const libc::c_char,
    mut profile: *mut libc::c_char,
) -> bool {
    let mut buffer: [libc::c_char; 250] = [(0 as libc::c_char); 250];
    let mut offset: *mut libc::c_char = std::ptr::null_mut();
    let mut next: *mut libc::c_char = std::ptr::null_mut();
    let mut c: libc::c_char = (0 as libc::c_char);
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_29(
            section,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            profile,
        )
    });
    if (!(!(offset).is_null())) && (!(entry).is_null()) {
        (unsafe {
            sprintf_32(
                buffer.as_mut_ptr(),
                c"\r\n[%s]\r\n".as_ptr(),
                Box::new([(section).into()]),
            )
        });
        (unsafe { overlay_strcat_18(profile, (buffer.as_mut_ptr()).cast_const()) });
    }
    if (!(offset).is_null()) && (!(!(entry).is_null())) {
        next = (unsafe { strchr_39(offset, (('[' as libc::c_char) as i32)) });
        'loop_: while true {
            if !(next).is_null() {
                c = (*(next.offset(-((1) as isize))));
                if ((c as i32) == (('\n' as libc::c_char) as i32)) {
                    if (((*(next.offset(-((1) as isize)))) as i32)
                        == (('\n' as libc::c_char) as i32))
                        && (((*(next.offset(-((3) as isize)))) as i32)
                            == (('\n' as libc::c_char) as i32))
                    {
                        next = (next).wrapping_sub((2 as i32) as usize);
                    }
                    break;
                }
                next = (unsafe {
                    strchr_39(next.offset((1) as isize), (('[' as libc::c_char) as i32))
                });
            } else {
                next = offset.offset((libc::strlen((offset).cast_const())) as isize);
                break;
            };
        }
        (unsafe { strcpy_40(offset, (next).cast_const()) });
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_29(
            section,
            entry,
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            profile,
        )
    });
    if !(offset).is_null() {
        let mut eol: i32 = (unsafe { overlay_strcspn_19((offset).cast_const(), c"\n".as_ptr()) });
        if (eol != 0) {
            (unsafe {
                let ___dest: *mut libc::c_char = offset;
                let ___src: *const libc::c_char =
                    (offset.offset((eol) as isize).offset((1) as isize)).cast_const();
                strcpy_40(___dest, ___src)
            });
        }
    } else {
        offset = (unsafe {
            WWGetPrivateProfileString_29(
                section,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                0,
                profile,
            )
        });
    }
    if (!(entry).is_null()) && (!(string).is_null()) {
        (unsafe {
            sprintf_32(
                buffer.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([(entry).into(), (string).into()]),
            )
        });
        {
            let mut __tmp_9 = {
                (offset.offset((libc::strlen((buffer.as_mut_ptr()).cast_const())) as isize)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_10 = { (offset as *const ::libc::c_void) };
            let mut __tmp_11 = { (libc::strlen((offset).cast_const())).wrapping_add(1_usize) };
            if __tmp_11 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, __tmp_11)
            }
            __tmp_9
        };
        {
            let mut __tmp_12 = { (offset as *mut ::libc::c_void) };
            let mut __tmp_13 = { (buffer.as_mut_ptr() as *const ::libc::c_void) };
            let mut __tmp_14 = { libc::strlen((buffer.as_mut_ptr()).cast_const()) };
            if __tmp_14 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, __tmp_14)
            }
            __tmp_12
        };
    }
    return (true);
}
pub static mut Ground_8: std::cell::LazyCell<[GroundType; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            GroundType {
                Color: 66,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
                Build: true,
            },
            GroundType {
                Color: 68,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
                Build: true,
            },
            GroundType {
                Color: 0,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
                Build: false,
            },
            GroundType {
                Color: 0,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
                Build: false,
            },
            GroundType {
                Color: 0,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
                Build: false,
            },
            GroundType {
                Color: 143,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
                Build: false,
            },
            GroundType {
                Color: 66,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
                Build: false,
            },
        ]
    });
pub static mut GameActive_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ShapeBufferSize_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 65536 });
pub static mut GameToPlay_12: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| unsafe { GameType_GAME_NORMAL });
pub static mut CrateCount_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Special_14: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SpecialClass = <SpecialClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_21: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Overlays_22: std::cell::LazyCell<OverlayHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayHeapClass = <OverlayHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut OverlayStrtokState_15: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct OverlayTypeInit {
    pub Type: OverlayType,
    pub Name: *const libc::c_char,
    pub Land: LandType,
    pub IsWall: bool,
    pub IsCrate: bool,
    pub IsCrushable: bool,
}
pub static mut OverlayTypeTable_41: std::cell::LazyCell<[OverlayTypeInit; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_CONCRETE,
                Name: c"CONC".as_ptr(),
                Land: LandType_LAND_ROAD,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_SANDBAG_WALL,
                Name: c"SBAG".as_ptr(),
                Land: LandType_LAND_WALL,
                IsWall: true,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_CYCLONE_WALL,
                Name: c"CYCL".as_ptr(),
                Land: LandType_LAND_WALL,
                IsWall: true,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_BRICK_WALL,
                Name: c"BRIK".as_ptr(),
                Land: LandType_LAND_WALL,
                IsWall: true,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_BARBWIRE_WALL,
                Name: c"BARB".as_ptr(),
                Land: LandType_LAND_WALL,
                IsWall: true,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_WOOD_WALL,
                Name: c"WOOD".as_ptr(),
                Land: LandType_LAND_WALL,
                IsWall: true,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM1,
                Name: c"TI1".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM2,
                Name: c"TI2".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM3,
                Name: c"TI3".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM4,
                Name: c"TI4".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM5,
                Name: c"TI5".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM6,
                Name: c"TI6".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM7,
                Name: c"TI7".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM8,
                Name: c"TI8".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM9,
                Name: c"TI9".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM10,
                Name: c"TI10".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM11,
                Name: c"TI11".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_TIBERIUM12,
                Name: c"TI12".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_ROAD,
                Name: c"ROAD".as_ptr(),
                Land: LandType_LAND_ROAD,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_SQUISH,
                Name: c"SQUISH".as_ptr(),
                Land: LandType_LAND_CLEAR,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_V12,
                Name: c"V12".as_ptr(),
                Land: LandType_LAND_ROCK,
                IsWall: false,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_V13,
                Name: c"V13".as_ptr(),
                Land: LandType_LAND_ROCK,
                IsWall: false,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_V14,
                Name: c"V14".as_ptr(),
                Land: LandType_LAND_ROCK,
                IsWall: false,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_V15,
                Name: c"V15".as_ptr(),
                Land: LandType_LAND_ROCK,
                IsWall: false,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_V16,
                Name: c"V16".as_ptr(),
                Land: LandType_LAND_ROCK,
                IsWall: false,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_V17,
                Name: c"V17".as_ptr(),
                Land: LandType_LAND_ROCK,
                IsWall: false,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_V18,
                Name: c"V18".as_ptr(),
                Land: LandType_LAND_ROCK,
                IsWall: false,
                IsCrate: false,
                IsCrushable: true,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_FLAG_SPOT,
                Name: c"FPLS".as_ptr(),
                Land: LandType_LAND_CLEAR,
                IsWall: false,
                IsCrate: false,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_WOOD_CRATE,
                Name: c"WCRATE".as_ptr(),
                Land: LandType_LAND_CLEAR,
                IsWall: false,
                IsCrate: true,
                IsCrushable: false,
            },
            OverlayTypeInit {
                Type: OverlayType_OVERLAY_STEEL_CRATE,
                Name: c"SCRATE".as_ptr(),
                Land: LandType_LAND_CLEAR,
                IsWall: false,
                IsCrate: true,
                IsCrushable: false,
            },
        ]
    });
pub static mut OverlayTypeRecords_20: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 30, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut OverlayTypesReady_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Overlay_Type_Pool_Init_43() {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypesReady_42)) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypesReady_42)) = true;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (OverlayType_OVERLAY_COUNT as i32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRecords_20))
                    [(i) as usize]
                    .Type = (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeTable_41))
                    [(i) as usize]
                    .Type;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRecords_20))
                    [(i) as usize]
                    .Land = (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeTable_41))
                    [(i) as usize]
                    .Land;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRecords_20))
                    [(i) as usize]
                    .IsWall = (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeTable_41))
                    [(i) as usize]
                    .IsWall;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRecords_20))
                    [(i) as usize]
                    .IsCrate =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeTable_41))
                        [(i) as usize]
                        .IsCrate;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRecords_20))
                    [(i) as usize]
                    .IsCrushable =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeTable_41))
                        [(i) as usize]
                        .IsCrushable;
                (unsafe {
                    let _buf: *const libc::c_char =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeTable_41))
                            [(i) as usize]
                            .Name;
                    ObjectTypeClass::Set_Name(
                        &raw mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut OverlayTypeRecords_20,
                        ))[(i) as usize],
                        _buf,
                    )
                });
            }
            i.postfix_inc();
        }
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        (unsafe { Overlay_Type_Pool_Init_43() });
        let mut index: i32 = (type_ as i32);
        if ((index) < (0)) || ((index) >= (OverlayType_OVERLAY_COUNT as i32)) {
            index = 0;
        }
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRecords_20))
            [(index) as usize]);
    }
}
impl OverlayTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> OverlayType {
        if !(name).is_null() {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (OverlayType_OVERLAY_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stub_stricmp_37(
                                (*(unsafe {
                                    OverlayTypeClass::As_Reference(((index) as OverlayType))
                                }))
                                .IniName
                                .as_ptr(),
                                name,
                            )
                        }) == (0))
                        {
                            return ((index) as OverlayType);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (OverlayType_OVERLAY_NONE);
    }
}
impl OverlayClass {
    unsafe fn Code_Pointers(&mut self) {}
}
impl OverlayClass {
    unsafe fn Decode_Pointers(&mut self) {}
}
impl OverlayTypeClass {
    unsafe fn Create_And_Place(&self, cell: i16, _a1: HousesType) -> bool {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_22)).ActiveCount)
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_22)).TotalCount))
        {
            return (false);
        }
        if !({
            let __p: *mut OverlayClass = Box::leak(Box::new(<OverlayClass>::zero_init()));
            OverlayClass::construct_1(__p, self.Type, cell, HousesType_HOUSE_NONE);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
}
pub static mut OverlayPool_44: std::cell::LazyCell<[u8; 45056]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 45056] });
pub unsafe fn CNC_Overlay_Delete_This_27(mut object: *mut OverlayClass) {
    if !((object).is_null()) {
        (unsafe { (*object)() });
        (unsafe { OverlayClass::operator_delete((object as *mut ::libc::c_void)) });
    }
}
pub unsafe fn CNC_OverlayCpp_Pool_Init_45() {
    (unsafe {
        OverlayHeapClass::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_22)),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayPool_44)).as_mut_ptr()
                as *mut ::libc::c_void),
            1,
            (::std::mem::size_of::<OverlayClass>() as i32),
        )
    });
}
pub unsafe fn CNC_OverlayCpp_Pool_Slot_46(mut index: i32) -> *mut ::libc::c_void {
    if ((index) < (0)) || ((index) >= (512)) {
        return std::ptr::null_mut();
    }
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayPool_44))
        .as_mut_ptr()
        .offset(
            (((index as usize) as u64).wrapping_mul((::std::mem::size_of::<OverlayClass>() as u64)))
                as isize,
        )) as *mut ::libc::c_void);
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct TerrainClass;
unsafe impl ObjectClass for OverlayClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_OVERLAY;
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { self.Mark(mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let cell: i16 = (unsafe { Coord_Cell_3(self.Coord) });
                let cellptr: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                        cell,
                    )
                })) as *mut CellClass);
                if (((unsafe {
                    OverlayClass::to_OverlayType(&raw const (*(self as *mut OverlayClass)))
                }) as i32)
                    == (OverlayType_OVERLAY_ROAD as i32))
                {
                    if ((((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_ROAD as i32))
                        && (((*cellptr).OverlayData as i32) == (0)))
                        || ((((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_NONE as i32))
                            && (unsafe {
                                CellClass::Is_Generally_Clear(
                                    &raw const (*(cellptr).cast_const()),
                                    false,
                                )
                            }))
                    {
                        if (((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_ROAD as i32)) {
                            (*cellptr).OverlayData = 1_u8;
                        } else {
                            (*cellptr).OverlayData = 0_u8;
                        }
                        (*cellptr).Overlay = (*self.Class).Type;
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                    }
                } else {
                    if (*self.Class).IsWall {
                        if (unsafe {
                            CellClass::Is_Generally_Clear(
                                &raw const (*(cellptr).cast_const()),
                                false,
                            )
                        }) && (((*cellptr).Overlay as i32)
                            != (OverlayType_OVERLAY_FLAG_SPOT as i32))
                        {
                            (*cellptr).Overlay = (*self.Class).Type;
                            (*cellptr).OverlayData = 0_u8;
                            (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                            (unsafe { CellClass::Wall_Update(&raw mut (*cellptr)) });
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25)) as i32)
                                != (HousesType_HOUSE_NONE as i32))
                            {
                                (*cellptr).Owner =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25));
                            }
                        } else {
                            (unsafe { CNC_Overlay_Delete_This_27((self as *mut OverlayClass)) });
                            return (false);
                        }
                    } else {
                        if ( ( ( ( ( ( ( ( * cellptr ) . Overlay as i32 ) ) == ( ( OverlayType_OVERLAY_NONE as i32 ) ) ) ) || ( ( ( ( ( * cellptr ) . Overlay as i32 ) ) == ( ( OverlayType_OVERLAY_SQUISH as i32 ) ) ) ) ) ) && ( ! ( ! ( ( unsafe { CellClass :: Cell_Terrain ( &raw const ( * ( cellptr ) .cast_const() ) , ) } ) ).is_null() ) ) ) && ( (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_8)) [ ( ( unsafe { CellClass :: Land_Type ( &raw const ( * ( cellptr ) .cast_const() ) , ) } ) ) as usize ] . Build ) { if ( * self . Class ) . IsCrate { (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateCount_13)) .postfix_inc() ;
} if ( ! ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_14)) . IsGross != 0 ) ) ) && ( ( ( ( ( * self . Class ) . Type as i32 ) ) != ( ( OverlayType_OVERLAY_SQUISH as i32 ) ) ) ) { ( * cellptr ) . Overlay = ( * self . Class ) . Type ;
( * cellptr ) . OverlayData = 0_u8 ;
} ( unsafe { CellClass :: Redraw_Objects ( &raw mut ( * cellptr ) , false , ) } ) ;
if ( ( ( ( * self . Class ) . Land as i32 ) ) == ( ( LandType_LAND_TIBERIUM as i32 ) ) ) { ( * cellptr ) . OverlayData = 1_u8 ;
( unsafe { CellClass :: Tiberium_Adjust ( &raw mut ( * cellptr ) , false , ) } ) ;
} else { if ( ( ( ( unsafe { OverlayClass :: to_OverlayType ( &raw const ( * ( self as *mut OverlayClass ) ) , ) } ) as i32 ) ) == ( ( OverlayType_OVERLAY_CONCRETE as i32 ) ) ) { let newcell : i16 = 0_i16 ;
;
;
( * cellptr ) . Smudge = SmudgeType_SMUDGE_NONE ;
( * cellptr ) . SmudgeData = 0_u8 ;
( unsafe { CellClass :: Concrete_Calc ( &raw mut ( * cellptr ) , ) } ) ;
if ( ( ( ( unsafe { Cell_X_0 ( cell , ) } ) ) & ( 1 ) ) != 0 ) { newcell = ( unsafe { Adjacent_Cell_6 ( ( ( unsafe { CellClass :: Cell_Number ( &raw const ( * ( cellptr ) .cast_const() ) , ) } ) ) , FacingType_FACING_W , ) } ) ;
} else { newcell = ( unsafe { Adjacent_Cell_6 ( ( ( unsafe { CellClass :: Cell_Number ( &raw const ( * ( cellptr ) .cast_const() ) , ) } ) ) , FacingType_FACING_E , ) } ) ;
} if ( ( ( ( * ( unsafe { MapClass :: operator_index_3 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)) , newcell , ) } ) ) . Overlay as i32 ) ) != ( ( OverlayType_OVERLAY_CONCRETE as i32 ) ) ) { ( unsafe { ( * self . Class ) . Create_And_Place ( newcell , HousesType_HOUSE_NONE , ) } ) ;
} ;
{ let index : i32 = 0 ;
;
;
'loop_: while ( ( ( index as usize ) ) < ( ( ( ( ::std::mem::size_of::<[ FacingType ; 4]>() as usize ) ) . wrapping_div ( ( ::std::mem::size_of::<FacingType>() as usize ) ) ) ) ) { 'for_body: { let adjcell : *mut CellClass = ( unsafe { CellClass :: Adjacent_Cell_12 ( &raw mut ( * cellptr ) , (*std::cell::LazyCell::force_mut(&mut *&raw mut _face_28)) [ ( index ) as usize ] , ) } ) ;
;
;
if ! ( adjcell ).is_null() { ( unsafe { CellClass :: Concrete_Calc ( &raw mut ( * adjcell ) , ) } ) ;
} } index .postfix_inc() ;
} } } } }
                    }
                    (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                }
                (unsafe { CNC_Overlay_Delete_This_27((self as *mut OverlayClass)) });
                return (true);
            }
        }
        return (false);
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn Draw_It(&mut self, _a0: i32, _a1: i32, _a2: WindowNumberType) {}
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { self.Mark(mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let cell: i16 = (unsafe { Coord_Cell_3(self.Coord) });
                let cellptr: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)),
                        cell,
                    )
                })) as *mut CellClass);
                if (((unsafe {
                    OverlayClass::to_OverlayType(&raw const (*(self as *mut OverlayClass)))
                }) as i32)
                    == (OverlayType_OVERLAY_ROAD as i32))
                {
                    if ((((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_ROAD as i32))
                        && (((*cellptr).OverlayData as i32) == (0)))
                        || ((((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_NONE as i32))
                            && (unsafe {
                                CellClass::Is_Generally_Clear(
                                    &raw const (*(cellptr).cast_const()),
                                    false,
                                )
                            }))
                    {
                        if (((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_ROAD as i32)) {
                            (*cellptr).OverlayData = 1_u8;
                        } else {
                            (*cellptr).OverlayData = 0_u8;
                        }
                        (*cellptr).Overlay = (*self.Class).Type;
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                    }
                } else {
                    if (*self.Class).IsWall {
                        if (unsafe {
                            CellClass::Is_Generally_Clear(
                                &raw const (*(cellptr).cast_const()),
                                false,
                            )
                        }) && (((*cellptr).Overlay as i32)
                            != (OverlayType_OVERLAY_FLAG_SPOT as i32))
                        {
                            (*cellptr).Overlay = (*self.Class).Type;
                            (*cellptr).OverlayData = 0_u8;
                            (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                            (unsafe { CellClass::Wall_Update(&raw mut (*cellptr)) });
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25)) as i32)
                                != (HousesType_HOUSE_NONE as i32))
                            {
                                (*cellptr).Owner =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25));
                            }
                        } else {
                            (unsafe { CNC_Overlay_Delete_This_27((self as *mut OverlayClass)) });
                            return (false);
                        }
                    } else {
                        if ( ( ( ( ( ( ( ( * cellptr ) . Overlay as i32 ) ) == ( ( OverlayType_OVERLAY_NONE as i32 ) ) ) ) || ( ( ( ( ( * cellptr ) . Overlay as i32 ) ) == ( ( OverlayType_OVERLAY_SQUISH as i32 ) ) ) ) ) ) && ( ! ( ! ( ( unsafe { CellClass :: Cell_Terrain ( &raw const ( * ( cellptr ) .cast_const() ) , ) } ) ).is_null() ) ) ) && ( (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_8)) [ ( ( unsafe { CellClass :: Land_Type ( &raw const ( * ( cellptr ) .cast_const() ) , ) } ) ) as usize ] . Build ) { if ( * self . Class ) . IsCrate { (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateCount_13)) .postfix_inc() ;
} if ( ! ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_14)) . IsGross != 0 ) ) ) && ( ( ( ( ( * self . Class ) . Type as i32 ) ) != ( ( OverlayType_OVERLAY_SQUISH as i32 ) ) ) ) { ( * cellptr ) . Overlay = ( * self . Class ) . Type ;
( * cellptr ) . OverlayData = 0_u8 ;
} ( unsafe { CellClass :: Redraw_Objects ( &raw mut ( * cellptr ) , false , ) } ) ;
if ( ( ( ( * self . Class ) . Land as i32 ) ) == ( ( LandType_LAND_TIBERIUM as i32 ) ) ) { ( * cellptr ) . OverlayData = 1_u8 ;
( unsafe { CellClass :: Tiberium_Adjust ( &raw mut ( * cellptr ) , false , ) } ) ;
} else { if ( ( ( ( unsafe { OverlayClass :: to_OverlayType ( &raw const ( * ( self as *mut OverlayClass ) ) , ) } ) as i32 ) ) == ( ( OverlayType_OVERLAY_CONCRETE as i32 ) ) ) { let newcell : i16 = 0_i16 ;
;
;
( * cellptr ) . Smudge = SmudgeType_SMUDGE_NONE ;
( * cellptr ) . SmudgeData = 0_u8 ;
( unsafe { CellClass :: Concrete_Calc ( &raw mut ( * cellptr ) , ) } ) ;
if ( ( ( ( unsafe { Cell_X_0 ( cell , ) } ) ) & ( 1 ) ) != 0 ) { newcell = ( unsafe { Adjacent_Cell_6 ( ( ( unsafe { CellClass :: Cell_Number ( &raw const ( * ( cellptr ) .cast_const() ) , ) } ) ) , FacingType_FACING_W , ) } ) ;
} else { newcell = ( unsafe { Adjacent_Cell_6 ( ( ( unsafe { CellClass :: Cell_Number ( &raw const ( * ( cellptr ) .cast_const() ) , ) } ) ) , FacingType_FACING_E , ) } ) ;
} if ( ( ( ( * ( unsafe { MapClass :: operator_index_3 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_21)) , newcell , ) } ) ) . Overlay as i32 ) ) != ( ( OverlayType_OVERLAY_CONCRETE as i32 ) ) ) { ( unsafe { ( * self . Class ) . Create_And_Place ( newcell , HousesType_HOUSE_NONE , ) } ) ;
} ;
{ let index : i32 = 0 ;
;
;
'loop_: while ( ( ( index as usize ) ) < ( ( ( ( ::std::mem::size_of::<[ FacingType ; 4]>() as usize ) ) . wrapping_div ( ( ::std::mem::size_of::<FacingType>() as usize ) ) ) ) ) { 'for_body: { let adjcell : *mut CellClass = ( unsafe { CellClass :: Adjacent_Cell_12 ( &raw mut ( * cellptr ) , (*std::cell::LazyCell::force_mut(&mut *&raw mut _face_28)) [ ( index ) as usize ] , ) } ) ;
;
;
if ! ( adjcell ).is_null() { ( unsafe { CellClass :: Concrete_Calc ( &raw mut ( * adjcell ) , ) } ) ;
} } index .postfix_inc() ;
} } } } }
                    }
                    (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                }
                (unsafe { CNC_Overlay_Delete_This_27((self as *mut OverlayClass)) });
                return (true);
            }
        }
        return (false);
    }
}
unsafe impl ObjectTypeClass for OverlayTypeClass {
    unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {
        return ((coord) & (4278255360_u32));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const VTable_26);
    std::cell::LazyCell::force(&*&raw const ToOwn_25);
    std::cell::LazyCell::force(&*&raw const Ground_8);
    std::cell::LazyCell::force(&*&raw const GameActive_9);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_10);
    std::cell::LazyCell::force(&*&raw const ShapeBufferSize_11);
    std::cell::LazyCell::force(&*&raw const GameToPlay_12);
    std::cell::LazyCell::force(&*&raw const CrateCount_13);
    std::cell::LazyCell::force(&*&raw const Special_14);
    std::cell::LazyCell::force(&*&raw const Map_21);
    std::cell::LazyCell::force(&*&raw const Overlays_22);
    std::cell::LazyCell::force(&*&raw const OverlayStrtokState_15);
    std::cell::LazyCell::force(&*&raw const OverlayTypeTable_41);
    std::cell::LazyCell::force(&*&raw const OverlayTypeRecords_20);
    std::cell::LazyCell::force(&*&raw const OverlayTypesReady_42);
    std::cell::LazyCell::force(&*&raw const OverlayPool_44);
}
