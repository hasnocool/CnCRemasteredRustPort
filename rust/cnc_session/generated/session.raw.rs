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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_SKIRMISH: GameEnum = 5;
pub const GameEnum_GAME_TEN: GameEnum = 6;
pub const GameEnum_GAME_MPATH: GameEnum = 7;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 8;
pub type CommProtocolEnum = u32;
pub const CommProtocolEnum_COMM_PROTOCOL_SINGLE_E_COMP: CommProtocolEnum = 0;
pub const CommProtocolEnum_COMM_PROTOCOL_MULTI_E_COMP: CommProtocolEnum = 1;
pub const CommProtocolEnum_DEFAULT_COMM_PROTOCOL: CommProtocolEnum = 1;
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
pub type PlayerColorType = libc::c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
pub type DialMethodType = u32;
pub const DialMethodType_DIAL_TOUCH_TONE: DialMethodType = 0;
pub const DialMethodType_DIAL_PULSE: DialMethodType = 1;
pub const DialMethodType_DIAL_METHODS: DialMethodType = 2;
pub type CallWaitStringType = u32;
pub const CallWaitStringType_CALL_WAIT_TONE_1: CallWaitStringType = 0;
pub const CallWaitStringType_CALL_WAIT_TONE_2: CallWaitStringType = 1;
pub const CallWaitStringType_CALL_WAIT_PULSE: CallWaitStringType = 2;
pub const CallWaitStringType_CALL_WAIT_CUSTOM: CallWaitStringType = 3;
pub const CallWaitStringType_CALL_WAIT_STRINGS_NUM: CallWaitStringType = 4;
pub type ModemGameType = u32;
pub const ModemGameType_MODEM_NULL_HOST: ModemGameType = 0;
pub const ModemGameType_MODEM_NULL_JOIN: ModemGameType = 1;
pub const ModemGameType_MODEM_DIALER: ModemGameType = 2;
pub const ModemGameType_MODEM_ANSWERER: ModemGameType = 3;
pub type anon_0 = i32;
pub const anon_0_RTTI_NONE_STUB: anon_0 = -1;
pub const anon_0_RTTI_AIRCRAFT_STUB: anon_0 = 1;
pub const anon_0_RTTI_ANIM_STUB: anon_0 = 2;
pub const anon_0_RTTI_BUILDING_STUB: anon_0 = 3;
pub const anon_0_RTTI_BULLET_STUB: anon_0 = 4;
pub const anon_0_RTTI_INFANTRY_STUB: anon_0 = 5;
pub const anon_0_RTTI_UNIT_STUB: anon_0 = 6;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_8POINT_T: TextPrintType = 2;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_EFNT: TextPrintType = 9;
pub const TextPrintType_TPF_MEDIUM_COLOR: TextPrintType = 4096;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub unsafe fn operator_bitor_1(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return ((((a as u16) as i32) | ((b as u16) as i32)) as TextPrintType);
}
pub unsafe fn _strlwr_2(mut s: *mut libc::c_char) -> *mut libc::c_char {
    {
        let mut p: *mut libc::c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                (*p) = ((unsafe { tolower_3((((*p) as u8) as i32)) }) as libc::c_char);
            }
            p.postfix_inc();
        }
    }
    return s;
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
pub struct WIN32_FIND_DATA {
    pub dwFileAttributes: u32,
    pub dwReserved: u32,
    pub cFileName: [libc::c_char; 260],
    pub cAlternateFileName: [libc::c_char; 260],
}
impl Default for WIN32_FIND_DATA {
    fn default() -> Self {
        unsafe {
            WIN32_FIND_DATA {
                dwFileAttributes: 0_u32,
                dwReserved: 0_u32,
                cFileName: [(0 as libc::c_char); 260],
                cAlternateFileName: [(0 as libc::c_char); 260],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_MultiMission_ptr_ {
    Items: [*mut MultiMission; 64],
    ActiveCount: i32,
}
impl Default for DynamicVectorClass_MultiMission_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_MultiMission_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_NodeNameType_ptr_ {
    Items: [*mut NodeNameType; 64],
    ActiveCount: i32,
}
impl Default for DynamicVectorClass_NodeNameType_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_NodeNameType_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_PhoneEntryClass_ptr_ {
    Items: [*mut PhoneEntryClass; 64],
    ActiveCount: i32,
}
impl Default for DynamicVectorClass_PhoneEntryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_PhoneEntryClass_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_char_ptr_ {
    Items: [*mut libc::c_char; 64],
    ActiveCount: i32,
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_char_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {
    pub Dummy: i32,
}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Dummy).write(0);
    }
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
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
pub struct MessageListClass {}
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
pub struct SpecialClass {}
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
pub struct MPlayerScoreType {
    pub Name: [libc::c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: PlayerColorType,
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
pub struct SerialSettingsType {
    pub Port: i32,
    pub IRQ: i32,
    pub Baud: i32,
    pub DialMethod: DialMethodType,
    pub InitStringIndex: i32,
    pub CallWaitStringIndex: i32,
    pub CallWaitString: [libc::c_char; 16],
    pub Compression: bool,
    pub ErrorCorrection: bool,
    pub HardwareFlowControl: bool,
    pub ModemName: [libc::c_char; 63],
}
impl Default for SerialSettingsType {
    fn default() -> Self {
        unsafe {
            SerialSettingsType {
                Port: 0_i32,
                IRQ: 0_i32,
                Baud: 0_i32,
                DialMethod: 0_u32,
                InitStringIndex: 0_i32,
                CallWaitStringIndex: 0_i32,
                CallWaitString: [(0 as libc::c_char); 16],
                Compression: false,
                ErrorCorrection: false,
                HardwareFlowControl: false,
                ModemName: [(0 as libc::c_char); 63],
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
pub struct NodeNameType {
    pub Name: [libc::c_char; 12],
    pub Address: i32,
    pub House: i32,
    pub Color: i32,
    pub ID: i32,
    pub ProcessTime: i32,
    pub LastTime: u32,
    pub IsOpen: u8,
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
pub struct GlobalPacketType {
    pub Command: i32,
    pub Name: [libc::c_char; 12],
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
pub struct GameOptionsType {
    pub ScenarioIndex: i32,
    pub Bases: i32,
    pub Credits: i32,
    pub Tiberium: i32,
    pub Goodies: i32,
    pub Ghosts: i32,
    pub UnitCount: i32,
    pub AIPlayers: i32,
    pub ScenarioDescription: [libc::c_char; 44],
}
impl Default for GameOptionsType {
    fn default() -> Self {
        unsafe {
            GameOptionsType {
                ScenarioIndex: 0_i32,
                Bases: 0_i32,
                Credits: 0_i32,
                Tiberium: 0_i32,
                Goodies: 0_i32,
                Ghosts: 0_i32,
                UnitCount: 0_i32,
                AIPlayers: 0_i32,
                ScenarioDescription: [(0 as libc::c_char); 44],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PhoneEntryClass {
    pub Name: [libc::c_char; 64],
    pub Number: [libc::c_char; 64],
    pub Settings: SerialSettingsType,
}
impl DefaultConstructibleUnsafe for PhoneEntryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Number).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Settings).write(<SerialSettingsType>::default());
        (*this).Name[(0) as usize] = (0 as libc::c_char);
        (*this).Number[(0) as usize] = (0 as libc::c_char);
        {
            let mut __tmp_0 =
                { ((&mut (*this).Settings as *mut SerialSettingsType) as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<SerialSettingsType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl Default for PhoneEntryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PhoneEntryClass = <PhoneEntryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Idx: i32,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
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
pub struct AircraftClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl AircraftClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
    }
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).TargetVal).write(0);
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
    pub Coord: i32,
    pub TargetVal: i32,
}
impl AnimClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
    }
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).TargetVal).write(0);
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
pub struct BuildingClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl BuildingClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).TargetVal).write(0);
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
    pub Coord: i32,
    pub TargetVal: i32,
}
impl BulletClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
    }
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).TargetVal).write(0);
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
pub struct InfantryClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl InfantryClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
    }
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).TargetVal).write(0);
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
pub struct UnitClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl UnitClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
    }
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).TargetVal).write(0);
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
pub struct TrapTrackerClass_AircraftClass_ptr_ {
    pub Items: [*mut AircraftClass; 8],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for TrapTrackerClass_AircraftClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for TrapTrackerClass_AircraftClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_AircraftClass_ptr_ =
                    <TrapTrackerClass_AircraftClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TrapTrackerClass_AnimClass_ptr_ {
    pub Items: [*mut AnimClass; 8],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for TrapTrackerClass_AnimClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for TrapTrackerClass_AnimClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_AnimClass_ptr_ =
                    <TrapTrackerClass_AnimClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TrapTrackerClass_BuildingClass_ptr_ {
    pub Items: [*mut BuildingClass; 8],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for TrapTrackerClass_BuildingClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for TrapTrackerClass_BuildingClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_BuildingClass_ptr_ =
                    <TrapTrackerClass_BuildingClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TrapTrackerClass_BulletClass_ptr_ {
    pub Items: [*mut BulletClass; 8],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for TrapTrackerClass_BulletClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for TrapTrackerClass_BulletClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_BulletClass_ptr_ =
                    <TrapTrackerClass_BulletClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TrapTrackerClass_InfantryClass_ptr_ {
    pub Items: [*mut InfantryClass; 8],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for TrapTrackerClass_InfantryClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for TrapTrackerClass_InfantryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_InfantryClass_ptr_ =
                    <TrapTrackerClass_InfantryClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TrapTrackerClass_UnitClass_ptr_ {
    pub Items: [*mut UnitClass; 8],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for TrapTrackerClass_UnitClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for TrapTrackerClass_UnitClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_UnitClass_ptr_ =
                    <TrapTrackerClass_UnitClass_ptr_>::zero_init();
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
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_10 {
    pub Aircraft: *mut AircraftClass,
    pub Anim: *mut AnimClass,
    pub Building: *mut BuildingClass,
    pub Bullet: *mut BulletClass,
    pub Infantry: *mut InfantryClass,
    pub Unit: *mut UnitClass,
    pub All: *mut ::libc::c_void,
}
impl Default for anon_10 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct TrapObjectType {
    pub Ptr: anon_10,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RemapControlType {
    pub Shadow: i32,
}
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Shadow).write(0);
    }
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = <RemapControlType>::zero_init();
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
pub struct GadgetClass {}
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
pub struct GraphicPageClass {}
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
pub struct Pipe {}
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
pub struct Straw {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    pub Name: [libc::c_char; 64],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (unsafe { CCFileClass::Set_Name(this, name) });
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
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
pub struct INIClass {
    pub FileName: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for INIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 64]);
        (*this).FileName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for INIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: INIClass = <INIClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub IsHuman: bool,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsHuman).write(false);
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct MultiMission {
    ScenarioDescription: [libc::c_char; 44],
    Filename: [libc::c_char; 12],
    Digest: [libc::c_char; 32],
    IsOfficial: bool,
    IsExpansion: bool,
}
impl MultiMission {
    pub unsafe fn Description(this: *const Self) -> *const libc::c_char {
        return ((*this).ScenarioDescription).as_ptr();
    }
    pub unsafe fn Get_Filename(this: *const Self) -> *const libc::c_char {
        return ((*this).Filename).as_ptr();
    }
    pub unsafe fn Get_Digest(this: *const Self) -> *const libc::c_char {
        return ((*this).Digest).as_ptr();
    }
    pub unsafe fn Get_Official(this: *mut Self) -> bool {
        return ((*this).IsOfficial);
    }
    pub unsafe fn Get_Expansion(this: *mut Self) -> bool {
        return ((*this).IsExpansion);
    }
}
impl Default for MultiMission {
    fn default() -> Self {
        unsafe {
            MultiMission {
                ScenarioDescription: [(0 as libc::c_char); 44],
                Filename: [(0 as libc::c_char); 12],
                Digest: [(0 as libc::c_char); 32],
                IsOfficial: false,
                IsExpansion: false,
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
pub struct SessionClass {
    pub Type: GameEnum,
    pub CommProtocol: CommProtocolEnum,
    pub Options: GameOptionsType,
    pub UniqueID: u32,
    pub Handle: [libc::c_char; 12],
    pub PrefColor: PlayerColorType,
    pub ColorIdx: PlayerColorType,
    pub House: HousesType,
    pub ObiWan: i32,
    pub Solo: i32,
    pub MaxPlayers: i32,
    pub NumPlayers: i32,
    pub MaxAhead: u32,
    pub FrameSendRate: u32,
    pub DesiredFrameRate: i32,
    pub ProcessTimer: i32,
    pub ProcessTicks: i32,
    pub ProcessFrames: i32,
    pub LoadGame: i32,
    pub EmergencySave: i32,
    pub Scenarios: DynamicVectorClass_MultiMission_ptr_,
    pub ScenarioFileName: [libc::c_char; 13],
    pub ScenarioDigest: [libc::c_char; 32],
    pub ScenarioFileLength: u32,
    pub ScenarioIsOfficial: bool,
    pub ScenarioRequests: [libc::c_char; 20],
    pub RequestCount: i32,
    pub HostAddress: IPXAddressClass,
    pub Messages: MessageListClass,
    pub MessageAddress: IPXAddressClass,
    pub LastMessage: [libc::c_char; 128],
    pub WWChat: u32,
    pub Score: [MPlayerScoreType; 8],
    pub GamesPlayed: i32,
    pub NumScores: i32,
    pub Winner: i32,
    pub CurGame: i32,
    pub RecordFile: CCFileClass,
    pub Record: u32,
    pub Play: u32,
    pub Attract: u32,
    pub IsBridge: i32,
    pub BridgeNet: IPXAddressClass,
    pub NetStealth: bool,
    pub NetProtect: bool,
    pub NetOpen: bool,
    pub GameName: [libc::c_char; 12],
    pub GPacket: GlobalPacketType,
    pub GPacketlen: i32,
    pub GAddress: IPXAddressClass,
    pub GProductID: u16,
    pub MetaPacket: [libc::c_char; 528],
    pub MetaSize: i32,
    pub Games: DynamicVectorClass_NodeNameType_ptr_,
    pub Players: DynamicVectorClass_NodeNameType_ptr_,
    pub Chat: DynamicVectorClass_NodeNameType_ptr_,
    pub ModemService: u32,
    pub CurPhoneIdx: i32,
    pub SerialDefaults: SerialSettingsType,
    pub ModemType: ModemGameType,
    pub PhoneBook: DynamicVectorClass_PhoneEntryClass_ptr_,
    pub InitStrings: DynamicVectorClass_char_ptr_,
    pub TrapFrame: i32,
    pub TrapObjType: i32,
    pub TrapObject: TrapObjectType,
    pub TrapCoord: i32,
    pub TrapTarget: i32,
    pub TrapCell: *mut CellClass,
    pub TrapCheckHeap: i32,
    pub TrapPrintCRC: i32,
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
pub struct SessionStubRecord {
    pub PipePutCalls: i32,
    pub PipeLen: i32,
    pub PipeData: [u8; 2048],
    pub StrawGetCalls: i32,
    pub StrawPos: i32,
    pub StrawLen: i32,
    pub StrawData: [u8; 2048],
    pub FileWriteCalls: i32,
    pub FileWriteLen: i32,
    pub FileWriteData: [u8; 2048],
    pub FileReadCalls: i32,
    pub FileReadPos: i32,
    pub FileReadLen: i32,
    pub FileReadData: [u8; 2048],
    pub CCFileCtorCalls: i32,
    pub CCFileIsAvailableCalls: i32,
    pub LastCCFileName: [libc::c_char; 64],
    pub IniLoadCalls: i32,
    pub LastIniFile: [libc::c_char; 64],
    pub FindFirstCalls: i32,
    pub FindNextCalls: i32,
    pub LastFindPattern: [libc::c_char; 32],
    pub CounterstrikeInstalled: i32,
    pub AftermathInstalled: i32,
    pub CSInstalledCalls: i32,
    pub AMInstalledCalls: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub FillRectCalls: i32,
    pub LastFillX1: i32,
    pub LastFillY1: i32,
    pub LastFillX2: i32,
    pub LastFillY2: i32,
    pub LastFillColor: i32,
    pub ClipTextCalls: i32,
    pub LastClipX: i32,
    pub LastClipY: i32,
    pub LastClipBack: i32,
    pub LastClipFlags: i32,
    pub LastClipWidth: i32,
    pub LastClipSchemeShadow: i32,
    pub LastClipText: [libc::c_char; 128],
    pub GetColorSchemeCalls: i32,
    pub MultiMissionCtorCalls: i32,
}
impl Default for SessionStubRecord {
    fn default() -> Self {
        unsafe {
            SessionStubRecord {
                PipePutCalls: 0_i32,
                PipeLen: 0_i32,
                PipeData: [0_u8; 2048],
                StrawGetCalls: 0_i32,
                StrawPos: 0_i32,
                StrawLen: 0_i32,
                StrawData: [0_u8; 2048],
                FileWriteCalls: 0_i32,
                FileWriteLen: 0_i32,
                FileWriteData: [0_u8; 2048],
                FileReadCalls: 0_i32,
                FileReadPos: 0_i32,
                FileReadLen: 0_i32,
                FileReadData: [0_u8; 2048],
                CCFileCtorCalls: 0_i32,
                CCFileIsAvailableCalls: 0_i32,
                LastCCFileName: [(0 as libc::c_char); 64],
                IniLoadCalls: 0_i32,
                LastIniFile: [(0 as libc::c_char); 64],
                FindFirstCalls: 0_i32,
                FindNextCalls: 0_i32,
                LastFindPattern: [(0 as libc::c_char); 32],
                CounterstrikeInstalled: 0_i32,
                AftermathInstalled: 0_i32,
                CSInstalledCalls: 0_i32,
                AMInstalledCalls: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                FillRectCalls: 0_i32,
                LastFillX1: 0_i32,
                LastFillY1: 0_i32,
                LastFillX2: 0_i32,
                LastFillY2: 0_i32,
                LastFillColor: 0_i32,
                ClipTextCalls: 0_i32,
                LastClipX: 0_i32,
                LastClipY: 0_i32,
                LastClipBack: 0_i32,
                LastClipFlags: 0_i32,
                LastClipWidth: 0_i32,
                LastClipSchemeShadow: 0_i32,
                LastClipText: [(0 as libc::c_char); 128],
                GetColorSchemeCalls: 0_i32,
                MultiMissionCtorCalls: 0_i32,
            }
        }
    }
}
pub static mut record_22: std::cell::LazyCell<SessionStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <SessionStubRecord>::default() });
pub static mut HouseTable_23: std::cell::LazyCell<[HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut AircraftTable_24: std::cell::LazyCell<[AircraftClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: AircraftClass = <AircraftClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut AnimTable_25: std::cell::LazyCell<[AnimClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: AnimClass = <AnimClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut BuildingTable_26: std::cell::LazyCell<[BuildingClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BuildingClass = <BuildingClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut BulletTable_27: std::cell::LazyCell<[BulletClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BulletClass = <BulletClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut InfantryTable_28: std::cell::LazyCell<[InfantryClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: InfantryClass = <InfantryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut UnitTable_29: std::cell::LazyCell<[UnitClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: UnitClass = <UnitClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut SchemeInstance_30: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPageInstance_31: std::cell::LazyCell<GraphicPageClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicPageClass>::default() });
pub static mut PlayerPtr_13: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Session_21: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: SessionClass = <SessionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut Session_21,
                ))
            });
            __static
        }
    });
pub static mut Aircraft_4: std::cell::LazyCell<TrapTrackerClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TrapTrackerClass_AircraftClass_ptr_ =
                <TrapTrackerClass_AircraftClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Anims_5: std::cell::LazyCell<TrapTrackerClass_AnimClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TrapTrackerClass_AnimClass_ptr_ =
                <TrapTrackerClass_AnimClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Buildings_6: std::cell::LazyCell<TrapTrackerClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TrapTrackerClass_BuildingClass_ptr_ =
                <TrapTrackerClass_BuildingClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Bullets_7: std::cell::LazyCell<TrapTrackerClass_BulletClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TrapTrackerClass_BulletClass_ptr_ =
                <TrapTrackerClass_BulletClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Infantry_8: std::cell::LazyCell<TrapTrackerClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TrapTrackerClass_InfantryClass_ptr_ =
                <TrapTrackerClass_InfantryClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Units_9: std::cell::LazyCell<TrapTrackerClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TrapTrackerClass_UnitClass_ptr_ =
                <TrapTrackerClass_UnitClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ColorRemaps_11: std::cell::LazyCell<[RemapControlType; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut LogicPage_12: std::cell::LazyCell<*mut GraphicPageClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_31))
            as *mut GraphicPageClass)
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
)]
pub struct IniEntry {
    pub File: [libc::c_char; 64],
    pub Section: [libc::c_char; 32],
    pub Key: [libc::c_char; 64],
    pub Value: [libc::c_char; 128],
}
impl Default for IniEntry {
    fn default() -> Self {
        unsafe {
            IniEntry {
                File: [(0 as libc::c_char); 64],
                Section: [(0 as libc::c_char); 32],
                Key: [(0 as libc::c_char); 64],
                Value: [(0 as libc::c_char); 128],
            }
        }
    }
}
pub static mut IniTable_32: std::cell::LazyCell<[IniEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { [<IniEntry>::default(); 64] });
pub static mut IniCount_33: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
pub struct FileEntry {
    pub Name: [libc::c_char; 64],
    pub Available: i32,
}
impl Default for FileEntry {
    fn default() -> Self {
        unsafe {
            FileEntry {
                Name: [(0 as libc::c_char); 64],
                Available: 0_i32,
            }
        }
    }
}
pub static mut FileTable_34: std::cell::LazyCell<[FileEntry; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<FileEntry>::default(); 16] });
pub static mut FileCount_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
pub struct FindEntry {
    pub Pattern: [libc::c_char; 32],
    pub FileName: [libc::c_char; 260],
    pub AltName: [libc::c_char; 260],
}
impl Default for FindEntry {
    fn default() -> Self {
        unsafe {
            FindEntry {
                Pattern: [(0 as libc::c_char); 32],
                FileName: [(0 as libc::c_char); 260],
                AltName: [(0 as libc::c_char); 260],
            }
        }
    }
}
pub static mut FindTable_36: std::cell::LazyCell<[FindEntry; 32]> =
    std::cell::LazyCell::new(|| unsafe { [<FindEntry>::default(); 32] });
