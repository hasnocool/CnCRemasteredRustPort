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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub const RTTIType_RTTI_TERRAIN: RTTIType = 19;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 20;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 21;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 22;
pub const RTTIType_RTTI_UNIT: RTTIType = 23;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 24;
pub type ZoneType = libc::c_char;
pub const ZoneType_ZONE_CORE: ZoneType = 0;
pub const ZoneType_ZONE_NORTH: ZoneType = 1;
pub const ZoneType_ZONE_EAST: ZoneType = 2;
pub const ZoneType_ZONE_SOUTH: ZoneType = 3;
pub const ZoneType_ZONE_WEST: ZoneType = 4;
pub const ZoneType_ZONE_COUNT: ZoneType = 5;
pub const ZoneType_ZONE_FIRST: ZoneType = 0;
pub const ZoneType_ZONE_NONE: ZoneType = -1;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
pub type HousesType = u32;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_MULTI1: HousesType = 3;
pub const HousesType_HOUSE_MULTI2: HousesType = 4;
pub const HousesType_HOUSE_MULTI3: HousesType = 5;
pub const HousesType_HOUSE_MULTI4: HousesType = 6;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub const HousesType_HOUSE_LAST: HousesType = 6;
pub const HousesType_HOUSE_COUNT: HousesType = 7;
pub const HousesType_HOUSE_NONE: HousesType = 7;
pub const HousesType_HOUSE_RANDOM: HousesType = 8;
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type OverlayType = libc::c_char;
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
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub static mut FACING_N_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FACING_NE_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut FACING_E_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut FACING_SE_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
pub static mut FACING_S_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
pub static mut FACING_SW_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 5 });
pub static mut FACING_W_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 6 });
pub static mut FACING_NW_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 7 });
pub static mut FACING_COUNT_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut FACING_NONE_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub unsafe fn Pixel_To_Lepton_10(mut pixel: i32) -> i32 {
    return ((pixel) * (2));
}
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_NAPALM3: AnimType = 9;
pub type WarheadType = libc::c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type TemplateType = u8;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 170;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 171;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 172;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 173;
pub const TemplateType_TEMPLATE_BRIDGE3: TemplateType = 174;
pub const TemplateType_TEMPLATE_BRIDGE3D: TemplateType = 175;
pub const TemplateType_TEMPLATE_BRIDGE4: TemplateType = 176;
pub const TemplateType_TEMPLATE_BRIDGE4D: TemplateType = 177;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 227;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub unsafe fn Cell_X_11(mut cell: i16) -> i32 {
    return ((cell as i32) & (63));
}
pub unsafe fn Cell_Y_12(mut cell: i16) -> i32 {
    return (((cell as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_13(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (63)) | (((y) & (63)) << (6))) as i16);
}
pub unsafe fn XY_Coord_14(mut x: u16, mut y: u16) -> u32 {
    return ((((y as u32) << (16)) | (x as u32)) as u32);
}
pub unsafe fn Coord_X_15(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_16(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Cell_17(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (255_u32)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (255_u32)) as i32);
        XY_Cell_13(_x, _y)
    });
}
pub unsafe fn Cell_Coord_18(mut cell: i16) -> u32 {
    let mut xraw: u32 = ((((unsafe { Cell_X_11(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    let mut yraw: u32 = ((((unsafe { Cell_Y_12(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Coord_Add_19(mut c1: u32, mut c2: u32) -> u32 {
    let mut xraw: u32 = ((((((unsafe { Coord_X_15(c1) }) as i16) as i32)
        + (((unsafe { Coord_X_15(c2) }) as i16) as i32)) as u16) as u32);
    let mut yraw: u32 = ((((((unsafe { Coord_Y_16(c1) }) as i16) as i32)
        + (((unsafe { Coord_Y_16(c2) }) as i16) as i32)) as u16) as u32);
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Distance_20(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 =
        (((unsafe { Coord_Y_16(coord1) }) as i32) - ((unsafe { Coord_Y_16(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    let mut diff2: i32 =
        (((unsafe { Coord_X_15(coord1) }) as i32) - ((unsafe { Coord_X_15(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn Distance_21(mut cell1: i16, mut cell2: i16) -> i32 {
    let mut diff1: i32 = ((unsafe { Cell_Y_12(cell1) }) - (unsafe { Cell_Y_12(cell2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    let mut diff2: i32 = ((unsafe { Cell_X_11(cell1) }) - (unsafe { Cell_X_11(cell2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return ((diff1) + ((diff2) >> (1)));
    }
    return ((diff2) + ((diff1) >> (1)));
}
pub unsafe fn List_Copy_22(mut source: *const i16, mut len: i32, mut dest: *mut i16) {
    if (dest).is_null() {
        return;
    }
    'loop_: while ((len) > (0)) {
        (*dest) = (*source);
        if (((*dest) as i32) == (32767)) {
            break;
        }
        dest.postfix_inc();
        source.postfix_inc();
        len.postfix_dec();
    }
}
pub unsafe fn Mem_Copy_23(
    mut dest: *mut ::libc::c_void,
    mut source: *const ::libc::c_void,
    mut size: usize,
) {
    {
        if size != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, size)
        }
        dest
    };
}
pub unsafe fn operator_inc_24(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub unsafe fn operator_post_inc_25(ht: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut old: HousesType = (*ht);
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return old;
}
pub unsafe fn operator_inc_26(n: *mut TemplateType) -> TemplateType {
    (*n) = ((((*n) as i32) + (1)) as TemplateType);
    return (*n);
}
pub unsafe fn operator_post_inc_27(n: *mut TemplateType, mut _a1: i32) -> TemplateType {
    let mut old: TemplateType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TemplateType);
    return old;
}
pub unsafe fn itoa_28(
    mut value: i32,
    mut str: *mut libc::c_char,
    mut radix: i32,
) -> *mut libc::c_char {
    let mut tmp: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut i: i32 = 0;
    let mut neg: i32 = (((value) < (0)) as i32);
    let mut v: u32 = if (neg != 0) {
        ((-((value) + (1))) as u32).wrapping_add((1_u32 as u32))
    } else {
        (value as u32)
    };
    if ((v) == (0_u32)) {
        tmp[(i.postfix_inc()) as usize] = ('0' as libc::c_char);
    }
    'loop_: while ((v) > (0_u32)) {
        tmp[(i.postfix_inc()) as usize] = (((('0' as libc::c_char) as u32)
            .wrapping_add(((v).wrapping_rem(10_u32))))
            as libc::c_char);
        v = (v).wrapping_div(10_u32);
    }
    let mut j: i32 = 0;
    if (neg != 0) {
        (*str.offset((j.postfix_inc()) as isize)) = ('-' as libc::c_char);
    }
    'loop_: while ((i) > (0)) {
        (*str.offset((j.postfix_inc()) as isize)) = tmp[(*i.prefix_dec()) as usize];
    }
    (*str.offset((j) as isize)) = (0 as libc::c_char);
    return str;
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
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            Pipe {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            Straw {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
                Pos: 0_i32,
            }
        }
    }
}
pub type anon_29 = u32;
pub const anon_29_COMPRESS: anon_29 = 0;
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
    pub Target: *mut Pipe,
    pub Mode: i32,
}
impl LCWPipe {}
pub type anon_30 = u32;
pub const anon_30_DECOMPRESS: anon_30 = 0;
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
    pub Source: *mut Straw,
    pub Mode: i32,
}
impl LCWStraw {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub Id: i32,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = <TriggerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectTypeClass {
    pub IsFootprint: bool,
    pub IniName: [libc::c_char; 32],
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFootprint).write(false);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        {
            let mut __tmp_0 = { ((*this).IniName.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 32]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
    pub IsInLimbo: bool,
    pub Coord: u32,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub IsTechnoFlag: bool,
    pub Rtti: RTTIType,
    pub CenterCoord: u32,
    pub Layer: LayerType,
    pub TargetValue: u16,
    pub IsActive: bool,
    pub DamageTaken: i32,
    pub TakeDamageCount: i32,
    pub LookCount: i32,
    pub TypeObj: ObjectTypeClass,
    pub OccupyList: [i16; 32],
    pub OverlapList: [i16; 32],
    pub CloakedFlag: bool,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {
    pub House: *mut HouseClass,
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = <TechnoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftClass {
    pub Altitude: i32,
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Altitude).write(0);
    }
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = <AircraftClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateTypeClass {
    pub Width: i32,
    pub Height: i32,
    pub IsCrate: bool,
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsCrate).write(false);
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayTypeClass {
    pub IsCrate: bool,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCrate).write(false);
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
pub struct TemplateTypeList {}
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
pub struct AnimClass {}
impl AnimClass {}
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
pub struct TemplateClass {}
impl TemplateClass {}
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
pub struct HouseRegion {
    pub Threat: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub IsPlayerControl: bool,
    pub IsActive: bool,
    pub IsDefeated: bool,
    pub Center: u32,
    pub Id: i32,
    pub IsHuman: bool,
    pub ZoneResult: ZoneType,
    pub Regions: [HouseRegion; 324],
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            HouseClass {
                IsPlayerControl: false,
                IsActive: false,
                IsDefeated: false,
                Center: 0_u32,
                Id: 0_i32,
                IsHuman: false,
                ZoneResult: (0 as libc::c_char),
                Regions: [<HouseRegion>::default(); 324],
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
pub struct NodePlayerRec {
    pub ID: HousesType,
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
pub struct NodeNameType {
    pub Player: NodePlayerRec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PlayerList {
    pub Items: [*mut NodeNameType; 16],
    pub ActiveCount: i32,
}
impl PlayerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for PlayerList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for PlayerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerList = <PlayerList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GameOptionsType {
    pub Tiberium: i32,
    pub Goodies: i32,
}
impl DefaultConstructibleUnsafe for GameOptionsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Tiberium).write(0);
        (&raw mut (*this).Goodies).write(0);
    }
}
impl Default for GameOptionsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsType = <GameOptionsType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameType,
    pub Options: GameOptionsType,
    pub Players: PlayerList,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Options);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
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
pub struct RulesClass {
    pub GapShroudRadius: i32,
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub GrowthRate: i32,
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GapShroudRadius).write(0);
        (&raw mut (*this).IsTGrowth).write(false);
        (&raw mut (*this).IsTSpread).write(false);
        (&raw mut (*this).GrowthRate).write(1);
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = <RulesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Theater: TheaterType,
    pub BridgeCount: i32,
    pub IsBridgeChanged: bool,
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Theater).write(TheaterType_THEATER_NONE);
        (&raw mut (*this).BridgeCount).write(0);
        (&raw mut (*this).IsBridgeChanged).write(false);
    }
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsCaptureTheFlag: bool,
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub IsTFast: bool,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCaptureTheFlag).write(false);
        (&raw mut (*this).IsTGrowth).write(false);
        (&raw mut (*this).IsTSpread).write(false);
        (&raw mut (*this).IsTFast).write(false);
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CrateClass {
    pub Cell: i16,
    pub ExpiredFlag: bool,
    pub CreateResult: bool,
    pub RemoveResult: bool,
    pub InitCount: i32,
    pub CreateCount: i32,
    pub RemoveCount: i32,
    pub LastCreateCell: i32,
}
impl DefaultConstructibleUnsafe for CrateClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cell).write((-1_i32 as i16));
        (&raw mut (*this).ExpiredFlag).write(false);
        (&raw mut (*this).CreateResult).write(false);
        (&raw mut (*this).RemoveResult).write(true);
        (&raw mut (*this).InitCount).write(0);
        (&raw mut (*this).CreateCount).write(0);
        (&raw mut (*this).RemoveCount).write(0);
        (&raw mut (*this).LastCreateCell).write(-1_i32);
    }
}
impl Default for CrateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CrateClass = <CrateClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainTypeClass {
    pub IsTiberiumSpawn: bool,
}
impl DefaultConstructibleUnsafe for TerrainTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsTiberiumSpawn).write(false);
    }
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainClass {
    pub Class: *mut TerrainTypeClass,
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = <TerrainClass>::zero_init();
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
pub struct OverlayClass {}
impl OverlayClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AbstractClass {
    pub VtableWord: u32,
}
impl DefaultConstructibleUnsafe for AbstractClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).VtableWord).write(0_u32);
    }
}
impl Default for AbstractClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractClass = <AbstractClass>::zero_init();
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
    pub Zones: [u8; 4],
    pub Jammed: u16,
    pub Trigger: *mut TriggerClass,
    pub TType: TemplateType,
    pub TIcon: u8,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Owner: HousesType,
    pub InfType: HousesType,
    pub OccupierPtr: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 6],
    pub IsMappedByPlayerMask: u32,
    pub IsVisibleByPlayerMask: u32,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub CTFFlag: *mut AnimClass,
    pub IsFlagged: bool,
    pub ClearToMove: i32,
    pub CanGrowFlag: i32,
    pub CanSpreadFlag: i32,
    pub TiberiumValue: i32,
    pub RecalcCount: i32,
    pub RedrawCount: i32,
    pub GrowCount: i32,
    pub SpreadCount: i32,
    pub OccupyDownCount: i32,
    pub OccupyUpCount: i32,
    pub OverlapDownCount: i32,
    pub OverlapUpCount: i32,
    pub TemplateName: [libc::c_char; 64],
    pub TemplateNameSet: i32,
    pub TemplateImageData: *mut ::libc::c_void,
    pub HasTerrain: bool,
    pub TerrainObj: TerrainClass,
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            CellClass {
                ID: 0_i16,
                Zones: [0_u8; 4],
                Jammed: 0_u16,
                Trigger: std::ptr::null_mut(),
                TType: 0_u8,
                TIcon: 0_u8,
                Overlay: (0 as libc::c_char),
                OverlayData: 0_u8,
                Smudge: (0 as libc::c_char),
                SmudgeData: 0_u8,
                Owner: 0_u32,
                InfType: 0_u32,
                OccupierPtr: std::ptr::null_mut(),
                Overlapper: [std::ptr::null_mut(); 6],
                IsMappedByPlayerMask: 0_u32,
                IsVisibleByPlayerMask: 0_u32,
                Land: (0 as libc::c_char),
                OverrideLand: (0 as libc::c_char),
                CTFFlag: std::ptr::null_mut(),
                IsFlagged: false,
                ClearToMove: 0_i32,
                CanGrowFlag: 0_i32,
                CanSpreadFlag: 0_i32,
                TiberiumValue: 0_i32,
                RecalcCount: 0_i32,
                RedrawCount: 0_i32,
                GrowCount: 0_i32,
                SpreadCount: 0_i32,
                OccupyDownCount: 0_i32,
                OccupyUpCount: 0_i32,
                OverlapDownCount: 0_i32,
                OverlapUpCount: 0_i32,
                TemplateName: [(0 as libc::c_char); 64],
                TemplateNameSet: 0_i32,
                TemplateImageData: std::ptr::null_mut(),
                HasTerrain: false,
                TerrainObj: <TerrainClass>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct VectorClass_CellClass_ {
    pub Vector: *mut CellClass,
    pub VectorMax: i32,
    pub IsAllocated: i32,
}
impl VectorClass_CellClass_ {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Vector).write(std::ptr::null_mut());
        (&raw mut (*this).VectorMax).write(0);
        (&raw mut (*this).IsAllocated).write(0);
    }
    pub unsafe fn Resize(this: *mut Self, mut count: i32) {
        if !((*this).Vector).is_null() {
            libcc2rs::free_unsafe(((*this).Vector as *mut ::libc::c_void));
        }
        (*this).Vector = ((libcc2rs::malloc_unsafe(
            (::std::mem::size_of::<CellClass>() as usize)
                .wrapping_mul(((if ((count) > (0)) { count } else { 1 }) as usize)),
        )) as *mut CellClass);
        (*this).VectorMax = count;
        (*this).IsAllocated = 1;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    {
                        let __p: *mut CellClass = Box::leak(Box::new(<CellClass>::zero_init()));
                        DefaultConstructibleUnsafe::default_constructor(__p);
                        __p
                    };
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        libcc2rs::free_unsafe(((*this).Vector as *mut ::libc::c_void));
        (*this).Vector = std::ptr::null_mut();
        (*this).VectorMax = 0;
        (*this).IsAllocated = 0;
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        return &mut (*(*this).Vector.offset((index) as isize));
    }
    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        return &(*(*this).Vector.offset((index) as isize));
    }
}
impl DefaultConstructibleUnsafe for VectorClass_CellClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Vector).write(std::ptr::null_mut());
        (&raw mut (*this).VectorMax).write(0);
        (&raw mut (*this).IsAllocated).write(0);
    }
}
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = <VectorClass_CellClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct VectorClass_TriggerClass_ptr_ {
    pub Vector: *mut *mut TriggerClass,
    pub VectorMax: i32,
    pub IsAllocated: i32,
}
impl VectorClass_TriggerClass_ptr_ {
    pub unsafe fn Resize(this: *mut Self, mut count: i32) {
        if !((*this).Vector).is_null() {
            libcc2rs::free_unsafe(((*this).Vector as *mut ::libc::c_void));
        }
        (*this).Vector = ((libcc2rs::malloc_unsafe(
            (::std::mem::size_of::<*mut TriggerClass>() as usize)
                .wrapping_mul(((if ((count) > (0)) { count } else { 1 }) as usize)),
        )) as *mut *mut TriggerClass);
        (*this).VectorMax = count;
        (*this).IsAllocated = 1;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    (Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut TriggerClass);
                }
                i.postfix_inc();
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerList {
    pub Items: [*mut TriggerClass; 64],
    pub ActiveCount: i32,
}
impl TriggerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut TriggerClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) {
        {
            let mut i: i32 = index;
            'loop_: while (((i) + (1)) < ((*this).ActiveCount)) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        if (((*this).ActiveCount) > (0)) {
            (*this).ActiveCount.postfix_dec();
        }
    }
    pub unsafe fn Add(this: *mut Self, mut trigger: *mut TriggerClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = trigger;
        return (*this).ActiveCount.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for TriggerList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TriggerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerList = <TriggerList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftList {
    pub Items: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl AircraftList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut aircraft: *mut AircraftClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = aircraft;
        return (*this).ActiveCount.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for AircraftList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for AircraftList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftList = <AircraftList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LayerClass {
    pub Items: [*mut ObjectClass; 64],
    pub ActiveCount: i32,
}
impl LayerClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut object: *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = object;
        return (*this).ActiveCount.postfix_inc();
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
}
impl DefaultConstructibleUnsafe for LayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = <LayerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct GScreenClass {}
impl GScreenClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for GScreenClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for GScreenClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GScreenClass = <GScreenClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type FileMode = u32;
pub const FileMode_READ: FileMode = 0;
pub const FileMode_WRITE: FileMode = 1;
pub const FileMode_APPEND: FileMode = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCFileClass {
    pub Name: [libc::c_char; 64],
    pub Pos: i32,
    pub Mode: i32,
}
impl CCFileClass {}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            CCFileClass {
                Name: [(0 as libc::c_char); 64],
                Pos: 0_i32,
                Mode: 0_i32,
            }
        }
    }
}
pub type MapClass_MapEnum = u32;
pub const MapClass_MapEnum_SCAN_AMOUNT: MapClass_MapEnum = 4096;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    XSize: i32,
    YSize: i32,
    Size: i32,
    TiberiumGrowth: [i16; 50],
    TiberiumGrowthCount: i32,
    TiberiumSpread: [i16; 50],
    TiberiumSpreadCount: i32,
    TiberiumScan: i16,
    IsForwardScan: u32,
    SaveLoadPadding: [u8; 1024],
}
impl MapClass {
    pub unsafe fn Detach(this: *mut Self, mut _a0: *mut ObjectClass) {}
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                MapCellX: 0_i32,
                MapCellY: 0_i32,
                MapCellWidth: 0_i32,
                MapCellHeight: 0_i32,
                TotalValue: 0_i32,
                XSize: 0_i32,
                YSize: 0_i32,
                Size: 0_i32,
                TiberiumGrowth: [0_i16; 50],
                TiberiumGrowthCount: 0_i32,
                TiberiumSpread: [0_i16; 50],
                TiberiumSpreadCount: 0_i32,
                TiberiumScan: 0_i16,
                IsForwardScan: 0_u32,
                SaveLoadPadding: [0_u8; 1024],
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct DisplayClass {
    pub TacticalCoord: u32,
    pub TacLeptonWidth: u16,
    pub TacLeptonHeight: u16,
    pub ZoneCell: i16,
    pub ZoneOffset: i16,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
    pub ProximityCheck: bool,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
}
impl DisplayClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).TacLeptonWidth).write(0_u16);
        (&raw mut (*this).TacLeptonHeight).write(0_u16);
        (&raw mut (*this).ZoneCell).write(0_i16);
        (&raw mut (*this).ZoneOffset).write(0_i16);
        (&raw mut (*this).CursorSize).write(std::ptr::null());
        (&raw mut (*this).CursorShapeSave).write([0_i16; 256]);
        (&raw mut (*this).ProximityCheck).write(false);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write(0_u32);
    }
}
impl DefaultConstructibleUnsafe for DisplayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).TacLeptonWidth).write(0_u16);
        (&raw mut (*this).TacLeptonHeight).write(0_u16);
        (&raw mut (*this).ZoneCell).write(0_i16);
        (&raw mut (*this).ZoneOffset).write(0_i16);
        (&raw mut (*this).CursorSize).write(std::ptr::null());
        (&raw mut (*this).CursorShapeSave).write([0_i16; 256]);
        (&raw mut (*this).ProximityCheck).write(false);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write(HousesType_HOUSE_NONE);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).CursorShapeSave[(i) as usize] = 0_i16;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = <DisplayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct MouseClass {}
impl MouseClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut RadiusOffset_50: std::cell::LazyCell<[i32; 309]> = std::cell::LazyCell::new(|| unsafe {
    [
        0,
        (((-64_i32) * (1)) - (1)),
        (((-64_i32) * (1)) + (0)),
        (((-64_i32) * (1)) + (1)),
        -1_i32,
        1,
        (((64) * (1)) - (1)),
        (((64) * (1)) + (0)),
        (((64) * (1)) + (1)),
        (((-64_i32) * (2)) - (1)),
        (((-64_i32) * (2)) + (0)),
        (((-64_i32) * (2)) + (1)),
        (((-64_i32) * (1)) - (2)),
        (((-64_i32) * (1)) + (2)),
        -2_i32,
        2,
        (((64) * (1)) - (2)),
        (((64) * (1)) + (2)),
        (((64) * (2)) - (1)),
        (((64) * (2)) + (0)),
        (((64) * (2)) + (1)),
        (((-64_i32) * (3)) - (1)),
        (((-64_i32) * (3)) + (0)),
        (((-64_i32) * (3)) + (1)),
        (((-64_i32) * (2)) - (2)),
        (((-64_i32) * (2)) + (2)),
        (((-64_i32) * (1)) - (3)),
        (((-64_i32) * (1)) + (3)),
        -3_i32,
        3,
        (((64) * (1)) - (3)),
        (((64) * (1)) + (3)),
        (((64) * (2)) - (2)),
        (((64) * (2)) + (2)),
        (((64) * (3)) - (1)),
        (((64) * (3)) + (0)),
        (((64) * (3)) + (1)),
        (((-64_i32) * (4)) - (1)),
        (((-64_i32) * (4)) + (0)),
        (((-64_i32) * (4)) + (1)),
        (((-64_i32) * (3)) - (3)),
        (((-64_i32) * (3)) - (2)),
        (((-64_i32) * (3)) + (2)),
        (((-64_i32) * (3)) + (3)),
        (((-64_i32) * (2)) - (3)),
        (((-64_i32) * (2)) + (3)),
        (((-64_i32) * (1)) - (4)),
        (((-64_i32) * (1)) + (4)),
        -4_i32,
        4,
        (((64) * (1)) - (4)),
        (((64) * (1)) + (4)),
        (((64) * (2)) - (3)),
        (((64) * (2)) + (3)),
        (((64) * (3)) - (3)),
        (((64) * (3)) - (2)),
        (((64) * (3)) + (2)),
        (((64) * (3)) + (3)),
        (((64) * (4)) - (1)),
        (((64) * (4)) + (0)),
        (((64) * (4)) + (1)),
        (((-64_i32) * (5)) - (1)),
        (((-64_i32) * (5)) + (0)),
        (((-64_i32) * (5)) + (1)),
        (((-64_i32) * (4)) - (3)),
        (((-64_i32) * (4)) - (2)),
        (((-64_i32) * (4)) + (2)),
        (((-64_i32) * (4)) + (3)),
        (((-64_i32) * (3)) - (4)),
        (((-64_i32) * (3)) + (4)),
        (((-64_i32) * (2)) - (4)),
        (((-64_i32) * (2)) + (4)),
        (((-64_i32) * (1)) - (5)),
        (((-64_i32) * (1)) + (5)),
        -5_i32,
        5,
        (((64) * (1)) - (5)),
        (((64) * (1)) + (5)),
        (((64) * (2)) - (4)),
        (((64) * (2)) + (4)),
        (((64) * (3)) - (4)),
        (((64) * (3)) + (4)),
        (((64) * (4)) - (3)),
        (((64) * (4)) - (2)),
        (((64) * (4)) + (2)),
        (((64) * (4)) + (3)),
        (((64) * (5)) - (1)),
        (((64) * (5)) + (0)),
        (((64) * (5)) + (1)),
        (((-64_i32) * (6)) - (1)),
        (((-64_i32) * (6)) + (0)),
        (((-64_i32) * (6)) + (1)),
        (((-64_i32) * (5)) - (3)),
        (((-64_i32) * (5)) - (2)),
        (((-64_i32) * (5)) + (2)),
        (((-64_i32) * (5)) + (3)),
        (((-64_i32) * (4)) - (4)),
        (((-64_i32) * (4)) + (4)),
        (((-64_i32) * (3)) - (5)),
        (((-64_i32) * (3)) + (5)),
        (((-64_i32) * (2)) - (5)),
        (((-64_i32) * (2)) + (5)),
        (((-64_i32) * (1)) - (6)),
        (((-64_i32) * (1)) + (6)),
        -6_i32,
        6,
        (((64) * (1)) - (6)),
        (((64) * (1)) + (6)),
        (((64) * (2)) - (5)),
        (((64) * (2)) + (5)),
        (((64) * (3)) - (5)),
        (((64) * (3)) + (5)),
        (((64) * (4)) - (4)),
        (((64) * (4)) + (4)),
        (((64) * (5)) - (3)),
        (((64) * (5)) - (2)),
        (((64) * (5)) + (2)),
        (((64) * (5)) + (3)),
        (((64) * (6)) - (1)),
        (((64) * (6)) + (0)),
        (((64) * (6)) + (1)),
        (((-64_i32) * (7)) - (1)),
        (((-64_i32) * (7)) + (0)),
        (((-64_i32) * (7)) + (1)),
        (((-64_i32) * (6)) - (3)),
        (((-64_i32) * (6)) - (2)),
        (((-64_i32) * (6)) + (2)),
        (((-64_i32) * (6)) + (3)),
        (((-64_i32) * (5)) - (5)),
        (((-64_i32) * (5)) - (4)),
        (((-64_i32) * (5)) + (4)),
        (((-64_i32) * (5)) + (5)),
        (((-64_i32) * (4)) - (5)),
        (((-64_i32) * (4)) + (5)),
        (((-64_i32) * (3)) - (6)),
        (((-64_i32) * (3)) + (6)),
        (((-64_i32) * (2)) - (6)),
        (((-64_i32) * (2)) + (6)),
        (((-64_i32) * (1)) - (7)),
        (((-64_i32) * (1)) + (7)),
        -7_i32,
        7,
        (((64) * (1)) - (7)),
        (((64) * (1)) + (7)),
        (((64) * (2)) - (6)),
        (((64) * (2)) + (6)),
        (((64) * (3)) - (6)),
        (((64) * (3)) + (6)),
        (((64) * (4)) - (5)),
        (((64) * (4)) + (5)),
        (((64) * (5)) - (5)),
        (((64) * (5)) - (4)),
        (((64) * (5)) + (4)),
        (((64) * (5)) + (5)),
        (((64) * (6)) - (3)),
        (((64) * (6)) - (2)),
        (((64) * (6)) + (2)),
        (((64) * (6)) + (3)),
        (((64) * (7)) - (1)),
        (((64) * (7)) + (0)),
        (((64) * (7)) + (1)),
        (((-64_i32) * (8)) - (1)),
        (((-64_i32) * (8)) + (0)),
        (((-64_i32) * (8)) + (1)),
        (((-64_i32) * (7)) - (3)),
        (((-64_i32) * (7)) - (2)),
        (((-64_i32) * (7)) + (2)),
        (((-64_i32) * (7)) + (3)),
        (((-64_i32) * (6)) - (5)),
        (((-64_i32) * (6)) - (4)),
        (((-64_i32) * (6)) + (4)),
        (((-64_i32) * (6)) + (5)),
        (((-64_i32) * (5)) - (6)),
        (((-64_i32) * (5)) + (6)),
        (((-64_i32) * (4)) - (6)),
        (((-64_i32) * (4)) + (6)),
        (((-64_i32) * (3)) - (7)),
        (((-64_i32) * (3)) + (7)),
        (((-64_i32) * (2)) - (7)),
        (((-64_i32) * (2)) + (7)),
        (((-64_i32) * (1)) - (8)),
        (((-64_i32) * (1)) + (8)),
        -8_i32,
        8,
        (((64) * (1)) - (8)),
        (((64) * (1)) + (8)),
        (((64) * (2)) - (7)),
        (((64) * (2)) + (7)),
        (((64) * (3)) - (7)),
        (((64) * (3)) + (7)),
        (((64) * (4)) - (6)),
        (((64) * (4)) + (6)),
        (((64) * (5)) - (6)),
        (((64) * (5)) + (6)),
        (((64) * (6)) - (5)),
        (((64) * (6)) - (4)),
        (((64) * (6)) + (4)),
        (((64) * (6)) + (5)),
        (((64) * (7)) - (3)),
        (((64) * (7)) - (2)),
        (((64) * (7)) + (2)),
        (((64) * (7)) + (3)),
        (((64) * (8)) - (1)),
        (((64) * (8)) + (0)),
        (((64) * (8)) + (1)),
        (((-64_i32) * (9)) - (1)),
        (((-64_i32) * (9)) + (0)),
        (((-64_i32) * (9)) + (1)),
        (((-64_i32) * (8)) - (3)),
        (((-64_i32) * (8)) - (2)),
        (((-64_i32) * (8)) + (2)),
        (((-64_i32) * (8)) + (3)),
        (((-64_i32) * (7)) - (5)),
        (((-64_i32) * (7)) - (4)),
        (((-64_i32) * (7)) + (4)),
        (((-64_i32) * (7)) + (5)),
        (((-64_i32) * (6)) - (6)),
        (((-64_i32) * (6)) + (6)),
        (((-64_i32) * (5)) - (7)),
        (((-64_i32) * (5)) + (7)),
        (((-64_i32) * (4)) - (7)),
        (((-64_i32) * (4)) + (7)),
        (((-64_i32) * (3)) - (8)),
        (((-64_i32) * (3)) + (8)),
        (((-64_i32) * (2)) - (8)),
        (((-64_i32) * (2)) + (8)),
        (((-64_i32) * (1)) - (9)),
        (((-64_i32) * (1)) + (9)),
        -9_i32,
        9,
        (((64) * (1)) - (9)),
        (((64) * (1)) + (9)),
        (((64) * (2)) - (8)),
        (((64) * (2)) + (8)),
        (((64) * (3)) - (8)),
        (((64) * (3)) + (8)),
        (((64) * (4)) - (7)),
        (((64) * (4)) + (7)),
        (((64) * (5)) - (7)),
        (((64) * (5)) + (7)),
        (((64) * (6)) - (6)),
        (((64) * (6)) + (6)),
        (((64) * (7)) - (5)),
        (((64) * (7)) - (4)),
        (((64) * (7)) + (4)),
        (((64) * (7)) + (5)),
        (((64) * (8)) - (3)),
        (((64) * (8)) - (2)),
        (((64) * (8)) + (2)),
        (((64) * (8)) + (3)),
        (((64) * (9)) - (1)),
        (((64) * (9)) + (0)),
        (((64) * (9)) + (1)),
        (((-64_i32) * (10)) - (1)),
        (((-64_i32) * (10)) + (0)),
        (((-64_i32) * (10)) + (1)),
        (((-64_i32) * (9)) - (3)),
        (((-64_i32) * (9)) - (2)),
        (((-64_i32) * (9)) + (2)),
        (((-64_i32) * (9)) + (3)),
        (((-64_i32) * (8)) - (5)),
        (((-64_i32) * (8)) - (4)),
        (((-64_i32) * (8)) + (4)),
        (((-64_i32) * (8)) + (5)),
        (((-64_i32) * (7)) - (7)),
        (((-64_i32) * (7)) - (6)),
        (((-64_i32) * (7)) + (6)),
        (((-64_i32) * (7)) + (7)),
        (((-64_i32) * (6)) - (7)),
        (((-64_i32) * (6)) + (7)),
        (((-64_i32) * (5)) - (8)),
        (((-64_i32) * (5)) + (8)),
        (((-64_i32) * (4)) - (8)),
        (((-64_i32) * (4)) + (8)),
        (((-64_i32) * (3)) - (9)),
        (((-64_i32) * (3)) + (9)),
        (((-64_i32) * (2)) - (9)),
        (((-64_i32) * (2)) + (9)),
        (((-64_i32) * (1)) - (10)),
        (((-64_i32) * (1)) + (10)),
        -10_i32,
        10,
        (((64) * (1)) - (10)),
        (((64) * (1)) + (10)),
        (((64) * (2)) - (9)),
        (((64) * (2)) + (9)),
        (((64) * (3)) - (9)),
        (((64) * (3)) + (9)),
        (((64) * (4)) - (8)),
        (((64) * (4)) + (8)),
        (((64) * (5)) - (8)),
        (((64) * (5)) + (8)),
        (((64) * (6)) - (7)),
        (((64) * (6)) + (7)),
        (((64) * (7)) - (7)),
        (((64) * (7)) - (6)),
        (((64) * (7)) + (6)),
        (((64) * (7)) + (7)),
        (((64) * (8)) - (5)),
        (((64) * (8)) - (4)),
        (((64) * (8)) + (4)),
        (((64) * (8)) + (5)),
        (((64) * (9)) - (3)),
        (((64) * (9)) - (2)),
        (((64) * (9)) + (2)),
        (((64) * (9)) + (3)),
        (((64) * (10)) - (1)),
        (((64) * (10)) + (0)),
        (((64) * (10)) + (1)),
    ]
});
static mut RadiusCount_49: std::cell::LazyCell<[i32; 11]> =
    std::cell::LazyCell::new(|| unsafe { [1, 9, 21, 37, 61, 89, 121, 161, 205, 253, 309] });
pub static mut BlubCell_53: std::cell::LazyCell<*mut CellClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl MapClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { GScreenClass::One_Time(this) });
        (*this).XSize = 64;
        (*this).YSize = 64;
        (*this).Size = (((*this).XSize) * ((*this).YSize));
        (unsafe { MapClass::Alloc_Cells(this) });
        (unsafe {
            VectorClass_TriggerClass_ptr_::Resize(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_48)),
                ((64) * (64)),
            )
        });
    }
}
impl MapClass {
    pub unsafe fn One_Time_Editor(this: *mut Self) {
        (*this).XSize = 64;
        (*this).YSize = 64;
        (*this).Size = (((*this).XSize) * ((*this).YSize));
        (unsafe { MapClass::Alloc_Cells(this) });
        (unsafe {
            VectorClass_TriggerClass_ptr_::Resize(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_48)),
                ((64) * (64)),
            )
        });
    }
}
impl MapClass {
    pub unsafe fn Init_Clear(this: *mut Self) {
        (unsafe { GScreenClass::Init_Clear(this) });
        (unsafe { MapClass::Init_Cells(this) });
        (*this).TiberiumScan = 0_i16;
        (*this).IsForwardScan = (true as u32);
        (*this).TiberiumGrowthCount = 0;
        (*this).TiberiumSpreadCount = 0;
    }
}
impl MapClass {
    pub unsafe fn Alloc_Cells(this: *mut Self) {
        (*this).Vector = std::ptr::null_mut();
        (*this).VectorMax = 0;
        (*this).IsAllocated = 0;
        (unsafe {
            let _count: i32 = (*this).Size;
            VectorClass_CellClass_::Resize(this, _count)
        });
    }
}
impl MapClass {
    pub unsafe fn Free_Cells(this: *mut Self) {
        (unsafe { VectorClass_CellClass_::Clear(this) });
    }
}
impl MapClass {
    pub unsafe fn Init_Cells(this: *mut Self) {
        (*this).TotalValue = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((64) * (64))) {
                'for_body: {
                    (*(unsafe {
                        VectorClass_CellClass_::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                            index,
                        )
                    })) = {
                        let mut __v: CellClass = <CellClass>::zero_init();
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                        __v
                    };
                }
                index.postfix_inc();
            }
        }
    }
}
impl MapClass {
    pub unsafe fn Set_Map_Dimensions(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).MapCellX = x;
        (*this).MapCellY = y;
        (*this).MapCellWidth = w;
        (*this).MapCellHeight = h;
    }
}
impl MapClass {
    pub unsafe fn Sight_From(
        this: *mut Self,
        mut house: *mut HouseClass,
        mut cell: i16,
        mut sightrange: i32,
        mut incremental: bool,
    ) {
        let mut xx: i32 = 0_i32;
        let mut ptr: *const i32 = std::ptr::null();
        let mut count: i32 = 0_i32;
        if (((house).is_null()) || (((*house).IsHuman as i32) == (false as i32)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut ShareAllyVisibility_42)))
        {
            return;
        }
        if !(unsafe { MapClass::In_Radar((this).cast_const(), cell) }) {
            return;
        }
        if (!(sightrange != 0)) || ((sightrange) > (10)) {
            return;
        }
        xx = (unsafe { Cell_X_11(cell) });
        count =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RadiusCount_49))[(sightrange) as usize];
        ptr = (&(*std::cell::LazyCell::force_mut(&mut *&raw mut RadiusOffset_50))[(0) as usize]
            as *const i32);
        if incremental {
            if ((sightrange) > (1)) {
                ptr = (ptr).wrapping_add(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RadiusCount_49))
                        [((sightrange) - (2)) as usize] as usize,
                );
                count -= (*std::cell::LazyCell::force_mut(&mut *&raw mut RadiusCount_49))
                    [((sightrange) - (2)) as usize];
            }
        }
        'loop_: while (count.postfix_dec() != 0) {
            let mut newcell: i16 = 0_i16;
            let mut xdiff: i32 = 0_i32;
            newcell = (((cell as i32) + (*ptr.postfix_inc())) as i16);
            if ((newcell as u32) >= (((64) * (64)) as u32)) {
                continue 'loop_;
            }
            xdiff = ((unsafe { Cell_X_11(newcell) }) - (xx));
            xdiff = (if ((xdiff) < (0)) { -(xdiff) } else { (xdiff) });
            if ((xdiff) > (sightrange)) {
                continue 'loop_;
            }
            if ((unsafe { Distance_21(newcell, cell) }) > (sightrange)) {
                continue 'loop_;
            }
            (unsafe {
                DisplayClass::Map_Cell(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                    newcell,
                    house,
                    true,
                    true,
                )
            });
        }
    }
}
impl MapClass {
    pub unsafe fn Cell_Distance(this: *mut Self, mut cell1: i16, mut cell2: i16) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        x = ((unsafe { Cell_X_11(cell1) }) - (unsafe { Cell_X_11(cell2) }));
        y = ((unsafe { Cell_Y_12(cell1) }) - (unsafe { Cell_Y_12(cell2) }));
        if ((x) < (0)) {
            x = -x;
        }
        if ((y) < (0)) {
            y = -y;
        }
        if ((x) > (y)) {
            return ((x) + ((y) >> (1)));
        }
        return ((y) + ((x) >> (1)));
    }
}
impl MapClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if (((cell as i32) & (61440)) != 0) {
            return (false);
        }
        return (((((unsafe { Cell_X_11(cell) }) - ((*this).MapCellX)) as u32)
            < ((*this).MapCellWidth as u32))
            && ((((unsafe { Cell_Y_12(cell) }) - ((*this).MapCellY)) as u32)
                < ((*this).MapCellHeight as u32)));
    }
}
impl MapClass {
    pub unsafe fn Place_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        let mut list: *const i16 =
            (unsafe { ObjectClass::Occupy_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Occupy_Down(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Recalc_Attributes(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
        list = (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Overlap_Down(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
    }
}
impl MapClass {
    pub unsafe fn Pick_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        let mut list: *const i16 =
            (unsafe { ObjectClass::Occupy_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Occupy_Up(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Recalc_Attributes(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
        list = (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Overlap_Up(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
    }
}
impl MapClass {
    pub unsafe fn Overlap_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        let mut list: *const i16 =
            (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Overlap_Down(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
    }
}
impl MapClass {
    pub unsafe fn Overlap_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        let mut list: *const i16 =
            (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Overlap_Up(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
    }
}
impl MapClass {
    pub unsafe fn Overpass(this: *mut Self) -> i32 {
        let mut value: i32 = 0;
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (((*this).MapCellHeight) - (1))) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop_: while ((x) < ((*this).MapCellWidth)) {
                            'for_body: {
                                value += (unsafe {
                                    CellClass::Tiberium_Adjust(
                                        &raw mut (*(unsafe {
                                            let _index: i32 = (((((*this).MapCellY) + (y)) * (64))
                                                + (((*this).MapCellX) + (x)));
                                            VectorClass_CellClass_::operator_index_6(
                                                &raw mut (*this),
                                                _index,
                                            )
                                        })),
                                        true,
                                    )
                                });
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        return (value);
    }
}
impl MapClass {
    pub unsafe fn Read_Binary(
        this: *mut Self,
        mut root: *const libc::c_char,
        mut crc: *mut u32,
    ) -> bool {
        object_unsafe!(file, CCFileClass);
        let mut fname: [libc::c_char; 17] = [(0 as libc::c_char); 17];
        let mut i: i32 = 0_i32;
        let mut map: *mut libc::c_char = std::ptr::null_mut();
        let mut rawmap: *mut ::libc::c_void = std::ptr::null_mut();
        let mut shape: *const ::libc::c_void = std::ptr::null();
        (unsafe {
            sprintf_54(
                fname.as_mut_ptr(),
                c"%s.BIN".as_ptr(),
                Box::new([(root).into()]),
            )
        });
        (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
        if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
            return (false);
        }
        (unsafe { CCFileClass::Open(&raw mut file, FileMode_READ) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                0,
            )
        })) as *mut CellClass);
        i = 0;
        'loop_: while ((i) < ((64) * (64))) {
            'for_body: {
                let mut temp: anon_55 = <anon_55>::default();
                if (((unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut temp as *mut anon_55) as *mut ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<anon_55>() as i32);
                    CCFileClass::Read(&raw mut file, _buffer, _size)
                }) as usize)
                    != (::std::mem::size_of::<anon_55>()))
                {
                    break 'loop_;
                }
                if ((temp.TType as i32) == (((255) as TemplateType) as i32)) {
                    temp.TType = TemplateType_TEMPLATE_NONE;
                }
                if ((temp.TType as i32) != (TemplateType_TEMPLATE_CLEAR1 as i32))
                    && ((temp.TType as i32) != (TemplateType_TEMPLATE_NONE as i32))
                {
                    let ttype: *const TemplateTypeClass =
                        (unsafe { TemplateTypeClass::As_Reference(temp.TType) });
                    shape = (unsafe { TemplateTypeClass::Get_Image_Data(&raw const (*ttype)) });
                    if !(shape).is_null() {
                        rawmap = ((unsafe { Get_Icon_Set_Map_56(shape) }) as *mut ::libc::c_void);
                        if !(rawmap).is_null() {
                            map = (rawmap as *mut libc::c_char);
                            if ((temp.TIcon as i32) >= (((*ttype).Width) * ((*ttype).Height)))
                                || (((*map.offset((temp.TIcon) as isize)) as i32) == (-1_i32))
                            {
                                temp.TIcon = 0_u8;
                                temp.TType = TemplateType_TEMPLATE_NONE;
                            }
                        }
                    }
                }
                (*cellptr).TType = temp.TType;
                (*cellptr).TIcon = temp.TIcon;
                (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                (unsafe { Add_CRC_57(crc, ((*cellptr).TType as u32)) });
                (unsafe { Add_CRC_57(crc, ((*cellptr).TIcon as u32)) });
                cellptr.postfix_inc();
            }
            i.postfix_inc();
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        return ((i) == ((64) * (64)));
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
pub struct anon_55 {
    pub TType: TemplateType,
    pub TIcon: u8,
}
impl MapClass {
    pub unsafe fn Read_Binary_File(
        this: *mut Self,
        mut fname: *const libc::c_char,
        mut crc: *mut u32,
    ) -> bool {
        object_unsafe!(file, CCFileClass);
        let mut i: i32 = 0_i32;
        let mut map: *mut libc::c_char = std::ptr::null_mut();
        let mut rawmap: *mut ::libc::c_void = std::ptr::null_mut();
        let mut shape: *const ::libc::c_void = std::ptr::null();
        (unsafe { CCFileClass::Set_Name(&raw mut file, fname) });
        if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
            return (false);
        }
        (unsafe { CCFileClass::Open(&raw mut file, FileMode_READ) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                0,
            )
        })) as *mut CellClass);
        i = 0;
        'loop_: while ((i) < ((64) * (64))) {
            'for_body: {
                let mut temp: anon_58 = <anon_58>::default();
                if (((unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut temp as *mut anon_58) as *mut ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<anon_58>() as i32);
                    CCFileClass::Read(&raw mut file, _buffer, _size)
                }) as usize)
                    != (::std::mem::size_of::<anon_58>()))
                {
                    break 'loop_;
                }
                if ((temp.TType as i32) == (((255) as TemplateType) as i32)) {
                    temp.TType = TemplateType_TEMPLATE_NONE;
                }
                if ((temp.TType as i32) != (TemplateType_TEMPLATE_CLEAR1 as i32))
                    && ((temp.TType as i32) != (TemplateType_TEMPLATE_NONE as i32))
                {
                    shape = (unsafe {
                        TemplateTypeClass::Get_Image_Data(
                            &raw const (*(unsafe { TemplateTypeClass::As_Reference(temp.TType) })),
                        )
                    });
                    if !(shape).is_null() {
                        rawmap = ((unsafe { Get_Icon_Set_Map_56(shape) }) as *mut ::libc::c_void);
                        if !(rawmap).is_null() {
                            map = (rawmap as *mut libc::c_char);
                            if (((*map.offset((temp.TIcon) as isize)) as i32) == (-1_i32)) {
                                temp.TIcon = 0_u8;
                                temp.TType = TemplateType_TEMPLATE_NONE;
                            }
                        }
                    }
                }
                (*cellptr).TType = temp.TType;
                (*cellptr).TIcon = temp.TIcon;
                (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                (unsafe { Add_CRC_57(crc, ((*cellptr).TType as u32)) });
                (unsafe { Add_CRC_57(crc, ((*cellptr).TIcon as u32)) });
                cellptr.postfix_inc();
            }
            i.postfix_inc();
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        return ((i) == ((64) * (64)));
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
pub struct anon_58 {
    pub TType: TemplateType,
    pub TIcon: u8,
}
impl MapClass {
    pub unsafe fn Write_Binary(this: *mut Self, mut root: *const libc::c_char) -> bool {
        let mut file: *mut CCFileClass = std::ptr::null_mut();
        let mut fname: [libc::c_char; 17] = [(0 as libc::c_char); 17];
        let mut i: i32 = 0_i32;
        (unsafe {
            sprintf_54(
                fname.as_mut_ptr(),
                c"%s.BIN".as_ptr(),
                Box::new([(root).into()]),
            )
        });
        file = {
            let __p: *mut CCFileClass = Box::leak(Box::new(<CCFileClass>::zero_init()));
            CCFileClass::construct_1(__p, (fname.as_mut_ptr()).cast_const());
            __p
        };
        (unsafe { CCFileClass::Open(&raw mut (*file), FileMode_WRITE) });
        i = 0;
        'loop_: while ((i) < ((64) * (64))) {
            'for_body: {
                if (((unsafe {
                    CCFileClass::Write(
                        &raw mut (*file),
                        ((&mut ((*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                                i,
                            )
                        }))
                        .TType) as *mut TemplateType)
                            as *const ::libc::c_void),
                        (::std::mem::size_of::<TemplateType>() as i32),
                    )
                }) as usize)
                    != (::std::mem::size_of::<TemplateType>()))
                {
                    (unsafe { CCFileClass::Close(&raw mut (*file)) });
                    {
                        let __p = file;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    return (false);
                }
                if (((unsafe {
                    CCFileClass::Write(
                        &raw mut (*file),
                        ((&mut ((*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                                i,
                            )
                        }))
                        .TIcon) as *mut u8) as *const ::libc::c_void),
                        (::std::mem::size_of::<u8>() as i32),
                    )
                }) as usize)
                    != (::std::mem::size_of::<u8>()))
                {
                    (unsafe { CCFileClass::Close(&raw mut (*file)) });
                    {
                        let __p = file;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    return (false);
                }
            }
            i.postfix_inc();
        }
        (unsafe { CCFileClass::Close(&raw mut (*file)) });
        {
            let __p = file;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (true);
    }
}
impl MapClass {
    pub unsafe fn Logic(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Force_Crash_41)) {
            (*(std::ptr::null_mut())) = 1;
        }
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_38)).IsTGrowth))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_38)).IsTSpread))
        {
            return;
        }
        let mut subcount: i32 = 30;
        let mut index: i32 = 0_i32;
        index = ((*this).TiberiumScan as i32);
        'loop_: while ((index) < ((64) * (64))) {
            'for_body: {
                let mut cell: i16 = (index as i16);
                if !((*this).IsForwardScan != 0) {
                    cell = (((((64) * (64)) - (1)) - (index)) as i16);
                }
                let mut ptr: *mut CellClass = (&mut (*(unsafe {
                    VectorClass_CellClass_::operator_index_6(&raw mut (*this), (cell as i32))
                })) as *mut CellClass);
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_38)).IsTGrowth)
                    && (((unsafe { CellClass::Land_Type(&raw const (*(ptr).cast_const())) })
                        as i32)
                        == (LandType_LAND_TIBERIUM as i32)))
                    && (((*ptr).OverlayData as i32) < (11))
                {
                    if (((*this).TiberiumGrowthCount as usize)
                        < ((::std::mem::size_of::<[i16; 50]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                    {
                        (*this).TiberiumGrowth
                            [((*this).TiberiumGrowthCount.postfix_inc()) as usize] = cell;
                    } else {
                        (*this).TiberiumGrowth[(unsafe {
                            Random_Pick_59(0, (((*this).TiberiumGrowthCount) - (1)))
                        }) as usize] = cell;
                    }
                }
                let mut terrain: *mut TerrainClass =
                    (unsafe { CellClass::Cell_Terrain(&raw const (*(ptr).cast_const())) });
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_38)).IsTSpread)
                    && ((((unsafe { CellClass::Land_Type(&raw const (*(ptr).cast_const())) })
                        as i32)
                        == (LandType_LAND_TIBERIUM as i32))
                        && (((*ptr).OverlayData as i32) > (6))))
                    || ((!(terrain).is_null()) && ((*(*terrain).Class).IsTiberiumSpawn))
                {
                    let mut tries: i32 = 1;
                    if !(terrain).is_null() {
                        tries = 3;
                    }
                    {
                        let mut i: i32 = 0;
                        'loop_: while ((i) < (tries)) {
                            'for_body: {
                                if (((*this).TiberiumSpreadCount as usize)
                                    < ((::std::mem::size_of::<[i16; 50]>() as usize)
                                        .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                {
                                    (*this).TiberiumSpread
                                        [((*this).TiberiumSpreadCount.postfix_inc()) as usize] =
                                        cell;
                                } else {
                                    (*this).TiberiumSpread[(unsafe {
                                        Random_Pick_59(0, (((*this).TiberiumSpreadCount) - (1)))
                                    })
                                        as usize] = cell;
                                }
                            }
                            i.postfix_inc();
                        }
                    }
                }
                subcount.postfix_dec();
                if !(subcount != 0) {
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        (*this).TiberiumScan = (index as i16);
        if (((*this).TiberiumScan as i32) >= ((64) * (64))) {
            let mut tries: i32 = 1;
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_38)).IsTFast)
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_45)) as i32)
                    != (GameType_GAME_NORMAL as i32))
            {
                tries = 2;
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_45)) as i32)
                == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_43)) > (1)) {
                    tries +=
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_43))
                            - (1))
                            << (1));
                }
            }
            (*this).TiberiumScan = 0_i16;
            (*this).IsForwardScan = ((((*this).IsForwardScan as i32) == (false as i32)) as u32);
            if ((*this).TiberiumGrowthCount != 0) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (tries)) {
                        'for_body: {
                            let mut pick: i32 = (unsafe {
                                Random_Pick_59(0, (((*this).TiberiumGrowthCount) - (1)))
                            });
                            let mut cell: i16 = (*this).TiberiumGrowth[(pick) as usize];
                            let mut newcell: *mut CellClass = (&mut (*(unsafe {
                                VectorClass_CellClass_::operator_index_6(
                                    &raw mut (*this),
                                    (cell as i32),
                                )
                            }))
                                as *mut CellClass);
                            if (((unsafe {
                                CellClass::Land_Type(&raw const (*(newcell).cast_const()))
                            }) as i32)
                                == (LandType_LAND_TIBERIUM as i32))
                                && (((*newcell).OverlayData as i32) < ((12) - (1)))
                            {
                                (*newcell).OverlayData.postfix_inc();
                            }
                            (*this).TiberiumGrowth[(pick) as usize] = (*this).TiberiumGrowth
                                [(((*this).TiberiumGrowthCount) - (1)) as usize];
                            (*this).TiberiumGrowthCount.postfix_dec();
                            if (((*this).TiberiumGrowthCount) <= (0)) {
                                break 'loop_;
                            }
                        }
                        i.postfix_inc();
                    }
                }
            }
            (*this).TiberiumGrowthCount = 0;
            if ((*this).TiberiumSpreadCount != 0) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (tries)) {
                        'for_body: {
                            let mut pick: i32 = (unsafe {
                                Random_Pick_59(0, (((*this).TiberiumSpreadCount) - (1)))
                            });
                            let mut cell: i16 = (*this).TiberiumSpread[(pick) as usize];
                            if (unsafe {
                                MapClass::In_Radar(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_52,
                                    )),
                                    cell,
                                )
                            }) {
                                let mut offset: i32 = (unsafe {
                                    Random_Pick_59(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FACING_N_0,
                                        )),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FACING_NW_7,
                                        )),
                                    )
                                });
                                {
                                    let mut index: i32 = (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut FACING_N_0,
                                    ));
                                    'loop_: while ((index)
                                        < (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FACING_COUNT_8,
                                        )))
                                    {
                                        'for_body: {
                                            let mut newcell: *mut CellClass = (unsafe {
                                                CellClass::Adjacent_Cell(
                                                    &raw const (*(unsafe {
                                                        VectorClass_CellClass_::operator_index_6(
                                                            &raw mut (*this),
                                                            (cell as i32),
                                                        )
                                                    })),
                                                    ((index) + (offset)),
                                                )
                                            });
                                            if (((!(newcell).is_null())
                                                && ((unsafe {
                                                    CellClass::Cell_Object(
                                                        &raw const (*(newcell).cast_const()),
                                                    )
                                                })
                                                .is_null()))
                                                && (((unsafe {
                                                    CellClass::Land_Type(
                                                        &raw const (*(newcell).cast_const()),
                                                    )
                                                })
                                                    as i32)
                                                    == (LandType_LAND_CLEAR as i32)))
                                                && (((*newcell).Overlay as i32)
                                                    == (OverlayType_OVERLAY_NONE as i32))
                                            {
                                                let mut found: bool = false;
                                                'switch: {
                                                    match { ((*newcell).TType as i32) } {
                                                        __v if __v
                                                            == (TemplateType_TEMPLATE_BRIDGE1
                                                                as i32)
                                                            || __v
                                                                == (TemplateType_TEMPLATE_BRIDGE2
                                                                    as i32)
                                                            || __v
                                                                == (TemplateType_TEMPLATE_BRIDGE3
                                                                    as i32)
                                                            || __v
                                                                == (TemplateType_TEMPLATE_BRIDGE4
                                                                    as i32) =>
                                                        {
                                                            break 'switch;
                                                        }
                                                        _ => {
                                                            found = true;
                                                            {
                                                                let __p: *mut OverlayClass =
                                                                    Box::leak(Box::new(
                                                                        <OverlayClass>::zero_init(),
                                                                    ));
                                                                OverlayClass::construct(
                                                                    __p,
                                                                    (unsafe {
                                                                        Random_Pick_59 ( ( OverlayType_OVERLAY_TIBERIUM1 as i32 ) , ( OverlayType_OVERLAY_TIBERIUM12 as i32 ) , )
                                                                    }),
                                                                    (unsafe {
                                                                        CellClass::Cell_Number(
                                                                            &raw const (*(newcell)
                                                                                .cast_const()),
                                                                        )
                                                                    }),
                                                                );
                                                                __p
                                                            };
                                                            (*newcell).OverlayData = 1_u8;
                                                            break 'switch;
                                                        }
                                                    }
                                                };
                                                if found {
                                                    break 'loop_;
                                                }
                                            }
                                        }
                                        index.postfix_inc();
                                    }
                                }
                            }
                            (*this).TiberiumSpread[(pick) as usize] = (*this).TiberiumSpread
                                [(((*this).TiberiumSpreadCount) - (1)) as usize];
                            (*this).TiberiumSpreadCount.postfix_dec();
                            if (((*this).TiberiumSpreadCount) <= (0)) {
                                break 'loop_;
                            }
                        }
                        i.postfix_inc();
                    }
                }
            }
            (*this).TiberiumSpreadCount = 0;
        }
    }
}
impl MapClass {
    pub unsafe fn Cell_Region(this: *mut Self, mut cell: i16) -> i32 {
        return ((((unsafe { Cell_X_11(cell) }) / (4)) + (1))
            + ((((unsafe { Cell_Y_12(cell) }) / (4)) + (1))
                * ((((64) + ((4) - (1))) / (4)) + (2))));
    }
}
impl MapClass {
    pub unsafe fn Cell_Threat(this: *mut Self, mut cell: i16, mut house: HousesType) -> i32 {
        let mut threat: i32 = (unsafe {
            HouseRegion::Threat_Value(
                &raw const (*(unsafe { HouseClass::As_Pointer(house) })).Regions[(unsafe {
                    let _cell: i16 = (unsafe {
                        CellClass::Cell_Number(
                            &raw const (*(unsafe {
                                VectorClass_CellClass_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_52,
                                    )),
                                    (cell as i32),
                                )
                            })),
                        )
                    });
                    MapClass::Cell_Region(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                        _cell,
                    )
                })
                    as usize],
            )
        });
        if (!(threat != 0))
            && (unsafe {
                CellClass::Is_Visible_20(
                    &raw const (*(unsafe {
                        VectorClass_CellClass_::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                            (cell as i32),
                        )
                    })),
                    house,
                )
            })
        {
            threat = 1;
        }
        return (threat);
    }
}
impl MapClass {
    pub unsafe fn Place_Random_Crate(this: *mut Self) -> bool {
        let mut old: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_44));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_44)) = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (100)) {
                'for_body: {
                    let mut x: i32 = (unsafe { Random_Pick_59(0, (((*this).MapCellWidth) - (1))) });
                    let mut y: i32 =
                        (unsafe { Random_Pick_59(0, (((*this).MapCellHeight) - (1))) });
                    let mut cell: i16 = (unsafe {
                        let _x: i32 = (((*this).MapCellX) + (x));
                        let _y: i32 = (((*this).MapCellY) + (y));
                        XY_Cell_13(_x, _y)
                    });
                    let mut ptr: *mut CellClass = (&mut (*(unsafe {
                        VectorClass_CellClass_::operator_index_6(&raw mut (*this), (cell as i32))
                    })) as *mut CellClass);
                    if (unsafe { CellClass::Is_Generally_Clear(&raw const (*(ptr).cast_const())) })
                        && (((*ptr).Overlay as i32) == (OverlayType_OVERLAY_NONE as i32))
                    {
                        (*ptr).Overlay = OverlayType_OVERLAY_WOOD_CRATE;
                        (*ptr).OverlayData = 0_u8;
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*ptr)) });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_44)) = old;
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_44)) = old;
        return (false);
    }
}
impl MapClass {
    pub unsafe fn Validate(this: *mut Self) -> i32 {
        let mut cell: i16 = 0_i16;
        let mut ttype: TemplateType = 0_u8;
        let mut ticon: u8 = 0_u8;
        let mut overlay: OverlayType = (0 as libc::c_char);
        let mut smudge: SmudgeType = (0 as libc::c_char);
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        let mut land: LandType = (0 as libc::c_char);
        let mut i: i32 = 0_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BlubCell_53)) =
            (&mut (*(unsafe { VectorClass_CellClass_::operator_index_6(&raw mut (*this), 797) }))
                as *mut CellClass);
        if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut BlubCell_53))).Overlapper
            [(1) as usize])
            .is_null()
        {
            obj = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut BlubCell_53))).Overlapper
                [(1) as usize];
            if !(obj).is_null() {
                if (*obj).IsInLimbo {
                    obj = obj;
                }
            }
        }
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((64) * (64))) {
            'for_body: {
                ttype = (*(unsafe {
                    VectorClass_CellClass_::operator_index_6(&raw mut (*this), (cell as i32))
                }))
                .TType;
                ticon = (*(unsafe {
                    VectorClass_CellClass_::operator_index_6(&raw mut (*this), (cell as i32))
                }))
                .TIcon;
                if ((ttype as i32) >= (TemplateType_TEMPLATE_COUNT as i32))
                    && ((ttype as i32) != (TemplateType_TEMPLATE_NONE as i32))
                {
                    return ((false) as i32);
                }
                overlay = (*(unsafe {
                    VectorClass_CellClass_::operator_index_6(&raw mut (*this), (cell as i32))
                }))
                .Overlay;
                if ((overlay as i32) < (OverlayType_OVERLAY_NONE as i32))
                    || ((overlay as i32) >= (OverlayType_OVERLAY_COUNT as i32))
                {
                    return ((false) as i32);
                }
                smudge = (*(unsafe {
                    VectorClass_CellClass_::operator_index_6(&raw mut (*this), (cell as i32))
                }))
                .Smudge;
                if ((smudge as i32) < (SmudgeType_SMUDGE_NONE as i32))
                    || ((smudge as i32) >= (SmudgeType_SMUDGE_COUNT as i32))
                {
                    return ((false) as i32);
                }
                land = (unsafe {
                    CellClass::Land_Type(
                        &raw const (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (cell as i32),
                            )
                        })),
                    )
                });
                if ((land as i32) < (LandType_LAND_CLEAR as i32))
                    || ((land as i32) >= (LandType_LAND_COUNT as i32))
                {
                    return ((false) as i32);
                }
                obj = (unsafe {
                    CellClass::Cell_Occupier(
                        &raw const (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (cell as i32),
                            )
                        })),
                    )
                });
                if !(obj).is_null() {
                    let mut target: u16 =
                        (unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) });
                    if !((*obj).IsActive) {
                        return (false as i32);
                    }
                    if (*obj).IsInLimbo {
                        return (false as i32);
                    }
                    if (((unsafe { Coord_Cell_17((*obj).Coord) }) as u32) > (4095_u32)) {
                        return ((false) as i32);
                    }
                }
                i = 0;
                'loop_: while ((i) < (3)) {
                    'for_body: {
                        obj = (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (cell as i32),
                            )
                        }))
                        .Overlapper[(i) as usize];
                        if !(obj).is_null() {
                            let mut target: u16 = (unsafe {
                                ObjectClass::As_Target(&raw const (*(obj).cast_const()))
                            });
                            if !((*obj).IsActive) {
                                return (false as i32);
                            }
                            if (*obj).IsInLimbo {
                                return (false as i32);
                            }
                            if (((unsafe { Coord_Cell_17((*obj).Coord) }) as u32) > (4095_u32)) {
                                return ((false) as i32);
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            cell.postfix_inc();
        }
        return ((true) as i32);
    }
}
impl MapClass {
    pub unsafe fn Clean(this: *mut Self) {
        let mut cell: i16 = 0_i16;
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut debug_message: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        let mut active_fail: bool = false;
        let mut limbo_fail: bool = false;
        let mut type_text: *const libc::c_char = std::ptr::null();
        let mut ini_name: *const libc::c_char = std::ptr::null();
        object_unsafe!(abstract_object, AbstractClass);
        let mut abstract_vtable: u32 =
            (*((&mut abstract_object as *mut AbstractClass) as *mut u32));
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((64) * (64))) {
            'for_body: {
                (unsafe {
                    CellClass::Cell_Occupier(
                        &raw const (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (cell as i32),
                            )
                        })),
                    )
                });
                i = 0;
                'loop_: while ((i) < (3)) {
                    'for_body: {
                        obj = (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                &raw mut (*this),
                                (cell as i32),
                            )
                        }))
                        .Overlapper[(i) as usize];
                        if !(obj).is_null() {
                            if !((*obj).IsActive) {
                                (*(unsafe {
                                    VectorClass_CellClass_::operator_index_6(
                                        &raw mut (*this),
                                        (cell as i32),
                                    )
                                }))
                                .Overlapper[(i) as usize] = std::ptr::null_mut();
                                active_fail = true;
                            }
                            if (!(active_fail)) && ((*obj).IsInLimbo) {
                                (*(unsafe {
                                    VectorClass_CellClass_::operator_index_6(
                                        &raw mut (*this),
                                        (cell as i32),
                                    )
                                }))
                                .Overlapper[(i) as usize] = std::ptr::null_mut();
                                limbo_fail = true;
                            }
                            if (active_fail) || (limbo_fail) {
                                if ((abstract_vtable) == (*(obj as *mut u32))) {
                                    type_text = c"Abstract".as_ptr();
                                    ini_name = c"UNKNOWN".as_ptr();
                                } else {
                                    let mut type_: RTTIType = (unsafe {
                                        ObjectClass::What_Am_I(&raw const (*(obj).cast_const()))
                                    });
                                    'switch: {
                                        match { (type_ as i32) } {
                                            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                                                type_text = c"Infantry".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                                                type_text = c"Unit".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                                                type_text = c"Aircraft".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                                type_text = c"Building".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                                                type_text = c"Bullet".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                                                type_text = c"Anim".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_SMUDGE as i32) => {
                                                type_text = c"Smudge".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                                                type_text = c"Terrain".as_ptr();
                                                break 'switch;
                                            }
                                            _ => {
                                                type_text = c"Unknown".as_ptr();
                                                break 'switch;
                                            }
                                        }
                                    };
                                    ini_name = (*(unsafe {
                                        ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                                    }))
                                    .IniName
                                    .as_ptr();
                                }
                                (unsafe {
                                    let _dest: *mut libc::c_char = debug_message.as_mut_ptr();
                                    let _size: usize =
                                        (::std::mem::size_of::<[libc::c_char; 256]>() as usize)
                                            .wrapping_sub(1_usize);
                                    sprintf_s_60(
                                        _dest,
                                        _size,
                                        c"Cleaned %s overlapper in cell %08X. Type=%s, IniName=%s"
                                            .as_ptr(),
                                        Box::new([
                                            (if active_fail {
                                                c"inactive".as_ptr()
                                            } else {
                                                c"limbo".as_ptr()
                                            })
                                            .into(),
                                            (cell as i32).into(),
                                            (type_text).into(),
                                            (ini_name).into(),
                                        ]),
                                    )
                                });
                                (unsafe {
                                    GlyphX_Debug_Print_61((debug_message.as_mut_ptr()).cast_const())
                                });
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            cell.postfix_inc();
        }
    }
}
impl MapClass {
    pub unsafe fn Close_Object(this: *const Self, mut coord: u32) -> *mut ObjectClass {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut distance: i32 = 0;
        let mut cell: i16 = (unsafe { Coord_Cell_17(coord) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[i32; 9]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i32>() as usize))))
            {
                'for_body: {
                    let mut newcell: i16 = (((cell as i32)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut _offsets_62))
                            [(index) as usize]))
                        as i16);
                    if (unsafe { MapClass::In_Radar(this, newcell) }) {
                        let mut o: *mut ObjectClass = (unsafe {
                            CellClass::Cell_Occupier(
                                &raw const (*(unsafe {
                                    VectorClass_CellClass_::operator_index_7(
                                        &raw const (*this),
                                        (newcell as i32),
                                    )
                                })),
                            )
                        });
                        'loop_: while !(o).is_null() {
                            if (!(unsafe {
                                ObjectClass::Is_Techno(&raw const (*(o).cast_const()))
                            })) || (!(unsafe {
                                TechnoClass::Is_Cloaked(
                                    &raw const (*(o as *mut TechnoClass).cast_const()),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)),
                                )
                            })) {
                                let mut d: i32 = -1_i32;
                                if (((unsafe {
                                    ObjectClass::What_Am_I(&raw const (*(o).cast_const()))
                                }) as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                {
                                    d = (unsafe {
                                        Distance_20(coord, (unsafe { Cell_Coord_18(newcell) }))
                                    });
                                    if ((d) > (192)) {
                                        d = -1_i32;
                                    }
                                } else {
                                    d = (unsafe {
                                        Distance_20(
                                            coord,
                                            (unsafe {
                                                ObjectClass::Center_Coord(
                                                    &raw const (*(o).cast_const()),
                                                )
                                            }),
                                        )
                                    });
                                }
                                if ((d) >= (0)) && ((!(!(object).is_null())) || ((d) < (distance)))
                                {
                                    distance = d;
                                    object = o;
                                }
                            }
                            o = (*o).Next;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    AircraftList::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_47)),
                    )
                }))
            {
                'for_body: {
                    let mut aircraft: *mut AircraftClass = (unsafe {
                        AircraftList::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_47,
                            )),
                            index,
                        )
                    });
                    if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*aircraft)) }) as i32)
                        != (LayerType_LAYER_GROUND as i32))
                    {
                        if !(unsafe {
                            TechnoClass::Is_Cloaked(
                                &raw const (*aircraft),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)),
                            )
                        }) {
                            let mut d: i32 = (unsafe {
                                Distance_20(
                                    coord,
                                    (unsafe {
                                        let _c1: u32 = (unsafe {
                                            ObjectClass::Center_Coord(&raw const (*aircraft))
                                        });
                                        let _c2: u32 = (unsafe {
                                            XY_Coord_14(
                                                0_u16,
                                                (-(unsafe {
                                                    Pixel_To_Lepton_10((*aircraft).Altitude)
                                                })
                                                    as u16),
                                            )
                                        });
                                        Coord_Add_19(_c1, _c2)
                                    }),
                                )
                            });
                            if ((d) >= (0)) && ((!(!(object).is_null())) || ((d) < (distance))) {
                                distance = d;
                                object = aircraft;
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if (!(object).is_null()) && ((distance) > (192)) {
            object = std::ptr::null_mut();
        }
        return (object);
    }
}
static mut _offsets_62: std::cell::LazyCell<[i32; 9]> = std::cell::LazyCell::new(|| unsafe {
    [
        0,
        -1_i32,
        1,
        -64_i32,
        64,
        ((64) - (1)),
        ((64) + (1)),
        -((64) - (1)),
        -((64) + (1)),
    ]
});
impl MapClass {
    pub unsafe fn Nearby_Location(this: *const Self, mut cell: i16) -> i16 {
        let mut topten: [i16; 10] = [0_i16; 10];
        let mut count: i32 = 0;
        let mut xx: i32 = (unsafe { Cell_X_11(cell) });
        let mut yy: i32 = (unsafe { Cell_Y_12(cell) });
        let mut left: i32 = (*this).MapCellX;
        let mut right: i32 = ((((*this).MapCellX) + ((*this).MapCellWidth)) - (1));
        let mut top: i32 = (*this).MapCellY;
        let mut bottom: i32 = ((((*this).MapCellY) + ((*this).MapCellHeight)) - (1));
        {
            let mut radius: i32 = 0;
            'loop_: while ((radius) < (64)) {
                'for_body: {
                    let mut newcell: i16 = 0_i16;
                    let mut cellptr: *const CellClass = std::ptr::null();
                    {
                        let mut x: i32 = ((xx) - (radius));
                        'loop_: while ((x) <= ((xx) + (radius))) {
                            'for_body: {
                                if ((x) >= (left)) && ((x) <= (right)) {
                                    let mut y: i32 = ((yy) - (radius));
                                    if ((y) >= (top)) {
                                        newcell = (unsafe { XY_Cell_13(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            VectorClass_CellClass_::operator_index_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_52,
                                                )),
                                                (newcell as i32),
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_52,
                                                )),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move_26(
                                                &raw const (*cellptr),
                                                false,
                                                false,
                                            )
                                        }) {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop_;
                                    }
                                    y = ((yy) + (radius));
                                    if ((y) <= (bottom)) {
                                        newcell = (unsafe { XY_Cell_13(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            VectorClass_CellClass_::operator_index_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_52,
                                                )),
                                                (newcell as i32),
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_52,
                                                )),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move_26(
                                                &raw const (*cellptr),
                                                false,
                                                false,
                                            )
                                        }) {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop_;
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                    if ((count as usize)
                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                    {
                        break 'loop_;
                    }
                    {
                        let mut y: i32 = ((yy) - (radius));
                        'loop_: while ((y) <= ((yy) + (radius))) {
                            'for_body: {
                                if ((y) >= (top)) && ((y) <= (bottom)) {
                                    let mut x: i32 = ((xx) - (radius));
                                    if ((x) >= (left)) {
                                        newcell = (unsafe { XY_Cell_13(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            VectorClass_CellClass_::operator_index_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_52,
                                                )),
                                                (newcell as i32),
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_52,
                                                )),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move_26(
                                                &raw const (*cellptr),
                                                false,
                                                false,
                                            )
                                        }) {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop_;
                                    }
                                    x = ((xx) + (radius));
                                    if ((x) <= (right)) {
                                        newcell = (unsafe { XY_Cell_13(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            VectorClass_CellClass_::operator_index_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_52,
                                                )),
                                                (newcell as i32),
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_52,
                                                )),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move_26(
                                                &raw const (*cellptr),
                                                false,
                                                false,
                                            )
                                        }) {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop_;
                                    }
                                }
                            }
                            y.postfix_inc();
                        }
                    }
                    if ((count) > (0)) {
                        break 'loop_;
                    }
                }
                radius.postfix_inc();
            }
        }
        if ((count) > (0)) {
            return (topten
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_39)) % (count)) as usize]);
        }
        return ((0) as i16);
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCFileClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CellClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("HouseClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("ObjectClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("Pipe::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("Straw::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for VectorClass_TriggerClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("VectorClass_TriggerClass_ptr_::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const FACING_N_0);
    std::cell::LazyCell::force(&*&raw const FACING_NE_1);
    std::cell::LazyCell::force(&*&raw const FACING_E_2);
    std::cell::LazyCell::force(&*&raw const FACING_SE_3);
    std::cell::LazyCell::force(&*&raw const FACING_S_4);
    std::cell::LazyCell::force(&*&raw const FACING_SW_5);
    std::cell::LazyCell::force(&*&raw const FACING_W_6);
    std::cell::LazyCell::force(&*&raw const FACING_NW_7);
    std::cell::LazyCell::force(&*&raw const FACING_COUNT_8);
    std::cell::LazyCell::force(&*&raw const FACING_NONE_9);
    std::cell::LazyCell::force(&*&raw const RadiusOffset_50);
    std::cell::LazyCell::force(&*&raw const RadiusCount_49);
    std::cell::LazyCell::force(&*&raw const BlubCell_53);
}
