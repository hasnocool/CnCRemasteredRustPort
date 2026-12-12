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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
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
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_GRENADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_FRAG2: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 5;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 6;
pub const AnimType_ANIM_ART_EXP1: AnimType = 7;
pub const AnimType_ANIM_COUNT: AnimType = 8;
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
pub type WeaponType = libc::c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 0;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 1;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 2;
pub const WeaponType_WEAPON_M16: WeaponType = 3;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_FLAMETHROWER: WeaponType = 5;
pub const WeaponType_WEAPON_FLAME_TONGUE: WeaponType = 6;
pub const WeaponType_WEAPON_CHEMSPRAY: WeaponType = 7;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 8;
pub const WeaponType_WEAPON_75MM: WeaponType = 9;
pub const WeaponType_WEAPON_105MM: WeaponType = 10;
pub const WeaponType_WEAPON_120MM: WeaponType = 11;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 12;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 13;
pub const WeaponType_WEAPON_MLRS: WeaponType = 14;
pub const WeaponType_WEAPON_155MM: WeaponType = 15;
pub const WeaponType_WEAPON_M60MG: WeaponType = 16;
pub const WeaponType_WEAPON_TOMAHAWK: WeaponType = 17;
pub const WeaponType_WEAPON_TOW_TWO: WeaponType = 18;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 19;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_NIKE: WeaponType = 21;
pub const WeaponType_WEAPON_HONEST_JOHN: WeaponType = 22;
pub const WeaponType_WEAPON_STEG: WeaponType = 23;
pub const WeaponType_WEAPON_TREX: WeaponType = 24;
pub const WeaponType_WEAPON_COUNT: WeaponType = 25;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_PUBLIC: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_CHIP: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_UNUSED: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_SYSTEM: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_RELAXED: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 16;
pub const MemoryFlagType_MEM_PARA: MemoryFlagType = 32;
pub const MemoryFlagType_MEM_EMS: MemoryFlagType = 64;
pub const MemoryFlagType_MEM_XMS: MemoryFlagType = 128;
pub const MemoryFlagType_MEM_X: MemoryFlagType = 32768;
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
pub type DebugTdColor = u32;
pub const DebugTdColor_DEBUGTD_RED: DebugTdColor = 8;
pub const DebugTdColor_DEBUGTD_WHITE: DebugTdColor = 15;
pub type KeyNumType = i32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_GRAVE: KeyNumType = 96;
pub const KeyNumType_KN_B: KeyNumType = 98;
pub const KeyNumType_KN_C: KeyNumType = 99;
pub const KeyNumType_KN_D: KeyNumType = 100;
pub const KeyNumType_KN_F: KeyNumType = 102;
pub const KeyNumType_KN_K: KeyNumType = 107;
pub const KeyNumType_KN_L: KeyNumType = 108;
pub const KeyNumType_KN_M: KeyNumType = 109;
pub const KeyNumType_KN_O: KeyNumType = 111;
pub const KeyNumType_KN_P: KeyNumType = 112;
pub const KeyNumType_KN_R: KeyNumType = 114;
pub const KeyNumType_KN_T: KeyNumType = 116;
pub const KeyNumType_KN_W: KeyNumType = 119;
pub const KeyNumType_KN_Z: KeyNumType = 122;
pub const KeyNumType_KN_INSERT: KeyNumType = 4141;
pub const KeyNumType_KN_DELETE: KeyNumType = 4142;
pub const KeyNumType_KN_F3: KeyNumType = 4210;
pub const KeyNumType_KN_F4: KeyNumType = 4211;
pub const KeyNumType_KN_F7: KeyNumType = 4214;
pub const KeyNumType_KN_SHIFT_BIT: KeyNumType = 256;
pub const KeyNumType_KN_CTRL_BIT: KeyNumType = 4608;
pub const KeyNumType_KN_ALT_BIT: KeyNumType = 5120;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub SightRange: i32,
    pub Primary: WeaponType,
    pub CreateResult: *mut ObjectClass,
    pub CreateCalls: i32,
    pub LastHouse: HousesType,
    pub OccupyValue: i32,
    pub OccupyCalls: i32,
}
impl TechnoTypeClass {
    pub unsafe fn Occupy_List(this: *mut Self) -> i32 {
        (*this).OccupyCalls.postfix_inc();
        return (*this).OccupyValue;
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SightRange).write(0_i32);
        (&raw mut (*this).Primary).write((0 as libc::c_char));
        (&raw mut (*this).CreateResult).write(std::ptr::null_mut());
        (&raw mut (*this).CreateCalls).write(0_i32);
        (&raw mut (*this).LastHouse).write((0 as libc::c_char));
        (&raw mut (*this).OccupyValue).write(0_i32);
        (&raw mut (*this).OccupyCalls).write(0_i32);
        (*this).SightRange = 0;
        (*this).Primary = WeaponType_WEAPON_NONE;
        (*this).CreateResult = std::ptr::null_mut();
        (*this).CreateCalls = 0;
        (*this).LastHouse = HousesType_HOUSE_NONE;
        (*this).OccupyValue = 0;
        (*this).OccupyCalls = 0;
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
pub struct ObjectClass {
    pub IsCloakable: bool,
    pub IsActive: bool,
    pub IsTechnoFlag: bool,
    pub DebugDumpCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDistance: i32,
    pub LastWarhead: WarheadType,
    pub Type: TechnoTypeClass,
    pub OwnerHouse: HousesType,
    pub Center: u32,
    pub Fire: u32,
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *mut Self) -> bool {
        return (*this).IsTechnoFlag;
    }
    pub unsafe fn Class_Of(this: *mut Self) -> *mut TechnoTypeClass {
        return &mut (*this).Type;
    }
    pub unsafe fn Center_Coord(this: *mut Self) -> u32 {
        return (*this).Center;
    }
    pub unsafe fn Fire_Coord(this: *mut Self, mut which: i32) -> u32 {
        return (*this).Fire;
    }
    pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut ObjectClass,
    ) -> ResultType {
        (*this).TakeDamageCalls.postfix_inc();
        (*this).LastDamage = (*damage);
        (*this).LastDistance = distance;
        (*this).LastWarhead = warhead;
        return ResultType_RESULT_NONE;
    }
    pub unsafe fn Debug_Dump(this: *mut Self, mut mono: *mut MonoClass) {
        (*this).DebugDumpCalls.postfix_inc();
    }
    pub unsafe fn Owner(this: *mut Self) -> HousesType {
        return (*this).OwnerHouse;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCloakable).write(false);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsTechnoFlag).write(false);
        (&raw mut (*this).DebugDumpCalls).write(0_i32);
        (&raw mut (*this).TakeDamageCalls).write(0_i32);
        (&raw mut (*this).LastDamage).write(0_i32);
        (&raw mut (*this).LastDistance).write(0_i32);
        (&raw mut (*this).LastWarhead).write((0 as libc::c_char));
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Type);
        (&raw mut (*this).OwnerHouse).write((0 as libc::c_char));
        (&raw mut (*this).Center).write(0_u32);
        (&raw mut (*this).Fire).write(0_u32);
        (*this).IsCloakable = false;
        (*this).IsActive = false;
        (*this).IsTechnoFlag = false;
        (*this).DebugDumpCalls = 0;
        (*this).TakeDamageCalls = 0;
        (*this).LastDamage = 0;
        (*this).LastDistance = 0;
        (*this).LastWarhead = WarheadType_WARHEAD_NONE;
        (*this).OwnerHouse = HousesType_HOUSE_NONE;
        (*this).Center = 0_u32;
        (*this).Fire = 0_u32;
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
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write((0 as libc::c_char));
        (*this).House = HousesType_HOUSE_NONE;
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
    pub IsRecalcNeeded: bool,
    pub NukePieces: i32,
    pub WinCalls: i32,
    pub LoseCalls: i32,
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AsPointerCalls_1)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAsPointerHouse_2)) = house;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut AsPointerResult_0));
    }
    pub unsafe fn Add_Nuke_Piece(this: *mut Self, mut piece: i32) {
        (*this).NukePieces.postfix_inc();
    }
    pub unsafe fn Flag_To_Win(this: *mut Self) -> bool {
        (*this).WinCalls.postfix_inc();
        return true;
    }
    pub unsafe fn Flag_To_Lose(this: *mut Self) -> bool {
        (*this).LoseCalls.postfix_inc();
        return true;
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).IsRecalcNeeded).write(false);
        (&raw mut (*this).NukePieces).write(0_i32);
        (&raw mut (*this).WinCalls).write(0_i32);
        (&raw mut (*this).LoseCalls).write(0_i32);
        (*this).Class = std::ptr::null_mut();
        (*this).IsRecalcNeeded = false;
        (*this).NukePieces = 0;
        (*this).WinCalls = 0;
        (*this).LoseCalls = 0;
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
impl TechnoTypeClass {
    pub unsafe fn Create_One_Of(this: *mut Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        (*this).CreateCalls.postfix_inc();
        (*this).LastHouse = if !(house).is_null() {
            (*(*house).Class).House
        } else {
            HousesType_HOUSE_NONE
        };
        return (*this).CreateResult;
    }
}
pub type MonoClass_MonoClassPageEnums = u32;
pub const MonoClass_MonoClassPageEnums_MAX_MONO_PAGES: MonoClass_MonoClassPageEnums = 16;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MonoClass {
    pub X: libc::c_char,
    pub Y: libc::c_char,
    pub Attrib: libc::c_char,
    pub Page: libc::c_char,
    pub ClearCalls: i32,
    pub CursorCalls: i32,
    pub PrintfCalls: i32,
    pub LastAttrib: i32,
    pub LastCursorX: i32,
    pub LastCursorY: i32,
    pub LastPrintfA: i32,
    pub LastPrintfB: i32,
    pub LastPrintfC: i32,
    pub LastPrintfD: i32,
}
impl MonoClass {
    pub unsafe fn Enable() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EnableCalls_5)).postfix_inc();
    }
    pub unsafe fn Disable() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DisableCalls_6)).postfix_inc();
    }
    pub unsafe fn Is_Enabled() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3));
    }
    pub unsafe fn Get_Current() -> *mut MonoClass {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_4))[(0) as usize];
    }
    pub unsafe fn Set_Default_Attribute(this: *mut Self, mut attrib: libc::c_char) {
        (*this).Attrib = attrib;
        (*this).LastAttrib = (attrib as i32);
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
    }
    pub unsafe fn Set_Cursor(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).X = (x as libc::c_char);
        (*this).Y = (y as libc::c_char);
        (*this).LastCursorX = x;
        (*this).LastCursorY = y;
        (*this).CursorCalls.postfix_inc();
    }
    pub unsafe fn Printf(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut a: i32,
        mut b: i32,
        mut c: i32,
        mut d: i32,
    ) {
        (*this).PrintfCalls.postfix_inc();
        (*this).LastPrintfA = a;
        (*this).LastPrintfB = b;
        (*this).LastPrintfC = c;
        (*this).LastPrintfD = d;
    }
}
impl DefaultConstructibleUnsafe for MonoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write((0 as libc::c_char));
        (&raw mut (*this).Y).write((0 as libc::c_char));
        (&raw mut (*this).Attrib).write((0 as libc::c_char));
        (&raw mut (*this).Page).write((0 as libc::c_char));
        (&raw mut (*this).ClearCalls).write(0_i32);
        (&raw mut (*this).CursorCalls).write(0_i32);
        (&raw mut (*this).PrintfCalls).write(0_i32);
        (&raw mut (*this).LastAttrib).write(0_i32);
        (&raw mut (*this).LastCursorX).write(0_i32);
        (&raw mut (*this).LastCursorY).write(0_i32);
        (&raw mut (*this).LastPrintfA).write(0_i32);
        (&raw mut (*this).LastPrintfB).write(0_i32);
        (&raw mut (*this).LastPrintfC).write(0_i32);
        (&raw mut (*this).LastPrintfD).write(0_i32);
        (*this).X = (0 as libc::c_char);
        (*this).Y = (0 as libc::c_char);
        (*this).Attrib = (0 as libc::c_char);
        (*this).Page = (0 as libc::c_char);
        (*this).ClearCalls = 0;
        (*this).CursorCalls = 0;
        (*this).PrintfCalls = 0;
        (*this).LastAttrib = 0;
        (*this).LastCursorX = 0;
        (*this).LastCursorY = 0;
        (*this).LastPrintfA = 0;
        (*this).LastPrintfB = 0;
        (*this).LastPrintfC = 0;
        (*this).LastPrintfD = 0;
    }
}
impl Default for MonoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MonoClass = <MonoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LogicClass {
    pub DebugDumpCalls: i32,
}
impl LogicClass {
    pub unsafe fn Debug_Dump(this: *mut Self, mut mono: *mut MonoClass) {
        (*this).DebugDumpCalls.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for LogicClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DebugDumpCalls).write(0_i32);
        (*this).DebugDumpCalls = 0;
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
pub struct GraphicBufferClass {
    pub DrawLineCalls: i32,
    pub LastX: i32,
    pub LastY: i32,
    pub LastX1: i32,
    pub LastY1: i32,
    pub LastColor: i32,
}
impl GraphicBufferClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut x1: i32,
        mut y1: i32,
        mut color: i32,
    ) {
        (*this).DrawLineCalls.postfix_inc();
        (*this).LastX = x;
        (*this).LastY = y;
        (*this).LastX1 = x1;
        (*this).LastY1 = y1;
        (*this).LastColor = color;
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DrawLineCalls).write(0_i32);
        (&raw mut (*this).LastX).write(0_i32);
        (&raw mut (*this).LastY).write(0_i32);
        (&raw mut (*this).LastX1).write(0_i32);
        (&raw mut (*this).LastY1).write(0_i32);
        (&raw mut (*this).LastColor).write(0_i32);
        (*this).DrawLineCalls = 0;
        (*this).LastX = 0;
        (*this).LastY = 0;
        (*this).LastX1 = 0;
        (*this).LastY1 = 0;
        (*this).LastColor = 0;
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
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
pub struct AircraftClass {
    pub Type: AircraftType,
    pub House: HousesType,
    pub Altitude: i32,
    pub UnlimboCalls: i32,
    pub LastUnlimboCoord: u32,
    pub LastUnlimboDir: DirType,
}
impl AircraftClass {
    pub unsafe fn construct(this: *mut Self, mut classid: AircraftType, mut house: HousesType) {
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).House).write((0 as libc::c_char));
        (&raw mut (*this).Altitude).write(0_i32);
        (&raw mut (*this).UnlimboCalls).write(0_i32);
        (&raw mut (*this).LastUnlimboCoord).write(0_u32);
        (&raw mut (*this).LastUnlimboDir).write(0_u8);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubAircraftConstructCalls_7))
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubLastAircraftType_8)) = classid;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubLastAircraftHouse_9)) = house;
        (*this).Type = classid;
        (*this).House = house;
        (*this).Altitude = 0;
        (*this).UnlimboCalls = 0;
        (*this).LastUnlimboCoord = 0_u32;
        (*this).LastUnlimboDir = DirType_DIR_N;
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut facing: DirType) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubAircraftUnlimboCalls_10)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubLastUnlimboCoord_11)) = coord;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubLastUnlimboDir_12)) = facing;
        (*this).UnlimboCalls.postfix_inc();
        (*this).LastUnlimboCoord = coord;
        (*this).LastUnlimboDir = facing;
        return true;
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
pub struct AnimClass {
    pub Anim: AnimType,
    pub Coord: u32,
}
impl AnimClass {
    pub unsafe fn construct(this: *mut Self, mut animnum: AnimType, mut coord: u32) {
        (&raw mut (*this).Anim).write((0 as libc::c_char));
        (&raw mut (*this).Coord).write(0_u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubAnimCalls_13)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubLastAnim_14)) = animnum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubLastAnimCoord_15)) = coord;
        (*this).Anim = animnum;
        (*this).Coord = coord;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub UpdateBuildablesCalls: i32,
}
impl BuildingClass {
    pub unsafe fn Update_Buildables(this: *mut Self) {
        (*this).UpdateBuildablesCalls.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).UpdateBuildablesCalls).write(0_i32);
        (*this).UpdateBuildablesCalls = 0;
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
pub struct TeamClass {
    pub Dummy: i32,
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Dummy).write(0_i32);
        (*this).Dummy = 0;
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
pub struct BuildingHeapClass {
    pub Items: [*mut BuildingClass; 64],
    pub ItemCount: i32,
}
impl BuildingHeapClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        if ((index) >= (0)) && ((index) < ((*this).ItemCount)) {
            return (*this).Items[(index) as usize];
        }
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for BuildingHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ItemCount).write(0_i32);
        (*this).ItemCount = 0;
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
pub struct TeamHeapClass {
    pub Items: [*mut TeamClass; 64],
    pub ItemCount: i32,
}
impl TeamHeapClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut TeamClass {
        if ((index) >= (0)) && ((index) < ((*this).ItemCount)) {
            return (*this).Items[(index) as usize];
        }
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for TeamHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ItemCount).write(0_i32);
        (*this).ItemCount = 0;
    }
}
impl Default for TeamHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeapClass = <TeamHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SelectedObjectsClass {
    pub Items: [*mut ObjectClass; 16],
    pub ItemCount: i32,
}
impl SelectedObjectsClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for SelectedObjectsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).ItemCount).write(0_i32);
        (*this).ItemCount = 0;
    }
}
impl Default for SelectedObjectsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsClass = <SelectedObjectsClass>::zero_init();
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
    pub PendingObject: *mut TechnoTypeClass,
    pub PendingHouse: HousesType,
    pub PendingObjectPtr: *mut ObjectClass,
    pub RecalcCalls: i32,
    pub RedrawCalls: i32,
    pub LastRedrawArg: bool,
    pub CursorPosCalls: i32,
    pub CursorShapeCalls: i32,
    pub LastCursorShape: i32,
    pub PixelCoord: u32,
    pub CoordPixelResult: bool,
    pub PixelCalls: i32,
    pub CoordPixelCalls: i32,
}
impl MapClass {
    pub unsafe fn Pixel_To_Coord(this: *mut Self, mut x: i32, mut y: i32) -> u32 {
        (*this).PixelCalls.postfix_inc();
        return (*this).PixelCoord;
    }
    pub unsafe fn Coord_To_Pixel(
        this: *mut Self,
        mut coord: u32,
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        (*this).CoordPixelCalls.postfix_inc();
        (*x) = (((coord) & (65535_u32)) as i32);
        (*y) = ((((coord) >> (16)) & (65535_u32)) as i32);
        return (*this).CoordPixelResult;
    }
    pub unsafe fn Recalc(this: *mut Self) {
        (*this).RecalcCalls.postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*this).RedrawCalls.postfix_inc();
        (*this).LastRedrawArg = redraw;
    }
    pub unsafe fn Set_Cursor_Pos(this: *mut Self) {
        (*this).CursorPosCalls.postfix_inc();
    }
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: i32) {
        (*this).CursorShapeCalls.postfix_inc();
        (*this).LastCursorShape = shape;
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
        (&raw mut (*this).PendingObject).write(std::ptr::null_mut());
        (&raw mut (*this).PendingHouse).write((0 as libc::c_char));
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).RecalcCalls).write(0_i32);
        (&raw mut (*this).RedrawCalls).write(0_i32);
        (&raw mut (*this).LastRedrawArg).write(false);
        (&raw mut (*this).CursorPosCalls).write(0_i32);
        (&raw mut (*this).CursorShapeCalls).write(0_i32);
        (&raw mut (*this).LastCursorShape).write(0_i32);
        (&raw mut (*this).PixelCoord).write(0_u32);
        (&raw mut (*this).CoordPixelResult).write(false);
        (&raw mut (*this).PixelCalls).write(0_i32);
        (&raw mut (*this).CoordPixelCalls).write(0_i32);
        (*this).MapCellX = 0;
        (*this).MapCellY = 0;
        (*this).MapCellWidth = 0;
        (*this).MapCellHeight = 0;
        (*this).PendingObject = std::ptr::null_mut();
        (*this).PendingHouse = HousesType_HOUSE_NONE;
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).RecalcCalls = 0;
        (*this).RedrawCalls = 0;
        (*this).LastRedrawArg = false;
        (*this).CursorPosCalls = 0;
        (*this).CursorShapeCalls = 0;
        (*this).LastCursorShape = 0;
        (*this).PixelCoord = 0_u32;
        (*this).CoordPixelResult = true;
        (*this).PixelCalls = 0;
        (*this).CoordPixelCalls = 0;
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Keyboard {}
impl Keyboard {
    pub unsafe fn Clear() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ClearCalls_16)).postfix_inc();
    }
    pub unsafe fn Check() -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CheckCalls_17)).postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CheckResult_19));
    }
    pub unsafe fn Get() -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GetCalls_18)).postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut GetResult_20));
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(BaseTimerEnum, construct, value)]
pub struct CountDownTimerClass {
    pub Remaining: i32,
    pub SetCalls: i32,
    pub TimerKind: BaseTimerEnum,
}
impl CountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum) {
        (&raw mut (*this).Remaining).write(0_i32);
        (&raw mut (*this).SetCalls).write(0_i32);
        (&raw mut (*this).TimerKind).write(0_u32);
        (*this).Remaining = 0;
        (*this).SetCalls = 0;
        (*this).TimerKind = timer;
    }
    pub unsafe fn Time(this: *mut Self) -> i32 {
        return (*this).Remaining;
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Remaining = set;
        (*this).SetCalls.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for CountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CountDownTimerClass::construct(this, BaseTimerEnum_BT_SYSTEM);
        }
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
                CountDownTimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WeaponTypeClass {
    pub Range: i32,
}
impl DefaultConstructibleUnsafe for WeaponTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Range).write(0_i32);
        (*this).Range = 0;
    }
}
impl Default for WeaponTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WeaponTypeClass = <WeaponTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Get_Mouse_X_33() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMouseX_21));
}
pub unsafe fn Get_Mouse_Y_34() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMouseY_22));
}
pub unsafe fn Sound_Callback_35() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSoundCalls_23)).postfix_inc();
}
pub unsafe fn GDI_Ending_36() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubGdiEndingCalls_28)).postfix_inc();
}
pub unsafe fn Heap_Size_37(mut flag: MemoryFlagType) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHeapSize_29));
}
pub unsafe fn Ram_Free_38(mut flag: MemoryFlagType) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRamFree_30));
}
pub unsafe fn Total_Ram_Free_39(mut flag: MemoryFlagType) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTotalRamFree_31));
}
pub unsafe fn Coord_Move_40(mut start: u32, mut facing: DirType, mut distance: u16) -> u32 {
    return ((start).wrapping_add(((facing as u32) << (16)))).wrapping_add((distance as u32));
}
pub unsafe fn Set_Logic_Page_63(page: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_60)) = (page);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSetLogicPageCalls_32)).postfix_inc();
}
pub unsafe fn Explosion_Damage_64(
    mut coord: u32,
    mut strength: u32,
    mut source: *mut ObjectClass,
    mut warhead: WarheadType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubExplosionCalls_24)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubExplosionCoord_26)) = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubExplosionStrength_25)) = strength;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubExplosionWarhead_27)) = warhead;
}
pub static mut Debug_Flag_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Cheat_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Find_Path_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Icon_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Unshroud_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Instant_Build_46: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScreenRecording_47: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut NetMonoMode_48: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut NewMonoMode_49: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MonoPage_50: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MonoArray_51: std::cell::LazyCell<[MonoClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: MonoClass = <MonoClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut ScenarioInit_52: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerPtr_53: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_54: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut CurrentObject_55: std::cell::LazyCell<SelectedObjectsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedObjectsClass = <SelectedObjectsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Buildings_56: std::cell::LazyCell<BuildingHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingHeapClass = <BuildingHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Teams_57: std::cell::LazyCell<TeamHeapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: TeamHeapClass = <TeamHeapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Logic_58: std::cell::LazyCell<LogicClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: LogicClass = <LogicClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut SeenBuff_59: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPage_60: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GameToPlay_61: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| unsafe { GameType_GAME_NORMAL });
pub static mut Weapons_62: std::cell::LazyCell<[WeaponTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 25, _>(|_| {
            let mut __v: WeaponTypeClass = <WeaponTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut StubMouseX_21: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubMouseY_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubSoundCalls_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubExplosionCalls_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubExplosionStrength_25: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut StubExplosionCoord_26: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut StubExplosionWarhead_27: std::cell::LazyCell<WarheadType> =
    std::cell::LazyCell::new(|| unsafe { WarheadType_WARHEAD_NONE });
pub static mut StubGdiEndingCalls_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubHeapSize_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubRamFree_30: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubTotalRamFree_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubSetLogicPageCalls_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubAircraftConstructCalls_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubLastAircraftType_8: std::cell::LazyCell<AircraftType> =
    std::cell::LazyCell::new(|| unsafe { AircraftType_AIRCRAFT_NONE });
pub static mut StubLastAircraftHouse_9: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
pub static mut StubAircraftUnlimboCalls_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubLastUnlimboCoord_11: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut StubLastUnlimboDir_12: std::cell::LazyCell<DirType> =
    std::cell::LazyCell::new(|| unsafe { DirType_DIR_N });
pub static mut StubAnimCalls_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubLastAnim_14: std::cell::LazyCell<AnimType> =
    std::cell::LazyCell::new(|| unsafe { AnimType_ANIM_NONE });
pub static mut StubLastAnimCoord_15: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Enabled_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PageUsage_4: std::cell::LazyCell<[*mut MonoClass; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut EnableCalls_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DisableCalls_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AsPointerResult_0: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut AsPointerCalls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastAsPointerHouse_2: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
pub static mut ClearCalls_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CheckCalls_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GetCalls_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CheckResult_19: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GetResult_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn Debug_Key_65(mut input: u32) {
    if (!(input != 0)) || (((input) & (KeyNumType_KN_BUTTON as u32)) != 0) {
        return;
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_41)) {
        'switch: {
            match { input } {
                __v if __v == (KeyNumType_KN_L as u32) => {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut NetMonoMode_48)) != 0) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut NetMonoMode_48)) = 0;
                    } else {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut NetMonoMode_48)) = 1;
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewMonoMode_49)) = 1;
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_K as i32) | (KeyNumType_KN_CTRL_BIT as i32)) as u32) =>
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenRecording_47)) = true;
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_K as u32) => {
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_P as u32) => {
                    (unsafe { Keyboard::Clear() });
                    'loop_: while !((unsafe { Keyboard::Check() }) != 0) {
                        (unsafe { Self_Regulate_70() });
                        (unsafe { Sound_Callback_35() });
                    }
                    (unsafe { Keyboard::Clear() });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_O as u32) => {
                    {
                        let mut air: *mut AircraftClass = {
                            let __p: *mut AircraftClass =
                                Box::leak(Box::new(<AircraftClass>::zero_init()));
                            AircraftClass::construct(
                                __p,
                                AircraftType_AIRCRAFT_ORCA,
                                (*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_53,
                                )))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !(air).is_null() {
                            (*air).Altitude = 0;
                            (unsafe {
                                AircraftClass::Unlimbo(
                                    &raw mut (*air),
                                    (unsafe {
                                        MapClass::Pixel_To_Coord(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_54,
                                            )),
                                            (unsafe { Get_Mouse_X_33() }),
                                            (unsafe { Get_Mouse_Y_34() }),
                                        )
                                    }),
                                    DirType_DIR_N,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_B as i32) | (KeyNumType_KN_ALT_BIT as i32)) as u32) =>
                {
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Instant_Build_46)) =
                            (((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Debug_Instant_Build_46,
                            )) as i32)
                                ^ 1)
                                != 0;
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_B as u32) => {
                    {
                        let mut air: *mut AircraftClass = {
                            let __p: *mut AircraftClass =
                                Box::leak(Box::new(<AircraftClass>::zero_init()));
                            AircraftClass::construct(
                                __p,
                                AircraftType_AIRCRAFT_HELICOPTER,
                                (*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_53,
                                )))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !(air).is_null() {
                            (*air).Altitude = 0;
                            (unsafe {
                                AircraftClass::Unlimbo(
                                    &raw mut (*air),
                                    (unsafe {
                                        MapClass::Pixel_To_Coord(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_54,
                                            )),
                                            (unsafe { Get_Mouse_X_33() }),
                                            (unsafe { Get_Mouse_Y_34() }),
                                        )
                                    }),
                                    DirType_DIR_N,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_T as u32) => {
                    {
                        let mut air: *mut AircraftClass = {
                            let __p: *mut AircraftClass =
                                Box::leak(Box::new(<AircraftClass>::zero_init()));
                            AircraftClass::construct(
                                __p,
                                AircraftType_AIRCRAFT_TRANSPORT,
                                (*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_53,
                                )))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !(air).is_null() {
                            (*air).Altitude = 0;
                            (unsafe {
                                AircraftClass::Unlimbo(
                                    &raw mut (*air),
                                    (unsafe {
                                        MapClass::Pixel_To_Coord(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_54,
                                            )),
                                            (unsafe { Get_Mouse_X_33() }),
                                            (unsafe { Get_Mouse_Y_34() }),
                                        )
                                    }),
                                    DirType_DIR_N,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_GRAVE as u32) => {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct(
                            __p,
                            AnimType_ANIM_ART_EXP1,
                            (unsafe {
                                MapClass::Pixel_To_Coord(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_54,
                                    )),
                                    (unsafe { Get_Mouse_X_33() }),
                                    (unsafe { Get_Mouse_Y_34() }),
                                )
                            }),
                        );
                        __p
                    };
                    (unsafe {
                        Explosion_Damage_64(
                            (unsafe {
                                MapClass::Pixel_To_Coord(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_54,
                                    )),
                                    (unsafe { Get_Mouse_X_33() }),
                                    (unsafe { Get_Mouse_Y_34() }),
                                )
                            }),
                            250_u32,
                            std::ptr::null_mut(),
                            WarheadType_WARHEAD_HE,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_Z as u32) => {
                    (unsafe { GDI_Ending_36() });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_C as u32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Cheat_42)) =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Cheat_42)) as i32)
                            == (false as i32));
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_53)))
                        .IsRecalcNeeded = true;
                    (unsafe {
                        HouseClass::Add_Nuke_Piece(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_53,
                            ))),
                            -1_i32,
                        )
                    });
                    (unsafe {
                        HouseClass::Add_Nuke_Piece(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_53,
                            ))),
                            -1_i32,
                        )
                    });
                    (unsafe {
                        HouseClass::Add_Nuke_Piece(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_53,
                            ))),
                            -1_i32,
                        )
                    });
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_52)) != 0) {
                        (unsafe {
                            MapClass::Recalc(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)),
                            )
                        });
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    BuildingHeapClass::Count(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Buildings_56,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    (unsafe {
                                        BuildingClass::Update_Buildables(
                                            &raw mut (*(unsafe {
                                                BuildingHeapClass::Ptr(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Buildings_56,
                                                    )),
                                                    index,
                                                )
                                            })),
                                        )
                                    });
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_Z as i32) | (KeyNumType_KN_ALT_BIT as i32)) as u32) =>
                {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut map_x_66)) == (-1_i32)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut map_x_66)) =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellX;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut map_y_67)) =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellY;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut map_width_68)) =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellWidth;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut map_height_69)) =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellHeight;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellX = 1;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellY = 1;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellWidth = 62;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellHeight = 62;
                    } else {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellX =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut map_x_66));
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellY =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut map_y_67));
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellWidth =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut map_width_68));
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).MapCellHeight =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut map_height_69));
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut map_x_66)) = -1_i32;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut map_y_67)) = -1_i32;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut map_width_68)) = -1_i32;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut map_height_69)) = -1_i32;
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_R as u32) => {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_55,
                            )),
                        )
                    }) != 0)
                    {
                        (*((unsafe {
                            SelectedObjectsClass::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_55,
                                )),
                                0,
                            )
                        }) as *mut ObjectClass))
                            .IsCloakable = true;
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_M as u32) => {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_41)) {
                        if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
                            (unsafe { MonoClass::Disable() });
                        } else {
                            (unsafe { MonoClass::Enable() });
                        }
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_W as i32) | (KeyNumType_KN_ALT_BIT as i32)) as u32) =>
                {
                    (unsafe {
                        HouseClass::Flag_To_Win(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_53,
                            ))),
                        )
                    });
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_L as i32) | (KeyNumType_KN_ALT_BIT as i32)) as u32) =>
                {
                    (unsafe {
                        HouseClass::Flag_To_Lose(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_53,
                            ))),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_F as u32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Find_Path_43)) =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Find_Path_43))
                            as i32)
                            ^ 1)
                            != 0;
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_DELETE as u32) => {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_55,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            MapClass::Recalc(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)),
                            )
                        });
                        {
                            let __p = (unsafe {
                                SelectedObjectsClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_55,
                                    )),
                                    0,
                                )
                            });
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_D as u32) => {
                    if !(unsafe {
                        TeamHeapClass::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_57)),
                            0,
                        )
                    })
                    .is_null()
                    {
                        {
                            let __p = (unsafe {
                                TeamHeapClass::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Teams_57,
                                    )),
                                    0,
                                )
                            });
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_DELETE as i32) | (KeyNumType_KN_SHIFT_BIT as i32))
                        as u32) =>
                {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_55,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            MapClass::Recalc(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)),
                            )
                        });
                        let mut damage: i32 = 50;
                        (unsafe {
                            ObjectClass::Take_Damage(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_55,
                                        )),
                                        0,
                                    )
                                })),
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_SA,
                                std::ptr::null_mut(),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_INSERT as u32) => {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_55,
                            )),
                        )
                    }) != 0)
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).PendingObject = (unsafe {
                            ObjectClass::Class_Of(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_55,
                                        )),
                                        0,
                                    )
                                })),
                            )
                        });
                        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).PendingObject)
                            .is_null()
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)).PendingHouse =
                                (unsafe {
                                    ObjectClass::Owner(
                                        &raw mut (*(unsafe {
                                            SelectedObjectsClass::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_55,
                                                )),
                                                0,
                                            )
                                        })),
                                    )
                                });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54))
                                .PendingObjectPtr = (unsafe {
                                let _house: *mut HouseClass = (unsafe {
                                    HouseClass::As_Pointer(
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54))
                                            .PendingHouse,
                                    )
                                });
                                TechnoTypeClass::Create_One_Of(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_54,
                                    ))
                                    .PendingObject),
                                    _house,
                                )
                            });
                            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54))
                                .PendingObjectPtr)
                                .is_null()
                            {
                                (unsafe {
                                    MapClass::Set_Cursor_Pos(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_54,
                                        )),
                                    )
                                });
                                (unsafe {
                                    let _shape: i32 = (unsafe {
                                        TechnoTypeClass::Occupy_List(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_54,
                                            ))
                                            .PendingObject),
                                        )
                                    });
                                    MapClass::Set_Cursor_Shape(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_54,
                                        )),
                                        _shape,
                                    )
                                });
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_F3 as u32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Icon_44)) =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Icon_44)) as i32)
                            == (false as i32));
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)),
                            true,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_F4 as u32) => {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_61)) as i32)
                        == (GameType_GAME_NORMAL as i32))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_45)) =
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_45))
                                as i32)
                                == (false as i32));
                        (unsafe {
                            MapClass::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)),
                                true,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_F7 as u32) => {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_55,
                            )),
                        )
                    }) != 0)
                        && (unsafe {
                            ObjectClass::Is_Techno(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_55,
                                        )),
                                        0,
                                    )
                                })),
                            )
                        })
                    {
                        let ttype: *const TechnoTypeClass = (unsafe {
                            ObjectClass::Class_Of(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_55,
                                        )),
                                        0,
                                    )
                                })),
                            )
                        })
                        .cast_const();
                        let mut sight: i32 = (((*ttype).SightRange) << (8));
                        let mut weapon: i32 = 0;
                        if (((*ttype).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
                            weapon = (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_62))
                                [((*ttype).Primary) as usize]
                                .Range;
                        }
                        (unsafe {
                            Set_Logic_Page_63(
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_59)),
                            )
                        });
                        let mut center: u32 = (unsafe {
                            ObjectClass::Center_Coord(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_55,
                                        )),
                                        0,
                                    )
                                })),
                            )
                        });
                        let mut center2: u32 = (unsafe {
                            ObjectClass::Fire_Coord(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_55,
                                        )),
                                        0,
                                    )
                                })),
                                0,
                            )
                        });
                        {
                            let mut r: i32 = 0;
                            'loop_: while ((r) < (255)) {
                                'for_body: {
                                    let mut x: i32 = 0_i32;
                                    let mut y: i32 = 0_i32;
                                    let mut x1: i32 = 0_i32;
                                    let mut y1: i32 = 0_i32;
                                    let mut r1: DirType = ((r) as DirType);
                                    let mut r2: DirType = ((((r) + (10)) & (255)) as DirType);
                                    if (unsafe {
                                        MapClass::Coord_To_Pixel(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_54,
                                            )),
                                            (unsafe { Coord_Move_40(center, r1, (sight as u16)) }),
                                            &mut x,
                                            &mut y,
                                        )
                                    }) {
                                        (unsafe {
                                            MapClass::Coord_To_Pixel(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_54,
                                                )),
                                                (unsafe {
                                                    Coord_Move_40(center, r2, (sight as u16))
                                                }),
                                                &mut x1,
                                                &mut y1,
                                            )
                                        });
                                        (unsafe {
                                            GraphicBufferClass::Draw_Line(
                                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut LogicPage_60,
                                                ))),
                                                x,
                                                ((y) + (8)),
                                                x1,
                                                ((y1) + (8)),
                                                (DebugTdColor_DEBUGTD_WHITE as i32),
                                            )
                                        });
                                    }
                                    if (unsafe {
                                        MapClass::Coord_To_Pixel(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_54,
                                            )),
                                            (unsafe {
                                                Coord_Move_40(center2, r1, (weapon as u16))
                                            }),
                                            &mut x,
                                            &mut y,
                                        )
                                    }) {
                                        (unsafe {
                                            MapClass::Coord_To_Pixel(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_54,
                                                )),
                                                (unsafe {
                                                    Coord_Move_40(center2, r2, (weapon as u16))
                                                }),
                                                &mut x1,
                                                &mut y1,
                                            )
                                        });
                                        (unsafe {
                                            GraphicBufferClass::Draw_Line(
                                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut LogicPage_60,
                                                ))),
                                                x,
                                                ((y) + (8)),
                                                x1,
                                                ((y1) + (8)),
                                                (DebugTdColor_DEBUGTD_RED as i32),
                                            )
                                        });
                                    }
                                }
                                r += 10;
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_F4 as i32) | (KeyNumType_KN_CTRL_BIT as i32)) as u32) =>
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_45)) =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_45))
                            as i32)
                            == (false as i32));
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_54)),
                            true,
                        )
                    });
                    break 'switch;
                }
                _ => {}
            }
        };
    }
}
static mut map_x_66: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { -1_i32 });
static mut map_y_67: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { -1_i32 });
static mut map_width_68: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { -1_i32 });
static mut map_height_69: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub unsafe fn Self_Regulate_70() {
    if !((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DebugTimer_71)),
        )
    }) != 0)
    {
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DebugTimer_71)),
                60,
            )
        });
        if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
            let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
            (unsafe { MonoClass::Set_Default_Attribute(&raw mut (*mono), (2 as libc::c_char)) });
            'switch: {
                match { (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoPage_50)) } {
                    __v if __v == 0 => {
                        mono = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoArray_51))
                            [(0) as usize] as *mut MonoClass);
                        (unsafe { MonoClass::Clear(&raw mut (*mono)) });
                        if ((unsafe {
                            SelectedObjectsClass::Count(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_55,
                                )),
                            )
                        }) != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _lastobject_72)) = (unsafe {
                                SelectedObjectsClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_55,
                                    )),
                                    0,
                                )
                            });
                        }
                        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut _lastobject_72))
                            .is_null())
                            && (!((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _lastobject_72,
                            )))
                            .IsActive))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _lastobject_72)) =
                                std::ptr::null_mut();
                        }
                        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut _lastobject_72))
                            .is_null()
                        {
                            (unsafe {
                                ObjectClass::Debug_Dump(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut _lastobject_72,
                                    ))),
                                    mono,
                                )
                            });
                        }
                        (unsafe {
                            LogicClass::Debug_Dump(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_58)),
                                mono,
                            )
                        });
                        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 20) });
                        (unsafe {
                            let _b: i32 = (unsafe { Ram_Free_38(MemoryFlagType_MEM_NORMAL) });
                            let _c: i32 = (unsafe { Total_Ram_Free_39(MemoryFlagType_MEM_NORMAL) });
                            let _d: i32 =
                                ((unsafe { Total_Ram_Free_39(MemoryFlagType_MEM_NORMAL) })
                                    - (unsafe { Ram_Free_38(MemoryFlagType_MEM_NORMAL) }));
                            MonoClass :: Printf ( &raw mut ( * mono ) , c"Heap size:%10ld \rLargest:  %10ld \rTtl Free: %10ld \rFrag:     %10ld \r" .as_ptr() , ( unsafe { Heap_Size_37 ( MemoryFlagType_MEM_NORMAL , ) } ) , _b , _c , _d , )
                        });
                        (*(unsafe { MonoClass::Get_Current() })) = (*mono);
                        break 'switch;
                    }
                    _ => {}
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoArray_51))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut MonoPage_50)) as usize] = (*mono);
        }
    }
}
static mut DebugTimer_71: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            CountDownTimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM);
            __v
        }
    });
