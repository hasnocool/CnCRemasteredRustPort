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
pub unsafe fn stricmp_0(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_1((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_1((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_1((((*a) as u8) as i32)) })
        - (unsafe { tolower_1((((*b) as u8) as i32)) }));
}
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
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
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
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_RENOVATOR: InfantryType = 4;
pub const InfantryType_INFANTRY_TANYA: InfantryType = 5;
pub const InfantryType_INFANTRY_SPY: InfantryType = 6;
pub const InfantryType_INFANTRY_THIEF: InfantryType = 7;
pub const InfantryType_INFANTRY_MEDIC: InfantryType = 8;
pub const InfantryType_INFANTRY_GENERAL: InfantryType = 9;
pub const InfantryType_INFANTRY_DOG: InfantryType = 10;
pub const InfantryType_INFANTRY_C1: InfantryType = 11;
pub const InfantryType_INFANTRY_C2: InfantryType = 12;
pub const InfantryType_INFANTRY_C3: InfantryType = 13;
pub const InfantryType_INFANTRY_C4: InfantryType = 14;
pub const InfantryType_INFANTRY_C5: InfantryType = 15;
pub const InfantryType_INFANTRY_C6: InfantryType = 16;
pub const InfantryType_INFANTRY_C7: InfantryType = 17;
pub const InfantryType_INFANTRY_C8: InfantryType = 18;
pub const InfantryType_INFANTRY_C9: InfantryType = 19;
pub const InfantryType_INFANTRY_C10: InfantryType = 20;
pub const InfantryType_INFANTRY_EINSTEIN: InfantryType = 21;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 22;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 23;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 24;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_MTANK2: UnitType = 2;
pub const UnitType_UNIT_LTANK: UnitType = 3;
pub const UnitType_UNIT_APC: UnitType = 4;
pub const UnitType_UNIT_MINELAYER: UnitType = 5;
pub const UnitType_UNIT_JEEP: UnitType = 6;
pub const UnitType_UNIT_HARVESTER: UnitType = 7;
pub const UnitType_UNIT_ARTY: UnitType = 8;
pub const UnitType_UNIT_MRJ: UnitType = 9;
pub const UnitType_UNIT_MGG: UnitType = 10;
pub const UnitType_UNIT_MCV: UnitType = 11;
pub const UnitType_UNIT_V2_LAUNCHER: UnitType = 12;
pub const UnitType_UNIT_TRUCK: UnitType = 13;
pub const UnitType_UNIT_COUNT: UnitType = 14;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_BADGER: AircraftType = 1;
pub const AircraftType_AIRCRAFT_U2: AircraftType = 2;
pub const AircraftType_AIRCRAFT_MIG: AircraftType = 3;
pub const AircraftType_AIRCRAFT_YAK: AircraftType = 4;
pub const AircraftType_AIRCRAFT_LONGBOW: AircraftType = 5;
pub const AircraftType_AIRCRAFT_HIND: AircraftType = 6;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 7;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_GTOWER: StructType = 1;
pub const StructType_STRUCT_ATOWER: StructType = 2;
pub const StructType_STRUCT_OBELISK: StructType = 3;
pub const StructType_STRUCT_RADAR: StructType = 4;
pub const StructType_STRUCT_TURRET: StructType = 5;
pub const StructType_STRUCT_CONST: StructType = 6;
pub const StructType_STRUCT_REFINERY: StructType = 7;
pub const StructType_STRUCT_STORAGE: StructType = 8;
pub const StructType_STRUCT_HELIPAD: StructType = 9;
pub const StructType_STRUCT_SAM: StructType = 10;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_POWER: StructType = 12;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 13;
pub const StructType_STRUCT_HOSPITAL: StructType = 14;
pub const StructType_STRUCT_BARRACKS: StructType = 15;
pub const StructType_STRUCT_TANKER: StructType = 16;
pub const StructType_STRUCT_REPAIR: StructType = 17;
pub const StructType_STRUCT_BIO_LAB: StructType = 18;
pub const StructType_STRUCT_HAND: StructType = 19;
pub const StructType_STRUCT_TEMPLE: StructType = 20;
pub const StructType_STRUCT_EYE: StructType = 21;
pub const StructType_STRUCT_MISSION: StructType = 22;
pub const StructType_STRUCT_V01: StructType = 23;
pub const StructType_STRUCT_V02: StructType = 24;
pub const StructType_STRUCT_V03: StructType = 25;
pub const StructType_STRUCT_V04: StructType = 26;
pub const StructType_STRUCT_V05: StructType = 27;
pub const StructType_STRUCT_V06: StructType = 28;
pub const StructType_STRUCT_V07: StructType = 29;
pub const StructType_STRUCT_V08: StructType = 30;
pub const StructType_STRUCT_V09: StructType = 31;
pub const StructType_STRUCT_V10: StructType = 32;
pub const StructType_STRUCT_V11: StructType = 33;
pub const StructType_STRUCT_V12: StructType = 34;
pub const StructType_STRUCT_V13: StructType = 35;
pub const StructType_STRUCT_V14: StructType = 36;
pub const StructType_STRUCT_V15: StructType = 37;
pub const StructType_STRUCT_V16: StructType = 38;
pub const StructType_STRUCT_V17: StructType = 39;
pub const StructType_STRUCT_V18: StructType = 40;
pub const StructType_STRUCT_PUMP: StructType = 41;
pub const StructType_STRUCT_V20: StructType = 42;
pub const StructType_STRUCT_V21: StructType = 43;
pub const StructType_STRUCT_V22: StructType = 44;
pub const StructType_STRUCT_V23: StructType = 45;
pub const StructType_STRUCT_V24: StructType = 46;
pub const StructType_STRUCT_V25: StructType = 47;
pub const StructType_STRUCT_V26: StructType = 48;
pub const StructType_STRUCT_V27: StructType = 49;
pub const StructType_STRUCT_V28: StructType = 50;
pub const StructType_STRUCT_V29: StructType = 51;
pub const StructType_STRUCT_V30: StructType = 52;
pub const StructType_STRUCT_V31: StructType = 53;
pub const StructType_STRUCT_V32: StructType = 54;
pub const StructType_STRUCT_V33: StructType = 55;
pub const StructType_STRUCT_V34: StructType = 56;
pub const StructType_STRUCT_V35: StructType = 57;
pub const StructType_STRUCT_V36: StructType = 58;
pub const StructType_STRUCT_V37: StructType = 59;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 60;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 61;
pub const StructType_STRUCT_BRICK_WALL: StructType = 62;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 63;
pub const StructType_STRUCT_WOOD_WALL: StructType = 64;
pub const StructType_STRUCT_COUNT: StructType = 65;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub unsafe fn Build_Target_2(mut kind: RTTIType, mut value: i32) -> i32 {
    return ((((kind as u32) << (24)) | (value as u32)) as i32);
}
pub unsafe fn Target_Kind_3(mut a: i32) -> RTTIType {
    return ((((a as u32) >> (24)) & (255_u32)) as RTTIType);
}
pub unsafe fn Target_Value_4(mut a: i32) -> u32 {
    return ((a as u32) & (16777215_u32));
}
pub type GameType = i32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_QUIET: ThemeType = -3;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_BIGF: ThemeType = 0;
pub const ThemeType_THEME_CRUS: ThemeType = 1;
pub const ThemeType_THEME_FAC1: ThemeType = 2;
pub const ThemeType_THEME_FAC2: ThemeType = 3;
pub const ThemeType_THEME_HELL: ThemeType = 4;
pub const ThemeType_THEME_RUN1: ThemeType = 5;
pub const ThemeType_THEME_SMSH: ThemeType = 6;
pub const ThemeType_THEME_TREN: ThemeType = 7;
pub const ThemeType_THEME_WORK: ThemeType = 8;
pub const ThemeType_THEME_AWAIT: ThemeType = 9;
pub const ThemeType_THEME_DENSE_R: ThemeType = 10;
pub const ThemeType_THEME_FOGGER1A: ThemeType = 11;
pub const ThemeType_THEME_MUD1A: ThemeType = 12;
pub const ThemeType_THEME_RADIO2: ThemeType = 13;
pub const ThemeType_THEME_ROLLOUT: ThemeType = 14;
pub const ThemeType_THEME_SNAKE: ThemeType = 15;
pub const ThemeType_THEME_TERMINAT: ThemeType = 16;
pub const ThemeType_THEME_TWIN: ThemeType = 17;
pub const ThemeType_THEME_VECTOR1A: ThemeType = 18;
pub const ThemeType_THEME_MAP: ThemeType = 19;
pub const ThemeType_THEME_SCORE: ThemeType = 20;
pub const ThemeType_THEME_INTRO: ThemeType = 21;
pub const ThemeType_THEME_CREDITS: ThemeType = 22;
pub const ThemeType_THEME_2ND_HAND: ThemeType = 23;
pub const ThemeType_THEME_ARAZOID: ThemeType = 24;
pub const ThemeType_THEME_BACKSTAB: ThemeType = 25;
pub const ThemeType_THEME_CHAOS2: ThemeType = 26;
pub const ThemeType_THEME_SHUT_IT: ThemeType = 27;
pub const ThemeType_THEME_TWINMIX1: ThemeType = 28;
pub const ThemeType_THEME_UNDER3: ThemeType = 29;
pub const ThemeType_THEME_VR2: ThemeType = 30;
pub const ThemeType_THEME_COUNT: ThemeType = 31;
pub const ThemeType_THEME_LAST: ThemeType = 30;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct MemFileClass {
    pub Name: [libc::c_char; 64],
    pub Pos: i32,
}
impl MemFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Pos).write(0);
        (unsafe {
            strncpy_5(
                (*this).Name.as_mut_ptr(),
                if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                },
                63_usize,
            )
        });
        (*this).Name[(63) as usize] = ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for MemFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Pos).write(0);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for MemFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MemFileClass = <MemFileClass>::zero_init();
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
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct BufferIOFileClass {}
impl BufferIOFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {}
}
impl DefaultConstructibleUnsafe for BufferIOFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for BufferIOFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BufferIOFileClass = <BufferIOFileClass>::zero_init();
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
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct RawFileClass {}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {}
}
impl DefaultConstructibleUnsafe for RawFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RawFileClass = <RawFileClass>::zero_init();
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
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {}
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Pipe {
    pub File: *mut MemFileClass,
    pub Next: *mut Pipe,
    pub IsFile: bool,
}
impl Pipe {
    pub unsafe fn Flush(this: *mut Self) {}
    pub unsafe fn End(this: *mut Self) {}
    pub unsafe fn Put_To(this: *mut Self, next: *mut Pipe) {
        (*this).Next = (next);
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).File).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).IsFile).write(false);
    }
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = <Pipe>::zero_init();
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
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(*mut BufferIOFileClass , construct, value)]
pub struct FilePipe {}
impl FilePipe {
    pub unsafe fn construct(this: *mut Self, mut file: *mut BufferIOFileClass) {
        (*this).File = file;
        (*this).IsFile = true;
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
pub struct SHAPipe {}
pub type anon_6 = u32;
pub const anon_6_MAX_KEY_LENGTH: anon_6 = 56;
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
pub struct BlowfishEngine {}
pub type anon_7 = u32;
pub const anon_7_ENCRYPT: anon_7 = 0;
pub const anon_7_DECRYPT: anon_7 = 1;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct BlowPipe {}
impl BlowPipe {
    pub unsafe fn construct(this: *mut Self, mut mode: i32) {}
    pub unsafe fn Key(this: *mut Self, mut key: *mut ::libc::c_void, mut len: i32) {}
}
pub type anon_8 = u32;
pub const anon_8_COMPRESS: anon_8 = 0;
pub const anon_8_DECOMPRESS: anon_8 = 1;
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
pub struct LZOPipe {}
impl LZOPipe {
    pub unsafe fn construct(this: *mut Self, mut mode: i32, mut block: i32) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Straw {
    pub File: *mut MemFileClass,
    pub Next: *mut Straw,
    pub IsFile: bool,
}
impl Straw {
    pub unsafe fn Get_From_3(this: *mut Self, mut next: *mut Straw) {
        (*this).Next = next;
    }
    pub unsafe fn Get_From_4(this: *mut Self, next: *mut Straw) {
        (unsafe { Straw::Get_From_3(this, (next)) });
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).File).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).IsFile).write(false);
    }
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = <Straw>::zero_init();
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
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(BufferIOFileClass, construct_1, mut_ptr)]
#[cpp_from(RawFileClass, construct_2, mut_ptr)]
pub struct FileStraw {}
impl FileStraw {
    pub unsafe fn construct_1(this: *mut Self, file: *mut BufferIOFileClass) {
        (*this).File = (file);
        (*this).IsFile = true;
    }
    pub unsafe fn construct_2(this: *mut Self, file: *mut RawFileClass) {
        (*this).File = (file);
        (*this).IsFile = true;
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
pub struct SHAStraw {}
pub type anon_9 = u32;
pub const anon_9_ENCRYPT: anon_9 = 0;
pub const anon_9_DECRYPT: anon_9 = 1;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct BlowStraw {}
impl BlowStraw {
    pub unsafe fn construct(this: *mut Self, mut mode: i32) {}
    pub unsafe fn Key(this: *mut Self, mut key: *mut ::libc::c_void, mut len: i32) {}
}
pub type anon_10 = u32;
pub const anon_10_COMPRESS: anon_10 = 0;
pub const anon_10_DECOMPRESS: anon_10 = 1;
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
pub struct LZOStraw {}
impl LZOStraw {
    pub unsafe fn construct(this: *mut Self, mut mode: i32, mut block: i32) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_0 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub ITarget: i32,
    pub IOType: *mut ObjectTypeClass,
    pub Pad: [libc::c_char; 48],
}
impl ObjectClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (*this).ITarget;
    }
    pub unsafe fn Class_Of(this: *const Self) -> *mut ObjectTypeClass {
        return &mut (*(*this).IOType);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ITarget).write(0);
        (&raw mut (*this).IOType).write(std::ptr::null_mut());
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 48]);
        {
            let mut __tmp_1 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 48]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub IniName: [libc::c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Pad: [libc::c_char; 44],
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).IRTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IType).write(0);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 44]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
pub struct InfantryTypeClass {
    pub Type: InfantryType,
    pub Pad2: [libc::c_char; 47],
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).Pad2).write([(0 as libc::c_char); 47]);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {
    pub Type: UnitType,
    pub Pad2: [libc::c_char; 47],
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
        (&raw mut (*this).Pad2).write([(0 as libc::c_char); 47]);
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftTypeClass {
    pub Type: AircraftType,
    pub Pad2: [libc::c_char; 47],
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(AircraftType_AIRCRAFT_NONE);
        (&raw mut (*this).Pad2).write([(0 as libc::c_char); 47]);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {
    pub Type: StructType,
    pub Pad2: [libc::c_char; 47],
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
        (&raw mut (*this).Pad2).write([(0 as libc::c_char); 47]);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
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
    pub IniName: *const libc::c_char,
    pub Pad: [libc::c_char; 48],
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IniName).write(c"".as_ptr());
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 48]);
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
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub ActLike: HousesType,
    pub IsActive: bool,
    pub IsHuman: bool,
    pub IsStarted: bool,
    pub IQ: i32,
    pub RemapColor: i32,
    pub Credits: i32,
    pub IniName: [libc::c_char; 9],
    pub Pad: [libc::c_char; 19],
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).IsStarted).write(false);
        (&raw mut (*this).IQ).write(0);
        (&raw mut (*this).RemapColor).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 19]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
