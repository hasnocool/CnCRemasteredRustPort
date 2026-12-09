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
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 4;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 5;
pub type SpeedType = libc::c_char;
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
pub type HousesType = libc::c_char;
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
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type OverlayType = libc::c_char;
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
pub type SmudgeType = libc::c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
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
pub unsafe fn smudge_is_delim_1(mut c: libc::c_char, mut delim: *const libc::c_char) -> bool {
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
pub unsafe fn smudge_strtok_3(
    mut s: *mut libc::c_char,
    mut delim: *const libc::c_char,
) -> *mut libc::c_char {
    let mut p: *mut libc::c_char = if (!((s).is_null())) {
        s
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStrtokState_2))
    };
    if (p).is_null() {
        return std::ptr::null_mut();
    }
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (unsafe { smudge_is_delim_1((*p), delim) })
    {
        p.postfix_inc();
    }
    if (((*p) as i32) == (('\0' as libc::c_char) as i32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStrtokState_2)) =
            std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut start: *mut libc::c_char = p;
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (!(unsafe { smudge_is_delim_1((*p), delim) }))
    {
        p.postfix_inc();
    }
    if (((*p) as i32) != (('\0' as libc::c_char) as i32)) {
        (*p) = ('\0' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStrtokState_2)) =
            p.offset((1) as isize);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStrtokState_2)) =
            std::ptr::null_mut();
    }
    return (start);
}
pub unsafe fn smudge_streq_4(mut a: *const libc::c_char, mut b: *const libc::c_char) -> bool {
    if ((a).is_null()) || ((b).is_null()) {
        return ((a) == (b));
    }
    {
        let mut i: i32 = 0;
        'loop_: while true {
            'for_body: {
                if (((*a.offset((i) as isize)) as i32) != ((*b.offset((i) as isize)) as i32)) {
                    return (false);
                }
                if (((*a.offset((i) as isize)) as i32) == (('\0' as libc::c_char) as i32)) {
                    return (true);
                }
            }
            i.postfix_inc();
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn smudge_copy_s_5(
    mut dst: *mut libc::c_char,
    mut src: *const libc::c_char,
    mut size: i32,
) {
    let mut i: i32 = 0;
    if ((size) <= (0)) {
        return;
    }
    if !((src).is_null()) {
        'loop_: while (((*src.offset((i) as isize)) as i32) != (('\0' as libc::c_char) as i32))
            && ((i) < ((size) - (1)))
        {
            'for_body: {
                (*dst.offset((i) as isize)) = (*src.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
    (*dst.offset((i) as isize)) = ('\0' as libc::c_char);
}
pub unsafe fn smudge_strcaseeq_6(mut a: *const libc::c_char, mut b: *const libc::c_char) -> bool {
    if ((a).is_null()) || ((b).is_null()) {
        return ((a) == (b));
    }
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
                    return (false);
                }
                if ((ca as i32) == (('\0' as libc::c_char) as i32)) {
                    return (true);
                }
            }
            i.postfix_inc();
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn min_7(mut a: i32, mut b: i32) -> i32 {
    return (if ((a) < (b)) { a } else { b });
}
pub unsafe fn Cell_X_8(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_9(mut cell: i16) -> i32 {
    return ((((((cell as u16) as i32) >> (7)) as u32) & (127_u32)) as i32);
}
pub unsafe fn XY_Cell_10(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Coord_X_11(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_12(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (65535_u32)) as u16);
}
pub unsafe fn Coord_XCell_13(mut coord: u32) -> i16 {
    return ((((coord) >> (8)) & (255_u32)) as i16);
}
pub unsafe fn Coord_YCell_14(mut coord: u32) -> i16 {
    return ((((coord) >> (24)) & (255_u32)) as i16);
}
pub unsafe fn Coord_Cell_15(mut coord: u32) -> i16 {
    let mut xcell: u32 = (((coord as u32) >> (8)) & (255_u32));
    let mut ycell: u32 = (((coord as u32) >> (24)) & (255_u32));
    return ((((xcell) & (127_u32)) | (((ycell) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_16(mut cell: i16) -> u32 {
    let mut x: u32 = (((cell as u16) as u32) & (127_u32));
    let mut y: u32 = (((((cell as u16) as i32) >> (7)) as u32) & (127_u32));
    return (((((((256) / (2)) as u32) | ((x) << (8))) | ((((256) / (2)) << (16)) as u32))
        | ((y) << (24))) as u32);
}
pub unsafe fn Coord_Fraction_17(mut coord: u32) -> u32 {
    return (((coord) & (16711935_u32)) as u32);
}
pub unsafe fn Distance_18(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = (((unsafe { Coord_Y_12(coord1) }) as i32) - ((unsafe { Coord_Y_12(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = (((unsafe { Coord_X_11(coord1) }) as i32) - ((unsafe { Coord_X_11(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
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
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [libc::c_char; 24],
    pub FullName: i32,
    pub IsSentient: bool,
    pub IsFootprint: bool,
}
impl ObjectTypeClass {
    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const libc::c_char) {
        let mut i: i32 = 0;
        'loop_: while ((!((buf).is_null()))
            && (((*buf.offset((i) as isize)) as i32) != (('\0' as libc::c_char) as i32)))
            && ((i) < ((::std::mem::size_of::<[libc::c_char; 24]>() as i32) - (1)))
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
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).IsSentient).write(false);
        (&raw mut (*this).IsFootprint).write(false);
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
pub struct SmudgeTypeClass {
    pub Type: SmudgeType,
    pub Width: i32,
    pub Height: i32,
    pub IsCrater: bool,
    pub IsBib: bool,
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsCrater).write(false);
        (&raw mut (*this).IsBib).write(false);
    }
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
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
pub struct SmudgeTypeHeapClass {
    pub Types: [SmudgeTypeClass; 16],
    pub Ready: bool,
}
impl DefaultConstructibleUnsafe for SmudgeTypeHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Types).write(std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Ready).write(false);
    }
}
impl Default for SmudgeTypeHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeHeapClass = <SmudgeTypeHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl SmudgeTypeHeapClass {
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut SmudgeTypeClass {
        if !((*this).Ready) {
            (unsafe { Smudge_Type_Pool_Init_21(&mut (*this)) });
            (*this).Ready = true;
        }
        if ((index) < (0)) || ((index) >= (SmudgeType_SMUDGE_COUNT as i32)) {
            return (&mut (*this).Types[(0) as usize] as *mut SmudgeTypeClass);
        }
        return (&mut (*this).Types[(index) as usize] as *mut SmudgeTypeClass);
    }
}
pub unsafe fn Smudge_Type_Pool_Init_21(pool: *mut SmudgeTypeHeapClass) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                let t: *mut SmudgeTypeClass = &mut (*pool).Types[(i) as usize];
                (*t).RTTI = RTTIType_RTTI_SMUDGETYPE;
                (*t).ID = i;
                (*t).FullName = 0;
                (*t).IsSentient = false;
                (*t).IsFootprint = false;
                (*t).Type = ((i) as SmudgeType);
                (*t).Width = 1;
                (*t).Height = 1;
                (*t).IsCrater = false;
                (*t).IsBib = false;
                (*t).IniName[(0) as usize] = ('\0' as libc::c_char);
            }
            i.postfix_inc();
        }
    }
    let mut names: [*const libc::c_char; 15] = [
        c"CR1".as_ptr(),
        c"CR2".as_ptr(),
        c"CR3".as_ptr(),
        c"CR4".as_ptr(),
        c"CR5".as_ptr(),
        c"CR6".as_ptr(),
        c"SC1".as_ptr(),
        c"SC2".as_ptr(),
        c"SC3".as_ptr(),
        c"SC4".as_ptr(),
        c"SC5".as_ptr(),
        c"SC6".as_ptr(),
        c"BIB1".as_ptr(),
        c"BIB2".as_ptr(),
        c"BIB3".as_ptr(),
    ];
    let mut crater: [bool; 15] = [
        true, true, true, true, true, true, false, false, false, false, false, false, false, false,
        false,
    ];
    let mut bib: [bool; 15] = [
        false, false, false, false, false, false, false, false, false, false, false, false, true,
        true, true,
    ];
    let mut width: [i32; 15] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 3, 2];
    let mut height: [i32; 15] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (15)) {
            'for_body: {
                let t: *mut SmudgeTypeClass = &mut (*pool).Types[(i) as usize];
                (*t).Type = ((i) as SmudgeType);
                (*t).Width = width[(i) as usize];
                (*t).Height = height[(i) as usize];
                (*t).IsCrater = crater[(i) as usize];
                (*t).IsBib = bib[(i) as usize];
                (unsafe { ObjectTypeClass::Set_Name(&raw mut (*t), names[(i) as usize]) });
            }
            i.postfix_inc();
        }
    }
}
impl SmudgeTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> SmudgeType {
        if !((name).is_null()) {
            {
                let mut index: i32 = (SmudgeType_SMUDGE_FIRST as i32);
                'loop_: while ((index) < (SmudgeType_SMUDGE_COUNT as i32)) {
                    'for_body: {
                        if (unsafe {
                            smudge_strcaseeq_6(
                                ((*(unsafe {
                                    SmudgeTypeHeapClass::Ptr(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SmudgeTypes_20,
                                        )),
                                        index,
                                    )
                                }))
                                .IniName
                                .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) {
                            return ((index) as SmudgeType);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (SmudgeType_SMUDGE_NONE);
    }
}
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: SmudgeType) -> *mut SmudgeTypeClass {
        return &mut (*(unsafe {
            SmudgeTypeHeapClass::Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_20)),
                (type_ as i32),
            )
        }));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayTypeClass {
    pub Type: OverlayType,
    pub IsWall: bool,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).IsWall).write(false);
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
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *mut OverlayTypeClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRef_22)).Type = type_;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRef_22)).IsWall =
            (((type_ as i32) >= (OverlayType_OVERLAY_SANDBAG_WALL as i32))
                && ((type_ as i32) <= (OverlayType_OVERLAY_WOOD_WALL as i32)))
                || ((type_ as i32) == (OverlayType_OVERLAY_FENCE as i32));
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRef_22));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Owner: HousesType,
    pub Overlay: OverlayType,
    pub IsFlagged: bool,
    pub CellIndex: i32,
    pub RedrawCount: i32,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Smudge).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).SmudgeData).write(0_u8);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).IsFlagged).write(false);
        (&raw mut (*this).CellIndex).write(0);
        (&raw mut (*this).RedrawCount).write(0);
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
        if ((((unsafe { Cell_X_8(cell) }) - ((*this).MapCellX)) as u32)
            >= ((*this).MapCellWidth as u32))
        {
            return (false);
        }
        if ((((unsafe { Cell_Y_9(cell) }) - ((*this).MapCellY)) as u32)
            >= ((*this).MapCellHeight as u32))
        {
            return (false);
        }
        return (true);
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*this).Array[(unsafe { Coord_Cell_15(coord) }) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Array[(unsafe { Coord_Cell_15(coord) }) as usize]);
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
impl MapClass {
    pub unsafe fn Remove(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: i32) {
        (*this).RemoveCount.postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Submit(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: i32) {
        (*this).SubmitCount.postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Overlap_Up(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {
        (*this).FlagToRedraw.postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Is_Clear_To_Move(
        this: *const Self,
        mut loco: SpeedType,
        mut _a1: bool,
        mut _a2: bool,
    ) -> bool {
        if ((loco as i32) == (SpeedType_SPEED_WINGED as i32)) {
            return (true);
        }
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let overlay: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*this).Overlay) });
            if (*overlay).IsWall {
                return (false);
            }
        }
        return (true);
    }
}
impl CellClass {
    pub unsafe fn Redraw_Objects(this: *mut Self) {
        (*this).RedrawCount.postfix_inc();
        let mut cell: i16 = ((*this).CellIndex as i16);
        if (unsafe {
            MapClass::In_View(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                cell,
            )
        }) && (!(unsafe {
            MapClass::Is_Cell_Flagged(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                cell,
            )
        })) {
            (unsafe {
                MapClass::Flag_Cell(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                    cell,
                )
            });
        }
    }
}
impl CellClass {
    pub unsafe fn Spot_Index(mut coord: u32) -> i32 {
        let mut rel: u32 = (unsafe { Coord_Fraction_17(coord) });
        if ((unsafe { Distance_18(rel, (8388736_u32 as u32)) }) < (60)) {
            return (0);
        }
        let mut index: i32 = 0;
        if (((unsafe { Coord_X_11(rel) }) as i32) > (128)) {
            index |= 1;
        }
        if (((unsafe { Coord_Y_12(rel) }) as i32) > (128)) {
            index |= 2;
        }
        return ((index) + (1));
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
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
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
        (&raw mut (*this).IsToDisplay).write((false as u32));
        (&raw mut (*this).IsInLimbo).write((true as u32));
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
    }
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl ObjectClass {}
impl ObjectClass {}
impl ObjectClass {
    pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).IsToDisplay != 0) {
            (*this).IsToDisplay = (true as u32);
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                    false,
                )
            });
        }
    }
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
                            let _arg0: i16 = (unsafe { Coord_Cell_15(self.Coord) });
                            let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                            MapClass::Overlap_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                                _arg0,
                                _arg1,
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
                            let _arg0: i16 = (unsafe { Coord_Cell_15(self.Coord) });
                            let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                            MapClass::Overlap_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                                _arg0,
                                _arg1,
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
                        let _arg0: i16 = (unsafe { Coord_Cell_15(self.Coord) });
                        let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                            _arg0,
                            _arg1,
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
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_0))
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { self.Mark(MarkType_MARK_UP) });
            (unsafe {
                MapClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                    (self as *mut ObjectClass).cast_const(),
                    0,
                )
            });
            self.IsInLimbo = (true as u32);
            self.IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
}
impl ObjectClass {
    unsafe fn Unlimbo(&mut self, coord: u32) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_0)) && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            self.IsInLimbo = (false as u32);
            self.IsToDisplay = (false as u32);
            self.Coord = coord;
            if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {
                if (self.IsActive != 0) {
                    (unsafe {
                        MapClass::Submit(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                            (self as *mut ObjectClass).cast_const(),
                            0,
                        )
                    });
                }
                return (true);
            }
        }
        return (false);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeHeapClass {
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
    pub TotalCount: i32,
    pub ActiveCount: i32,
    pub FreeFlag: [bool; 256],
}
impl SmudgeHeapClass {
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
        if (!((pointer).is_null())) && ((*this).ActiveCount != 0) {
            let mut index: i32 =
                (unsafe { SmudgeHeapClass::ID((this).cast_const(), (pointer).cast_const()) });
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
    pub unsafe fn ID(this: *const Self, mut pointer: *const ::libc::c_void) -> i32 {
        if (((pointer).is_null()) || (((*this).Buffer).is_null())) || (((*this).Size) == (0)) {
            return (-1_i32);
        }
        let mut offset: i64 = ((((pointer as *const libc::c_char) as usize
            - ((*this).Buffer as *const libc::c_char) as usize)
            / ::std::mem::size_of::<libc::c_char>()) as i64);
        if ((offset) < (0_i64)) || (((offset) % ((*this).Size as i64)) != (0_i64)) {
            return (-1_i32);
        }
        return (((offset) / ((*this).Size as i64)) as i32);
    }
}
impl DefaultConstructibleUnsafe for SmudgeHeapClass {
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
impl Default for SmudgeHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeHeapClass = <SmudgeHeapClass>::zero_init();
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
)]
pub struct SmudgeIniEntry {
    pub Section: [libc::c_char; 16],
    pub Name: [libc::c_char; 64],
    pub Value: [libc::c_char; 192],
}
impl Default for SmudgeIniEntry {
    fn default() -> Self {
        unsafe {
            SmudgeIniEntry {
                Section: [(0 as libc::c_char); 16],
                Name: [(0 as libc::c_char); 64],
                Value: [(0 as libc::c_char); 192],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCINIClass {
    pub Entries: [SmudgeIniEntry; 64],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Entry_Count(this: *const Self, mut section: *const libc::c_char) -> i32 {
        let mut count: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count)) {
                'for_body: {
                    if (unsafe {
                        smudge_strcaseeq_6((*this).Entries[(i) as usize].Section.as_ptr(), section)
                    }) {
                        count.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (count);
    }
    pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut index: i32,
    ) -> *const libc::c_char {
        let mut count: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count)) {
                'for_body: {
                    if (unsafe {
                        smudge_strcaseeq_6((*this).Entries[(i) as usize].Section.as_ptr(), section)
                    }) {
                        if ((count) == (index)) {
                            return ((*this).Entries[(i) as usize].Name).as_ptr();
                        }
                        count.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null();
    }
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: i32,
    ) -> i32 {
        if ((buffer).is_null()) || ((size) <= (0)) {
            return (0);
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count)) {
                'for_body: {
                    if (unsafe {
                        smudge_strcaseeq_6((*this).Entries[(i) as usize].Section.as_ptr(), section)
                    }) && (unsafe {
                        smudge_strcaseeq_6((*this).Entries[(i) as usize].Name.as_ptr(), entry)
                    }) {
                        let mut n: i32 = 0;
                        'loop_: while (((*this).Entries[(i) as usize].Value[(n) as usize] as i32)
                            != (('\0' as libc::c_char) as i32))
                            && ((n) < ((size) - (1)))
                        {
                            'for_body: {
                                (*buffer.offset((n) as isize)) =
                                    (*this).Entries[(i) as usize].Value[(n) as usize];
                            }
                            n.postfix_inc();
                        }
                        (*buffer.offset((n) as isize)) = ('\0' as libc::c_char);
                        return (n);
                    }
                }
                i.postfix_inc();
            }
        }
        if !((defvalue).is_null()) {
            let mut n: i32 = 0;
            'loop_: while (((*defvalue.offset((n) as isize)) as i32)
                != (('\0' as libc::c_char) as i32))
                && ((n) < ((size) - (1)))
            {
                'for_body: {
                    (*buffer.offset((n) as isize)) = (*defvalue.offset((n) as isize));
                }
                n.postfix_inc();
            }
            (*buffer.offset((n) as isize)) = ('\0' as libc::c_char);
            return (n);
        }
        (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
        return (0);
    }
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: *const libc::c_char,
    ) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count)) {
                'for_body: {
                    if (unsafe {
                        smudge_strcaseeq_6(
                            ((*this).Entries[(i) as usize].Section.as_mut_ptr()).cast_const(),
                            section,
                        )
                    }) && (unsafe {
                        smudge_strcaseeq_6(
                            ((*this).Entries[(i) as usize].Name.as_mut_ptr()).cast_const(),
                            entry,
                        )
                    }) {
                        (unsafe {
                            let _dst: *mut libc::c_char =
                                (*this).Entries[(i) as usize].Value.as_mut_ptr();
                            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 192]>() as i32);
                            smudge_copy_s_5(_dst, value, _size)
                        });
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
        if (((*this).Count) < (64)) {
            let e: *mut SmudgeIniEntry = &mut (*this).Entries[((*this).Count) as usize];
            (unsafe {
                let _dst: *mut libc::c_char = (*e).Section.as_mut_ptr();
                let _size: i32 = (::std::mem::size_of::<[libc::c_char; 16]>() as i32);
                smudge_copy_s_5(_dst, section, _size)
            });
            (unsafe {
                let _dst: *mut libc::c_char = (*e).Name.as_mut_ptr();
                let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
                smudge_copy_s_5(_dst, entry, _size)
            });
            (unsafe {
                let _dst: *mut libc::c_char = (*e).Value.as_mut_ptr();
                let _size: i32 = (::std::mem::size_of::<[libc::c_char; 192]>() as i32);
                smudge_copy_s_5(_dst, value, _size)
            });
            (*this).Count.postfix_inc();
        }
    }
    pub unsafe fn Clear(this: *mut Self, mut section: *const libc::c_char) {
        let mut write: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count)) {
                'for_body: {
                    if !(unsafe {
                        smudge_strcaseeq_6(
                            ((*this).Entries[(i) as usize].Section.as_mut_ptr()).cast_const(),
                            section,
                        )
                    }) {
                        if ((write) != (i)) {
                            (unsafe {
                                let _dst: *mut libc::c_char =
                                    (*this).Entries[(write) as usize].Section.as_mut_ptr();
                                let _src: *const libc::c_char =
                                    ((*this).Entries[(i) as usize].Section.as_mut_ptr())
                                        .cast_const();
                                let _size: i32 =
                                    (::std::mem::size_of::<[libc::c_char; 16]>() as i32);
                                smudge_copy_s_5(_dst, _src, _size)
                            });
                            (unsafe {
                                let _dst: *mut libc::c_char =
                                    (*this).Entries[(write) as usize].Name.as_mut_ptr();
                                let _src: *const libc::c_char =
                                    ((*this).Entries[(i) as usize].Name.as_mut_ptr()).cast_const();
                                let _size: i32 =
                                    (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
                                smudge_copy_s_5(_dst, _src, _size)
                            });
                            (unsafe {
                                let _dst: *mut libc::c_char =
                                    (*this).Entries[(write) as usize].Value.as_mut_ptr();
                                let _src: *const libc::c_char =
                                    ((*this).Entries[(i) as usize].Value.as_mut_ptr()).cast_const();
                                let _size: i32 =
                                    (::std::mem::size_of::<[libc::c_char; 192]>() as i32);
                                smudge_copy_s_5(_dst, _src, _size)
                            });
                        }
                        write.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        (*this).Count = write;
    }
    pub unsafe fn Add_Entry(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: *const libc::c_char,
    ) {
        (unsafe { CCINIClass::Put_String(this, section, entry, value) });
    }
}
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Entries).write([<SmudgeIniEntry>::default(); 64]);
        (&raw mut (*this).Count).write(0);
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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_into(SmudgeType, to_SmudgeType)]
pub struct SmudgeClass {
    pub Class: *const SmudgeTypeClass,
    SaveLoadPadding: [u8; 8],
}
impl SmudgeClass {
    pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: SmudgeType,
        mut pos: u32,
        mut house: HousesType,
    ) {
        (&raw mut (*this).Class).write(
            (unsafe {
                SmudgeTypeHeapClass::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_20)),
                    (type_ as i32),
                )
            })
            .cast_const(),
        );
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos) != (-1_i32 as u32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25)) = house;
            if !(unsafe { (*this).Unlimbo(pos) }) {
                (unsafe { CNC_Smudge_Delete_This_26(this) });
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_25)) = HousesType_HOUSE_NONE;
            }
        }
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
    pub unsafe fn to_SmudgeType(this: *const Self) -> SmudgeType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"SMUDGE".as_ptr()).cast_mut();
    }
}
impl DestructibleUnsafe for SmudgeClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_0)) {
            (unsafe { (*this).Limbo() });
        }
        (*this).Class = std::ptr::null();
    }
}
static mut ToOwn_25: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
impl SmudgeClass {
    pub unsafe fn operator_new_1(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            SmudgeHeapClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_24)),
            )
        });
        if !((ptr).is_null()) {
            (unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut SmudgeClass))) });
        }
        return (ptr);
    }
}
impl SmudgeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !((ptr).is_null()) {
            (*(ptr as *mut SmudgeClass)).IsActive = (false as u32);
        }
        (unsafe {
            SmudgeHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_24)),
                ((ptr as *mut SmudgeClass) as *mut ::libc::c_void),
            )
        });
    }
}
impl SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn Init() {
        (unsafe {
            SmudgeHeapClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_24)),
            )
        });
    }
}
impl SmudgeClass {
    pub unsafe fn Disown(this: *mut Self, mut cell: i16) {
        assert!(
            ((unsafe {
                SmudgeHeapClass::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_24)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        if (*(*this).Class).IsBib {
            {
                let mut w: i32 = 0;
                'loop_: while ((w) < ((*(*this).Class).Width)) {
                    'for_body: {
                        {
                            let mut h: i32 = 0;
                            'loop_: while ((h) < ((*(*this).Class).Height)) {
                                'for_body: {
                                    let cellptr: *mut CellClass = &mut (*(unsafe {
                                        MapClass::operator_index_4(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_23,
                                            )),
                                            ((((cell as i32) + (w)) + ((h) * (128))) as i16),
                                        )
                                    }));
                                    if (((*cellptr).Overlay as i32)
                                        == (OverlayType_OVERLAY_NONE as i32))
                                        || (!((*(unsafe {
                                            OverlayTypeClass::As_Reference((*cellptr).Overlay)
                                        }))
                                        .IsWall))
                                    {
                                        (*cellptr).Smudge = SmudgeType_SMUDGE_NONE;
                                        (*cellptr).SmudgeData = 0_u8;
                                        if !((*cellptr).IsFlagged) {
                                            (*cellptr).Owner = HousesType_HOUSE_NONE;
                                        }
                                        (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr)) });
                                    }
                                }
                                h.postfix_inc();
                            }
                        }
                    }
                    w.postfix_inc();
                }
            }
        }
    }
}
impl SmudgeClass {
    pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut len: i32 = (unsafe {
            CCINIClass::Entry_Count(
                &raw const (*ini),
                (unsafe { SmudgeClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (len)) {
                'for_body: {
                    let mut entry: *const libc::c_char = (unsafe {
                        CCINIClass::Get_Entry(
                            &raw const (*ini),
                            (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                            index,
                        )
                    });
                    let mut smudge: SmudgeType = (0 as libc::c_char);
                    (unsafe {
                        let _buffer: *mut libc::c_char = buf.as_mut_ptr();
                        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                        CCINIClass::Get_String(
                            &raw const (*ini),
                            (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                            entry,
                            std::ptr::null(),
                            _buffer,
                            _size,
                        )
                    });
                    smudge = (unsafe {
                        SmudgeTypeClass::From_Name(
                            (unsafe { smudge_strtok_3(buf.as_mut_ptr(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    });
                    if ((smudge as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
                        let mut ptr: *mut libc::c_char =
                            (unsafe { smudge_strtok_3(std::ptr::null_mut(), c",".as_ptr()) });
                        if !((ptr).is_null()) {
                            let mut data: i32 = 0;
                            let mut cell: i16 = ((unsafe { atoi_27((ptr).cast_const()) }) as i16);
                            ptr = (unsafe { smudge_strtok_3(std::ptr::null_mut(), c",".as_ptr()) });
                            if !((ptr).is_null()) {
                                data = (unsafe { atoi_27((ptr).cast_const()) });
                            }
                            {
                                let __p: *mut SmudgeClass =
                                    Box::leak(Box::new(<SmudgeClass>::zero_init()));
                                SmudgeClass::construct_3(
                                    __p,
                                    smudge,
                                    (unsafe { Cell_Coord_16(cell) }),
                                    HousesType_HOUSE_NONE,
                                );
                                __p
                            };
                            if (((*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_23,
                                    )),
                                    cell,
                                )
                            }))
                            .Smudge as i32)
                                == (smudge as i32))
                                && ((data) != (0))
                            {
                                (*(unsafe {
                                    MapClass::operator_index_4(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_23,
                                        )),
                                        cell,
                                    )
                                }))
                                .SmudgeData = (data as u8);
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl SmudgeClass {
    pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { SmudgeClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i16 = 0_i16;
            'loop_: while ((index as i32) < ((128) * (128))) {
                'for_body: {
                    let mut ptr: *mut CellClass = std::ptr::null_mut();
                    ptr = (&mut (*(unsafe {
                        MapClass::operator_index_4(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                            index,
                        )
                    })) as *mut CellClass);
                    if (((*ptr).Smudge as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
                        let mut stype: *const SmudgeTypeClass =
                            (unsafe { SmudgeTypeClass::As_Reference((*ptr).Smudge) }).cast_const();
                        if !((*stype).IsBib) {
                            let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
                            let mut buf: [libc::c_char; 127] = [(0 as libc::c_char); 127];
                            (unsafe {
                                sprintf_28(
                                    uname.as_mut_ptr(),
                                    c"%d".as_ptr(),
                                    Box::new([(index as i32).into()]),
                                )
                            });
                            (unsafe {
                                sprintf_28(
                                    buf.as_mut_ptr(),
                                    c"%s,%d,%d".as_ptr(),
                                    Box::new([
                                        ((*stype).IniName.as_ptr()).into(),
                                        (index as i32).into(),
                                        ((*ptr).SmudgeData as i32).into(),
                                    ]),
                                )
                            });
                            (unsafe {
                                CCINIClass::Put_String(
                                    &raw mut (*ini),
                                    (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                                    (uname.as_mut_ptr()).cast_const(),
                                    (buf.as_mut_ptr()).cast_const(),
                                )
                            });
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
unsafe impl ObjectClass for SmudgeClass {
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                SmudgeHeapClass::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_24)),
                    ((self as *mut SmudgeClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (unsafe { self.Mark(mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let origin: i16 = (unsafe { Coord_Cell_15(self.Coord) });
                {
                    let w: i32 = 0;
                    'loop_: while ((w) < ((*self.Class).Width)) {
                        'for_body: {
                            {
                                let h: i32 = 0;
                                'loop_: while ((h) < ((*self.Class).Height)) {
                                    'for_body: {
                                        let newcell: i16 =
                                            ((((origin as i32) + (w)) + ((h) * (128))) as i16);
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_23,
                                                )),
                                                newcell,
                                            )
                                        }) {
                                            let cell: *mut CellClass = (&mut (*(unsafe {
                                                MapClass::operator_index_4(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_23,
                                                    )),
                                                    newcell,
                                                )
                                            }))
                                                as *mut CellClass);
                                            if (*self.Class).IsBib {
                                                (*cell).Smudge = (*self.Class).Type;
                                                (*cell).SmudgeData =
                                                    (((w) + ((h) * ((*self.Class).Width))) as u8);
                                                (*cell).Owner = (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut ToOwn_25,
                                                ));
                                            } else {
                                                if (unsafe {
                                                    CellClass::Is_Clear_To_Move(
                                                        &raw const (*(cell).cast_const()),
                                                        SpeedType_SPEED_TRACK,
                                                        true,
                                                        true,
                                                    )
                                                }) {
                                                    if (((*self.Class).IsCrater)
                                                        && (((*cell).Smudge as i32)
                                                            != (SmudgeType_SMUDGE_NONE as i32)))
                                                        && ((*(unsafe {
                                                            SmudgeTypeClass::As_Reference(
                                                                (*cell).Smudge,
                                                            )
                                                        }))
                                                        .IsCrater)
                                                    {
                                                        (*cell).SmudgeData.postfix_inc();
                                                        (*cell).SmudgeData = ((unsafe {
                                                            min_7(((*cell).SmudgeData as i32), 4)
                                                        })
                                                            as u8);
                                                    }
                                                    if (((*cell).Smudge as i32)
                                                        == (SmudgeType_SMUDGE_NONE as i32))
                                                    {
                                                        if (*self.Class).IsCrater {
                                                            (*cell).Smudge =
                                                                (((SmudgeType_SMUDGE_CRATER1
                                                                    as i32)
                                                                    + (unsafe {
                                                                        CellClass::Spot_Index(
                                                                            self.Coord,
                                                                        )
                                                                    }))
                                                                    as SmudgeType);
                                                        } else {
                                                            (*cell).Smudge = (*self.Class).Type;
                                                        }
                                                        (*cell).SmudgeData = 0_u8;
                                                    }
                                                }
                                            }
                                            (unsafe {
                                                CellClass::Redraw_Objects(&raw mut (*cell))
                                            });
                                        }
                                    }
                                    h.postfix_inc();
                                }
                            }
                        }
                        w.postfix_inc();
                    }
                }
                (unsafe {
                    let _arg0: i16 = (unsafe { Coord_Cell_15(self.Coord) });
                    let _arg1: *const ObjectClass = (self as *mut SmudgeClass);
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                        _arg0,
                        _arg1,
                    )
                });
                self.IsDown = (false as u32);
                self.IsInLimbo = (true as u32);
                (unsafe { CNC_Smudge_Delete_This_26((self as *mut SmudgeClass)) });
                return (true);
            }
        }
        return (false);
    }
    unsafe fn Draw_It(&self, _a0: i32, _a1: i32, _a2: WindowNumberType) {}
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                SmudgeHeapClass::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_24)),
                    ((self as *mut SmudgeClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (unsafe { self.Mark(mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let origin: i16 = (unsafe { Coord_Cell_15(self.Coord) });
                {
                    let w: i32 = 0;
                    'loop_: while ((w) < ((*self.Class).Width)) {
                        'for_body: {
                            {
                                let h: i32 = 0;
                                'loop_: while ((h) < ((*self.Class).Height)) {
                                    'for_body: {
                                        let newcell: i16 =
                                            ((((origin as i32) + (w)) + ((h) * (128))) as i16);
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_23,
                                                )),
                                                newcell,
                                            )
                                        }) {
                                            let cell: *mut CellClass = (&mut (*(unsafe {
                                                MapClass::operator_index_4(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_23,
                                                    )),
                                                    newcell,
                                                )
                                            }))
                                                as *mut CellClass);
                                            if (*self.Class).IsBib {
                                                (*cell).Smudge = (*self.Class).Type;
                                                (*cell).SmudgeData =
                                                    (((w) + ((h) * ((*self.Class).Width))) as u8);
                                                (*cell).Owner = (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut ToOwn_25,
                                                ));
                                            } else {
                                                if (unsafe {
                                                    CellClass::Is_Clear_To_Move(
                                                        &raw const (*(cell).cast_const()),
                                                        SpeedType_SPEED_TRACK,
                                                        true,
                                                        true,
                                                    )
                                                }) {
                                                    if (((*self.Class).IsCrater)
                                                        && (((*cell).Smudge as i32)
                                                            != (SmudgeType_SMUDGE_NONE as i32)))
                                                        && ((*(unsafe {
                                                            SmudgeTypeClass::As_Reference(
                                                                (*cell).Smudge,
                                                            )
                                                        }))
                                                        .IsCrater)
                                                    {
                                                        (*cell).SmudgeData.postfix_inc();
                                                        (*cell).SmudgeData = ((unsafe {
                                                            min_7(((*cell).SmudgeData as i32), 4)
                                                        })
                                                            as u8);
                                                    }
                                                    if (((*cell).Smudge as i32)
                                                        == (SmudgeType_SMUDGE_NONE as i32))
                                                    {
                                                        if (*self.Class).IsCrater {
                                                            (*cell).Smudge =
                                                                (((SmudgeType_SMUDGE_CRATER1
                                                                    as i32)
                                                                    + (unsafe {
                                                                        CellClass::Spot_Index(
                                                                            self.Coord,
                                                                        )
                                                                    }))
                                                                    as SmudgeType);
                                                        } else {
                                                            (*cell).Smudge = (*self.Class).Type;
                                                        }
                                                        (*cell).SmudgeData = 0_u8;
                                                    }
                                                }
                                            }
                                            (unsafe {
                                                CellClass::Redraw_Objects(&raw mut (*cell))
                                            });
                                        }
                                    }
                                    h.postfix_inc();
                                }
                            }
                        }
                        w.postfix_inc();
                    }
                }
                (unsafe {
                    let _arg0: i16 = (unsafe { Coord_Cell_15(self.Coord) });
                    let _arg1: *const ObjectClass = (self as *mut SmudgeClass);
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_23)),
                        _arg0,
                        _arg1,
                    )
                });
                self.IsDown = (false as u32);
                self.IsInLimbo = (true as u32);
                (unsafe { CNC_Smudge_Delete_This_26((self as *mut SmudgeClass)) });
                return (true);
            }
        }
        return (false);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ToOwn_25);
}
