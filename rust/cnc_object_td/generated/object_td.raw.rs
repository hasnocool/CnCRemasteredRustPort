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
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub type HousesType = libc::c_char;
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
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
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
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
pub type ActionType = u8;
pub const ActionType_ACTION_NONE: ActionType = 0;
pub const ActionType_ACTION_MOVE: ActionType = 1;
pub const ActionType_ACTION_NOMOVE: ActionType = 2;
pub const ActionType_ACTION_ENTER: ActionType = 3;
pub const ActionType_ACTION_SELF: ActionType = 4;
pub const ActionType_ACTION_ATTACK: ActionType = 5;
pub const ActionType_ACTION_HARVEST: ActionType = 6;
pub const ActionType_ACTION_SELECT: ActionType = 7;
pub const ActionType_ACTION_TOGGLE_SELECT: ActionType = 8;
pub const ActionType_ACTION_CAPTURE: ActionType = 9;
pub const ActionType_ACTION_REPAIR: ActionType = 10;
pub const ActionType_ACTION_SELL: ActionType = 11;
pub const ActionType_ACTION_SELL_UNIT: ActionType = 12;
pub const ActionType_ACTION_NO_SELL: ActionType = 13;
pub const ActionType_ACTION_NO_REPAIR: ActionType = 14;
pub const ActionType_ACTION_SABOTAGE: ActionType = 15;
pub const ActionType_ACTION_ION: ActionType = 16;
pub const ActionType_ACTION_NUKE_BOMB: ActionType = 17;
pub const ActionType_ACTION_AIR_STRIKE: ActionType = 18;
pub const ActionType_ACTION_GUARD_AREA: ActionType = 19;
pub const ActionType_ACTION_TOGGLE_PRIMARY: ActionType = 20;
pub const ActionType_ACTION_NO_DEPLOY: ActionType = 21;
pub const ActionType_ACTION_COUNT: ActionType = 22;
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type RadioMessageType = u8;
pub const RadioMessageType_RADIO_STATIC: RadioMessageType = 0;
pub const RadioMessageType_RADIO_ROGER: RadioMessageType = 1;
pub const RadioMessageType_RADIO_HELLO: RadioMessageType = 2;
pub const RadioMessageType_RADIO_OVER_OUT: RadioMessageType = 3;
pub const RadioMessageType_RADIO_PICK_UP: RadioMessageType = 4;
pub const RadioMessageType_RADIO_ATTACH: RadioMessageType = 5;
pub const RadioMessageType_RADIO_DELIVERY: RadioMessageType = 6;
pub const RadioMessageType_RADIO_HOLD_STILL: RadioMessageType = 7;
pub const RadioMessageType_RADIO_UNLOADED: RadioMessageType = 8;
pub const RadioMessageType_RADIO_UNLOAD: RadioMessageType = 9;
pub const RadioMessageType_RADIO_NEGATIVE: RadioMessageType = 10;
pub const RadioMessageType_RADIO_BUILDING: RadioMessageType = 11;
pub const RadioMessageType_RADIO_COMPLETE: RadioMessageType = 12;
pub const RadioMessageType_RADIO_REDRAW: RadioMessageType = 13;
pub const RadioMessageType_RADIO_DOCKING: RadioMessageType = 14;
pub const RadioMessageType_RADIO_CAN_LOAD: RadioMessageType = 15;
pub const RadioMessageType_RADIO_ARE_REFINERY: RadioMessageType = 16;
pub const RadioMessageType_RADIO_TRYING_TO_LOAD: RadioMessageType = 17;
pub const RadioMessageType_RADIO_MOVE_HERE: RadioMessageType = 18;
pub const RadioMessageType_RADIO_NEED_TO_MOVE: RadioMessageType = 19;
pub const RadioMessageType_RADIO_YEA_NOW_WHAT: RadioMessageType = 20;
pub const RadioMessageType_RADIO_IM_IN: RadioMessageType = 21;
pub const RadioMessageType_RADIO_BACKUP_NOW: RadioMessageType = 22;
pub const RadioMessageType_RADIO_RUN_AWAY: RadioMessageType = 23;
pub const RadioMessageType_RADIO_TETHER: RadioMessageType = 24;
pub const RadioMessageType_RADIO_UNTETHER: RadioMessageType = 25;
pub const RadioMessageType_RADIO_REPAIR: RadioMessageType = 26;
pub const RadioMessageType_RADIO_PREPARED: RadioMessageType = 27;
pub const RadioMessageType_RADIO_ATTACK_THIS: RadioMessageType = 28;
pub const RadioMessageType_RADIO_RELOAD: RadioMessageType = 29;
pub const RadioMessageType_RADIO_KICK: RadioMessageType = 30;
pub const RadioMessageType_RADIO_PUNCH: RadioMessageType = 31;
pub const RadioMessageType_RADIO_PREPARE_TO_BOX: RadioMessageType = 32;
pub const RadioMessageType_RADIO_NEED_REPAIR: RadioMessageType = 33;
pub const RadioMessageType_RADIO_ON_DEPOT: RadioMessageType = 34;
pub const RadioMessageType_RADIO_COUNT: RadioMessageType = 35;
pub type MissionType = i8;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type WarheadType = libc::c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_LASER: WarheadType = 4;
pub const WarheadType_WARHEAD_PB: WarheadType = 5;
pub const WarheadType_WARHEAD_FIST: WarheadType = 6;
pub const WarheadType_WARHEAD_FOOT: WarheadType = 7;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 8;
pub const WarheadType_WARHEAD_SPORE: WarheadType = 9;
pub const WarheadType_WARHEAD_HEADBUTT: WarheadType = 10;
pub const WarheadType_WARHEAD_FEEDME: WarheadType = 11;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type EventType = libc::c_char;
pub const EventType_EVENT_NONE: EventType = -1;
pub const EventType_EVENT_PLAYER_ENTERED: EventType = 0;
pub const EventType_EVENT_CELLFIRST: EventType = 0;
pub const EventType_EVENT_DISCOVERED: EventType = 1;
pub const EventType_EVENT_OBJECTFIRST: EventType = 1;
pub const EventType_EVENT_ATTACKED: EventType = 2;
pub const EventType_EVENT_DESTROYED: EventType = 3;
pub const EventType_EVENT_ANY: EventType = 4;
pub const EventType_EVENT_COUNT: EventType = 5;
pub type ColorType = i32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub const ColorType_COLOR_PADDING: ColorType = 4096;
pub unsafe fn Coord_X_0(mut coord: u32) -> i32 {
    return (((((((coord) as i32) as i64) & (65535_i64)) as u16) as i16) as i32);
}
pub unsafe fn Coord_Y_1(mut coord: u32) -> i32 {
    return (((((coord) as u32) >> (16)) as i16) as i32);
}
pub unsafe fn Cell_X_2(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_3(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn XY_Cell_4(mut x: i32, mut y: i32) -> i16 {
    return ((((y) << (6)) | (x)) as i16);
}
pub unsafe fn XY_Coord_5(mut x: i32, mut y: i32) -> u32 {
    return (((((y) as i32) << (16)) | ((((x) as i64) & (65535_i64)) as i32)) as u32);
}
pub unsafe fn Cell_Coord_6(mut cell: i16) -> u32 {
    return ((((((((cell as i32) & (4032)) << (2)) | (128)) as i32) << (16))
        | ((((((((cell as i32) & (63)) << (1)) + (1)) << (7)) as i64) & (65535_i64)) as i32))
        as u32);
}
pub unsafe fn Coord_Add_7(mut coord1: u32, mut coord2: u32) -> u32 {
    return (((((((*(((&mut coord1 as *mut u32) as *mut i16).offset((1) as isize))) as i32)
        + ((*(((&mut coord2 as *mut u32) as *mut i16).offset((1) as isize))) as i32))
        as i32)
        << (16))
        | ((((((*((&mut coord1 as *mut u32) as *mut i16)) as i32)
            + ((*((&mut coord2 as *mut u32) as *mut i16)) as i32)) as i64)
            & (65535_i64)) as i32)) as u32);
}
pub unsafe fn Coord_Snap_8(mut coord: u32) -> u32 {
    return ((((((((*(((&mut coord as *mut u32) as *mut u16).offset((1) as isize))) as i32)
        & (65280))
        | (128)) as i32)
        << (16))
        | (((((((*((&mut coord as *mut u32) as *mut u16)) as i32) & (65280)) | (128)) as i64)
            & (65535_i64)) as i32)) as u32);
}
pub unsafe fn Coord_Cell_9(mut coord: u32) -> i16 {
    return ((((((*(((&mut coord as *mut u32) as *mut u16).offset((1) as isize))) as i32)
        & (65280))
        >> (2))
        | ((*(((&mut coord as *mut u32) as *mut u8).offset((1) as isize))) as i32))
        as i16);
}
pub static mut AdjacentCell_10: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (-(64) as i16),
            (-((64) - (1)) as i16),
            1_i16,
            (((64) + (1)) as i16),
            64_i16,
            (((64) - (1)) as i16),
            (-1_i32 as i16),
            (-((64) + (1)) as i16),
        ]
    });