pub struct AircraftClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_2 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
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
pub struct AnimClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_3 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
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
pub struct AnimTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for AnimTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_4 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
    }
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_5 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_5 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_5
        };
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
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_6 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_6 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_6
        };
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
pub struct BulletTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for BulletTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_7 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_7 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_7
        };
    }
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_8 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_8 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_8
        };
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
pub struct OverlayClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for OverlayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_9 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_9 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_9
        };
    }
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = <OverlayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_10 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_10 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_10
        };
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for SmudgeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_11 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_11 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_11
        };
    }
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = <SmudgeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_12 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_12 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_12
        };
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TemplateClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_13 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_13 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_13
        };
    }
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = <TemplateClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_14 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_14 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_14
        };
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
pub struct TerrainClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_15 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_15 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_15
        };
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TerrainTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_16 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_16 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_16
        };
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
pub struct UnitClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_17 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_17 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_17
        };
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
pub struct MouseClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_18 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_18 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_18
        };
    }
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_19 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_19 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_19
        };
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
pub struct FactoryClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_20 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_20 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_20
        };
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VesselClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for VesselClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_21 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_21 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_21
        };
    }
}
impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = <VesselClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_22 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_22 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_22
        };
    }
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = <TriggerTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ChronalVortexClassBase {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for ChronalVortexClassBase {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_23 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_23 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_23
        };
    }
}
impl Default for ChronalVortexClassBase {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ChronalVortexClassBase = <ChronalVortexClassBase>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
    pub Pad: [libc::c_char; 48],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 48]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
    pub Pad: [libc::c_char; 48],
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 48]);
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
pub struct TriggerClass {
    pub ITarget: i32,
    pub Pad: [libc::c_char; 60],
}
impl TriggerClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (*this).ITarget;
    }
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ITarget).write(0);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 60]);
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
pub struct ChronalVortexClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for ChronalVortexClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl Default for ChronalVortexClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ChronalVortexClass = <ChronalVortexClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Scenario: i32,
    pub ScenarioName: [libc::c_char; 512],
    pub Description: [libc::c_char; 44],
    pub TransitTheme: ThemeType,
    pub Pad: [libc::c_char; 8],
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Scenario).write(0);
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 512]);
        (&raw mut (*this).Description).write([(0 as libc::c_char); 44]);
        (&raw mut (*this).TransitTheme).write(ThemeType_THEME_NONE);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 8]);
        (*this).ScenarioName[(0) as usize] = ('\0' as libc::c_char);
        (*this).Description[(0) as usize] = ('\0' as libc::c_char);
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
pub struct LayerClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for LayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub Layer: [LayerClass; 3],
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *mut ObjectTypeClass,
    pub Pad: [libc::c_char; 24],
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Layer).write(std::array::from_fn::<_, 3, _>(|_| {
            let mut __v: LayerClass = <LayerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null_mut());
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 24]);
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
pub struct HeapStub {
    pub Name: *const libc::c_char,
    pub Id: i32,
    pub FailSave: bool,
    pub FailLoad: bool,
}
impl DefaultConstructibleUnsafe for HeapStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write(c"".as_ptr());
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).FailSave).write(false);
        (&raw mut (*this).FailLoad).write(false);
    }
}
impl Default for HeapStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub = <HeapStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LogicClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for LogicClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ScoreClass {
    pub Pad: [libc::c_char; 64],
}
impl ScoreClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl DefaultConstructibleUnsafe for ScoreClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = <ScoreClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = <BaseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    pub Items: [*mut ObjectClass; 16],
    pub N: i32,
}
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut i: i32) -> *mut *mut ObjectClass {
        return &mut (*this).Items[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, v: *const *mut ObjectClass) -> i32 {
        if (((*this).N) < (16)) {
            (*this).Items[((*this).N.postfix_inc()) as usize] = (*v);
        }
        return (*this).N;
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_ObjectClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).N).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                    <DynamicVectorClass_ObjectClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_PlayerClass_ptr_ {
    pub Items: [*mut PlayerClass; 16],
    pub N: i32,
}
impl DynamicVectorClass_PlayerClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut i: i32) -> *mut *mut PlayerClass {
        return &mut (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_PlayerClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).N).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_PlayerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_PlayerClass_ptr_ =
                    <DynamicVectorClass_PlayerClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_ScenarioDescClass_ptr_ {
    pub Items: [*mut ScenarioDescClass; 16],
    pub N: i32,
}
impl DynamicVectorClass_ScenarioDescClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut i: i32) -> *mut *mut ScenarioDescClass {
        return &mut (*this).Items[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_ScenarioDescClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).N).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_ScenarioDescClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ScenarioDescClass_ptr_ =
                    <DynamicVectorClass_ScenarioDescClass_ptr_>::zero_init();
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
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub Items: [*mut TriggerClass; 16],
    pub N: i32,
}
impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut i: i32) -> *mut *mut TriggerClass {
        return &mut (*this).Items[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, v: *const *mut TriggerClass) -> i32 {
        if (((*this).N) < (16)) {
            (*this).Items[((*this).N.postfix_inc()) as usize] = (*v);
        }
        return (*this).N;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).N = 0;
    }
}
pub type anon_13 = u32;
pub const anon_13_COUNT: anon_13 = 10;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SelectedObjectsType {
    pub Vecs: [DynamicVectorClass_ObjectClass_ptr_; 10],
}
impl SelectedObjectsType {
    pub unsafe fn Raw(this: *mut Self, mut i: i32) -> *mut DynamicVectorClass_ObjectClass_ptr_ {
        return &mut (*this).Vecs[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for SelectedObjectsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Vecs).write(std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                <DynamicVectorClass_ObjectClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
pub struct PlayerClass_PlayerInfo {
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PlayerClass {
    pub Name: [libc::c_char; 32],
    pub Player: PlayerClass_PlayerInfo,
}
impl DefaultConstructibleUnsafe for PlayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Player).write(PlayerClass_PlayerInfo {
            ID: HousesType_HOUSE_NONE,
        });
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for PlayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerClass = <PlayerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioDescClass {
    pub Desc: [libc::c_char; 44],
    pub Digest: [libc::c_char; 20],
    pub Official: bool,
}
impl ScenarioDescClass {
    pub unsafe fn Description(this: *const Self) -> *const libc::c_char {
        return (*this).Desc.as_ptr();
    }
    pub unsafe fn Get_Digest(this: *const Self) -> *const libc::c_char {
        return (*this).Digest.as_ptr();
    }
    pub unsafe fn Get_Official(this: *const Self) -> bool {
        return (*this).Official;
    }
}
impl DefaultConstructibleUnsafe for ScenarioDescClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Desc).write([(0 as libc::c_char); 44]);
        (&raw mut (*this).Digest).write([(0 as libc::c_char); 20]);
        (&raw mut (*this).Official).write(false);
        (*this).Desc[(0) as usize] = ('\0' as libc::c_char);
        (*this).Digest[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for ScenarioDescClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioDescClass = <ScenarioDescClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GameOptionsType {
    pub ScenarioDescription: [libc::c_char; 64],
    pub ScenarioIndex: i32,
    pub Pad: [libc::c_char; 52],
}
impl DefaultConstructibleUnsafe for GameOptionsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ScenarioDescription).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).ScenarioIndex).write(0);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 52]);
        (*this).ScenarioDescription[(0) as usize] = ('\0' as libc::c_char);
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
pub struct CCINIClass {}
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameType,
    pub MaxPlayers: i32,
    pub NumPlayers: i32,
    pub LoadGame: bool,
    pub Options: GameOptionsType,
    pub ScenarioFileName: [libc::c_char; 512],
    pub ScenarioFileLength: i32,
    pub ScenarioDigest: [libc::c_char; 20],
    pub ScenarioIsOfficial: bool,
    pub Players: DynamicVectorClass_PlayerClass_ptr_,
    pub Scenarios: DynamicVectorClass_ScenarioDescClass_ptr_,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
        (&raw mut (*this).MaxPlayers).write(0);
        (&raw mut (*this).NumPlayers).write(0);
        (&raw mut (*this).LoadGame).write(false);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Options);
        (&raw mut (*this).ScenarioFileName).write([(0 as libc::c_char); 512]);
        (&raw mut (*this).ScenarioFileLength).write(0);
        (&raw mut (*this).ScenarioDigest).write([(0 as libc::c_char); 20]);
        (&raw mut (*this).ScenarioIsOfficial).write(false);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Scenarios);
        (*this).ScenarioFileName[(0) as usize] = ('\0' as libc::c_char);
        (*this).ScenarioDigest[(0) as usize] = ('\0' as libc::c_char);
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
pub struct SpecialClass {
    pub IsFromWChat: bool,
    pub Pad: [libc::c_char; 63],
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFromWChat).write(false);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 63]);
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
pub struct GameOptionsClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for GameOptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_24 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_24 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_24
        };
    }
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RuleClass {
    pub MaxIQ: i32,
    pub IsSmartDefense: bool,
}
impl DefaultConstructibleUnsafe for RuleClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MaxIQ).write(0);
        (&raw mut (*this).IsSmartDefense).write(false);
    }
}
impl Default for RuleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RuleClass = <RuleClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ThemeClass {}
impl DefaultConstructibleUnsafe for ThemeClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = <ThemeClass>::zero_init();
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
pub struct CarryoverClass {
    pub Pad: [libc::c_char; 64],
}
impl CarryoverClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl DefaultConstructibleUnsafe for CarryoverClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl Default for CarryoverClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CarryoverClass = <CarryoverClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn operator_post_inc_60(e: *mut HousesType, mut _a1: i32) -> HousesType {
    return {
        (*e) = ((((*e) as i32) + (1)) as HousesType);
        (*e)
    };
}
pub unsafe fn Put_All_62(pipe: *mut Pipe, mut save_net: i32) {
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                as *mut ScenarioClass) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioClass>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        MapClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_21)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_32)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        LogicClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_15)),
            pipe,
        )
    });
    let mut count: i32 = (unsafe {
        DynamicVectorClass_TriggerClass_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_51)),
        )
    });
    (unsafe {
        let _buf: *const ::libc::c_void = ((&mut count as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    let mut index: i32 = 0_i32;
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_TriggerClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_51)),
                )
            }))
        {
            'for_body: {
                let mut target: i32 = (unsafe {
                    TriggerClass::As_Target(
                        &raw const (*(*(unsafe {
                            DynamicVectorClass_TriggerClass_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MapTriggers_51,
                                )),
                                index,
                            )
                        }))
                        .cast_const()),
                    )
                });
                (unsafe {
                    let _buf: *const ::libc::c_void =
                        ((&mut target as *mut i32) as *const ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                    Pipe::Put(&raw mut (*pipe), _buf, _size)
                });
            }
            index.postfix_inc();
        }
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    count = (unsafe {
        DynamicVectorClass_TriggerClass_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_52)),
        )
    });
    (unsafe {
        let _buf: *const ::libc::c_void = ((&mut count as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            DynamicVectorClass_TriggerClass_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_52)),
            )
        }))
    {
        'for_body: {
            let mut target: i32 = (unsafe {
                TriggerClass::As_Target(
                    &raw const (*(*(unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicTriggers_52,
                            )),
                            index,
                        )
                    }))
                    .cast_const()),
                )
            });
            (unsafe {
                let _buf: *const ::libc::c_void =
                    ((&mut target as *mut i32) as *const ::libc::c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                Pipe::Put(&raw mut (*pipe), _buf, _size)
            });
        }
        index.postfix_inc();
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    {
        let mut h: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                count = (unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut HouseTriggers_53,
                        ))[(h) as usize],
                    )
                });
                (unsafe {
                    let _buf: *const ::libc::c_void =
                        ((&mut count as *mut i32) as *const ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                    Pipe::Put(&raw mut (*pipe), _buf, _size)
                });
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HouseTriggers_53,
                            ))[(h) as usize],
                        )
                    }))
                {
                    'for_body: {
                        let mut target: i32 = (unsafe {
                            TriggerClass::As_Target(
                                &raw const (*(*(unsafe {
                                    DynamicVectorClass_TriggerClass_ptr_::operator_index_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut HouseTriggers_53,
                                        ))[(h) as usize],
                                        index,
                                    )
                                }))
                                .cast_const()),
                            )
                        });
                        (unsafe {
                            let _buf: *const ::libc::c_void =
                                ((&mut target as *mut i32) as *const ::libc::c_void);
                            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                            Pipe::Put(&raw mut (*pipe), _buf, _size)
                        });
                    }
                    index.postfix_inc();
                }
            }
            (unsafe {
                let _e: *mut HousesType = &mut h;
                operator_post_inc_60(_e, 0)
            });
        }
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (unsafe {
                    LayerClass::Save(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).Layer
                            [(i) as usize],
                        pipe,
                    )
                });
            }
            i.postfix_inc();
        }
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_16))
                as *mut ScoreClass) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<ScoreClass>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        BaseClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    let mut carry_count: i32 = 0;
    let mut cptr: *const CarryoverClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)).cast_const();
    'loop_: while !((cptr).is_null()) {
        carry_count.postfix_inc();
        cptr = ((unsafe { CarryoverClass::Get_Next(&raw const (*cptr)) }) as *const CarryoverClass);
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        let _buf: *const ::libc::c_void = ((&mut carry_count as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    let mut object_to_write: *const CarryoverClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)).cast_const();
    'loop_: while !((object_to_write).is_null()) {
        (unsafe {
            let _buf: *const ::libc::c_void = (object_to_write as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<CarryoverClass>() as i32);
            Pipe::Put(&raw mut (*pipe), _buf, _size)
        });
        object_to_write = ((unsafe { CarryoverClass::Get_Next(&raw const (*object_to_write)) })
            as *const CarryoverClass);
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe { Save_Misc_Values_64(pipe) });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        let _buf: *const ::libc::c_void = ((&mut save_net as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    if (save_net != 0) {
        (unsafe { Save_MPlayer_Values_65(pipe) });
    }
    (unsafe { Pipe::Flush(&raw mut (*pipe)) });
}
pub unsafe fn Save_Game_66(mut id: i32, mut descr: *const libc::c_char, mut _a2: bool) -> bool {
    let mut name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    if ((id) == (-1_i32)) {
        (unsafe { strcpy_67(name.as_mut_ptr(), c"SAVEGAME.NET".as_ptr()) });
    } else {
        (unsafe {
            sprintf_68(
                name.as_mut_ptr(),
                c"SAVEGAME.%03d".as_ptr(),
                Box::new([(id).into()]),
            )
        });
    }
    return (unsafe { Save_Game_69((name.as_mut_ptr()).cast_const(), descr) });
}
pub static mut NowSavingGame_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Save_Game_69(
    mut file_name: *const libc::c_char,
    mut descr: *const libc::c_char,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NowSavingGame_61)) = true;
    let mut save_net: i32 = 0;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Type as i32)
        == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        save_net = 1;
    }
    let mut scenario: u32 = 0_u32;
    let mut house: HousesType = (0 as libc::c_char);
    scenario = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).Scenario as u32);
    house = (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class).House;
    (unsafe { Code_All_Pointers_70() });
    object_unsafe!(file, BufferIOFileClass::construct_1(file_name));
    object_unsafe!(fpipe, FilePipe((&mut file as *mut BufferIOFileClass)));
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_39)) {
        (unsafe { DLLSave_71(&mut fpipe) });
    }
    let mut descr_buf: [libc::c_char; 44] = [(0 as libc::c_char); 44];
    {
        let mut __tmp_25 = { (descr_buf.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = __tmp_25 as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 44]>() {
            *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
        }
        __tmp_25
    };
    (unsafe {
        sprintf_68(
            descr_buf.as_mut_ptr(),
            c"%s\r\n".as_ptr(),
            Box::new([(descr).into()]),
        )
    });
    (unsafe {
        Pipe::Put(
            &raw mut fpipe,
            (descr_buf.as_mut_ptr() as *const ::libc::c_void),
            44,
        )
    });
    (unsafe {
        let _buf: *const ::libc::c_void = ((&mut scenario as *mut u32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&mut house as *mut HousesType) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    let mut version: u32 = (((((44) + (16777222)) as usize).wrapping_add(
        (((((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
            .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BaseClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<CellClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<LayerClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<MouseClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<OverlayClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<OverlayTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<SmudgeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<SmudgeTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TeamClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TeamTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TemplateClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TemplateTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TerrainClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TerrainTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TriggerClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TriggerTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<UnitClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<VesselClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<ScenarioClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<ChronalVortexClass>() as usize)))
            as usize),
    )) as u32);
    (unsafe {
        let _buf: *const ::libc::c_void = ((&mut version as *mut u32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    let mut pos: i32 = (unsafe { MemFileClass::Seek(&raw mut file, 0, ::libc::SEEK_CUR) });
    let mut digest: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    (unsafe {
        let _buf: *const ::libc::c_void = (digest.as_mut_ptr() as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 20]>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    let mut sha: SHAPipe = <SHAPipe>::default();
    object_unsafe!(bpipe, BlowPipe((anon_7_ENCRYPT as i32)));
    object_unsafe!(pipe, LZOPipe((anon_8_COMPRESS as i32), 4096));
    (unsafe {
        BlowPipe::Key(
            &raw mut bpipe,
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_11))
                as *mut [libc::c_char; 64]) as *mut ::libc::c_void),
            (anon_6_MAX_KEY_LENGTH as i32),
        )
    });
    (unsafe { Pipe::Put_To(&raw mut sha, &mut fpipe) });
    (unsafe { Pipe::Put_To(&raw mut bpipe, &mut sha) });
    (unsafe { Pipe::Put_To(&raw mut pipe, &mut bpipe) });
    (unsafe { Put_All_62(&mut pipe, save_net) });
    (unsafe { Pipe::Flush(&raw mut pipe) });
    (unsafe { MemFileClass::Seek(&raw mut file, pos, ::libc::SEEK_SET) });
    (unsafe { SHAPipe::Result(&raw mut sha, digest.as_mut_ptr()) });
    (unsafe {
        let _buf: *const ::libc::c_void = (digest.as_mut_ptr() as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 20]>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    (unsafe { Pipe::End(&raw mut pipe) });
    (unsafe { Decode_All_Pointers_72() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NowSavingGame_61)) = false;
    return (true);
}
pub unsafe fn Load_Game_73(mut id: i32) -> bool {
    let mut name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    if ((id) == (-1_i32)) {
        (unsafe { strcpy_67(name.as_mut_ptr(), c"SAVEGAME.NET".as_ptr()) });
    } else {
        (unsafe {
            sprintf_68(
                name.as_mut_ptr(),
                c"SAVEGAME.%03d".as_ptr(),
                Box::new([(id).into()]),
            )
        });
    }
    return (unsafe { Load_Game_74((name.as_mut_ptr()).cast_const()) });
}
pub unsafe fn Load_Game_74(mut file_name: *const libc::c_char) -> bool {
    let mut i: i32 = 0_i32;
    let mut scenario: u32 = 0_u32;
    let mut house: HousesType = (0 as libc::c_char);
    let mut descr_buf: [libc::c_char; 44] = [(0 as libc::c_char); 44];
    let mut load_net: i32 = 0;
    object_unsafe!(file, RawFileClass::construct_1(file_name));
    if !(unsafe { MemFileClass::Is_Available(&raw mut file) }) {
        return (false);
    }
    object_unsafe!(fstraw, FileStraw::construct_2(&mut file));
    (unsafe { Call_Back_63() });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_39)) {
        (unsafe { DLLLoad_75(&mut fstraw) });
    }
    if ((unsafe {
        Straw::Get(
            &raw mut fstraw,
            (descr_buf.as_mut_ptr() as *mut ::libc::c_void),
            44,
        )
    }) != (44))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut scenario as *mut u32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Straw::Get(&raw mut fstraw, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut house as *mut HousesType) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        Straw::Get(&raw mut fstraw, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<HousesType>()))
    {
        return (false);
    }
    let mut version: u32 = 0_u32;
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut version as *mut u32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Straw::Get(&raw mut fstraw, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameVersion_59)) = version;
    if ((version as usize)
        != ((((44) + (16777222)) as usize).wrapping_add(
            (((((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
                .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BaseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<CellClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<LayerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<MouseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<OverlayClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<OverlayTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<SmudgeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<SmudgeTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TeamClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TeamTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TemplateClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TemplateTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TerrainClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TerrainTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TriggerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TriggerTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<VesselClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<ScenarioClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<ChronalVortexClass>() as usize)))
                as usize),
        )))
    {
        return (false);
    }
    let mut digest: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    (unsafe {
        let _buf: *mut ::libc::c_void = (digest.as_mut_ptr() as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 20]>() as i32);
        Straw::Get(&raw mut fstraw, _buf, _size)
    });
    let mut pos: i32 = (unsafe { MemFileClass::Seek(&raw mut file, 0, ::libc::SEEK_CUR) });
    let mut sha: SHAStraw = <SHAStraw>::default();
    (unsafe { Straw::Get_From_4(&raw mut sha, &mut fstraw) });
    'loop_: while true {
        if (((unsafe {
            let _buf: *mut ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_12)).as_mut_ptr()
                    as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 4096]>() as i32);
            Straw::Get(&raw mut sha, _buf, _size)
        }) as usize)
            != (::std::mem::size_of::<[libc::c_char; 4096]>()))
        {
            break;
        };
    }
    let mut actual: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    (unsafe { SHAStraw::Result(&raw mut sha, actual.as_mut_ptr()) });
    (unsafe { Straw::Get_From_3(&raw mut sha, std::ptr::null_mut()) });
    (unsafe { Call_Back_63() });
    if (({
        let sa = core::slice::from_raw_parts(
            (actual.as_mut_ptr() as *const ::libc::c_void) as *const u8,
            ::std::mem::size_of::<[libc::c_char; 20]>(),
        );
        let sb = core::slice::from_raw_parts(
            (digest.as_mut_ptr() as *const ::libc::c_void) as *const u8,
            ::std::mem::size_of::<[libc::c_char; 20]>(),
        );
        let mut diff = 0_i32;
        for (x, y) in sa.iter().zip(sb.iter()) {
            if x != y {
                diff = (*x as i32) - (*y as i32);
                break;
            }
        }
        diff
    }) != (0))
    {
        return (false);
    }
    (unsafe { MemFileClass::Seek(&raw mut file, pos, ::libc::SEEK_SET) });
    object_unsafe!(bstraw, BlowStraw((anon_9_DECRYPT as i32)));
    object_unsafe!(straw, LZOStraw((anon_10_DECOMPRESS as i32), 4096));
    (unsafe {
        BlowStraw::Key(
            &raw mut bstraw,
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_11))
                as *mut [libc::c_char; 64]) as *mut ::libc::c_void),
            (anon_6_MAX_KEY_LENGTH as i32),
        )
    });
    (unsafe { Straw::Get_From_4(&raw mut bstraw, &mut fstraw) });
    (unsafe { Straw::Get_From_4(&raw mut straw, &mut bstraw) });
    (unsafe { Clear_Scenario_76() });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                as *mut ScenarioClass) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioClass>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    if (load_net != 0) {
        object_unsafe!(
            scenario_file,
            CCFileClass::construct_1(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const()
            )
        );
        if !(unsafe { MemFileClass::Is_Available(&raw mut scenario_file) }) {
            let mut cd: i32 = -1_i32;
            if (unsafe {
                Is_Mission_Counterstrike_77(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                        .ScenarioName
                        .as_mut_ptr(),
                )
            }) {
                cd = 2;
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) = cd;
            if !(unsafe {
                Force_CD_Available_78(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)),
                )
            }) {
                (unsafe { Emergency_Exit_79(1) });
            }
            (unsafe {
                SessionClass::Read_Scenario_Descriptions(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)),
                )
            });
        } else {
            let mut current_drive: i32 = (unsafe { CCFileClass::Get_CD_Drive() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) =
                (unsafe { Get_CD_Index_80(current_drive, ((1) * (60))) });
        }
    }
    (unsafe {
        MapClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
            &mut straw,
        )
    });
    (unsafe { Call_Back_63() });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_21)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26)),
            &mut straw,
        )
    });
    (unsafe { Call_Back_63() });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_32)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34)),
            &mut straw,
        )
    });
    (unsafe {
        LogicClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_15)),
            &mut straw,
        )
    });
    let mut count: i32 = 0_i32;
    (unsafe {
        let _buf: *mut ::libc::c_void = ((&mut count as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    (unsafe {
        DynamicVectorClass_TriggerClass_ptr_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_51)),
        )
    });
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index) < (count)) {
        'for_body: {
            let mut target: i32 = 0_i32;
            (unsafe {
                let _buf: *mut ::libc::c_void = ((&mut target as *mut i32) as *mut ::libc::c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                Straw::Get(&raw mut straw, _buf, _size)
            });
            (unsafe {
                let mut _v: *mut TriggerClass = (unsafe { As_Trigger_81(target) });
                DynamicVectorClass_TriggerClass_ptr_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_51)),
                    &mut _v,
                )
            });
        }
        index.postfix_inc();
    }
    (unsafe {
        let _buf: *mut ::libc::c_void = ((&mut count as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    (unsafe {
        DynamicVectorClass_TriggerClass_ptr_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_52)),
        )
    });
    index = 0;
    'loop_: while ((index) < (count)) {
        'for_body: {
            let mut target: i32 = 0_i32;
            (unsafe {
                let _buf: *mut ::libc::c_void = ((&mut target as *mut i32) as *mut ::libc::c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                Straw::Get(&raw mut straw, _buf, _size)
            });
            (unsafe {
                let mut _v: *mut TriggerClass = (unsafe { As_Trigger_81(target) });
                DynamicVectorClass_TriggerClass_ptr_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_52)),
                    &mut _v,
                )
            });
        }
        index.postfix_inc();
    }
    {
        let mut h: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (unsafe {
                    let _buf: *mut ::libc::c_void =
                        ((&mut count as *mut i32) as *mut ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                    Straw::Get(&raw mut straw, _buf, _size)
                });
                (unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::Clear(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_53))
                            [(h) as usize],
                    )
                });
                index = 0;
                'loop_: while ((index) < (count)) {
                    'for_body: {
                        let mut target: i32 = 0_i32;
                        (unsafe {
                            let _buf: *mut ::libc::c_void =
                                ((&mut target as *mut i32) as *mut ::libc::c_void);
                            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                            Straw::Get(&raw mut straw, _buf, _size)
                        });
                        (unsafe {
                            let mut _v: *mut TriggerClass = (unsafe { As_Trigger_81(target) });
                            DynamicVectorClass_TriggerClass_ptr_::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HouseTriggers_53,
                                ))[(h) as usize],
                                &mut _v,
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
            (unsafe {
                let _e: *mut HousesType = &mut h;
                operator_post_inc_60(_e, 0)
            });
        }
    }
    i = 0;
    'loop_: while ((i) < (3)) {
        'for_body: {
            (unsafe {
                LayerClass::Load(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).Layer
                        [(i) as usize],
                    &mut straw,
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe { Call_Back_63() });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_16))
                as *mut ScoreClass) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<ScoreClass>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    {
        let __p: *mut ScoreClass = Box::leak(Box::new(<ScoreClass>::zero_init()));
        {
            let mut __tmp_26: NoInitClass = <NoInitClass>::default();
            ScoreClass::construct_1(__p, &mut __tmp_26)
        };
        __p
    };
    (unsafe {
        BaseClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
            &mut straw,
        )
    });
    'loop_: while !((*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)).is_null()) {
        let mut cptr: *mut CarryoverClass = ((unsafe {
            CarryoverClass::Get_Next(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50))
                    .cast_const()),
            )
        }) as *mut CarryoverClass);
        (unsafe {
            CarryoverClass::Remove(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50))),
            )
        });
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)) = cptr;
    }
    let mut carry_count: i32 = 0;
    (unsafe {
        let _buf: *mut ::libc::c_void = ((&mut carry_count as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    'loop_: while (carry_count != 0) {
        let mut cptr: *mut CarryoverClass = {
            let __p: *mut CarryoverClass = Box::leak(Box::new(<CarryoverClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        assert!(!((cptr).is_null()));
        (unsafe {
            Straw::Get(
                &raw mut straw,
                (cptr as *mut ::libc::c_void),
                (::std::mem::size_of::<CarryoverClass>() as i32),
            )
        });
        {
            let __p: *mut CarryoverClass = Box::leak(Box::new(<CarryoverClass>::zero_init()));
            {
                let mut __tmp_27: NoInitClass = <NoInitClass>::default();
                CarryoverClass::construct_1(__p, &mut __tmp_27)
            };
            __p
        };
        (unsafe { CarryoverClass::Zap(&raw mut (*cptr)) });
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)) = cptr;
        } else {
            (unsafe {
                CarryoverClass::Add_Tail(
                    &raw mut (*cptr),
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50))),
                )
            });
        }
        carry_count.postfix_dec();
    }
    (unsafe { Call_Back_63() });
    (unsafe { Load_Misc_Values_82(&mut straw) });
    (unsafe {
        let _buf: *mut ::libc::c_void = ((&mut load_net as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    if (load_net != 0) {
        (unsafe { Load_MPlayer_Values_83(&mut straw) });
    }
    (unsafe { MemFileClass::Close(&raw mut file) });
    (unsafe { Decode_All_Pointers_72() });
    (unsafe {
        MapClass::Init_IO(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)))
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
            true,
        )
    });
    (unsafe { Post_Load_Game_84(load_net) });
    {
        let mut house: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                if (!(hptr).is_null()) && ((*hptr).IsActive) {
                    (unsafe { HouseClass::Init_Unit_Trackers(&raw mut (*hptr)) });
                }
            }
            (unsafe {
                let _e: *mut HousesType = &mut house;
                operator_post_inc_60(_e, 0)
            });
        }
    }
    (unsafe { Call_Back_63() });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) != (-2_i32))
        && (!(load_net != 0))
    {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).Scenario) == (1)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) = -1_i32;
        } else {
            if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class).House
                as i32)
                != (HousesType_HOUSE_USSR as i32))
                && (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class)
                    .House as i32)
                    != (HousesType_HOUSE_UKRAINE as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) = 0;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) = 1;
            }
        }
    } else {
        if (load_net != 0) {
            object_unsafe!(
                scenario_file,
                CCFileClass::construct_1(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                        .ScenarioName
                        .as_mut_ptr())
                    .cast_const()
                )
            );
            {
                let mut s: i32 = 0;
                'loop_: while ((s)
                    < (unsafe {
                        DynamicVectorClass_ScenarioDescClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                .Scenarios,
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe {
                            ScenarioDescClass::Description(
                                &raw const (*(*(unsafe {
                                    DynamicVectorClass_ScenarioDescClass_ptr_::operator_index_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_44,
                                        ))
                                        .Scenarios,
                                        s,
                                    )
                                }))
                                .cast_const()),
                            )
                        }) == (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                            .Description
                            .as_mut_ptr())
                        .cast_const()))
                        {
                            {
                                if ::std::mem::size_of::<[libc::c_char; 64]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                                            .Description
                                            .as_mut_ptr()
                                            as *const ::libc::c_void),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_44,
                                        ))
                                        .Options
                                        .ScenarioDescription
                                        .as_mut_ptr()
                                            as *mut ::libc::c_void),
                                        ::std::mem::size_of::<[libc::c_char; 64]>(),
                                    )
                                }
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                    .Options
                                    .ScenarioDescription
                                    .as_mut_ptr()
                                    as *mut ::libc::c_void)
                            };
                            {
                                if ::std::mem::size_of::<[libc::c_char; 512]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                                            .ScenarioName
                                            .as_mut_ptr()
                                            as *const ::libc::c_void),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_44,
                                        ))
                                        .ScenarioFileName
                                        .as_mut_ptr()
                                            as *mut ::libc::c_void),
                                        ::std::mem::size_of::<[libc::c_char; 512]>(),
                                    )
                                }
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                    .ScenarioFileName
                                    .as_mut_ptr()
                                    as *mut ::libc::c_void)
                            };
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                .ScenarioFileLength =
                                (unsafe { MemFileClass::Size(&raw mut scenario_file) });
                            {
                                let mut __tmp_28 = {
                                    ((unsafe {
                                        ScenarioDescClass :: Get_Digest ( &raw const ( * ( ( * ( unsafe { DynamicVectorClass_ScenarioDescClass_ptr_ :: operator_index_3 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)) . Scenarios , s , ) } ) ) ) .cast_const() ) , )
                                    })
                                        as *const ::libc::c_void)
                                };
                                if ::std::mem::size_of::<[libc::c_char; 20]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        __tmp_28,
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_44,
                                        ))
                                        .ScenarioDigest
                                        .as_mut_ptr()
                                            as *mut ::libc::c_void),
                                        ::std::mem::size_of::<[libc::c_char; 20]>(),
                                    )
                                }
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                    .ScenarioDigest
                                    .as_mut_ptr()
                                    as *mut ::libc::c_void)
                            };
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                .ScenarioIsOfficial = (unsafe {
                                ScenarioDescClass::Get_Official(
                                    &raw const (*(*(unsafe {
                                        DynamicVectorClass_ScenarioDescClass_ptr_::operator_index_3(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_44,
                                            ))
                                            .Scenarios,
                                            s,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).Scenario = s;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                .Options
                                .ScenarioIndex = s;
                            break 'loop_;
                        }
                    }
                    s.postfix_inc();
                }
            }
        }
    }
    if !(unsafe {
        Force_CD_Available_78((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)))
    }) {
        (unsafe { Prog_End_85(c"Load_Game Force_CD_Available failed".as_ptr(), true) });
        (unsafe { Emergency_Exit_79(1) });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_41)) = 0;
    if (load_net != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).LoadGame = true;
    }
    (unsafe {
        MapClass::Reload_Sidebar(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)))
    });
    object_unsafe!(ini, CCINIClass);
    let mut result: i32 = (unsafe {
        CCINIClass::Load(
            &raw mut ini,
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                CCFileClass::construct_1(
                    &raw mut __v,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                        .ScenarioName
                        .as_mut_ptr())
                    .cast_const(),
                );
                __v
            },
            true,
        )
    });
    (unsafe {
        RuleClass::General(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Recharge(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::AI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Powerups(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Land_Types(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Themes(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::IQ(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Objects(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Difficulty(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::General(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Recharge(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::AI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Powerups(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Land_Types(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Themes(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::IQ(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Objects(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Difficulty(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).TransitTheme as i32)
        == (ThemeType_THEME_NONE as i32))
    {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_49)),
                ThemeType_THEME_FIRST,
            )
        });
    } else {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_49)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).TransitTheme,
            )
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Type as i32)
        == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)).IsSmartDefense = true;
    }
    return (true);
}
pub unsafe fn Save_Misc_Values_64(file: *mut Pipe) -> bool {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut count: i32 = 0_i32;
    let mut ptr: *mut ObjectClass = std::ptr::null_mut();
    let mut x: i32 =
        ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class).House as i32);
    (unsafe {
        let _buf: *const ::libc::c_void = ((&mut x as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_37)) as *mut i32)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    i = 0;
    'loop_: while ((i) < (anon_13_COUNT as i32)) {
        'for_body: {
            let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                SelectedObjectsType::Raw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_35)),
                    i,
                )
            });
            count =
                (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) });
            (unsafe {
                let _buf: *const ::libc::c_void =
                    ((&mut count as *mut i32) as *const ::libc::c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                Pipe::Put(&raw mut (*file), _buf, _size)
            });
            j = 0;
            'loop_: while ((j) < (count)) {
                'for_body: {
                    ptr = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    }));
                    (unsafe {
                        let _buf: *const ::libc::c_void =
                            ((&mut ptr as *mut *mut ObjectClass) as *const ::libc::c_void);
                        let _size: i32 = (::std::mem::size_of::<*mut ObjectClass>() as i32);
                        Pipe::Put(&raw mut (*file), _buf, _size)
                    });
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        ChronalVortexClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_54)),
            file,
        )
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_55))
                as *mut bool) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_56)) as *mut bool)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    return (true);
}
pub unsafe fn Load_Misc_Values_82(file: *mut Straw) -> bool {
    let mut ptr: *mut ObjectClass = std::ptr::null_mut();
    let mut x: i32 = 0_i32;
    (unsafe {
        let _buf: *mut ::libc::c_void = ((&mut x as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36)) =
        (unsafe { HouseClass::As_Pointer(((x) as HousesType)) });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_37)) as *mut i32)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (anon_13_COUNT as i32)) {
            'for_body: {
                let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                    SelectedObjectsType::Raw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_35)),
                        i,
                    )
                });
                let mut count: i32 = 0_i32;
                (unsafe {
                    let _buf: *mut ::libc::c_void =
                        ((&mut count as *mut i32) as *mut ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                    Straw::Get(&raw mut (*file), _buf, _size)
                });
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (count)) {
                        'for_body: {
                            (unsafe {
                                let _buf: *mut ::libc::c_void =
                                    ((&mut ptr as *mut *mut ObjectClass) as *mut ::libc::c_void);
                                let _size: i32 = (::std::mem::size_of::<*mut ObjectClass>() as i32);
                                Straw::Get(&raw mut (*file), _buf, _size)
                            });
                            (unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::Add(
                                    &raw mut (*selection),
                                    &ptr,
                                )
                            });
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        ChronalVortexClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_54)),
            file,
        )
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_55))
                as *mut bool) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_56)) as *mut bool)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    return (true);
}
pub unsafe fn Save_MPlayer_Values_65(file: *mut Pipe) -> bool {
    (unsafe {
        SessionClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)),
            file,
        )
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_38)) as *mut u32)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_57))
                as *mut bool) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_58)) as *mut i32)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut Whom_42,
        )) as *mut HousesType) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        Pipe::Put(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_45))
                as *mut SpecialClass) as *const ::libc::c_void),
            (::std::mem::size_of::<SpecialClass>() as i32),
        )
    });
    (unsafe {
        Pipe::Put(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_46))
                as *mut GameOptionsClass) as *const ::libc::c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i32),
        )
    });
    return (true);
}
pub unsafe fn Load_MPlayer_Values_83(file: *mut Straw) -> bool {
    (unsafe {
        SessionClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)),
            file,
        )
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_38)) as *mut u32)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_57))
                as *mut bool) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_58)) as *mut i32)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut Whom_42,
        )) as *mut HousesType) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        Straw::Get(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_45))
                as *mut SpecialClass) as *mut ::libc::c_void),
            (::std::mem::size_of::<SpecialClass>() as i32),
        )
    });
    (unsafe {
        Straw::Get(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_46))
                as *mut GameOptionsClass) as *mut ::libc::c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i32),
        )
    });
    return (true);
}
pub unsafe fn Code_All_Pointers_70() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    (unsafe {
        MapClass::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_32)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34)),
        )
    });
    (unsafe {
        LogicClass::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_15)),
        )
    });
    i = 0;
    'loop_: while ((i) < (3)) {
        'for_body: {
            (unsafe {
                LayerClass::Code_Pointers(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).Layer
                        [(i) as usize],
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe {
        ScoreClass::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_16)),
        )
    });
    (unsafe {
        BaseClass::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)))
    });
    i = 0;
    'loop_: while ((i) < (anon_13_COUNT as i32)) {
        'for_body: {
            let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                SelectedObjectsType::Raw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_35)),
                    i,
                )
            });
            j = 0;
            'loop_: while ((j)
                < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) }))
            {
                'for_body: {
                    (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    })) = ((unsafe {
                        ObjectClass::As_Target(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                    &raw mut (*selection),
                                    j,
                                )
                            }))
                            .cast_const()),
                        )
                    }) as *mut ObjectClass);
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    (unsafe { DLL_Code_Pointers_86() });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18)),
        )
    });
}
pub unsafe fn Decode_All_Pointers_72() {
    (unsafe {
        MapClass::Decode_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)))
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18)),
        )
    });
    (unsafe { DLL_Decode_Pointers_87() });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_32)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34)),
        )
    });
    (unsafe {
        LogicClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_15)),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (unsafe {
                    LayerClass::Decode_Pointers(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).Layer
                            [(i) as usize],
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        ScoreClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_16)),
        )
    });
    (unsafe {
        BaseClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_42)) =
        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class).House;
    assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36)).is_null()));
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (anon_13_COUNT as i32)) {
            'for_body: {
                let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                    SelectedObjectsType::Raw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_35)),
                        index,
                    )
                });
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j)
                        < (unsafe {
                            DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection))
                        }))
                    {
                        'for_body: {
                            (*(unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                    &raw mut (*selection),
                                    j,
                                )
                            })) = (unsafe {
                                As_Object_88(
                                    ((*(unsafe {
                                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                            &raw mut (*selection),
                                            j,
                                        )
                                    })) as i32),
                                )
                            });
                            assert!(
                                !((*(unsafe {
                                    DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                        &raw mut (*selection),
                                        j,
                                    )
                                }))
                                .is_null())
                            );
                        }
                        j.postfix_inc();
                    }
                }
            }
            index.postfix_inc();
        }
    }
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).PendingObjectPtr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).PendingObject = (unsafe {
            ObjectClass::Class_Of(
                &raw const (*((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14))
                    .PendingObjectPtr)
                    .cast_const()),
            )
        });
        assert!(
            !(((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).PendingObject).is_null())
        );
        (unsafe {
            let _shape: *const i16 = (unsafe {
                ObjectTypeClass::Occupy_List(
                    &raw const (*((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14))
                        .PendingObject)
                        .cast_const()),
                    true,
                )
            });
            MapClass::Set_Cursor_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
                _shape,
            )
        });
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).PendingObject =
            std::ptr::null_mut();
        (unsafe {
            MapClass::Set_Cursor_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
                std::ptr::null(),
            )
        });
    }
}
pub unsafe fn Get_Savefile_Info_89(
    mut id: i32,
    mut buf: *mut libc::c_char,
    mut scenp: *mut u32,
    mut housep: *mut HousesType,
) -> bool {
    let mut name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut version: u32 = 0_u32;
    let mut descr_buf: [libc::c_char; 44] = [(0 as libc::c_char); 44];
    (unsafe {
        sprintf_68(
            name.as_mut_ptr(),
            c"SAVEGAME.%03d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    object_unsafe!(
        file,
        BufferIOFileClass::construct_1((name.as_mut_ptr()).cast_const())
    );
    object_unsafe!(straw, FileStraw::construct_1(&mut file));
    if ((unsafe {
        Straw::Get(
            &raw mut straw,
            (descr_buf.as_mut_ptr() as *mut ::libc::c_void),
            44,
        )
    }) != (44))
    {
        return (false);
    }
    descr_buf[((libc::strlen((descr_buf.as_mut_ptr()).cast_const())).wrapping_sub(2_usize))] =
        ('\0' as libc::c_char);
    (unsafe { strcpy_67(buf, (descr_buf.as_mut_ptr()).cast_const()) });
    if (((unsafe {
        Straw::Get(
            &raw mut straw,
            (scenp as *mut ::libc::c_void),
            (::std::mem::size_of::<u32>() as i32),
        )
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if (((unsafe {
        Straw::Get(
            &raw mut straw,
            (housep as *mut ::libc::c_void),
            (::std::mem::size_of::<HousesType>() as i32),
        )
    }) as usize)
        != (::std::mem::size_of::<HousesType>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut version as *mut u32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if ((version as usize)
        != ((((44) + (16777222)) as usize).wrapping_add(
            (((((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
                .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BaseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<CellClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<LayerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<MouseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<OverlayClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<OverlayTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<SmudgeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<SmudgeTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TeamClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TeamTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TemplateClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TemplateTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TerrainClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TerrainTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TriggerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TriggerTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<VesselClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<ScenarioClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<ChronalVortexClass>() as usize)))
                as usize),
        )))
    {
        return (false);
    }
    return (true);
}
pub unsafe fn Reconcile_Players_90() -> i32 {
    let mut i: i32 = 0_i32;
    let mut found: i32 = 0_i32;
    let mut house: HousesType = (0 as libc::c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    if ((unsafe {
        DynamicVectorClass_PlayerClass_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Players,
        )
    }) == (0))
    {
        return ((true) as i32);
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_PlayerClass_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Players,
            )
        }))
    {
        'for_body: {
            found = 0;
            house = HousesType_HOUSE_MULTI1;
            'loop_: while ((house as i32)
                < ((HousesType_HOUSE_MULTI1 as i32)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).MaxPlayers)))
            {
                'for_body: {
                    housep = (unsafe { HouseClass::As_Pointer(house) });
                    if !(!(housep).is_null()) {
                        break 'for_body;
                    }
                    if !((unsafe {
                        stricmp_0(
                            ((*(*(unsafe {
                                DynamicVectorClass_PlayerClass_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_44,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr())
                            .cast_const(),
                            ((*housep).IniName.as_mut_ptr()).cast_const(),
                        )
                    }) != 0)
                    {
                        found = 1;
                        break 'loop_;
                    }
                }
                (unsafe {
                    let _e: *mut HousesType = &mut house;
                    operator_post_inc_60(_e, 0)
                });
            }
            if !(found != 0) {
                return ((false) as i32);
            }
        }
        i.postfix_inc();
    }
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32)
        < ((HousesType_HOUSE_MULTI1 as i32)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).MaxPlayers)))
    {
        'for_body: {
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(!(housep).is_null()) {
                break 'for_body;
            }
            if !((*housep).IsHuman) {
                break 'for_body;
            }
            found = 0;
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_PlayerClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    if !((unsafe {
                        stricmp_0(
                            ((*(*(unsafe {
                                DynamicVectorClass_PlayerClass_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_44,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr())
                            .cast_const(),
                            ((*housep).IniName.as_mut_ptr()).cast_const(),
                        )
                    }) != 0)
                    {
                        found = 1;
                        (*(*(unsafe {
                            DynamicVectorClass_PlayerClass_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_44,
                                ))
                                .Players,
                                i,
                            )
                        })))
                        .Player
                        .ID = house;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
            if !(found != 0) {
                (*housep).IsHuman = false;
                (*housep).IsStarted = true;
                (*housep).IQ = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)).MaxIQ;
                (unsafe {
                    strcpy_67(
                        (*housep).IniName.as_mut_ptr(),
                        (unsafe { Text_String_91(0) }),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                    .NumPlayers
                    .postfix_dec();
            }
        }
        (unsafe {
            let _e: *mut HousesType = &mut house;
            operator_post_inc_60(_e, 0)
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).NumPlayers)
        == (unsafe {
            DynamicVectorClass_PlayerClass_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Players,
            )
        }))
    {
        return ((true) as i32);
    } else {
        return ((false) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn MPlayer_Save_Message_92() {}
impl DefaultConstructibleUnsafe for DynamicVectorClass_TriggerClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_TriggerClass_ptr_::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const NowSavingGame_61);
}