pub static mut FindCount_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CurFindPattern_38: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub static mut CurFindIndex_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub unsafe fn copy_str_40(mut dst: *mut libc::c_char, mut src: *const libc::c_char, mut size: i32) {
    if !(!(src).is_null()) {
        src = c"".as_ptr();
    }
    (unsafe { strncpy_41(dst, src, (((size) - (1)) as usize)) });
    (*dst.offset(((size) - (1)) as isize)) = (0 as libc::c_char);
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .GetColorSchemeCalls
            .postfix_inc();
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_30))
            as *mut RemapControlType);
    }
}
impl GraphicPageClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .FillRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastFillX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastFillY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastFillX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastFillY2 = y2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastFillColor = color;
    }
}
pub unsafe fn Conquer_Clip_Text_Print_42(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: TextPrintType,
    mut width: i32,
    mut tabs: *const i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
        .ClipTextCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastClipX = (x as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastClipY = (y as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastClipBack = (back as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastClipFlags = (flag as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastClipWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastClipSchemeShadow =
        if !(fore).is_null() {
            (*fore).Shadow
        } else {
            -1_i32
        };
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .LastClipText
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
        copy_str_40(_dst, text, _size)
    });
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut data: *const ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .PipePutCalls
            .postfix_inc();
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = size;
            if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).PipeLen) + (n))
                > (::std::mem::size_of::<[u8; 2048]>() as i32))
            {
                n = ((::std::mem::size_of::<[u8; 2048]>() as i32)
                    - ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).PipeLen));
            }
            if ((n) > (0)) {
                {
                    let mut __tmp_1 = {
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                            .PipeData
                            .as_mut_ptr()
                            .offset(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                                    .PipeLen) as isize,
                            ) as *mut ::libc::c_void)
                    };
                    let mut __tmp_2 = { (n as usize) };
                    if __tmp_2 != 0 {
                        ::std::ptr::copy_nonoverlapping(data, __tmp_1, __tmp_2)
                    }
                    __tmp_1
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).PipeLen += n;
            }
        }
        return (size);
    }
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut data: *mut ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .StrawGetCalls
            .postfix_inc();
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = size;
            let mut avail: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                .StrawLen)
                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).StrawPos));
            if ((n) > (avail)) {
                n = avail;
            }
            if ((n) > (0)) {
                {
                    let mut __tmp_3 = {
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                            .StrawData
                            .as_mut_ptr()
                            .offset(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                                    .StrawPos) as isize,
                            ) as *const ::libc::c_void)
                    };
                    let mut __tmp_4 = { (n as usize) };
                    if __tmp_4 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_3, data, __tmp_4)
                    }
                    data
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).StrawPos += n;
                if ((n) < (size)) {
                    {
                        let mut __tmp_5 = {
                            ((data as *mut libc::c_char).offset((n) as isize)
                                as *mut ::libc::c_void)
                        };
                        let byte_0 = __tmp_5 as *mut u8;
                        for offset in 0..(((size) - (n)) as usize) {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_5
                    };
                }
            } else {
                {
                    let byte_0 = data as *mut u8;
                    for offset in 0..(size as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    data
                };
            }
        }
        return (size);
    }
}
impl CCFileClass {
    pub unsafe fn Set_Name(this: *mut Self, mut name: *const libc::c_char) {
        (unsafe {
            let _dst: *mut libc::c_char = (*this).Name.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_40(_dst, name, _size)
        });
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                    .LastCCFileName
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_40(_dst, ((*this).Name.as_mut_ptr()).cast_const(), _size)
        });
    }
}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .CCFileIsAvailableCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut FileCount_35))) {
                'for_body: {
                    if ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut FileTable_34))
                            [(i) as usize]
                            .Name
                            .as_mut_ptr())
                        .cast_const(),
                        (*this).Name.as_ptr(),
                    )) == (0))
                    {
                        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut FileTable_34))
                            [(i) as usize]
                            .Available)
                            != (0));
                    }
                }
                i.postfix_inc();
            }
        }
        return (false);
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut data: *mut ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .FileReadCalls
            .postfix_inc();
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = size;
            let mut avail: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                .FileReadLen)
                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).FileReadPos));
            if ((n) > (avail)) {
                n = avail;
            }
            if ((n) > (0)) {
                {
                    let mut __tmp_6 = {
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                            .FileReadData
                            .as_mut_ptr()
                            .offset(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                                    .FileReadPos) as isize,
                            ) as *const ::libc::c_void)
                    };
                    let mut __tmp_7 = { (n as usize) };
                    if __tmp_7 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_6, data, __tmp_7)
                    }
                    data
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).FileReadPos += n;
                if ((n) < (size)) {
                    {
                        let mut __tmp_8 = {
                            ((data as *mut libc::c_char).offset((n) as isize)
                                as *mut ::libc::c_void)
                        };
                        let byte_0 = __tmp_8 as *mut u8;
                        for offset in 0..(((size) - (n)) as usize) {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_8
                    };
                }
            } else {
                {
                    let byte_0 = data as *mut u8;
                    for offset in 0..(size as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    data
                };
            }
        }
        return (size);
    }
}
impl CCFileClass {
    pub unsafe fn Write(this: *mut Self, mut data: *const ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .FileWriteCalls
            .postfix_inc();
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = size;
            if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).FileWriteLen) + (n))
                > (::std::mem::size_of::<[u8; 2048]>() as i32))
            {
                n = ((::std::mem::size_of::<[u8; 2048]>() as i32)
                    - ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).FileWriteLen));
            }
            if ((n) > (0)) {
                {
                    let mut __tmp_9 = {
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                            .FileWriteData
                            .as_mut_ptr()
                            .offset(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                                    .FileWriteLen) as isize,
                            ) as *mut ::libc::c_void)
                    };
                    let mut __tmp_10 = { (n as usize) };
                    if __tmp_10 != 0 {
                        ::std::ptr::copy_nonoverlapping(data, __tmp_9, __tmp_10)
                    }
                    __tmp_9
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).FileWriteLen += n;
            }
        }
        return (size);
    }
}
impl INIClass {
    pub unsafe fn Load(this: *mut Self, file: *mut CCFileClass) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .IniLoadCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char = (*this).FileName.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_40(_dst, ((*file).Name.as_mut_ptr()).cast_const(), _size)
        });
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                    .LastIniFile
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_40(_dst, ((*file).Name.as_mut_ptr()).cast_const(), _size)
        });
        return (true);
    }
}
pub unsafe fn ini_find_43(
    mut file: *const libc::c_char,
    mut section: *const libc::c_char,
    mut key: *const libc::c_char,
    mut ordinal: i32,
) -> *const IniEntry {
    let mut seen: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33))) {
            'for_body: {
                if ((libc::strcmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))[(i) as usize]
                        .File
                        .as_mut_ptr())
                    .cast_const(),
                    file,
                )) != (0))
                {
                    break 'for_body;
                }
                if ((libc::strcmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))[(i) as usize]
                        .Section
                        .as_mut_ptr())
                    .cast_const(),
                    section,
                )) != (0))
                {
                    break 'for_body;
                }
                if !(key).is_null() {
                    if ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
                            [(i) as usize]
                            .Key
                            .as_mut_ptr())
                        .cast_const(),
                        key,
                    )) == (0))
                    {
                        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
                            [(i) as usize] as *mut IniEntry)
                            .cast_const();
                    }
                } else {
                    if ((seen) == (ordinal)) {
                        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
                            [(i) as usize] as *mut IniEntry)
                            .cast_const();
                    }
                    seen.postfix_inc();
                }
            }
            i.postfix_inc();
        }
    }
    return std::ptr::null();
}
impl INIClass {
    pub unsafe fn Entry_Count(this: *const Self, mut section: *const libc::c_char) -> i32 {
        let mut count: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33))) {
                'for_body: {
                    if ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
                            [(i) as usize]
                            .File
                            .as_mut_ptr())
                        .cast_const(),
                        (*this).FileName.as_ptr(),
                    )) == (0))
                        && ((libc::strcmp(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
                                [(i) as usize]
                                .Section
                                .as_mut_ptr())
                            .cast_const(),
                            section,
                        )) == (0))
                    {
                        count.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (count);
    }
}
impl INIClass {
    pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut index: i32,
    ) -> *const libc::c_char {
        let mut e: *const IniEntry =
            (unsafe { ini_find_43((*this).FileName.as_ptr(), section, std::ptr::null(), index) });
        return (if !(e).is_null() {
            (*e).Key.as_ptr()
        } else {
            c"".as_ptr()
        });
    }
}
impl INIClass {
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: *const libc::c_char,
        mut buf: *mut libc::c_char,
        mut size: i32,
    ) {
        let mut e: *const IniEntry =
            (unsafe { ini_find_43((*this).FileName.as_ptr(), section, key, 0) });
        let mut value: *const libc::c_char = if !(e).is_null() {
            (*e).Value.as_ptr()
        } else {
            (if !(def).is_null() { def } else { c"".as_ptr() })
        };
        if (!(buf).is_null()) && ((size) > (0)) {
            (unsafe { strncpy_41(buf, value, (((size) - (1)) as usize)) });
            (*buf.offset(((size) - (1)) as isize)) = (0 as libc::c_char);
        }
    }
}
impl INIClass {
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: bool,
    ) -> bool {
        let mut e: *const IniEntry =
            (unsafe { ini_find_43((*this).FileName.as_ptr(), section, key, 0) });
        if !(!(e).is_null()) {
            return (def);
        }
        return ((((libc::strcmp((*e).Value.as_ptr(), c"1".as_ptr())) == (0))
            || ((libc::strcmp((*e).Value.as_ptr(), c"true".as_ptr())) == (0)))
            || ((libc::strcmp((*e).Value.as_ptr(), c"TRUE".as_ptr())) == (0)));
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .HouseAsPointerCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).LastHouseArg = house;
        if ((house) < (0)) || ((house) >= (16)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_23))
            [(house) as usize] as *mut HouseClass);
    }
}
pub unsafe fn Is_Counterstrike_Installed_44() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
        .CSInstalledCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).CounterstrikeInstalled)
        != (0));
}
pub unsafe fn Is_Aftermath_Installed_45() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
        .AMInstalledCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).AftermathInstalled)
        != (0));
}
pub unsafe fn fill_find_block_46(mut block: *mut WIN32_FIND_DATA, mut e: *const FindEntry) {
    {
        let mut __tmp_11 = { (block as *mut ::libc::c_void) };
        let byte_0 = __tmp_11 as *mut u8;
        for offset in 0..::std::mem::size_of::<WIN32_FIND_DATA>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_11
    };
    (*block).dwFileAttributes = 0_u32;
    (unsafe {
        let _dst: *mut libc::c_char = (*block).cFileName.as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 260]>() as i32);
        copy_str_40(_dst, (*e).FileName.as_ptr(), _size)
    });
    (unsafe {
        let _dst: *mut libc::c_char = (*block).cAlternateFileName.as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 260]>() as i32);
        copy_str_40(_dst, (*e).AltName.as_ptr(), _size)
    });
}
pub unsafe fn FindFirstFile_47(
    mut pattern: *const libc::c_char,
    mut block: *mut WIN32_FIND_DATA,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
        .FindFirstCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .LastFindPattern
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        copy_str_40(_dst, pattern, _size)
    });
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindPattern_38)).as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        copy_str_40(_dst, pattern, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindIndex_39)) = -1_i32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut FindCount_37))) {
            'for_body: {
                if ((libc::strcmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36))[(i) as usize]
                        .Pattern
                        .as_mut_ptr())
                    .cast_const(),
                    pattern,
                )) == (0))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindIndex_39)) = i;
                    (unsafe {
                        fill_find_block_46(
                            block,
                            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36))
                                [(i) as usize] as *mut FindEntry)
                                .cast_const(),
                        )
                    });
                    return ((1 as i32) as *mut ::libc::c_void);
                }
            }
            i.postfix_inc();
        }
    }
    return ((-1_i32 as i32) as *mut ::libc::c_void);
}
pub unsafe fn FindNextFile_48(
    mut handle: *mut ::libc::c_void,
    mut block: *mut WIN32_FIND_DATA,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
        .FindNextCalls
        .postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindIndex_39)) < (0)) {
        return (0);
    }
    let mut next: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindIndex_39)) + (1));
    if ((next) < (*std::cell::LazyCell::force_mut(&mut *&raw mut FindCount_37)))
        && ((libc::strcmp(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36))[(next) as usize]
                .Pattern
                .as_mut_ptr())
            .cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindPattern_38)).as_mut_ptr())
                .cast_const(),
        )) == (0))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindIndex_39)) = next;
        (unsafe {
            fill_find_block_46(
                block,
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36))
                    [(next) as usize] as *mut FindEntry)
                    .cast_const(),
            )
        });
        return (1);
    }
    return (0);
}
pub unsafe fn CNC_SESSION_Record_Get_49() -> *mut SessionStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
        as *mut SessionStubRecord);
}
pub unsafe fn CNC_SESSION_Record_Reset_50() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            as *mut SessionStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            as *mut SessionStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[IniEntry; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33)) = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut FileTable_34)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[FileEntry; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut FileTable_34)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FileCount_35)) = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[FindEntry; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FindCount_37)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindIndex_39)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CurFindPattern_38))[(0) as usize] =
        (0 as libc::c_char);
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_23)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_23)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_23))[(i) as usize]
                    .IsHuman = false;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTable_24))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[AircraftClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTable_24)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTable_25)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[AnimClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTable_25)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTable_26))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTable_26)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTable_27)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BulletClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTable_27)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTable_28))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[InfantryClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTable_28)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTable_29)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[UnitClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTable_29)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_4)).Items[(i) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTable_24))
                        [(i) as usize] as *mut AircraftClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)).Items[(i) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTable_25))
                        [(i) as usize] as *mut AnimClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_6)).Items[(i) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTable_26))
                        [(i) as usize] as *mut BuildingClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_7)).Items[(i) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTable_27))
                        [(i) as usize] as *mut BulletClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_8)).Items[(i) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTable_28))
                        [(i) as usize] as *mut InfantryClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_9)).Items[(i) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTable_29))
                        [(i) as usize] as *mut UnitClass);
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_4)).Count_ = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)).Count_ = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_6)).Count_ = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_7)).Count_ = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_8)).Count_ = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_9)).Count_ = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_30)).Shadow = 77;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_11)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[RemapControlType; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_11)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_11))
        [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
        .Shadow = 101;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_11))
        [(PlayerColorType_PCOLOR_GREY) as usize]
        .Shadow = 102;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_13)) = std::ptr::null_mut();
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_21))
            as *mut SessionClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_21))
            as *mut SessionClass) as *mut ::libc::c_void)
    };
}
pub unsafe fn CNC_SESSION_Ini_Set_51(
    mut file: *const libc::c_char,
    mut section: *const libc::c_char,
    mut key: *const libc::c_char,
    mut value: *const libc::c_char,
) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33)) >= (64)) {
        return;
    }
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33)) as usize]
            .File
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        copy_str_40(_dst, file, _size)
    });
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33)) as usize]
            .Section
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        copy_str_40(_dst, section, _size)
    });
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33)) as usize]
            .Key
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        copy_str_40(_dst, key, _size)
    });
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut IniTable_32))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33)) as usize]
            .Value
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
        copy_str_40(_dst, value, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IniCount_33)).postfix_inc();
}
pub unsafe fn CNC_SESSION_File_Set_52(mut name: *const libc::c_char, mut available: i32) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FileCount_35)) >= (16)) {
        return;
    }
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FileTable_34))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut FileCount_35)) as usize]
                .Name
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        copy_str_40(_dst, name, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FileTable_34))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut FileCount_35)) as usize]
        .Available = available;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FileCount_35)).postfix_inc();
}
pub unsafe fn CNC_SESSION_Find_Add_53(
    mut pattern: *const libc::c_char,
    mut filename: *const libc::c_char,
    mut altname: *const libc::c_char,
) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FindCount_37)) >= (32)) {
        return;
    }
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut FindCount_37)) as usize]
                .Pattern
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        copy_str_40(_dst, pattern, _size)
    });
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut FindCount_37)) as usize]
                .FileName
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 260]>() as i32);
        copy_str_40(_dst, filename, _size)
    });
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FindTable_36))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut FindCount_37)) as usize]
                .AltName
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 260]>() as i32);
        copy_str_40(_dst, altname, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FindCount_37)).postfix_inc();
}
pub unsafe fn CNC_SESSION_Straw_Set_54(mut data: *const libc::c_char, mut len: i32) {
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .StrawData
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 2048]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .StrawData
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).StrawLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).StrawPos = 0;
    if (!(data).is_null()) && ((len) > (0)) {
        if ((len) > (::std::mem::size_of::<[u8; 2048]>() as i32)) {
            len = (::std::mem::size_of::<[u8; 2048]>() as i32);
        }
        {
            let mut __tmp_12 = { (data as *const ::libc::c_void) };
            let mut __tmp_13 = { (len as usize) };
            if __tmp_13 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_12,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                        .StrawData
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_13,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                .StrawData
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).StrawLen = len;
    }
}
pub unsafe fn CNC_SESSION_FileRead_Set_55(mut data: *const libc::c_char, mut len: i32) {
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .FileReadData
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 2048]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
            .FileReadData
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).FileReadLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).FileReadPos = 0;
    if (!(data).is_null()) && ((len) > (0)) {
        if ((len) > (::std::mem::size_of::<[u8; 2048]>() as i32)) {
            len = (::std::mem::size_of::<[u8; 2048]>() as i32);
        }
        {
            let mut __tmp_14 = { (data as *const ::libc::c_void) };
            let mut __tmp_15 = { (len as usize) };
            if __tmp_15 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_14,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                        .FileReadData
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_15,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_22))
                .FileReadData
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).FileReadLen = len;
    }
}
pub unsafe fn CNC_SESSION_Counterstrike_Set_56(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).CounterstrikeInstalled = value;
}
pub unsafe fn CNC_SESSION_Aftermath_Set_57(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_22)).AftermathInstalled = value;
}
pub unsafe fn CNC_SESSION_House_Set_58(mut idx: i32, mut is_human: i32) {
    if ((idx) >= (0)) && ((idx) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_23))[(idx) as usize].IsHuman =
            ((is_human) != (0));
    }
}
pub unsafe fn CNC_SESSION_Player_Set_59(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_13)) =
        if (((idx) >= (0)) && ((idx) < (16))) {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_23))[(idx) as usize]
                as *mut HouseClass)
        } else {
            std::ptr::null_mut()
        };
}
pub unsafe fn CNC_SESSION_SessionMaxPlayers_Set_60(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_21)).MaxPlayers = value;
}
pub unsafe fn CNC_SESSION_TrapObject_Set_61(
    mut tracker: i32,
    mut idx: i32,
    mut coord: i64,
    mut target: i64,
) {
    if ((idx) < (0)) || ((idx) >= (8)) {
        return;
    }
    'switch: {
        match { tracker } {
            __v if __v == 0 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTable_24))
                    [(idx) as usize]
                    .Coord = (coord as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTable_24))
                    [(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTable_25))[(idx) as usize]
                    .Coord = (coord as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTable_25))[(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTable_26))
                    [(idx) as usize]
                    .Coord = (coord as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTable_26))
                    [(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTable_27))[(idx) as usize]
                    .Coord = (coord as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTable_27))[(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTable_28))
                    [(idx) as usize]
                    .Coord = (coord as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTable_28))
                    [(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTable_29))[(idx) as usize]
                    .Coord = (coord as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTable_29))[(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_SESSION_TrapCount_Set_62(mut tracker: i32, mut count: i32) {
    'switch: {
        match { tracker } {
            __v if __v == 0 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_4)).Count_ = count;
                break 'switch;
            }
            __v if __v == 1 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)).Count_ = count;
                break 'switch;
            }
            __v if __v == 2 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_6)).Count_ = count;
                break 'switch;
            }
            __v if __v == 3 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_7)).Count_ = count;
                break 'switch;
            }
            __v if __v == 4 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_8)).Count_ = count;
                break 'switch;
            }
            __v if __v == 5 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_9)).Count_ = count;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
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
impl DynamicVectorClass_MultiMission_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *mut MultiMission) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut *mut MultiMission {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_MultiMission_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl DynamicVectorClass_NodeNameType_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *mut NodeNameType) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut *mut NodeNameType {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_NodeNameType_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_PhoneEntryClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut *mut libc::c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl TrapTrackerClass_AircraftClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_AnimClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AnimClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut AnimClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_BuildingClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_BulletClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BulletClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut BulletClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_InfantryClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_UnitClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl MultiMission {
    pub unsafe fn construct(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut description: *const libc::c_char,
        mut digest: *const libc::c_char,
        mut official: bool,
        mut expansion: bool,
    ) {
        (&raw mut (*this).ScenarioDescription).write([(0 as libc::c_char); 44]);
        (&raw mut (*this).Filename).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).Digest).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).IsOfficial).write(false);
        (&raw mut (*this).IsExpansion).write(false);
        (unsafe { MultiMission::Set_Filename(this, filename) });
        (unsafe { MultiMission::Set_Description(this, description) });
        (unsafe { MultiMission::Set_Digest(this, digest) });
        (unsafe { MultiMission::Set_Official(this, official) });
        (unsafe { MultiMission::Set_Expansion(this, expansion) });
    }
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0_u32);
        (&raw mut (*this).CommProtocol).write(0_u32);
        (&raw mut (*this).Options).write(<GameOptionsType>::default());
        (&raw mut (*this).UniqueID).write(0_u32);
        (&raw mut (*this).Handle).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).PrefColor).write((0 as libc::c_char));
        (&raw mut (*this).ColorIdx).write((0 as libc::c_char));
        (&raw mut (*this).House).write((0 as libc::c_char));
        (&raw mut (*this).ObiWan).write(0_i32);
        (&raw mut (*this).Solo).write(0_i32);
        (&raw mut (*this).MaxPlayers).write(0_i32);
        (&raw mut (*this).NumPlayers).write(0_i32);
        (&raw mut (*this).MaxAhead).write(0_u32);
        (&raw mut (*this).FrameSendRate).write(0_u32);
        (&raw mut (*this).DesiredFrameRate).write(0_i32);
        (&raw mut (*this).ProcessTimer).write(0_i32);
        (&raw mut (*this).ProcessTicks).write(0_i32);
        (&raw mut (*this).ProcessFrames).write(0_i32);
        (&raw mut (*this).LoadGame).write(0_i32);
        (&raw mut (*this).EmergencySave).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Scenarios);
        (&raw mut (*this).ScenarioFileName).write([(0 as libc::c_char); 13]);
        (&raw mut (*this).ScenarioDigest).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).ScenarioFileLength).write(0_u32);
        (&raw mut (*this).ScenarioIsOfficial).write(false);
        (&raw mut (*this).ScenarioRequests).write([(0 as libc::c_char); 20]);
        (&raw mut (*this).RequestCount).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).HostAddress);
        (&raw mut (*this).Messages).write(<MessageListClass>::default());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).MessageAddress);
        (&raw mut (*this).LastMessage).write([(0 as libc::c_char); 128]);
        (&raw mut (*this).WWChat).write(0_u32);
        (&raw mut (*this).Score).write([<MPlayerScoreType>::default(); 8]);
        (&raw mut (*this).GamesPlayed).write(0_i32);
        (&raw mut (*this).NumScores).write(0_i32);
        (&raw mut (*this).Winner).write(0_i32);
        (&raw mut (*this).CurGame).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RecordFile);
        (&raw mut (*this).Record).write(0_u32);
        (&raw mut (*this).Play).write(0_u32);
        (&raw mut (*this).Attract).write(0_u32);
        (&raw mut (*this).IsBridge).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).BridgeNet);
        (&raw mut (*this).NetStealth).write(false);
        (&raw mut (*this).NetProtect).write(false);
        (&raw mut (*this).NetOpen).write(false);
        (&raw mut (*this).GameName).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).GPacket).write(<GlobalPacketType>::default());
        (&raw mut (*this).GPacketlen).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).GAddress);
        (&raw mut (*this).GProductID).write(0_u16);
        (&raw mut (*this).MetaPacket).write([(0 as libc::c_char); 528]);
        (&raw mut (*this).MetaSize).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Games);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Chat);
        (&raw mut (*this).ModemService).write(0_u32);
        (&raw mut (*this).CurPhoneIdx).write(0_i32);
        (&raw mut (*this).SerialDefaults).write(<SerialSettingsType>::default());
        (&raw mut (*this).ModemType).write(0_u32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PhoneBook);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).InitStrings);
        (&raw mut (*this).TrapFrame).write(0_i32);
        (&raw mut (*this).TrapObjType).write(0_i32);
        (&raw mut (*this).TrapObject).write(<TrapObjectType>::default());
        (&raw mut (*this).TrapCoord).write(0_i32);
        (&raw mut (*this).TrapTarget).write(0_i32);
        (&raw mut (*this).TrapCell).write(std::ptr::null_mut());
        (&raw mut (*this).TrapCheckHeap).write(0_i32);
        (&raw mut (*this).TrapPrintCRC).write(0_i32);
        (*this).Type = GameEnum_GAME_NORMAL;
        (*this).CommProtocol = CommProtocolEnum_DEFAULT_COMM_PROTOCOL;
        (*this).Options.ScenarioIndex = 0;
        (*this).Options.Bases = 0;
        (*this).Options.Credits = 0;
        (*this).Options.Tiberium = 0;
        (*this).Options.Goodies = 0;
        (*this).Options.Ghosts = 0;
        (*this).Options.UnitCount = 0;
        (*this).UniqueID = 0_u32;
        (*this).Handle[(0) as usize] = (0 as libc::c_char);
        (*this).PrefColor = PlayerColorType_PCOLOR_FIRST;
        (*this).ColorIdx = PlayerColorType_PCOLOR_FIRST;
        (*this).House = HousesType_HOUSE_GOOD;
        (*this).ObiWan = 0;
        (*this).Solo = 0;
        (*this).MaxPlayers = 8;
        (*this).NumPlayers = 0;
        (*this).MaxAhead = 5_u32;
        (*this).FrameSendRate = 3_u32;
        (*this).LoadGame = 0;
        (*this).EmergencySave = 0;
        (*this).LastMessage[(0) as usize] = (0 as libc::c_char);
        (*this).WWChat = 0_u32;
        (unsafe { CCFileClass::Set_Name(&raw mut (*this).RecordFile, c"RECORD.BIN".as_ptr()) });
        (*this).Record = 0_u32;
        (*this).Play = 0_u32;
        (*this).Attract = 0_u32;
        (*this).IsBridge = 0;
        (*this).NetStealth = false;
        (*this).NetProtect = true;
        (*this).NetOpen = false;
        (*this).GameName[(0) as usize] = (0 as libc::c_char);
        (*this).GProductID = 0_u16;
        (*this).MetaSize = 528;
        (*this).ModemService = (true as u32);
        (*this).CurPhoneIdx = 0;
        (*this).SerialDefaults.Port = 760;
        (*this).SerialDefaults.IRQ = 3;
        (*this).SerialDefaults.Baud = 9600;
        (*this).SerialDefaults.DialMethod = DialMethodType_DIAL_TOUCH_TONE;
        (*this).SerialDefaults.InitStringIndex = 0;
        (*this).SerialDefaults.CallWaitStringIndex = 0;
        (unsafe {
            strcpy_63(
                (*this).SerialDefaults.CallWaitString.as_mut_ptr(),
                c"".as_ptr(),
            )
        });
        (*this).ModemType = ModemGameType_MODEM_NULL_HOST;
        (*this).TrapFrame = 2147483647;
        (*this).TrapObjType = (anon_0_RTTI_NONE_STUB as i32);
        (*this).TrapObject.Ptr.All = std::ptr::null_mut();
        (*this).TrapCoord = 0;
        (*this).TrapTarget = 0;
        (*this).TrapCell = std::ptr::null_mut();
        (*this).TrapCheckHeap = 0;
        (*this).TrapPrintCRC = 0;
    }
}
pub static mut CountMin_15: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [1, 0] });
pub static mut CountMax_16: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [50, 12] });
pub static mut Descriptions_14: std::cell::LazyCell<[[libc::c_char; 40]; 100]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 40]; 100] });
pub static mut GlobalPacketNames_17: std::cell::LazyCell<[*mut libc::c_char; 13]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"Game?".as_ptr()).cast_mut(),
            (c"Game!".as_ptr()).cast_mut(),
            (c"Player?".as_ptr()).cast_mut(),
            (c"Player!".as_ptr()).cast_mut(),
            (c"Join?".as_ptr()).cast_mut(),
            (c"Join!".as_ptr()).cast_mut(),
            (c"Reject".as_ptr()).cast_mut(),
            (c"GameOptions".as_ptr()).cast_mut(),
            (c"Sign Off".as_ptr()).cast_mut(),
            (c"GO!".as_ptr()).cast_mut(),
            (c"Message".as_ptr()).cast_mut(),
            (c"Ping".as_ptr()).cast_mut(),
            (c"Load".as_ptr()).cast_mut(),
        ]
    });