pub static mut AdjacentCoord_11: std::cell::LazyCell<[u32; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            4278190080_u32,
            4278190336_u32,
            256_u32,
            16777472_u32,
            16777216_u32,
            16842496_u32,
            65280_u32,
            4278255360_u32,
        ]
    });
pub unsafe fn Adjacent_Cell_12(mut coord: u32, mut dir: FacingType) -> u32 {
    return (unsafe {
        Coord_Snap_8(
            (unsafe {
                Coord_Add_7(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCoord_11))
                        [((dir as i32) & (7)) as usize],
                    coord,
                )
            }),
        )
    });
}
pub unsafe fn Adjacent_Cell_13(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_10))[(dir) as usize]
            as i32)) as i16);
}
pub unsafe fn Cardinal_To_Fixed_14(mut base: u32, mut cardinal: u32) -> u32 {
    if (base != 0) {
        return (((((cardinal as u32) << (8)).wrapping_div((base as u32))) as u32) & (65535_u32));
    }
    return (65535_u32);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return RTTIType_RTTI_ABSTRACTTYPE;
    }
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return coord;
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const libc::c_char) {
        (unsafe {
            let ___dest: *mut libc::c_char = ((*this).IniName.as_ptr() as *mut libc::c_char);
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_15(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as libc::c_char);
    }
    pub unsafe fn Get_Ownable(this: *const Self) -> u16 {
        return 65535_u16;
    }
}
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = <AbstractTypeClass>::zero_init();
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
pub struct AbstractClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub OwnerHouse: HousesType,
    pub CanEnterResult: MoveType,
}
impl AbstractClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Can_Enter_Cell(this: *const Self, mut _a0: i16, mut _a1: FacingType) -> MoveType {
        return (*this).CanEnterResult;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
    pub unsafe fn Recorder_Owner(this: *const Self) -> HousesType {
        return (*this).OwnerHouse;
    }
}
impl DefaultConstructibleUnsafe for AbstractClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).CanEnterResult).write(MoveType_MOVE_OK);
    }
}
impl DestructibleUnsafe for AbstractClass {
    unsafe fn destroy(this: *mut Self) {}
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
pub struct ObjectTypeClass {
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut is_sentient: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut name: i32,
        mut ini: *const libc::c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).IsSentient = (is_sentient as u32);
        (*this).IsFlammable = (is_flammable as u32);
        (*this).IsCrushable = (is_crushable as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).Armor = armor;
        (*this).MaxStrength = strength;
        (*this).ImageData = std::ptr::null();
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).RadarIcon;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub IsLeader: u32,
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsLeader).write(0_u32);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub SpringCalls: i32,
    pub LastEvent: EventType,
    pub LastObject: *mut ObjectClass,
}
impl TriggerClass {
    pub unsafe fn Spring(
        this: *mut Self,
        mut event: EventType,
        mut object: *mut ObjectClass,
    ) -> bool {
        (*this).SpringCalls.postfix_inc();
        (*this).LastEvent = event;
        (*this).LastObject = object;
        return (true);
    }
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SpringCalls).write(0);
        (&raw mut (*this).LastEvent).write(EventType_EVENT_NONE);
        (&raw mut (*this).LastObject).write(std::ptr::null_mut());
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
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl HouseClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).DetachTarget).write(0_u16);
        (&raw mut (*this).DetachAll).write(0);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl TeamClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).DetachTarget).write(0_u16);
        (&raw mut (*this).DetachAll).write(0);
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = <TeamClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl UnitClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).DetachTarget).write(0_u16);
        (&raw mut (*this).DetachAll).write(0);
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = <UnitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl InfantryClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).DetachTarget).write(0_u16);
        (&raw mut (*this).DetachAll).write(0);
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = <InfantryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl AircraftClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).DetachTarget).write(0_u16);
        (&raw mut (*this).DetachAll).write(0);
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
pub struct BuildingClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl BuildingClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).DetachTarget).write(0_u16);
        (&raw mut (*this).DetachAll).write(0);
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
pub struct BulletClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl BulletClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).DetachTarget).write(0_u16);
        (&raw mut (*this).DetachAll).write(0);
    }
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = <BulletClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl AnimClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).DetachTarget).write(0_u16);
        (&raw mut (*this).DetachAll).write(0);
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseVector {
    pub Items: [*mut HouseClass; 16],
    pub n: i32,
}
impl HouseVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut HouseClass {
        return (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for HouseVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for HouseVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseVector = <HouseVector>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamVector {
    pub Items: [*mut TeamClass; 16],
    pub n: i32,
}
impl TeamVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut TeamClass {
        return (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for TeamVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for TeamVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamVector = <TeamVector>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitVector {
    pub Items: [*mut UnitClass; 16],
    pub n: i32,
}
impl UnitVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut UnitClass {
        return (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for UnitVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for UnitVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitVector = <UnitVector>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryVector {
    pub Items: [*mut InfantryClass; 16],
    pub n: i32,
}
impl InfantryVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut InfantryClass {
        return (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for InfantryVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for InfantryVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryVector = <InfantryVector>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftVector {
    pub Items: [*mut AircraftClass; 16],
    pub n: i32,
}
impl AircraftVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AircraftClass {
        return (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for AircraftVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for AircraftVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftVector = <AircraftVector>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingVector {
    pub Items: [*mut BuildingClass; 16],
    pub n: i32,
}
impl BuildingVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BuildingClass {
        return (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for BuildingVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for BuildingVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingVector = <BuildingVector>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletVector {
    pub Items: [*mut BulletClass; 16],
    pub n: i32,
}
impl BulletVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BulletClass {
        return (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for BulletVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for BulletVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletVector = <BulletVector>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimVector {
    pub Items: [*mut AnimClass; 16],
    pub n: i32,
}
impl AnimVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AnimClass {
        return (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for AnimVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for AnimVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimVector = <AnimVector>::zero_init();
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
pub struct FireDataType {
    pub Center: u32,
    pub Distance: i32,
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct ObjectClass {
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding: [u8; 16],
    pub ClassOf: *const ObjectTypeClass,
    pub TechnoOverride: i32,
    pub LayerOverride: i32,
    pub RTTIOverride: i32,
}
impl ObjectClass {
    pub unsafe fn operator_lt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { ObjectClass::Sort_Y(this) })
            < (unsafe { ObjectClass::Sort_Y(&raw const (*object)) })) as i32);
    }
    pub unsafe fn operator_gt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { ObjectClass::Sort_Y(this) })
            > (unsafe { ObjectClass::Sort_Y(&raw const (*object)) })) as i32);
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return &(*(*this).ClassOf);
    }
    pub unsafe fn Detach(this: *mut Self, mut _a0: u16, mut _a1: bool) {}
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
        (&raw mut (*this).ClassOf).write(std::ptr::null());
        (&raw mut (*this).TechnoOverride).write(0_i32);
        (&raw mut (*this).LayerOverride).write(0_i32);
        (&raw mut (*this).RTTIOverride).write(0_i32);
        (*this).Coord = 4294967295_u32;
        (*this).Next = std::ptr::null_mut();
        (*this).Trigger = std::ptr::null_mut();
        (*this).IsToDamage = (false as u32);
        (*this).IsToDisplay = (false as u32);
        (*this).IsInLimbo = (true as u32);
        (*this).IsSelected = (false as u32);
        (*this).IsDown = (false as u32);
        (*this).IsAnimAttached = (false as u32);
        (*this).Strength = 255_i16;
        (*this).IsSelectedMask = 0_u16;
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl LessThanComparableUnsafe for ObjectClass {
    unsafe fn less(this: *const Self, object: *const Self) -> bool {
        ((ObjectClass::operator_lt(this, object)) != 0)
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TechnoClass {
    pub IsALoaner: u32,
    pub RiskValue: i32,
    pub OwnerHouse: HousesType,
}
impl TechnoClass {
    pub unsafe fn Risk(this: *const Self) -> i32 {
        return ((*this).RiskValue);
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).RiskValue).write(0);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct FootClass {
    pub HeadToCoord: u32,
    pub Path: [FacingType; 9],
}
impl FootClass {
    pub unsafe fn Head_To_Coord(this: *const Self) -> u32 {
        return ((*this).HeadToCoord);
    }
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).Path).write([(0 as libc::c_char); 9]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (*this).Path[(i) as usize] = FacingType_FACING_NONE;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = <FootClass>::zero_init();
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
pub struct MonoClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub ThreatGood: i32,
    pub ThreatBad: i32,
    pub ThreatNeutral: i32,
    pub AdjustCalls: i32,
    pub LastHouse: HousesType,
    pub LastThreat: i32,
}
impl CellClass {
    pub unsafe fn Adjust_Threat(this: *mut Self, mut house: HousesType, mut threat_value: i32) {
        (*this).AdjustCalls.postfix_inc();
        (*this).LastHouse = house;
        (*this).LastThreat = threat_value;
        if ((house as i32) == (HousesType_HOUSE_GOOD as i32)) {
            (*this).ThreatGood += threat_value;
        } else if ((house as i32) == (HousesType_HOUSE_BAD as i32)) {
            (*this).ThreatBad += threat_value;
        } else if ((house as i32) == (HousesType_HOUSE_NEUTRAL as i32)) {
            (*this).ThreatNeutral += threat_value;
        }
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ThreatGood).write(0);
        (&raw mut (*this).ThreatBad).write(0);
        (&raw mut (*this).ThreatNeutral).write(0);
        (&raw mut (*this).AdjustCalls).write(0);
        (&raw mut (*this).LastHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).LastThreat).write(0);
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
    pub PendingObject: *const TechnoTypeClass,
    pub PixelOk: i32,
    pub PixelX: i32,
    pub PixelY: i32,
    pub RemoveCalls: i32,
    pub RemoveLayer: LayerType,
    pub SubmitCalls: i32,
    pub SubmitLayer: LayerType,
    pub DetachCalls: i32,
    pub FlagCalls: i32,
    pub FlagArg: i32,
    pub OverlapUpCalls: i32,
    pub OverlapDownCalls: i32,
    pub LastCell: i16,
    pub Cells: [CellClass; 4096],
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn Coord_To_Pixel(
        this: *const Self,
        mut coord: u32,
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        (*x) = (*this).PixelX;
        (*y) = (*this).PixelY;
        return (((*this).PixelOk) != (0));
    }
    pub unsafe fn Remove(this: *mut Self, mut _a0: *const ObjectClass, mut layer: LayerType) {
        (*this).RemoveCalls.postfix_inc();
        (*this).RemoveLayer = layer;
    }
    pub unsafe fn Submit(this: *mut Self, mut _a0: *const ObjectClass, mut layer: LayerType) {
        (*this).SubmitCalls.postfix_inc();
        (*this).SubmitLayer = layer;
    }
    pub unsafe fn Detach(this: *mut Self, mut _a0: *mut ObjectClass) {
        (*this).DetachCalls.postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*this).FlagCalls.postfix_inc();
        (*this).FlagArg = if redraw { 1 } else { 0 };
    }
    pub unsafe fn Overlap_Up(this: *mut Self, mut cell: i16, mut _a1: *mut ObjectClass) {
        (*this).OverlapUpCalls.postfix_inc();
        (*this).LastCell = cell;
    }
    pub unsafe fn Overlap_Down(this: *mut Self, mut cell: i16, mut _a1: *mut ObjectClass) {
        (*this).OverlapDownCalls.postfix_inc();
        (*this).LastCell = cell;
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PixelOk).write(1);
        (&raw mut (*this).PixelX).write(0);
        (&raw mut (*this).PixelY).write(0);
        (&raw mut (*this).RemoveCalls).write(0);
        (&raw mut (*this).RemoveLayer).write(LayerType_LAYER_NONE);
        (&raw mut (*this).SubmitCalls).write(0);
        (&raw mut (*this).SubmitLayer).write(LayerType_LAYER_NONE);
        (&raw mut (*this).DetachCalls).write(0);
        (&raw mut (*this).FlagCalls).write(0);
        (&raw mut (*this).FlagArg).write(0);
        (&raw mut (*this).OverlapUpCalls).write(0);
        (&raw mut (*this).OverlapDownCalls).write(0);
        (&raw mut (*this).LastCell).write(0_i16);
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 4096, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4096)) {
                'for_body: {
                    (*this).Cells[(i) as usize] = {
                        let mut __v: CellClass = <CellClass>::zero_init();
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                        __v
                    };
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
pub struct LogicClass {
    pub SubmitCalls: i32,
    pub DeleteCalls: i32,
    pub LastSubmit: *mut ObjectClass,
    pub LastDelete: *mut ObjectClass,
}
impl LogicClass {
    pub unsafe fn Submit(this: *mut Self, mut object: *mut ObjectClass) {
        (*this).SubmitCalls.postfix_inc();
        (*this).LastSubmit = object;
    }
    pub unsafe fn Delete(this: *mut Self, mut object: *mut ObjectClass) {
        (*this).DeleteCalls.postfix_inc();
        (*this).LastDelete = object;
    }
}
impl DefaultConstructibleUnsafe for LogicClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SubmitCalls).write(0);
        (&raw mut (*this).DeleteCalls).write(0);
        (&raw mut (*this).LastSubmit).write(std::ptr::null_mut());
        (&raw mut (*this).LastDelete).write(std::ptr::null_mut());
    }
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = <LogicClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SelectedObjectsType {
    pub Items: [*mut ObjectClass; 64],
    pub n: i32,
}
impl SelectedObjectsType {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn operator_index(this: *const Self, mut i: i32) -> *mut ObjectClass {
        return (*this).Items[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut _a0: HousesType, mut object: *mut ObjectClass) {
        if (((*this).n) < (64)) {
            (*this).Items[((*this).n.postfix_inc()) as usize] = object;
        }
    }
    pub unsafe fn Add_Head(this: *mut Self, mut _a0: HousesType, mut object: *mut ObjectClass) {
        if (((*this).n) < (64)) {
            {
                let mut i: i32 = (*this).n;
                'loop_: while ((i) > (0)) {
                    'for_body: {
                        (*this).Items[(i) as usize] = (*this).Items[((i) - (1)) as usize];
                    }
                    i.postfix_dec();
                }
            }
            (*this).Items[(0) as usize] = object;
            (*this).n.postfix_inc();
        }
    }
    pub unsafe fn Delete(this: *mut Self, mut _a0: HousesType, mut object: *mut ObjectClass) {
        (unsafe { SelectedObjectsType::RemoveOne(this, object) });
    }
    pub unsafe fn Delete_All(this: *mut Self, mut object: *mut ObjectClass) {
        (unsafe { SelectedObjectsType::RemoveOne(this, object) });
    }
    pub unsafe fn Delete_All_Except(
        this: *mut Self,
        mut keep: *mut ObjectClass,
        mut _a1: HousesType,
    ) {
        let mut w: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).n)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (keep)) {
                        (*this).Items[(w.postfix_inc()) as usize] = (*this).Items[(i) as usize];
                    }
                }
                i.postfix_inc();
            }
        }
        (*this).n = w;
    }
    pub unsafe fn Clear_All(this: *mut Self) {
        (*this).n = 0;
    }
    pub unsafe fn RemoveOne(this: *mut Self, mut object: *mut ObjectClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).n)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (object)) {
                        {
                            let mut j: i32 = ((i) + (1));
                            'loop_: while ((j) < ((*this).n)) {
                                'for_body: {
                                    (*this).Items[((j) - (1)) as usize] =
                                        (*this).Items[(j) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).n.postfix_dec();
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for SelectedObjectsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).n).write(0);
    }
}
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsShowPath: u32,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsShowPath).write(0_u32);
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
pub struct GraphicViewPortClass {
    pub DrawLineCalls: i32,
    pub LastX1: i32,
    pub LastY1: i32,
    pub LastX2: i32,
    pub LastY2: i32,
    pub LastColor: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*this).DrawLineCalls.postfix_inc();
        (*this).LastX1 = x1;
        (*this).LastY1 = y1;
        (*this).LastX2 = x2;
        (*this).LastY2 = y2;
        (*this).LastColor = color;
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DrawLineCalls).write(0);
        (&raw mut (*this).LastX1).write(0);
        (&raw mut (*this).LastY1).write(0);
        (&raw mut (*this).LastX2).write(0);
        (&raw mut (*this).LastY2).write(0);
        (&raw mut (*this).LastColor).write(0);
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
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
pub struct MixFileClass {}
pub static mut SelectShapes_16: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut PipShapes_17: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
impl ObjectClass {
    pub unsafe fn Is_Infantry(this: *const Self) -> bool {
        return (false);
    }
}
impl ObjectTypeClass {}
impl ObjectTypeClass {
    pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        return (0);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = 10;
        (*height) = 10;
    }
}
impl ObjectTypeClass {
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return (0);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Time_To_Build(this: *const Self, mut _a0: HousesType) -> i32 {
        return (0);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut _a0: bool,
        mut _a1: bool,
        mut _a2: HousesType,
    ) -> *mut BuildingClass {
        return std::ptr::null_mut();
    }
}
impl ObjectTypeClass {
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const ::libc::c_void {
        return std::ptr::null();
    }
}
impl ObjectClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return (RTTIType_RTTI_OBJECT);
    }
}
impl ObjectClass {
    pub unsafe fn What_Action_7(this: *const Self, mut _a0: *mut ObjectClass) -> ActionType {
        return (ActionType_ACTION_NONE);
    }
}
impl ObjectClass {
    pub unsafe fn What_Action_8(this: *const Self, mut _a0: i16) -> ActionType {
        return (ActionType_ACTION_NONE);
    }
}
impl ObjectClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
        return (LayerType_LAYER_GROUND);
    }
}
impl ObjectClass {
    unsafe fn Is_Techno(&self) -> bool {
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Get_Ownable(this: *const Self) -> u8 {
        return ((255) as u8);
    }
}
impl ObjectClass {
    pub unsafe fn Can_Repair(this: *const Self) -> bool {
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Can_Demolish(this: *const Self) -> bool {
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Can_Demolish_Unit(this: *const Self) -> bool {
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Can_Capture(this: *const Self) -> bool {
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Can_Player_Fire(this: *const Self) -> bool {
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Can_Player_Move(this: *const Self) -> bool {
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this) });
    }
}
impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
}
impl ObjectClass {
    pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this) });
    }
}
impl ObjectClass {
    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this) });
    }
}
impl ObjectClass {
    pub unsafe fn Sort_Y(this: *const Self) -> u32 {
        return (*this).Coord;
    }
}
impl ObjectClass {
    pub unsafe fn Fire_Data(this: *const Self, mut which: i32) -> FireDataType {
        return FireDataType {
            Center: (unsafe { ObjectClass::Fire_Coord(this, which) }),
            Distance: 0,
        };
    }
}
impl ObjectClass {
    pub unsafe fn Fire_Coord(this: *const Self, mut _a0: i32) -> u32 {
        return (*this).Coord;
    }
}
impl ObjectClass {
    pub unsafe fn Record_The_Kill(this: *mut Self, mut _a0: *mut TechnoClass) {}
}
impl ObjectClass {
    pub unsafe fn Do_Shimmer(this: *mut Self) {}
}
impl ObjectClass {
    pub unsafe fn Exit_Object(this: *mut Self, mut _a0: *mut TechnoClass) -> i32 {
        return 0;
    }
}
impl ObjectClass {
    pub unsafe fn Hidden(this: *mut Self) {}
}
impl ObjectClass {
    pub unsafe fn Look(this: *mut Self, mut _a0: bool) {}
}
impl ObjectClass {
    pub unsafe fn Active_Click_With_44(
        this: *mut Self,
        mut _a0: ActionType,
        mut _a1: *mut ObjectClass,
    ) {
    }
}
impl ObjectClass {
    pub unsafe fn Active_Click_With_45(this: *mut Self, mut _a0: ActionType, mut _a1: i16) {}
}
impl ObjectClass {
    pub unsafe fn Clicked_As_Target(this: *mut Self, mut house: HousesType, mut _a1: i32) {}
}
impl ObjectClass {
    pub unsafe fn In_Range(this: *const Self, mut _a0: u32, mut _a1: i32) -> bool {
        return false;
    }
}
impl ObjectClass {
    pub unsafe fn Weapon_Range(this: *const Self, mut _a0: i32) -> i32 {
        return 0;
    }
}
impl ObjectClass {
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (0_u16);
    }
}
impl ObjectClass {
    pub unsafe fn Scatter(this: *mut Self, mut _a0: u32, mut _a1: bool, mut _a2: bool) {}
}
impl ObjectClass {
    pub unsafe fn Catch_Fire(this: *mut Self) -> bool {
        return false;
    }
}
impl ObjectClass {
    pub unsafe fn Fire_Out(this: *mut Self) {}
}
impl ObjectClass {
    pub unsafe fn Value(this: *const Self) -> i32 {
        return (0);
    }
}
impl ObjectClass {
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return (MissionType_MISSION_NONE);
    }
}
impl ObjectClass {
    pub unsafe fn Repair(this: *mut Self, mut _a0: i32) {}
}
impl ObjectClass {
    pub unsafe fn Sell_Back(this: *mut Self, mut _a0: i32) {}
}
impl ObjectClass {
    pub unsafe fn Move(this: *mut Self, mut facing: FacingType) {
        let mut coord: u32 = 0_u32;
        (unsafe { ObjectClass::Mark(this, MarkType_MARK_UP) });
        coord = (unsafe { Adjacent_Cell_12((*this).Coord, facing) });
        if (((unsafe {
            AbstractClass::Can_Enter_Cell(
                this,
                (unsafe { Coord_Cell_9(coord) }),
                FacingType_FACING_NONE,
            )
        }) as i32)
            == (MoveType_MOVE_OK as i32))
        {
            (*this).Coord = coord;
        }
        (unsafe { ObjectClass::Mark(this, MarkType_MARK_DOWN) });
    }
}
impl ObjectClass {
    pub unsafe fn Unselect(this: *mut Self) {
        if (unsafe {
            ObjectClass::Is_Selected_By_Player((this).cast_const(), std::ptr::null_mut())
        }) {
            if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                == (LayerType_LAYER_GROUND as i32))
            {
                (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
            }
            (unsafe { ObjectClass::Set_Unselected_By_Player(this, std::ptr::null_mut()) });
            if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                == (LayerType_LAYER_GROUND as i32))
            {
                (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
            }
        }
    }
}
impl ObjectClass {
    pub unsafe fn Unselect_All_Players(this: *mut Self) {
        (unsafe {
            SelectedObjectsType::Delete_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
                this,
            )
        });
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
        }
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u16;
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
        }
    }
}
impl ObjectClass {
    pub unsafe fn Unselect_All_Players_Except_Owner(this: *mut Self) {
        (unsafe {
            let _keep: *mut ObjectClass = this;
            let _arg1: HousesType = (unsafe { (*this).Owner() });
            SelectedObjectsType::Delete_All_Except(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
                _keep,
                _arg1,
            )
        });
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
        }
        let mut owner_mask: i32 = ((1) << ((unsafe { (*this).Owner() }) as i32));
        if ((((*this).IsSelectedMask as i32) & (owner_mask)) != 0) {
            (*this).IsSelected = (true as u32);
            (*this).IsSelectedMask = (owner_mask as u16);
        } else {
            (*this).IsSelected = (false as u32);
            (*this).IsSelectedMask = 0_u16;
        }
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
        }
    }
}
impl ObjectClass {
    pub unsafe fn Select(this: *mut Self, mut allow_mixed: bool) -> bool {
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_35)))
            && ((unsafe {
                ObjectClass::Is_Selected_By_Player((this).cast_const(), std::ptr::null_mut())
            }) || (!((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSelectable
                != 0)))
        {
            return (false);
        }
        if ((unsafe { ObjectClass::Can_Player_Move((this).cast_const()) })
            && (unsafe { (*(this).cast_const()).Is_Techno() }))
            && ((*(this as *mut TechnoClass)).IsALoaner != 0)
        {
            return (false);
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingObject).is_null() {
            return (false);
        }
        if !(allow_mixed) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_20,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((unsafe { (*this).Owner() }) as i32)
                            != ((unsafe {
                                (*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_20,
                                        )),
                                        i,
                                    )
                                }))
                                .Owner()
                            }) as i32))
                        {
                            (unsafe { Unselect_All_37() });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
        }
        (unsafe { ObjectClass::Set_Selected_By_Player(this, std::ptr::null_mut()) });
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
        }
        return (true);
    }
}
impl ObjectClass {
    pub unsafe fn Render(this: *mut Self, mut forced: bool) -> bool {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut coord: u32 = (unsafe { ObjectClass::Render_Coord((this).cast_const()) });
        let mut cell: i16 = (unsafe { Coord_Cell_9(coord) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_35))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_36)))
            || ((((forced) || ((*this).IsToDisplay != 0)) && ((*this).IsDown != 0))
                && (!((*this).IsInLimbo != 0)))
        {
            (*this).IsToDisplay = (false as u32);
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_29)).IsShowPath != 0)
                && (unsafe {
                    ObjectClass::Is_Selected_By_Player((this).cast_const(), std::ptr::null_mut())
                })
            {
                'switch: {
                    match { ((unsafe { (*(this).cast_const()).What_Am_I() }) as i32) } {
                        __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                            || __v == (RTTIType_RTTI_UNIT as i32) =>
                        {
                            let mut foot: *mut FootClass = (this as *mut FootClass);
                            let mut cell: i16 = 0_i16;
                            let mut oldx: i32 = 0_i32;
                            let mut oldy: i32 = 0_i32;
                            if ((unsafe {
                                FootClass::Head_To_Coord(&raw const (*(foot).cast_const()))
                            }) != 0)
                                && (((*foot).Path[(0) as usize] as i32)
                                    != (FacingType_FACING_NONE as i32))
                            {
                                cell = (unsafe {
                                    let _cell: i16 = (unsafe {
                                        Coord_Cell_9(
                                            (unsafe {
                                                FootClass::Head_To_Coord(
                                                    &raw const (*(foot).cast_const()),
                                                )
                                            }),
                                        )
                                    });
                                    let _dir: FacingType = (((((*foot).Path[(0) as usize] as i32)
                                        + (FacingType_FACING_S as i32))
                                        & (FacingType_FACING_NW as i32))
                                        as FacingType);
                                    Adjacent_Cell_13(_cell, _dir)
                                });
                                (unsafe {
                                    MapClass::Coord_To_Pixel(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_18,
                                        )),
                                        (unsafe { Cell_Coord_6(cell) }),
                                        &mut oldx,
                                        &mut oldy,
                                    )
                                });
                                {
                                    let mut index: i32 = 0;
                                    'loop_: while ((index) < (260)) {
                                        'for_body: {
                                            if (((*foot).Path[(index) as usize] as i32)
                                                == (FacingType_FACING_NONE as i32))
                                            {
                                                break 'loop_;
                                            }
                                            cell = (unsafe {
                                                Adjacent_Cell_13(
                                                    cell,
                                                    (*foot).Path[(index) as usize],
                                                )
                                            });
                                            if (unsafe {
                                                MapClass::Coord_To_Pixel(
                                                    &raw const (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_18,
                                                    )),
                                                    (unsafe { Cell_Coord_6(cell) }),
                                                    &mut x,
                                                    &mut y,
                                                )
                                            }) {
                                                (unsafe {
                                                    GraphicViewPortClass :: Draw_Line ( &raw mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_30)) ) , oldx , ( ( 8 ) + ( oldy ) ) , x , ( ( 8 ) + ( y ) ) , ( ColorType_BLACK as i32 ) , )
                                                });
                                            }
                                            oldx = x;
                                            oldy = y;
                                        }
                                        index.postfix_inc();
                                    }
                                }
                            }
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
            if (unsafe {
                MapClass::Coord_To_Pixel(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    coord,
                    &mut x,
                    &mut y,
                )
            }) {
                (unsafe { ObjectClass::Draw_It(this, x, y, WindowNumberType_WINDOW_TACTICAL) });
                return (true);
            }
        }
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Debug_Dump(this: *const Self, mut mono: *mut MonoClass) {
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).IsToDisplay != 0) { 2 } else { 0 })),
                18,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).IsActive != 0) { 2 } else { 0 })),
                3,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).IsInLimbo != 0) { 2 } else { 0 })),
                4,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16)
                    + (if (unsafe {
                        ObjectClass::Is_Selected_By_Player(this, std::ptr::null_mut())
                    }) {
                        2
                    } else {
                        0
                    })),
                7,
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 56, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%08lX".as_ptr(),
                Box::new([((*this).Coord).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 14, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"[%04X]".as_ptr(),
                Box::new([((unsafe { ObjectClass::As_Target(this) }) as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 20, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d[%d]".as_ptr(),
                Box::new([
                    ((*this).Strength as i32).into(),
                    ((*(unsafe { ObjectClass::Class_Of(this) })).MaxStrength as i32).into(),
                ]),
            )
        });
    }
}
impl ObjectTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_38)).as_ptr();
    }
}
static mut _list_38: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
impl ObjectTypeClass {
    pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_39)).as_ptr();
    }
}
static mut _list_39: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl ObjectTypeClass {
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectShapes_16)) =
            (unsafe { MixFileClass::Retrieve(c"SELECT.SHP".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_17)) =
            (unsafe { Hires_Retrieve_40(c"PIPS.SHP".as_ptr()) });
    }
}
impl ObjectClass {
    unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).IsToDisplay != 0) {
            (*this).IsToDisplay = (true as u32);
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    false,
                )
            });
        }
    }
}
impl ObjectClass {
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_32))
            && (!((*this).IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players(this) });
            (unsafe { ObjectClass::Detach_All(this, true) });
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (this).cast_const();
                let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    _arg0,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient != 0) {
                (unsafe {
                    LogicClass::Delete(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19)),
                        this,
                    )
                });
            }
            (unsafe { ObjectClass::Hidden(this) });
            (*this).IsInLimbo = (true as u32);
            (*this).IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut _a1: DirType) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_32))
            && ((*this).IsInLimbo != 0))
            && (!((*this).IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33)) != 0)
                || (((unsafe {
                    AbstractClass::Can_Enter_Cell(
                        this,
                        (unsafe { Coord_Cell_9(coord) }),
                        FacingType_FACING_NONE,
                    )
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                (*this).IsInLimbo = (false as u32);
                (*this).IsToDisplay = (false as u32);
                (*this).Coord = (unsafe {
                    AbstractTypeClass::Coord_Fixup(
                        &raw const (*(unsafe { ObjectClass::Class_Of((this).cast_const()) })),
                        coord,
                    )
                });
                if (unsafe { ObjectClass::Mark(this, MarkType_MARK_DOWN) }) {
                    if ((*this).IsActive != 0) {
                        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _arg0: *const ObjectClass = (this).cast_const();
                                let _layer: LayerType =
                                    (unsafe { (*(this).cast_const()).In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_18,
                                    )),
                                    _arg0,
                                    _layer,
                                )
                            });
                        }
                        if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient
                            != 0)
                        {
                            (unsafe {
                                LogicClass::Submit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Logic_19,
                                    )),
                                    this,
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
    pub unsafe fn Detach_All(this: *mut Self, mut all: bool) {
        if all {
            (unsafe { ObjectClass::Unselect_All_Players(this) });
        } else {
            (unsafe { ObjectClass::Unselect_All_Players_Except_Owner(this) });
        }
        (unsafe {
            MapClass::Detach(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                this,
            )
        });
        (unsafe {
            ObjectClass::Detach_This_From_All(
                (unsafe { ObjectClass::As_Target((this).cast_const()) }),
                all,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Detach_This_From_All(mut target: u16, mut all: bool) {
        let mut index: i32 = 0_i32;
        if (unsafe { Target_Legal_41(target) }) {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    HouseVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_21)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        HouseClass::Detach(
                            &raw mut (*(unsafe {
                                HouseVector::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_21,
                                    )),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_22)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        TeamClass::Detach(
                            &raw mut (*(unsafe {
                                TeamVector::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Teams_22,
                                    )),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    UnitVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_23)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        UnitClass::Detach(
                            &raw mut (*(unsafe {
                                UnitVector::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_23,
                                    )),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    InfantryVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_24)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        InfantryClass::Detach(
                            &raw mut (*(unsafe {
                                InfantryVector::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_24,
                                    )),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    AircraftVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_25)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        AircraftClass::Detach(
                            &raw mut (*(unsafe {
                                AircraftVector::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_25,
                                    )),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    BuildingVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_26)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        BuildingClass::Detach(
                            &raw mut (*(unsafe {
                                BuildingVector::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_26,
                                    )),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    BulletVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_27)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        BulletClass::Detach(
                            &raw mut (*(unsafe {
                                BulletVector::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_27,
                                    )),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    AnimVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_28)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        AnimClass::Detach(
                            &raw mut (*(unsafe {
                                AnimVector::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_28,
                                    )),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
}
impl ObjectClass {
    pub unsafe fn Receive_Message(
        this: *mut Self,
        mut _a0: *mut RadioClass,
        mut message: RadioMessageType,
        _a2: *mut i32,
    ) -> RadioMessageType {
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_REDRAW as i32) => {
                    (unsafe { ObjectClass::Mark(this, MarkType_MARK_CHANGE) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (RadioMessageType_RADIO_STATIC);
    }
}
impl ObjectClass {
    pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut TechnoClass,
    ) -> ResultType {
        let mut result: ResultType = ResultType_RESULT_NONE;
        let mut oldstrength: i32 = ((*this).Strength as i32);
        if ((oldstrength != 0) && ((*damage) != 0))
            && (!((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsImmune != 0))
        {
            let mut maxstrength: i32 =
                ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).MaxStrength as i32);
            (*damage) = (unsafe {
                Modify_Damage_42(
                    (*damage),
                    warhead,
                    (*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).Armor,
                    distance,
                )
            });
            if !((*damage) != 0) {
                return (ResultType_RESULT_NONE);
            }
            result = ResultType_RESULT_LIGHT;
            if ((oldstrength) > (*damage)) {
                if ((oldstrength) >= ((maxstrength) >> (1)))
                    && (((oldstrength) - (*damage)) < ((maxstrength) >> (1)))
                {
                    result = ResultType_RESULT_HALF;
                }
            } else {
                (*damage) = oldstrength;
            }
            (*this).Strength = (((oldstrength) - (*damage)) as i16);
            'switch: {
                match { ((*this).Strength as i32) } {
                    __v if __v == 0 => {
                        (unsafe { ObjectClass::Record_The_Kill(this, source) });
                        result = ResultType_RESULT_DESTROYED;
                        (unsafe { ObjectClass::Detach_All(this, true) });
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        result = ResultType_RESULT_MAJOR;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if ((!(source).is_null()) && (!((*this).Trigger).is_null()))
                && ((result as i32) != (ResultType_RESULT_DESTROYED as i32))
            {
                (unsafe {
                    let _object: *mut ObjectClass = this;
                    TriggerClass::Spring(
                        &raw mut (*(*this).Trigger),
                        EventType_EVENT_ATTACKED,
                        _object,
                    )
                });
            }
            if ((result as i32) != (ResultType_RESULT_NONE as i32))
                && (unsafe {
                    ObjectClass::Is_Selected_By_Player((this).cast_const(), std::ptr::null_mut())
                })
            {
                (unsafe { ObjectClass::Mark(this, MarkType_MARK_CHANGE) });
            }
        }
        return (result);
    }
}
impl ObjectClass {
    pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        let mut tech: *mut TechnoClass = std::ptr::null_mut();
        let mut cell: i16 = 0_i16;
        let mut threat: i32 = 0_i32;
        let mut house: HousesType = (0 as libc::c_char);
        if (!((*this).IsInLimbo != 0)) && ((*this).IsActive != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32)) {
                if ((*this).IsToDisplay != 0) {
                    return (false);
                }
                if (((*this).IsDown as i32) == (true as i32)) {
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_UP as i32)) {
                if (((*this).IsDown as i32) == (true as i32)) {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_9((*this).Coord) });
                        let _arg1: *mut ObjectClass = this;
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            _cell,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (((*this).IsDown as i32) == (true as i32)) {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_9((*this).Coord) });
                        let _arg1: *mut ObjectClass = this;
                        MapClass::Overlap_Down(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            _cell,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
                    return (true);
                }
            }
            if (unsafe { (*(this).cast_const()).Is_Techno() }) {
                tech = (this as *mut TechnoClass);
                threat = (unsafe { TechnoClass::Risk(&raw const (*(tech).cast_const())) });
                house = (unsafe { (*(tech).cast_const()).Owner() });
                cell = (unsafe { Coord_Cell_9((*this).Coord) });
            } else {
                tech = std::ptr::null_mut();
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!((*this).IsDown != 0)) {
                if (!(tech).is_null())
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_34)) as i32)
                        == (GameType_GAME_NORMAL as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_18,
                                    )),
                                    cell,
                                )
                            })),
                            house,
                            threat,
                        )
                    });
                }
                (*this).IsDown = (true as u32);
                (unsafe { ObjectClass::Mark_For_Redraw(this) });
                return (true);
            }
            if ((mark as i32) == (MarkType_MARK_UP as i32)) && ((*this).IsDown != 0) {
                if (!(tech).is_null())
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_34)) as i32)
                        == (GameType_GAME_NORMAL as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_18,
                                    )),
                                    cell,
                                )
                            })),
                            house,
                            -threat,
                        )
                    });
                }
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_9((*this).Coord) });
                    let _arg1: *mut ObjectClass = this;
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        _cell,
                        _arg1,
                    )
                });
                (*this).IsDown = (false as u32);
                return (true);
            }
        }
        return (false);
    }
}
impl ObjectClass {
    pub unsafe fn Init() {
        (unsafe {
            SelectedObjectsType::Clear_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Revealed(this: *mut Self, mut house: *mut HouseClass) -> bool {
        return (!((house).is_null()));
    }
}
impl ObjectClass {
    pub unsafe fn Set_Selected_By_Player(this: *mut Self, mut player: *mut HouseClass) {
        if (!(!(player).is_null())) || (!(!((*player).Class).is_null())) {
            player = (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_31));
        }
        let mut house: HousesType = (*(*player).Class).House;
        if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsLeader != 0) {
            (unsafe {
                SelectedObjectsType::Add_Head(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
                    house,
                    this,
                )
            });
        } else {
            (unsafe {
                SelectedObjectsType::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
                    house,
                    this,
                )
            });
        }
        let mut shift: i32 = (house as i32);
        (*this).IsSelectedMask = (((*this).IsSelectedMask as i32) | ((1) << (shift))) as u16;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_34)) as i32)
            == (GameType_GAME_NORMAL as i32))
            && ((player) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_31)))
        {
            (*this).IsSelected = (true as u32);
        }
    }
}
impl ObjectClass {
    pub unsafe fn Set_Unselected_By_Player(this: *mut Self, mut player: *mut HouseClass) {
        if (!(!(player).is_null())) || (!(!((*player).Class).is_null())) {
            player = (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_31));
        }
        let mut house: HousesType = (*(*player).Class).House;
        (unsafe {
            SelectedObjectsType::Delete(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
                house,
                this,
            )
        });
        let mut shift: i32 = (house as i32);
        (*this).IsSelectedMask = (((*this).IsSelectedMask as i32) & !((1) << (shift))) as u16;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_34)) as i32)
            == (GameType_GAME_NORMAL as i32))
            && ((player) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_31)))
        {
            (*this).IsSelected = (false as u32);
        }
    }
}
impl ObjectClass {
    pub unsafe fn Is_Selected_By_Player(this: *const Self, mut player: *mut HouseClass) -> bool {
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            let mut shift: i32 = ((*(*player).Class).House as i32);
            return if ((((*this).IsSelectedMask as i32) & ((1) << (shift))) != 0) {
                true
            } else {
                false
            };
        } else {
            let mut shift: i32 =
                ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_31))).Class).House
                    as i32);
            return if ((((*this).IsSelectedMask as i32) & ((1) << (shift))) != 0) {
                true
            } else {
                false
            };
        }
        return false;
    }
}
impl ObjectClass {
    pub unsafe fn Occupy_List(this: *const Self, mut placement: bool) -> *const i16 {
        return (unsafe {
            ObjectTypeClass::Occupy_List(
                &raw const (*(unsafe { ObjectClass::Class_Of(this) })),
                placement,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        return (unsafe {
            ObjectTypeClass::Overlap_List(&raw const (*(unsafe { ObjectClass::Class_Of(this) })))
        });
    }
}
impl ObjectClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut intheory: bool,
        mut legal: bool,
    ) -> *mut BuildingClass {
        return (unsafe {
            let _arg2: HousesType = (unsafe { (*this).Owner() });
            ObjectTypeClass::Who_Can_Build_Me(
                &raw const (*(unsafe { ObjectClass::Class_Of(this) })),
                intheory,
                legal,
                _arg2,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Health_Ratio(this: *const Self) -> u32 {
        return (unsafe {
            let _base: u32 = ((*(unsafe { ObjectClass::Class_Of(this) })).MaxStrength as u32);
            let _cardinal: u32 = ((*this).Strength as u32);
            Cardinal_To_Fixed_14(_base, _cardinal)
        });
    }
}
impl ObjectClass {
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (unsafe {
            AbstractTypeClass::Full_Name(&raw const (*(unsafe { ObjectClass::Class_Of(this) })))
        });
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: i32, mut ini: *const libc::c_char) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_15(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
}
pub static mut Map_18: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Logic_19: std::cell::LazyCell<LogicClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: LogicClass = <LogicClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut CurrentObject_20: std::cell::LazyCell<SelectedObjectsType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Houses_21: std::cell::LazyCell<HouseVector> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HouseVector = <HouseVector>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Teams_22: std::cell::LazyCell<TeamVector> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: TeamVector = <TeamVector>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Units_23: std::cell::LazyCell<UnitVector> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: UnitVector = <UnitVector>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Infantry_24: std::cell::LazyCell<InfantryVector> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryVector = <InfantryVector>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Aircraft_25: std::cell::LazyCell<AircraftVector> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AircraftVector = <AircraftVector>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Buildings_26: std::cell::LazyCell<BuildingVector> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingVector = <BuildingVector>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Bullets_27: std::cell::LazyCell<BulletVector> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletVector = <BulletVector>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Anims_28: std::cell::LazyCell<AnimVector> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimVector = <AnimVector>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Special_29: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SpecialClass = <SpecialClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPage_30: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut PlayerPtr_31: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GameActive_32: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut ScenarioInit_33: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameToPlay_34: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| unsafe { GameType_GAME_NORMAL });
pub static mut Debug_Map_35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Unshroud_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
impl AbstractTypeClass {}
impl ObjectClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl ObjectClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
pub static mut DrawItCalls_43: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawItX_44: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawItY_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawItWindow_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl ObjectClass {
    pub unsafe fn Draw_It(this: *mut Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItCalls_43)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItX_44)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItY_45)) = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItWindow_46)) = (window as i32);
    }
}
pub static mut ModifyDamageReturn_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut ModifyDamageCalls_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ModifyDamageLastDamage_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ModifyDamageLastDistance_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ModifyDamageLastWarhead_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ModifyDamageLastArmor_52: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Modify_Damage_42(
    mut damage: i32,
    mut warhead: WarheadType,
    mut armor: ArmorType,
    mut distance: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageCalls_48)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastDamage_49)) = damage;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastDistance_50)) = distance;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastWarhead_51)) = (warhead as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastArmor_52)) = (armor as i32);
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageReturn_47)) >= (0)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageReturn_47));
    }
    return damage;
}
pub static mut TargetLegalReturn_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut TargetLegalCalls_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Target_Legal_41(mut target: u16) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TargetLegalCalls_54)).postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut TargetLegalReturn_53)) >= (0)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut TargetLegalReturn_53)) != (0));
    }
    return ((target as i32) != ((0_u16) as i32));
}
pub static mut RetrieveCalls_55: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RetrieveLastHash_56: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HiresCalls_57: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HiresLastHash_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn NameHash_59(mut name: *const libc::c_char) -> i32 {
    let mut h: u32 = 2166136261_u32;
    if !(name).is_null() {
        'loop_: while ((*name) != 0) {
            h ^= (((*name) as u8) as u32);
            h = (h).wrapping_mul((16777619_u32 as u32));
            name.postfix_inc();
        }
    }
    return (((h) & (65535_u32)) as i32);
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RetrieveCalls_55)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RetrieveLastHash_56)) =
            (unsafe { NameHash_59(name) });
        return ((((3237998080_u32 as u32).wrapping_add(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RetrieveLastHash_56)) as u32),
        )) as usize) as *const ::libc::c_void);
    }
}
pub unsafe fn Hires_Retrieve_40(mut name: *const libc::c_char) -> *const ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiresCalls_57)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiresLastHash_58)) =
        (unsafe { NameHash_59(name) });
    return ((((3237998080_u32 as u32)
        .wrapping_add(((*std::cell::LazyCell::force_mut(&mut *&raw mut HiresLastHash_58)) as u32)))
        as usize) as *const ::libc::c_void);
}
pub static mut UnselectAllCalls_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Unselect_All_37() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCalls_60)).postfix_inc();
    'loop_: while ((unsafe {
        SelectedObjectsType::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
        )
    }) != 0)
    {
        let mut count_before: i32 = (unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
            )
        });
        (unsafe {
            ObjectClass::Unselect(
                &raw mut (*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_20,
                        )),
                        0,
                    )
                })),
            )
        });
        if ((count_before)
            <= (unsafe {
                SelectedObjectsType::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
                )
            }))
        {
            (unsafe {
                let _object: *mut ObjectClass = (unsafe {
                    SelectedObjectsType::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_20,
                        )),
                        0,
                    )
                });
                SelectedObjectsType::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
                    HousesType_HOUSE_NONE,
                    _object,
                )
            });
        }
    }
}
pub static mut MonoTextCalls_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MonoLastTextX_62: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MonoLastTextY_63: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MonoLastText_64: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 64] });
pub static mut MonoCursorX_65: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MonoCursorY_66: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MonoPrintfBuf_67: std::cell::LazyCell<[libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 256] });
impl MonoClass {
    pub unsafe fn Text_Print(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut x: i32,
        mut y: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoTextCalls_61)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastTextX_62)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastTextY_63)) = y;
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastText_64)).as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
            strncpy_15(
                ___dest,
                if !(text).is_null() {
                    text
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastText_64))
            [((::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
    }
}
impl MonoClass {
    pub unsafe fn Set_Cursor(this: *mut Self, mut x: i32, mut y: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoCursorX_65)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoCursorY_66)) = y;
    }
}
impl MonoClass {
    pub unsafe fn Printf(this: *mut Self, mut fmt: *const libc::c_char, __args: Box<[VaArg]>) {
        let mut args: *const VaArg = ::std::ptr::null();
        args = __args.as_ptr();
        (unsafe {
            let ___s: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoPrintfBuf_67)).as_mut_ptr();
            let ___maxlen: usize = ::std::mem::size_of::<[libc::c_char; 256]>();
            vsnprintf_68(___s, ___maxlen, fmt, args)
        });
    }
}
pub unsafe fn CNC_ObjectCpp_World_Reset_69() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)) = {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19)) = {
        let mut __v: LogicClass = <LogicClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    (unsafe {
        SelectedObjectsType::Clear_All(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_20)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_29)) = {
        let mut __v: SpecialClass = <SpecialClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_32)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_34)) = GameType_GAME_NORMAL;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_35)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_36)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_31)) = std::ptr::null_mut();
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_30)).is_null() {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_30))) = {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItCalls_43)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItX_44)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItY_45)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItWindow_46)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageReturn_47)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageCalls_48)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastDamage_49)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastDistance_50)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastWarhead_51)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastArmor_52)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TargetLegalReturn_53)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TargetLegalCalls_54)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RetrieveCalls_55)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RetrieveLastHash_56)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiresCalls_57)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiresLastHash_58)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCalls_60)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoTextCalls_61)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastTextX_62)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastTextY_63)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastText_64))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoCursorX_65)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoCursorY_66)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoPrintfBuf_67))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_21)).n = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_22)).n = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_23)).n = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_24)).n = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_25)).n = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_26)).n = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_27)).n = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_28)).n = 0;
}
pub unsafe fn CNC_ObjectCpp_DrawIt_Calls_70() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItCalls_43));
}
pub unsafe fn CNC_ObjectCpp_DrawIt_X_71() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItX_44));
}
pub unsafe fn CNC_ObjectCpp_DrawIt_Y_72() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItY_45));
}
pub unsafe fn CNC_ObjectCpp_DrawIt_Window_73() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawItWindow_46));
}
pub unsafe fn CNC_ObjectCpp_Set_ModifyDamage_74(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageReturn_47)) = value;
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_Calls_75() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageCalls_48));
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_LastDamage_76() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastDamage_49));
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_LastDistance_77() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastDistance_50));
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_LastWarhead_78() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastWarhead_51));
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_LastArmor_79() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ModifyDamageLastArmor_52));
}
pub unsafe fn CNC_ObjectCpp_Set_TargetLegal_80(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TargetLegalReturn_53)) = value;
}
pub unsafe fn CNC_ObjectCpp_TargetLegal_Calls_81() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TargetLegalCalls_54));
}
pub unsafe fn CNC_ObjectCpp_Retrieve_Calls_82() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RetrieveCalls_55));
}
pub unsafe fn CNC_ObjectCpp_Retrieve_LastHash_83() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RetrieveLastHash_56));
}
pub unsafe fn CNC_ObjectCpp_Hires_Calls_84() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HiresCalls_57));
}
pub unsafe fn CNC_ObjectCpp_Hires_LastHash_85() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HiresLastHash_58));
}
pub unsafe fn CNC_ObjectCpp_Mono_TextCalls_86() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoTextCalls_61));
}
pub unsafe fn CNC_ObjectCpp_Mono_LastTextX_87() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastTextX_62));
}
pub unsafe fn CNC_ObjectCpp_Mono_LastTextY_88() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastTextY_63));
}
pub unsafe fn CNC_ObjectCpp_Mono_LastText_89() -> *const libc::c_char {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastText_64)).as_mut_ptr())
        .cast_const();
}
pub unsafe fn CNC_ObjectCpp_Mono_CursorX_90() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoCursorX_65));
}
pub unsafe fn CNC_ObjectCpp_Mono_CursorY_91() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoCursorY_66));
}
pub unsafe fn CNC_ObjectCpp_Mono_PrintfBuf_92() -> *const libc::c_char {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoPrintfBuf_67)).as_mut_ptr())
        .cast_const();
}
pub unsafe fn CNC_ObjectCpp_Mono_Reset_93() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoTextCalls_61)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastTextX_62)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastTextY_63)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoLastText_64))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoCursorX_65)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoCursorY_66)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoPrintfBuf_67))[(0) as usize] =
        ('\0' as libc::c_char);
}
pub unsafe fn CNC_ObjectCpp_UnselectAll_Calls_94() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCalls_60));
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct RadioClass;
unsafe impl AbstractClass for ObjectClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return (RTTIType_RTTI_OBJECT);
    }
    unsafe fn In_Which_Layer(&self) -> LayerType {
        return (LayerType_LAYER_GROUND);
    }
    unsafe fn Is_Techno(&self) -> bool {
        return (false);
    }
}
unsafe impl ObjectClass for TechnoClass {
    unsafe fn Is_Techno(&self) -> bool {
        return (true);
    }
    unsafe fn Owner(&self) -> HousesType {
        return (self.OwnerHouse);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const AdjacentCell_10);
    std::cell::LazyCell::force(&*&raw const AdjacentCoord_11);
    std::cell::LazyCell::force(&*&raw const SelectShapes_16);
    std::cell::LazyCell::force(&*&raw const PipShapes_17);
    std::cell::LazyCell::force(&*&raw const Map_18);
    std::cell::LazyCell::force(&*&raw const Logic_19);
    std::cell::LazyCell::force(&*&raw const CurrentObject_20);
    std::cell::LazyCell::force(&*&raw const Houses_21);
    std::cell::LazyCell::force(&*&raw const Teams_22);
    std::cell::LazyCell::force(&*&raw const Units_23);
    std::cell::LazyCell::force(&*&raw const Infantry_24);
    std::cell::LazyCell::force(&*&raw const Aircraft_25);
    std::cell::LazyCell::force(&*&raw const Buildings_26);
    std::cell::LazyCell::force(&*&raw const Bullets_27);
    std::cell::LazyCell::force(&*&raw const Anims_28);
    std::cell::LazyCell::force(&*&raw const Special_29);
    std::cell::LazyCell::force(&*&raw const LogicPage_30);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_31);
    std::cell::LazyCell::force(&*&raw const GameActive_32);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_33);
    std::cell::LazyCell::force(&*&raw const GameToPlay_34);
    std::cell::LazyCell::force(&*&raw const Debug_Map_35);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_36);
    std::cell::LazyCell::force(&*&raw const DrawItCalls_43);
    std::cell::LazyCell::force(&*&raw const DrawItX_44);
    std::cell::LazyCell::force(&*&raw const DrawItY_45);
    std::cell::LazyCell::force(&*&raw const DrawItWindow_46);
    std::cell::LazyCell::force(&*&raw const ModifyDamageReturn_47);
    std::cell::LazyCell::force(&*&raw const ModifyDamageCalls_48);
    std::cell::LazyCell::force(&*&raw const ModifyDamageLastDamage_49);
    std::cell::LazyCell::force(&*&raw const ModifyDamageLastDistance_50);
    std::cell::LazyCell::force(&*&raw const ModifyDamageLastWarhead_51);
    std::cell::LazyCell::force(&*&raw const ModifyDamageLastArmor_52);
    std::cell::LazyCell::force(&*&raw const TargetLegalReturn_53);
    std::cell::LazyCell::force(&*&raw const TargetLegalCalls_54);
    std::cell::LazyCell::force(&*&raw const RetrieveCalls_55);
    std::cell::LazyCell::force(&*&raw const RetrieveLastHash_56);
    std::cell::LazyCell::force(&*&raw const HiresCalls_57);
    std::cell::LazyCell::force(&*&raw const HiresLastHash_58);
    std::cell::LazyCell::force(&*&raw const UnselectAllCalls_60);
    std::cell::LazyCell::force(&*&raw const MonoTextCalls_61);
    std::cell::LazyCell::force(&*&raw const MonoLastTextX_62);
    std::cell::LazyCell::force(&*&raw const MonoLastTextY_63);
    std::cell::LazyCell::force(&*&raw const MonoLastText_64);
    std::cell::LazyCell::force(&*&raw const MonoCursorX_65);
    std::cell::LazyCell::force(&*&raw const MonoCursorY_66);
    std::cell::LazyCell::force(&*&raw const MonoPrintfBuf_67);
}