static mut _lastobject_72: std::cell::LazyCell<*mut ObjectClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Debug_Flag_41);
    std::cell::LazyCell::force(&*&raw const Debug_Cheat_42);
    std::cell::LazyCell::force(&*&raw const Debug_Find_Path_43);
    std::cell::LazyCell::force(&*&raw const Debug_Icon_44);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_45);
    std::cell::LazyCell::force(&*&raw const Debug_Instant_Build_46);
    std::cell::LazyCell::force(&*&raw const ScreenRecording_47);
    std::cell::LazyCell::force(&*&raw const NetMonoMode_48);
    std::cell::LazyCell::force(&*&raw const NewMonoMode_49);
    std::cell::LazyCell::force(&*&raw const MonoPage_50);
    std::cell::LazyCell::force(&*&raw const MonoArray_51);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_52);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_53);
    std::cell::LazyCell::force(&*&raw const Map_54);
    std::cell::LazyCell::force(&*&raw const CurrentObject_55);
    std::cell::LazyCell::force(&*&raw const Buildings_56);
    std::cell::LazyCell::force(&*&raw const Teams_57);
    std::cell::LazyCell::force(&*&raw const Logic_58);
    std::cell::LazyCell::force(&*&raw const SeenBuff_59);
    std::cell::LazyCell::force(&*&raw const LogicPage_60);
    std::cell::LazyCell::force(&*&raw const GameToPlay_61);
    std::cell::LazyCell::force(&*&raw const Weapons_62);
    std::cell::LazyCell::force(&*&raw const StubMouseX_21);
    std::cell::LazyCell::force(&*&raw const StubMouseY_22);
    std::cell::LazyCell::force(&*&raw const StubSoundCalls_23);
    std::cell::LazyCell::force(&*&raw const StubExplosionCalls_24);
    std::cell::LazyCell::force(&*&raw const StubExplosionStrength_25);
    std::cell::LazyCell::force(&*&raw const StubExplosionCoord_26);
    std::cell::LazyCell::force(&*&raw const StubExplosionWarhead_27);
    std::cell::LazyCell::force(&*&raw const StubGdiEndingCalls_28);
    std::cell::LazyCell::force(&*&raw const StubHeapSize_29);
    std::cell::LazyCell::force(&*&raw const StubRamFree_30);
    std::cell::LazyCell::force(&*&raw const StubTotalRamFree_31);
    std::cell::LazyCell::force(&*&raw const StubSetLogicPageCalls_32);
    std::cell::LazyCell::force(&*&raw const StubAircraftConstructCalls_7);
    std::cell::LazyCell::force(&*&raw const StubLastAircraftType_8);
    std::cell::LazyCell::force(&*&raw const StubLastAircraftHouse_9);
    std::cell::LazyCell::force(&*&raw const StubAircraftUnlimboCalls_10);
    std::cell::LazyCell::force(&*&raw const StubLastUnlimboCoord_11);
    std::cell::LazyCell::force(&*&raw const StubLastUnlimboDir_12);
    std::cell::LazyCell::force(&*&raw const StubAnimCalls_13);
    std::cell::LazyCell::force(&*&raw const StubLastAnim_14);
    std::cell::LazyCell::force(&*&raw const StubLastAnimCoord_15);
    std::cell::LazyCell::force(&*&raw const Enabled_3);
    std::cell::LazyCell::force(&*&raw const PageUsage_4);
    std::cell::LazyCell::force(&*&raw const EnableCalls_5);
    std::cell::LazyCell::force(&*&raw const DisableCalls_6);
    std::cell::LazyCell::force(&*&raw const AsPointerResult_0);
    std::cell::LazyCell::force(&*&raw const AsPointerCalls_1);
    std::cell::LazyCell::force(&*&raw const LastAsPointerHouse_2);
    std::cell::LazyCell::force(&*&raw const ClearCalls_16);
    std::cell::LazyCell::force(&*&raw const CheckCalls_17);
    std::cell::LazyCell::force(&*&raw const GetCalls_18);
    std::cell::LazyCell::force(&*&raw const CheckResult_19);
    std::cell::LazyCell::force(&*&raw const GetResult_20);
}