pub static mut SerialPacketNames_18: std::cell::LazyCell<[*mut libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"CONNECT".as_ptr()).cast_mut(),
            (c"GAME_OPTIONS".as_ptr()).cast_mut(),
            (c"SIGN_OFF".as_ptr()).cast_mut(),
            (c"GO".as_ptr()).cast_mut(),
            (c"MESSAGE".as_ptr()).cast_mut(),
            (c"TIMING".as_ptr()).cast_mut(),
            (c"SCORE_SCREEN".as_ptr()).cast_mut(),
            (c"LOADGAME".as_ptr()).cast_mut(),
            (c"LAST_COMMAND".as_ptr()).cast_mut(),
        ]
    });
pub static mut DialMethodCheck_19: std::cell::LazyCell<[*mut libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [(c"T".as_ptr()).cast_mut(), (c"P".as_ptr()).cast_mut()]
    });
pub static mut CallWaitStrings_20: std::cell::LazyCell<[*mut libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"*70,".as_ptr()).cast_mut(),
            (c"70#,".as_ptr()).cast_mut(),
            (c"1170,".as_ptr()).cast_mut(),
            (c"CUSTOM -                ".as_ptr()).cast_mut(),
        ]
    });
impl DestructibleUnsafe for SessionClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl SessionClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { SessionClass::Read_MultiPlayer_Settings(this) });
        (unsafe { SessionClass::Read_Scenario_Descriptions(this) });
        (*this).UniqueID = (unsafe { SessionClass::Compute_Unique_ID(this) });
    }
}
impl SessionClass {
    pub unsafe fn Init(this: *mut Self) {}
}
impl SessionClass {
    pub unsafe fn Create_Connections(this: *mut Self) -> i32 {
        return (1);
    }
}
impl SessionClass {
    pub unsafe fn Am_I_Master(this: *mut Self) -> bool {
        let mut i: i32 = 0_i32;
        let mut house: HousesType = (0 as libc::c_char);
        let mut hptr: *mut HouseClass = std::ptr::null_mut();
        i = 0;
        'loop_: while ((i)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_21)).MaxPlayers))
        {
            'for_body: {
                house = (((HousesType_HOUSE_MULTI1 as i32) + (i)) as HousesType);
                hptr = (unsafe { HouseClass::As_Pointer((house as i32)) });
                if (*hptr).IsHuman {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_13)) == (hptr)) {
                        return (true);
                    } else {
                        return (false);
                    }
                }
            }
            i.postfix_inc();
        }
        return (false);
    }
}
impl SessionClass {
    pub unsafe fn Save_12(this: *const Self, file: *mut Pipe) -> i32 {
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).CommProtocol as *const CommProtocolEnum) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<CommProtocolEnum>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).MaxAhead as *const u32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).FrameSendRate as *const u32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).DesiredFrameRate as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).PrefColor as *const PlayerColorType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).ColorIdx as *const PlayerColorType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).House as *const HousesType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).NumPlayers as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).Options.Bases as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).Options.Credits as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).Options.Tiberium as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).Options.Goodies as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).Options.Ghosts as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).Options.UnitCount as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).Options.AIPlayers as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).ObiWan as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&(*this).EmergencySave as *const i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        return (1);
    }
}
impl SessionClass {
    pub unsafe fn Load_13(this: *mut Self, file: *mut Straw) -> i32 {
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).CommProtocol as *mut CommProtocolEnum) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<CommProtocolEnum>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).MaxAhead as *mut u32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).FrameSendRate as *mut u32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).DesiredFrameRate as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).PrefColor as *mut PlayerColorType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).ColorIdx as *mut PlayerColorType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).House as *mut HousesType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).NumPlayers as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Bases as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Credits as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Tiberium as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Goodies as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Ghosts as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.UnitCount as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.AIPlayers as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).ObiWan as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).EmergencySave as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        return (1);
    }
}
impl SessionClass {
    pub unsafe fn Save_14(this: *mut Self, file: *mut CCFileClass) -> i32 {
        let mut i: i32 = 0_i32;
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).Type as *mut GameEnum) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<GameEnum>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).CommProtocol as *mut CommProtocolEnum) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<CommProtocolEnum>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).FrameSendRate as *mut u32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).PrefColor as *mut PlayerColorType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).ColorIdx as *mut PlayerColorType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).House as *mut HousesType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).NumPlayers as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).Options.Bases as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).Options.Credits as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).Options.Tiberium as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).Options.Goodies as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).Options.Ghosts as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).Options.UnitCount as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).Options.AIPlayers as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).ObiWan as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const ::libc::c_void =
                ((&mut (*this).EmergencySave as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        i = (unsafe { DynamicVectorClass_NodeNameType_ptr_::Count(&raw const (*this).Players) });
        (unsafe {
            let _data: *const ::libc::c_void = ((&mut i as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe { DynamicVectorClass_NodeNameType_ptr_::Count(&raw const (*this).Players) }))
        {
            'for_body: {
                (unsafe {
                    CCFileClass::Write(
                        &raw mut (*file),
                        ((*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_5(
                                &raw mut (*this).Players,
                                i,
                            )
                        })) as *const ::libc::c_void),
                        (::std::mem::size_of::<NodeNameType>() as i32),
                    )
                });
            }
            i.postfix_inc();
        }
        return (1);
    }
}
impl SessionClass {
    pub unsafe fn Load_15(this: *mut Self, file: *mut CCFileClass) -> i32 {
        let mut count: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut node: *mut NodeNameType = std::ptr::null_mut();
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Type as *mut GameEnum) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<GameEnum>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).CommProtocol as *mut CommProtocolEnum) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<CommProtocolEnum>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).FrameSendRate as *mut u32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).PrefColor as *mut PlayerColorType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).ColorIdx as *mut PlayerColorType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).House as *mut HousesType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).NumPlayers as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Bases as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Credits as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Tiberium as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Goodies as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.Ghosts as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.UnitCount as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).Options.AIPlayers as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).ObiWan as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void =
                ((&mut (*this).EmergencySave as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut ::libc::c_void = ((&mut count as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                node = (Box::leak(Box::new(<NodeNameType>::default())) as *mut NodeNameType);
                (unsafe {
                    CCFileClass::Read(
                        &raw mut (*file),
                        (node as *mut ::libc::c_void),
                        (::std::mem::size_of::<NodeNameType>() as i32),
                    )
                });
                (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Add(&raw mut (*this).Players, &node)
                });
            }
            i.postfix_inc();
        }
        return (1);
    }
}
impl SessionClass {
    pub unsafe fn Read_MultiPlayer_Settings(this: *mut Self) {}
}
impl SessionClass {
    pub unsafe fn Write_MultiPlayer_Settings(this: *mut Self) {}
}
pub unsafe fn Is_Mission_Counterstrike_64(mut file_name: *mut libc::c_char) -> bool {
    let mut scenario_number: i32 = 0;
    if ((unsafe { isdigit_65(((*file_name.offset((5) as isize)) as i32)) }) != 0) {
        (unsafe {
            sscanf_66(
                (file_name).cast_const(),
                c"SCM%03d".as_ptr(),
                Box::new([(&mut scenario_number as *mut i32).into()]),
            )
        });
    } else {
        if (!((unsafe { isdigit_65(((*file_name.offset((3) as isize)) as i32)) }) != 0))
            || (!((unsafe { isdigit_65(((*file_name.offset((4) as isize)) as i32)) }) != 0))
        {
            return (false);
        }
        (unsafe {
            sscanf_66(
                (file_name).cast_const(),
                c"SCM%02d".as_ptr(),
                Box::new([(&mut scenario_number as *mut i32).into()]),
            )
        });
    }
    return ((scenario_number) > (24));
}
pub unsafe fn Is_Mission_Aftermath_67(mut file_name: *mut libc::c_char) -> bool {
    let mut szCopy: [libc::c_char; 261] = [(0 as libc::c_char); 261];
    (unsafe { strcpy_63(szCopy.as_mut_ptr(), (file_name).cast_const()) });
    (unsafe { _strlwr_2(szCopy.as_mut_ptr()) });
    if ((libc::strstr(szCopy.as_mut_ptr(), c"scm".as_ptr())) != (szCopy.as_mut_ptr())) {
        return false;
    }
    if ((unsafe { isdigit_65(((*file_name.offset((5) as isize)) as i32)) }) != 0) {
        return (false);
    }
    if (!((unsafe { isdigit_65(((*file_name.offset((3) as isize)) as i32)) }) != 0))
        || (!((unsafe { isdigit_65(((*file_name.offset((4) as isize)) as i32)) }) != 0))
    {
        return (true);
    }
    return (false);
}
pub unsafe fn Is_Mission_126x126_68(mut file_name: *mut libc::c_char) -> bool {
    if ((unsafe { isdigit_65(((*file_name.offset((5) as isize)) as i32)) }) != 0) {
        return (false);
    }
    if ((((*file_name.offset((3) as isize)) as i32) >= (('k' as libc::c_char) as i32))
        && (((*file_name.offset((3) as isize)) as i32) <= (('m' as libc::c_char) as i32)))
        || ((((*file_name.offset((3) as isize)) as i32) >= (('K' as libc::c_char) as i32))
            && (((*file_name.offset((3) as isize)) as i32) <= (('M' as libc::c_char) as i32)))
    {
        return (true);
    }
    return (false);
}
impl SessionClass {
    pub unsafe fn Read_Scenario_Descriptions(this: *mut Self) {
        (unsafe { DynamicVectorClass_MultiMission_ptr_::Clear(&raw mut (*this).Scenarios) });
        object_unsafe!(file, CCFileClass::construct_1(c"MISSIONS.PKT".as_ptr()));
        if (unsafe { CCFileClass::Is_Available(&raw const file) }) {
            object_unsafe!(ini, INIClass);
            (unsafe { INIClass::Load(&raw mut ini, &mut file) });
            let mut count: i32 =
                (unsafe { INIClass::Entry_Count(&raw const ini, c"Missions".as_ptr()) });
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (count)) {
                    'for_body: {
                        let mut fname: *const libc::c_char = (unsafe {
                            INIClass::Get_Entry(&raw const ini, c"Missions".as_ptr(), index)
                        });
                        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                        (unsafe {
                            let _buf: *mut libc::c_char = buffer.as_mut_ptr();
                            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                            INIClass::Get_String(
                                &raw const ini,
                                c"Missions".as_ptr(),
                                fname,
                                c"".as_ptr(),
                                _buf,
                                _size,
                            )
                        });
                        (unsafe {
                            let mut _object: *mut MultiMission = {
                                let __p: *mut MultiMission =
                                    Box::leak(Box::new(<MultiMission>::zero_init()));
                                MultiMission::construct(
                                    __p,
                                    fname,
                                    (buffer.as_mut_ptr()).cast_const(),
                                    std::ptr::null(),
                                    true,
                                    (unsafe {
                                        Is_Mission_Counterstrike_64((fname as *mut libc::c_char))
                                    }),
                                );
                                __p
                            };
                            DynamicVectorClass_MultiMission_ptr_::Add(
                                &raw mut (*this).Scenarios,
                                &mut _object,
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
        let mut block: WIN32_FIND_DATA = <WIN32_FIND_DATA>::default();
        let mut handle: *mut ::libc::c_void =
            (unsafe { FindFirstFile_47(c"*.PKT".as_ptr(), (&mut block as *mut WIN32_FIND_DATA)) });
        'loop_: while ((handle) != ((-1_i32 as i32) as *mut ::libc::c_void)) {
            if (((block.dwFileAttributes) & (((((16) | (2)) | (4)) | (256)) as u32)) == (0_u32)) {
                let mut name: *const libc::c_char =
                    (&mut block.cAlternateFileName[(0) as usize] as *mut libc::c_char).cast_const();
                if (((*name) as i32) == (('\0' as libc::c_char) as i32)) {
                    name = (&mut block.cFileName[(0) as usize] as *mut libc::c_char).cast_const();
                }
                object_unsafe!(file, CCFileClass::construct_1(name));
                object_unsafe!(ini, INIClass);
                (unsafe { INIClass::Load(&raw mut ini, &mut file) });
                let mut count: i32 =
                    (unsafe { INIClass::Entry_Count(&raw const ini, c"Missions".as_ptr()) });
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (count)) {
                        'for_body: {
                            let mut fname: *const libc::c_char = (unsafe {
                                INIClass::Get_Entry(&raw const ini, c"Missions".as_ptr(), index)
                            });
                            let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                            (unsafe {
                                let _buf: *mut libc::c_char = buffer.as_mut_ptr();
                                let _size: i32 =
                                    (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                                INIClass::Get_String(
                                    &raw const ini,
                                    c"Missions".as_ptr(),
                                    fname,
                                    c"".as_ptr(),
                                    _buf,
                                    _size,
                                )
                            });
                            (unsafe {
                                let mut _object: *mut MultiMission = {
                                    let __p: *mut MultiMission =
                                        Box::leak(Box::new(<MultiMission>::zero_init()));
                                    MultiMission::construct(
                                        __p,
                                        fname,
                                        (buffer.as_mut_ptr()).cast_const(),
                                        std::ptr::null(),
                                        true,
                                        (unsafe {
                                            Is_Mission_Counterstrike_64(
                                                (fname as *mut libc::c_char),
                                            )
                                        }),
                                    );
                                    __p
                                };
                                DynamicVectorClass_MultiMission_ptr_::Add(
                                    &raw mut (*this).Scenarios,
                                    &mut _object,
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            }
            if ((unsafe { FindNextFile_48(handle, (&mut block as *mut WIN32_FIND_DATA)) }) == (0)) {
                break;
            }
        }
        if (unsafe { Is_Counterstrike_Installed_44() }) {
            object_unsafe!(file2, CCFileClass::construct_1(c"CSTRIKE.PKT".as_ptr()));
            if (unsafe { CCFileClass::Is_Available(&raw const file2) }) {
                object_unsafe!(ini, INIClass);
                (unsafe { INIClass::Load(&raw mut ini, &mut file2) });
                let mut count: i32 =
                    (unsafe { INIClass::Entry_Count(&raw const ini, c"Missions".as_ptr()) });
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (count)) {
                        'for_body: {
                            let mut fname: *const libc::c_char = (unsafe {
                                INIClass::Get_Entry(&raw const ini, c"Missions".as_ptr(), index)
                            });
                            let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                            (unsafe {
                                let _buf: *mut libc::c_char = buffer.as_mut_ptr();
                                let _size: i32 =
                                    (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                                INIClass::Get_String(
                                    &raw const ini,
                                    c"Missions".as_ptr(),
                                    fname,
                                    c"".as_ptr(),
                                    _buf,
                                    _size,
                                )
                            });
                            (unsafe {
                                let mut _object: *mut MultiMission = {
                                    let __p: *mut MultiMission =
                                        Box::leak(Box::new(<MultiMission>::zero_init()));
                                    MultiMission::construct(
                                        __p,
                                        fname,
                                        (buffer.as_mut_ptr()).cast_const(),
                                        std::ptr::null(),
                                        true,
                                        (unsafe {
                                            Is_Mission_Counterstrike_64(
                                                (fname as *mut libc::c_char),
                                            )
                                        }),
                                    );
                                    __p
                                };
                                DynamicVectorClass_MultiMission_ptr_::Add(
                                    &raw mut (*this).Scenarios,
                                    &mut _object,
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
        if (unsafe { Is_Aftermath_Installed_45() }) {
            object_unsafe!(file2, CCFileClass::construct_1(c"AFTMATH.PKT".as_ptr()));
            if (unsafe { CCFileClass::Is_Available(&raw const file2) }) {
                object_unsafe!(ini, INIClass);
                (unsafe { INIClass::Load(&raw mut ini, &mut file2) });
                let mut count: i32 =
                    (unsafe { INIClass::Entry_Count(&raw const ini, c"Missions".as_ptr()) });
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (count)) {
                        'for_body: {
                            let mut fname: *const libc::c_char = (unsafe {
                                INIClass::Get_Entry(&raw const ini, c"Missions".as_ptr(), index)
                            });
                            let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                            (unsafe {
                                let _buf: *mut libc::c_char = buffer.as_mut_ptr();
                                let _size: i32 =
                                    (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                                INIClass::Get_String(
                                    &raw const ini,
                                    c"Missions".as_ptr(),
                                    fname,
                                    c"".as_ptr(),
                                    _buf,
                                    _size,
                                )
                            });
                            (unsafe {
                                let mut _object: *mut MultiMission = {
                                    let __p: *mut MultiMission =
                                        Box::leak(Box::new(<MultiMission>::zero_init()));
                                    MultiMission::construct(
                                        __p,
                                        fname,
                                        (buffer.as_mut_ptr()).cast_const(),
                                        std::ptr::null(),
                                        true,
                                        (unsafe {
                                            Is_Mission_Counterstrike_64(
                                                (fname as *mut libc::c_char),
                                            )
                                        }),
                                    );
                                    __p
                                };
                                DynamicVectorClass_MultiMission_ptr_::Add(
                                    &raw mut (*this).Scenarios,
                                    &mut _object,
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
        let mut file_name: *const libc::c_char = std::ptr::null();
        let mut name_buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut digest_buffer: [libc::c_char; 32] = [(0 as libc::c_char); 32];
        handle =
            (unsafe { FindFirstFile_47(c"*.MPR".as_ptr(), (&mut block as *mut WIN32_FIND_DATA)) });
        'loop_: while ((handle) != ((-1_i32 as i32) as *mut ::libc::c_void)) {
            if (((block.dwFileAttributes) & (((((16) | (2)) | (4)) | (256)) as u32)) == (0_u32)) {
                file_name =
                    (&mut block.cAlternateFileName[(0) as usize] as *mut libc::c_char).cast_const();
                if (((*file_name) as i32) == (('\0' as libc::c_char) as i32)) {
                    file_name =
                        (&mut block.cFileName[(0) as usize] as *mut libc::c_char).cast_const();
                }
                object_unsafe!(file, CCFileClass::construct_1(file_name));
                object_unsafe!(ini, INIClass);
                (unsafe { INIClass::Load(&raw mut ini, &mut file) });
                (unsafe {
                    let _buf: *mut libc::c_char = name_buffer.as_mut_ptr();
                    let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                    INIClass::Get_String(
                        &raw const ini,
                        c"Basic".as_ptr(),
                        c"Name".as_ptr(),
                        c"No Name".as_ptr(),
                        _buf,
                        _size,
                    )
                });
                (unsafe {
                    let _buf: *mut libc::c_char = digest_buffer.as_mut_ptr();
                    let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
                    INIClass::Get_String(
                        &raw const ini,
                        c"Digest".as_ptr(),
                        c"1".as_ptr(),
                        c"No Digest".as_ptr(),
                        _buf,
                        _size,
                    )
                });
                (unsafe {
                    let mut _object: *mut MultiMission = {
                        let __p: *mut MultiMission =
                            Box::leak(Box::new(<MultiMission>::zero_init()));
                        MultiMission::construct(
                            __p,
                            file_name,
                            (name_buffer.as_mut_ptr()).cast_const(),
                            (digest_buffer.as_mut_ptr()).cast_const(),
                            (unsafe {
                                INIClass::Get_Bool(
                                    &raw const ini,
                                    c"Basic".as_ptr(),
                                    c"Official".as_ptr(),
                                    false,
                                )
                            }),
                            false,
                        );
                        __p
                    };
                    DynamicVectorClass_MultiMission_ptr_::Add(
                        &raw mut (*this).Scenarios,
                        &mut _object,
                    )
                });
            }
            if ((unsafe { FindNextFile_48(handle, (&mut block as *mut WIN32_FIND_DATA)) }) == (0)) {
                break;
            }
        }
    }
}
impl SessionClass {
    pub unsafe fn Free_Scenario_Descriptions(this: *mut Self) {
        let mut i: i32 = 0_i32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_MultiMission_ptr_::Count(&raw const (*this).Scenarios)
                }))
            {
                'for_body: {
                    {
                        let __p = (*(unsafe {
                            DynamicVectorClass_MultiMission_ptr_::operator_index_5(
                                &raw mut (*this).Scenarios,
                                index,
                            )
                        }));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                index.postfix_inc();
            }
        }
        (unsafe { DynamicVectorClass_MultiMission_ptr_::Clear(&raw mut (*this).Scenarios) });
        i = 0;
        'loop_: while ((i)
            < (unsafe { DynamicVectorClass_char_ptr_::Count(&raw const (*this).InitStrings) }))
        {
            'for_body: {
                {
                    let __p = (*(unsafe {
                        DynamicVectorClass_char_ptr_::operator_index_5(
                            &raw mut (*this).InitStrings,
                            i,
                        )
                    }));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            i.postfix_inc();
        }
        (unsafe { DynamicVectorClass_char_ptr_::Clear(&raw mut (*this).InitStrings) });
    }
}
impl SessionClass {
    pub unsafe fn Trap_Object(this: *mut Self) {
        let mut i: i32 = 0_i32;
        (*this).TrapObject.Ptr.All = std::ptr::null_mut();
        switch!(match (*this).TrapObjType {
            __v if __v == (anon_0_RTTI_AIRCRAFT_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_AircraftClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_4)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_AircraftClass_ptr_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_4,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                AircraftClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_AircraftClass_ptr_::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Aircraft_4,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Aircraft = (unsafe {
                                TrapTrackerClass_AircraftClass_ptr_::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_4,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (anon_0_RTTI_ANIM_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_AnimClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_AnimClass_ptr_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                AnimClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_AnimClass_ptr_::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Anims_5,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Anim = (unsafe {
                                TrapTrackerClass_AnimClass_ptr_::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_5,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (anon_0_RTTI_BUILDING_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_6,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_BuildingClass_ptr_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_6,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                BuildingClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_BuildingClass_ptr_::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_6,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Building = (unsafe {
                                TrapTrackerClass_BuildingClass_ptr_::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_6,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (anon_0_RTTI_BULLET_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_BulletClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_7)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_BulletClass_ptr_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Bullets_7,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                BulletClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_BulletClass_ptr_::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Bullets_7,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Bullet = (unsafe {
                                TrapTrackerClass_BulletClass_ptr_::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_7,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (anon_0_RTTI_INFANTRY_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_InfantryClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_8)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_InfantryClass_ptr_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_8,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                InfantryClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_InfantryClass_ptr_::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Infantry_8,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Infantry = (unsafe {
                                TrapTrackerClass_InfantryClass_ptr_::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_8,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (anon_0_RTTI_UNIT_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_UnitClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_9)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_UnitClass_ptr_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_9)),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                UnitClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_UnitClass_ptr_::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Units_9,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Unit = (unsafe {
                                TrapTrackerClass_UnitClass_ptr_::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_9,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (anon_0_RTTI_NONE_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_AircraftClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_4)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_AircraftClass_ptr_::Raw_Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_4,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                AircraftClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_AircraftClass_ptr_::Raw_Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Aircraft_4,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Aircraft = (unsafe {
                                TrapTrackerClass_AircraftClass_ptr_::Raw_Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_4,
                                    )),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_AIRCRAFT_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_AnimClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_AnimClass_ptr_::Raw_Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                AnimClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_AnimClass_ptr_::Raw_Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Anims_5,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Anim = (unsafe {
                                TrapTrackerClass_AnimClass_ptr_::Raw_Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_5,
                                    )),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_ANIM_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_6,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_BuildingClass_ptr_::Raw_Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_6,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                BuildingClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_BuildingClass_ptr_::Raw_Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_6,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Building = (unsafe {
                                TrapTrackerClass_BuildingClass_ptr_::Raw_Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_6,
                                    )),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_BUILDING_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_BulletClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_7)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_BulletClass_ptr_::Raw_Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Bullets_7,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                BulletClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_BulletClass_ptr_::Raw_Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Bullets_7,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Bullet = (unsafe {
                                TrapTrackerClass_BulletClass_ptr_::Raw_Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_7,
                                    )),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_BULLET_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_InfantryClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_8)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_InfantryClass_ptr_::Raw_Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_8,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                InfantryClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_InfantryClass_ptr_::Raw_Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Infantry_8,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Infantry = (unsafe {
                                TrapTrackerClass_InfantryClass_ptr_::Raw_Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_8,
                                    )),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_INFANTRY_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_UnitClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_9)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_UnitClass_ptr_::Raw_Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_9)),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                UnitClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_UnitClass_ptr_::Raw_Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Units_9,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Unit = (unsafe {
                                TrapTrackerClass_UnitClass_ptr_::Raw_Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_9,
                                    )),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_UNIT_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
            }
            _ => {
                break;
            }
        });
    }
}
impl SessionClass {
    pub unsafe fn Compute_Unique_ID(this: *mut Self) -> u32 {
        return 1_u32;
    }
}
impl MultiMission {}
impl MultiMission {
    pub unsafe fn Draw_It(
        this: *const Self,
        mut _a0: i32,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut selected: bool,
        mut flags: TextPrintType,
    ) {
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if (((flags as i32) & (15)) == (TextPrintType_TPF_6PT_GRAD as i32))
            || (((flags as i32) & (15)) == (TextPrintType_TPF_EFNT as i32))
        {
            if selected {
                flags = (unsafe {
                    let _a: TextPrintType = flags;
                    operator_bitor_1(_a, TextPrintType_TPF_BRIGHT_COLOR)
                });
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = (((x) + (width)) - (1));
                    let _y2: i32 = (((y) + (height)) - (1));
                    GraphicPageClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_12))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*scheme).Shadow,
                    )
                });
            } else {
                if !(((flags as i32) & (TextPrintType_TPF_USE_GRAD_PAL as i32)) != 0) {
                    flags = (unsafe {
                        let _a: TextPrintType = flags;
                        operator_bitor_1(_a, TextPrintType_TPF_MEDIUM_COLOR)
                    });
                }
            }
            (unsafe {
                Conquer_Clip_Text_Print_42(
                    (*this).ScenarioDescription.as_ptr(),
                    (x as u32),
                    (y as u32),
                    scheme,
                    0_u32,
                    flags,
                    width,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _tabs_69)).as_mut_ptr())
                        .cast_const(),
                )
            });
        } else {
            (unsafe {
                Conquer_Clip_Text_Print_42(
                    (*this).ScenarioDescription.as_ptr(),
                    (x as u32),
                    (y as u32),
                    (if selected {
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_11))
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType)
                    } else {
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_11))
                            [(PlayerColorType_PCOLOR_GREY) as usize]
                            as *mut RemapControlType)
                    }),
                    0_u32,
                    flags,
                    width,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _tabs_69)).as_mut_ptr())
                        .cast_const(),
                )
            });
        }
    }
}
static mut _tabs_69: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [35, 60, 80, 100] });
impl MultiMission {
    pub unsafe fn Set_Description(this: *mut Self, mut description: *const libc::c_char) {
        if !((description).is_null()) {
            (unsafe {
                let ___dest: *mut libc::c_char = (*this).ScenarioDescription.as_mut_ptr();
                let ___n: usize = ((((::std::mem::size_of::<[libc::c_char; 44]>() as usize)
                    .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
                    as i32) as usize);
                strncpy_41(___dest, description, ___n)
            });
            (*this).ScenarioDescription[((((::std::mem::size_of::<[libc::c_char; 44]>() as usize)
                .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
                as i32)
                - (1)) as usize] = ('\0' as libc::c_char);
        }
    }
}
impl MultiMission {
    pub unsafe fn Set_Filename(this: *mut Self, mut filename: *const libc::c_char) {
        if !((filename).is_null()) {
            (unsafe {
                let ___dest: *mut libc::c_char = (*this).Filename.as_mut_ptr();
                let ___n: usize = ((((::std::mem::size_of::<[libc::c_char; 12]>() as usize)
                    .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
                    as i32) as usize);
                strncpy_41(___dest, filename, ___n)
            });
            (*this).Filename[((((::std::mem::size_of::<[libc::c_char; 12]>() as usize)
                .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
                as i32)
                - (1)) as usize] = ('\0' as libc::c_char);
        }
    }
}
impl MultiMission {
    pub unsafe fn Set_Digest(this: *mut Self, mut digest: *const libc::c_char) {
        if !((digest).is_null()) {
            (unsafe {
                let ___dest: *mut libc::c_char = (*this).Digest.as_mut_ptr();
                let ___n: usize = ((((::std::mem::size_of::<[libc::c_char; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
                    as i32) as usize);
                strncpy_41(___dest, digest, ___n)
            });
            (*this).Digest[((((::std::mem::size_of::<[libc::c_char; 32]>() as usize)
                .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
                as i32)
                - (1)) as usize] = ('\0' as libc::c_char);
        } else {
            (unsafe { strcpy_63((*this).Digest.as_mut_ptr(), c"NODIGEST".as_ptr()) });
        }
    }
}
impl MultiMission {
    pub unsafe fn Set_Official(this: *mut Self, mut official: bool) {
        (*this).IsOfficial = official;
    }
}
impl MultiMission {
    pub unsafe fn Set_Expansion(this: *mut Self, mut expansion: bool) {
        (*this).IsExpansion = expansion;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_22);
    std::cell::LazyCell::force(&*&raw const HouseTable_23);
    std::cell::LazyCell::force(&*&raw const AircraftTable_24);
    std::cell::LazyCell::force(&*&raw const AnimTable_25);
    std::cell::LazyCell::force(&*&raw const BuildingTable_26);
    std::cell::LazyCell::force(&*&raw const BulletTable_27);
    std::cell::LazyCell::force(&*&raw const InfantryTable_28);
    std::cell::LazyCell::force(&*&raw const UnitTable_29);
    std::cell::LazyCell::force(&*&raw const SchemeInstance_30);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_31);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_13);
    std::cell::LazyCell::force(&*&raw const Session_21);
    std::cell::LazyCell::force(&*&raw const Aircraft_4);
    std::cell::LazyCell::force(&*&raw const Anims_5);
    std::cell::LazyCell::force(&*&raw const Buildings_6);
    std::cell::LazyCell::force(&*&raw const Bullets_7);
    std::cell::LazyCell::force(&*&raw const Infantry_8);
    std::cell::LazyCell::force(&*&raw const Units_9);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_11);
    std::cell::LazyCell::force(&*&raw const LogicPage_12);
    std::cell::LazyCell::force(&*&raw const IniTable_32);
    std::cell::LazyCell::force(&*&raw const IniCount_33);
    std::cell::LazyCell::force(&*&raw const FileTable_34);
    std::cell::LazyCell::force(&*&raw const FileCount_35);
    std::cell::LazyCell::force(&*&raw const FindTable_36);
    std::cell::LazyCell::force(&*&raw const FindCount_37);
    std::cell::LazyCell::force(&*&raw const CurFindPattern_38);
    std::cell::LazyCell::force(&*&raw const CurFindIndex_39);
    std::cell::LazyCell::force(&*&raw const CountMin_15);
    std::cell::LazyCell::force(&*&raw const CountMax_16);
    std::cell::LazyCell::force(&*&raw const Descriptions_14);
    std::cell::LazyCell::force(&*&raw const GlobalPacketNames_17);
    std::cell::LazyCell::force(&*&raw const SerialPacketNames_18);
    std::cell::LazyCell::force(&*&raw const DialMethodCheck_19);
    std::cell::LazyCell::force(&*&raw const CallWaitStrings_20);
}
