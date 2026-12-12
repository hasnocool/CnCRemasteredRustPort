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
pub unsafe fn max_1(mut a: i32, mut b: i32) -> i32 {
    return (if ((a) > (b)) { a } else { b });
}
pub unsafe fn min_2(mut a: i32, mut b: i32) -> i32 {
    return (if ((a) < (b)) { a } else { b });
}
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
pub type DoType = libc::c_char;
pub const DoType_DO_NOTHING: DoType = -1;
pub const DoType_DO_STAND_READY: DoType = 0;
pub const DoType_DO_STAND_GUARD: DoType = 1;
pub const DoType_DO_PRONE: DoType = 2;
pub const DoType_DO_WALK: DoType = 3;
pub const DoType_DO_FIRE_WEAPON: DoType = 4;
pub const DoType_DO_LIE_DOWN: DoType = 5;
pub const DoType_DO_CRAWL: DoType = 6;
pub const DoType_DO_GET_UP: DoType = 7;
pub const DoType_DO_FIRE_PRONE: DoType = 8;
pub const DoType_DO_IDLE1: DoType = 9;
pub const DoType_DO_IDLE2: DoType = 10;
pub const DoType_DO_GUN_DEATH: DoType = 11;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 12;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 13;
pub const DoType_DO_GRENADE_DEATH: DoType = 14;
pub const DoType_DO_FIRE_DEATH: DoType = 15;
pub const DoType_DO_GESTURE1: DoType = 16;
pub const DoType_DO_SALUTE1: DoType = 17;
pub const DoType_DO_GESTURE2: DoType = 18;
pub const DoType_DO_SALUTE2: DoType = 19;
pub const DoType_DO_DOG_MAUL: DoType = 20;
pub const DoType_DO_COUNT: DoType = 21;
pub const DoType_DO_FIRST: DoType = 0;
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
pub struct DoInfoStruct {
    pub Frame: i32,
    pub Count: u8,
    pub Jump: u8,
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
pub struct MPlayerScoreType {
    pub Name: [libc::c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: i32,
}
pub unsafe fn Cardinal_To_Fixed_11(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_12(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(u32, to_u32, mut_ptr)]
pub struct TimerClass {
    pub Accumulated: i32,
    pub StartedTick: i32,
    pub StartedFlag: i32,
}
impl TimerClass {
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
    pub unsafe fn to_u32(this: *mut Self) -> u32 {
        return ((unsafe { TimerClass::Time(this) }) as u32);
    }
}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Accumulated).write(0);
        (&raw mut (*this).StartedTick).write(0);
        (&raw mut (*this).StartedFlag).write(0);
    }
}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = <TimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CountDownTimerClass {
    pub DelayTime: i32,
    pub Accumulated: i32,
    pub StartedTick: i32,
    pub StartedFlag: i32,
}
impl CountDownTimerClass {
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { CountDownTimerClass::Set(this, 0, start) });
    }
}
impl DefaultConstructibleUnsafe for CountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DelayTime).write(0);
        (&raw mut (*this).Accumulated).write(0);
        (&raw mut (*this).StartedTick).write(0);
        (&raw mut (*this).StartedFlag).write(0);
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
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
pub struct SystemTimerClass {}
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
#[cpp_into(i32, to_i32)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub DelayTime: i32,
    pub Accumulated: i32,
    pub StartedTick: i32,
    pub StartedFlag: i32,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).DelayTime = value;
        (*this).Accumulated = 0;
        (*this).StartedTick = (unsafe { CNC_Tick_Value_15() });
        (*this).StartedFlag = if (start != 0) { 1 } else { 0 };
        return (unsafe { CDTimerClass_SystemTimerClass_::Time((this).cast_const()) });
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut e: i32 = (((*this).Accumulated)
            + (if ((*this).StartedFlag != 0) {
                ((unsafe { CNC_Tick_Value_15() }) - ((*this).StartedTick))
            } else {
                0
            }));
        let mut r: i32 = (((*this).DelayTime) - (e));
        return (if ((r) > (0)) { r } else { 0 });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { CDTimerClass_SystemTimerClass_::Time(this) });
    }
    pub unsafe fn operator_assign_8(
        this: *mut Self,
        mut value: i32,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (unsafe { CDTimerClass_SystemTimerClass_::Set(this, value, 1) });
        return &mut (*this);
    }
}
impl DefaultConstructibleUnsafe for CDTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DelayTime).write(0);
        (&raw mut (*this).Accumulated).write(0);
        (&raw mut (*this).StartedTick).write(0);
        (&raw mut (*this).StartedFlag).write(0);
    }
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TTimerClass_SystemTimerClass_ {
    pub DelayTime: i32,
    pub Accumulated: i32,
    pub StartedTick: i32,
    pub StartedFlag: i32,
}
impl TTimerClass_SystemTimerClass_ {
    pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).DelayTime = value;
        (*this).Accumulated = 0;
        (*this).StartedTick = (unsafe { CNC_Tick_Value_15() });
        (*this).StartedFlag = if (start != 0) { 1 } else { 0 };
        return (unsafe { TTimerClass_SystemTimerClass_::Time((this).cast_const()) });
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        return (((*this).Accumulated)
            + (if ((*this).StartedFlag != 0) {
                ((unsafe { CNC_Tick_Value_15() }) - ((*this).StartedTick))
            } else {
                0
            }));
    }
    pub unsafe fn operator_assign_8(
        this: *mut Self,
        mut value: i32,
    ) -> *mut TTimerClass_SystemTimerClass_ {
        (unsafe { TTimerClass_SystemTimerClass_::Set(this, value, 1) });
        return &mut (*this);
    }
}
impl DefaultConstructibleUnsafe for TTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DelayTime).write(0);
        (&raw mut (*this).Accumulated).write(0);
        (&raw mut (*this).StartedTick).write(0);
        (&raw mut (*this).StartedFlag).write(0);
    }
}
impl Default for TTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TTimerClass_SystemTimerClass_ =
                    <TTimerClass_SystemTimerClass_>::zero_init();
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
pub struct MFCD {}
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
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub CNC_PageId: i32,
    pub CNC_Buffer: *mut u8,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct GraphicBufferClass {}
impl GraphicBufferClass {}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {}
}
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ColorRemapClass {
    pub RemapTable: *const ::libc::c_void,
}
impl DefaultConstructibleUnsafe for ColorRemapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RemapTable).write(std::ptr::null());
    }
}
impl Default for ColorRemapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ColorRemapClass = <ColorRemapClass>::zero_init();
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
pub struct DisplayClass {}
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
pub struct FileClass {
    pub CNC_OpenMode: i32,
    pub CNC_Pos: i32,
    pub CNC_Name: [libc::c_char; 64],
}
impl DestructibleUnsafe for FileClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct CCFileClass {}
impl CCFileClass {}
impl DestructibleUnsafe for CCFileClass {
    unsafe fn destroy(this: *mut Self) {}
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
pub struct HouseTypeClass {
    pub House: HousesType,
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
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub UnitsLost: u32,
    pub BuildingsLost: u32,
    pub HarvestedCredits: u32,
    pub InitialCredits: i32,
    pub CNC_AvailableMoney: i32,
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
pub struct ObjectClass {
    pub CNC_Owner: i32,
}
impl ObjectClass {
    pub unsafe fn Owner(this: *const Self) -> i32 {
        return ((*this).CNC_Owner);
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
pub struct LogicClass {}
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
pub struct InfantryTypeClass {
    pub DoControls: [DoInfoStruct; 21],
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
pub struct OptionsClass {
    pub Volume: i32,
    pub IsPaletteScroll: bool,
}
impl OptionsClass {
    pub unsafe fn Normalize_Sound(this: *const Self, mut volume: i32) -> i32 {
        return ((unsafe { Fixed_To_Cardinal_12((volume as u32), ((*this).Volume as u32)) })
            as i32);
    }
    pub unsafe fn Normalize_Volume(this: *const Self, mut volume: i32) -> i32 {
        return (volume);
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
pub struct ThemeClass {}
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
pub struct MapClass {
    pub UnitShadow: [u8; 256],
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                UnitShadow: [0_u8; 256],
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
pub struct SpecialClass {
    pub IsJurassic: u32,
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
pub struct MouseClass {}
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
pub struct KeyboardClass {}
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
pub struct NonCriticalRandomClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RGBClass {
    pub Red: u8,
    pub Green: u8,
    pub Blue: u8,
}
impl DefaultConstructibleUnsafe for RGBClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Red).write(0_u8);
        (&raw mut (*this).Green).write(0_u8);
        (&raw mut (*this).Blue).write(0_u8);
    }
}
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = <RGBClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PaletteClass {
    pub Colors: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index(this: *mut Self, mut i: i32) -> *mut RGBClass {
        return &mut ((*this).Colors[(i) as usize]);
    }
    pub unsafe fn Set(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Colors).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: RGBClass = <RGBClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).Colors[(i) as usize] = {
                        let mut __v: RGBClass = <RGBClass>::zero_init();
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                        __v
                    };
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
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
struct TextBlitClass_BlitEntryType {
    pub SourceX: i32,
    pub SourceY: i32,
    pub DestX: i32,
    pub DestY: i32,
    pub Width: i32,
    pub Height: i32,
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
pub struct TextBlitClass {
    BlitListo: [TextBlitClass_BlitEntryType; 128],
    Count: i32,
}
impl DestructibleUnsafe for TextBlitClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ScoreClass {
    pub Score: i32,
    pub NKilled: i32,
    pub GKilled: i32,
    pub CKilled: i32,
    pub NBKilled: i32,
    pub GBKilled: i32,
    pub CBKilled: i32,
    pub NHarvested: i32,
    pub GHarvested: i32,
    pub CHarvested: i32,
    pub ElapsedTime: u32,
    pub RealTime: TTimerClass_SystemTimerClass_,
    ChangingGun: *mut u8,
}
impl ScoreClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Score).write(0_i32);
        (&raw mut (*this).NKilled).write(0_i32);
        (&raw mut (*this).GKilled).write(0_i32);
        (&raw mut (*this).CKilled).write(0_i32);
        (&raw mut (*this).NBKilled).write(0_i32);
        (&raw mut (*this).GBKilled).write(0_i32);
        (&raw mut (*this).CBKilled).write(0_i32);
        (&raw mut (*this).NHarvested).write(0_i32);
        (&raw mut (*this).GHarvested).write(0_i32);
        (&raw mut (*this).CHarvested).write(0_i32);
        (&raw mut (*this).ElapsedTime).write(0_u32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RealTime);
        (&raw mut (*this).ChangingGun).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for ScoreClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Score).write(0_i32);
        (&raw mut (*this).NKilled).write(0_i32);
        (&raw mut (*this).GKilled).write(0_i32);
        (&raw mut (*this).CKilled).write(0_i32);
        (&raw mut (*this).NBKilled).write(0_i32);
        (&raw mut (*this).GBKilled).write(0_i32);
        (&raw mut (*this).CBKilled).write(0_i32);
        (&raw mut (*this).NHarvested).write(0_i32);
        (&raw mut (*this).GHarvested).write(0_i32);
        (&raw mut (*this).CHarvested).write(0_i32);
        (&raw mut (*this).ElapsedTime).write(0_u32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RealTime);
        (&raw mut (*this).ChangingGun).write(std::ptr::null_mut());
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
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ScoreAnimClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CDTimerClass_SystemTimerClass_,
    pub DataPtr: *const ::libc::c_void,
}
impl ScoreAnimClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut data: *const ::libc::c_void,
    ) {
        (&raw mut (*this).XPos).write(0_i32);
        (&raw mut (*this).YPos).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Timer);
        (&raw mut (*this).DataPtr).write(std::ptr::null());
        (*this).XPos = ((x) * (1));
        (*this).YPos = ((y) * (1));
        (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut (*this).Timer, 0) });
        (*this).DataPtr = data;
    }
}
impl DestructibleUnsafe for ScoreAnimClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).DataPtr = std::ptr::null();
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct ScoreCredsClass {
    pub Stage: i32,
    pub MaxStage: i32,
    pub TimerReset: i32,
    pub CashTurn: *const ::libc::c_void,
    pub Clock1: *const ::libc::c_void,
}
impl ScoreCredsClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut xpos: i32,
        mut ypos: i32,
        mut data: *const ::libc::c_void,
        mut maxval: i32,
        mut xtimer: i32,
    ) {
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).MaxStage).write(0_i32);
        (&raw mut (*this).TimerReset).write(0_i32);
        (&raw mut (*this).CashTurn).write(std::ptr::null());
        (&raw mut (*this).Clock1).write(std::ptr::null());
        (*this).Stage = 0;
        (*this).MaxStage = maxval;
        (*this).TimerReset = xtimer;
        (*this).Clock1 = (unsafe { MFCD::Retrieve(c"CLOCK1.AUD".as_ptr()) });
        (*this).CashTurn = (unsafe { MFCD::Retrieve(c"CASHTURN.AUD".as_ptr()) });
    }
}
impl DestructibleUnsafe for ScoreCredsClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).CashTurn = std::ptr::null();
        (*this).Clock1 = std::ptr::null();
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct ScoreTimeClass {
    pub Stage: i32,
    pub MaxStage: i32,
    pub TimerReset: i32,
}
impl ScoreTimeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut xpos: i32,
        mut ypos: i32,
        mut data: *const ::libc::c_void,
        mut maxval: i32,
        mut xtimer: i32,
    ) {
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).MaxStage).write(0_i32);
        (&raw mut (*this).TimerReset).write(0_i32);
        (*this).Stage = 0;
        (*this).MaxStage = maxval;
        (*this).TimerReset = xtimer;
    }
}
impl DestructibleUnsafe for ScoreTimeClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct ScorePrintClass {
    pub Background: i32,
    pub Stage: i32,
    pub PrimaryPalette: *const ::libc::c_void,
}
impl ScorePrintClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut string: *const ::libc::c_void,
        mut xpos: i32,
        mut ypos: i32,
        mut palette: *const ::libc::c_void,
        mut background: i32,
    ) {
        (&raw mut (*this).Background).write(0_i32);
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).PrimaryPalette).write(std::ptr::null());
        (*this).Background = background;
        (*this).PrimaryPalette = palette;
        (*this).Stage = 0;
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut string: i32,
        mut xpos: i32,
        mut ypos: i32,
        mut palette: *const ::libc::c_void,
        mut background: i32,
    ) {
        (&raw mut (*this).Background).write(0_i32);
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).PrimaryPalette).write(std::ptr::null());
        (*this).Background = background;
        (*this).PrimaryPalette = palette;
        (*this).Stage = 0;
    }
}
impl DestructibleUnsafe for ScorePrintClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).PrimaryPalette = std::ptr::null();
    }
}
static mut localstr_45: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char), (0 as libc::c_char)] });
static mut _whitepal_46: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
            (15 as libc::c_char),
        ]
    });
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct ScoreScaleClass {
    pub Stage: i32,
    pub Palette: *const libc::c_char,
}
impl ScoreScaleClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut string: *const ::libc::c_void,
        mut xpos: i32,
        mut ypos: i32,
        mut palette: *const libc::c_char,
    ) {
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).Palette).write(std::ptr::null());
        (*this).Palette = (&(*palette.offset((0) as isize)) as *const libc::c_char);
        (*this).Stage = 5;
    }
}
impl DestructibleUnsafe for ScoreScaleClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).Palette = std::ptr::null();
    }
}
static mut _destx_49: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 80, 107, 134, 180, 228] });
static mut _destw_50: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [6, 20, 30, 40, 60, 80] });
pub static mut PseudoSeenBuff_51: std::cell::LazyCell<*mut GraphicBufferClass> =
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
pub struct InfantryAnim {
    pub xpos: i32,
    pub ypos: i32,
    pub shapefile: *const ::libc::c_void,
    pub remap: *const ::libc::c_void,
    pub anim: i32,
    pub stage: i32,
    pub delay: libc::c_char,
    pub Class: *const InfantryTypeClass,
}
pub static mut InfantryMan_52: std::cell::LazyCell<[InfantryAnim; 10]> =
    std::cell::LazyCell::new(|| unsafe { [<InfantryAnim>::default(); 10] });
pub static mut Beepy6_53: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ControlQ_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StillUpdating_55: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScreenNames_56: std::cell::LazyCell<[*mut libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"ALI-TRAN.WSA".as_ptr()).cast_mut(),
            (c"SOV-TRAN.WSA".as_ptr()).cast_mut(),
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
pub struct Fame {
    pub name: [libc::c_char; 11],
    pub score: i32,
    pub level: i32,
    pub side: i32,
}
pub static mut ScoreObjs_47: std::cell::LazyCell<[*mut ScoreAnimClass; 8]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 8] });
impl ScoreAnimClass {}
impl ScoreTimeClass {}
impl ScoreCredsClass {}
impl ScorePrintClass {}
impl ScorePrintClass {}
impl ScoreScaleClass {}
pub unsafe fn Alloc_Object_57(mut obj: *mut ScoreAnimClass) -> i32 {
    let mut i: i32 = 0_i32;
    let mut ret: i32 = 0_i32;
    i = {
        ret = 0;
        ret
    };
    'loop_: while ((i) < (8)) {
        'for_body: {
            if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))[(i) as usize])
                .is_null())
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))[(i) as usize] = obj;
                ret = i;
                break 'loop_;
            }
        }
        i.postfix_inc();
    }
    return (ret);
}
pub static mut _bluepal_58: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        192_u8, 193_u8, 193_u8, 195_u8, 194_u8, 197_u8, 195_u8, 199_u8, 196_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 192_u8, 207_u8,
    ]
});
pub static mut _greenpal_59: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        112_u8, 113_u8, 124_u8, 115_u8, 125_u8, 117_u8, 126_u8, 119_u8, 127_u8, 121_u8, 122_u8,
        123_u8, 124_u8, 125_u8, 124_u8, 127_u8,
    ]
});
pub static mut _redpal_60: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        208_u8, 209_u8, 215_u8, 211_u8, 217_u8, 213_u8, 218_u8, 215_u8, 219_u8, 217_u8, 218_u8,
        219_u8, 220_u8, 221_u8, 214_u8, 223_u8,
    ]
});
pub static mut _yellowpal_61: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 0_u8, 236_u8, 0_u8, 235_u8, 0_u8, 234_u8, 0_u8, 233_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        237_u8, 0_u8,
    ]
});
impl ScoreClass {
    pub unsafe fn Presentation(this: *mut Self) {}
}
pub unsafe fn Cycle_Wait_Click_62(mut cycle: bool) {
    let mut counter: i32 = 0;
    let mut minclicks: i32 = 20;
    let mut timingtime: u32 = (unsafe {
        TimerClass::to_u32(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_14)))
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_38))),
        )
    });
    'loop_: while (minclicks != 0)
        || ((!(unsafe {
            KeyboardClass::Check(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_38))),
            )
        })) && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_54)) != 0)))
    {
        (unsafe { Call_Back_Delay_63(1) });
        if (minclicks != 0) {
            minclicks.postfix_dec();
            (unsafe {
                KeyboardClass::Clear(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_38))),
                )
            });
        }
        if cycle {
            counter = ((*counter.prefix_inc()) & (7));
            if ((counter) == (0))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_32)).IsPaletteScroll)
            {
                let mut rgb: RGBClass = (*(unsafe {
                    PaletteClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScorePalette_39)),
                        233,
                    )
                }));
                {
                    let mut i: i32 = 233;
                    'loop_: while ((i) < (237)) {
                        'for_body: {
                            (*(unsafe {
                                PaletteClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScorePalette_39,
                                    )),
                                    i,
                                )
                            })) = (*(unsafe {
                                PaletteClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScorePalette_39,
                                    )),
                                    ((i) + (1)),
                                )
                            }));
                        }
                        i.postfix_inc();
                    }
                }
                (*(unsafe {
                    PaletteClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScorePalette_39)),
                        237,
                    )
                })) = rgb;
                (unsafe {
                    PaletteClass::Set(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScorePalette_39)),
                    )
                });
            }
        }
    }
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_38))),
        )
    });
}
impl ScoreClass {
    unsafe fn Do_Nod_Buildings_Graph(this: *mut Self) {
        let mut shapenum: i32 = 0_i32;
        let mut ramboclass: *const InfantryTypeClass = std::ptr::null();
        let mut factptr: *const ::libc::c_void = (unsafe { MFCD::Retrieve(c"POWR.SHP".as_ptr()) });
        let mut rmboptr: *const ::libc::c_void = (unsafe { MFCD::Retrieve(c"E7.SHP".as_ptr()) });
        let mut fball1ptr: *const ::libc::c_void =
            (unsafe { MFCD::Retrieve(c"FBALL1.SHP".as_ptr()) });
        ramboclass = (unsafe { InfantryTypeClass::As_Reference(InfantryType_INFANTRY_TANYA) });
        (unsafe {
            GraphicViewPortClass::Blit_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
            )
        });
        (unsafe {
            Set_Logic_Page_41(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)))
        });
        (unsafe { Call_Back_Delay_63(30) });
        (unsafe {
            Set_Font_Palette_48(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        (unsafe {
            GraphicViewPortClass::Print_5(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                0,
                ((256) + (16)),
                ((128) + (10)),
                0,
                0,
            )
        });
        (unsafe {
            Set_Font_Palette_48(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_58)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        (unsafe {
            GraphicViewPortClass::Print_5(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                0,
                ((256) + (16)),
                ((128) + (22)),
                0,
                0,
            )
        });
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (98)) {
            'for_body: {
                (unsafe {
                    let _dest: *mut GraphicViewPortClass =
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19));
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        _dest,
                        256,
                        128,
                        0,
                        0,
                        ((320) - (256)),
                        48,
                    )
                });
                shapenum = 0;
                if ((i) >= (60)) {
                    shapenum = ((unsafe { Extract_Shape_Count_64(factptr) }) - (2));
                    if ((i) == (60)) {
                        (unsafe { Shake_The_Screen_65(6) });
                        (unsafe { Sound_Effect_66(82, 1, 1, 0) });
                    }
                    if ((i) > (65)) {
                        shapenum = ((unsafe { Extract_Shape_Count_64(factptr) }) - (1));
                    }
                }
                if ((i) < (68)) {
                    (unsafe {
                        CC_Draw_Shape_43(
                            factptr,
                            shapenum,
                            0,
                            0,
                            0,
                            (((4096) | (256)) | (16)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                                [(PlayerColorType_PCOLOR_GOLD) as usize]
                                .RemapTable,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_17))
                                .as_mut_ptr()
                                as *const ::libc::c_void),
                        )
                    });
                }
                if ((i) >= (61)) {
                    let mut firecount: i32 = (unsafe { Extract_Shape_Count_64(fball1ptr) });
                    let mut shapeindex: i32 = (((i) - (61)) / (2));
                    if ((shapeindex) < (firecount)) {
                        (unsafe {
                            CC_Draw_Shape_43(
                                fball1ptr,
                                shapeindex,
                                10,
                                10,
                                0,
                                ((32) | (16)),
                                std::ptr::null(),
                                std::ptr::null(),
                            )
                        });
                    }
                    if ((i) > (64)) {
                        shapeindex = (((i) - (64)) / (2));
                        if ((shapeindex) < (firecount)) {
                            (unsafe {
                                CC_Draw_Shape_43(
                                    fball1ptr,
                                    shapeindex,
                                    50,
                                    30,
                                    0,
                                    ((32) | (16)),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                )
                            });
                        }
                    }
                }
                (unsafe {
                    let _shapenum: i32 = ((((((*ramboclass).DoControls[(DoType_DO_WALK) as usize]
                        .Frame)
                        + (((*ramboclass).DoControls[(DoType_DO_WALK) as usize].Jump as i32) * (6)))
                        as u32)
                        .wrapping_add(
                            (((i as u32) >> (1)).wrapping_rem(
                                ((*ramboclass).DoControls[(DoType_DO_WALK) as usize].Count as u32),
                            )),
                        )) as i32);
                    let _x: i32 = ((i) + (32));
                    CC_Draw_Shape_43(
                        rmboptr,
                        _shapenum,
                        _x,
                        40,
                        0,
                        ((((256) | (32)) | (16)) | (4096)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                            [(PlayerColorType_PCOLOR_RED) as usize]
                            .RemapTable,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_17))
                            .as_mut_ptr() as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        0,
                        0,
                        256,
                        128,
                        ((320) - (256)),
                        48,
                    )
                });
                (unsafe { Call_Back_Delay_63(1) });
            }
            i.postfix_inc();
        }
        i = (unsafe {
            let _a: i32 = (*this).GBKilled;
            let _b: i32 = (*this).NBKilled;
            max_1(_a, _b)
        });
        {
            let mut q: i32 = 0;
            'loop_: while ((q) <= (i)) {
                'for_body: {
                    (unsafe {
                        Set_Font_Palette_48(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                                as *const ::libc::c_void),
                        )
                    });
                    (unsafe {
                        let _max: i32 = (*this).NBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (16)),
                            ((128) + (10)),
                        )
                    });
                    (unsafe {
                        Set_Font_Palette_48(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_58)).as_ptr()
                                as *const ::libc::c_void),
                        )
                    });
                    (unsafe {
                        let _max: i32 = (*this).GBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (16)),
                            ((128) + (22)),
                        )
                    });
                    (unsafe {
                        Play_Sample_42(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_53)),
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Volume(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_32,
                                    )),
                                    60,
                                )
                            }),
                        )
                    });
                    (unsafe { Call_Back_Delay_63(1) });
                }
                q.postfix_inc();
            }
        }
        (unsafe {
            Set_Font_Palette_48(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).NBKilled;
            let _max: i32 = (*this).NBKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((256) + (16)),
                ((128) + (10)),
            )
        });
        (unsafe {
            Set_Font_Palette_48(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_58)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).GBKilled;
            let _max: i32 = (*this).GBKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((256) + (16)),
                ((128) + (22)),
            )
        });
    }
}
impl ScoreClass {
    unsafe fn Do_GDI_Graph(
        this: *mut Self,
        mut yellowptr: *const ::libc::c_void,
        mut redptr: *const ::libc::c_void,
        mut gkilled: i32,
        mut nkilled: i32,
        mut ypos: i32,
    ) {
        let mut i: i32 = 0_i32;
        let mut maxval: i32 = 0_i32;
        let mut xpos: i32 = 173;
        let mut gdikilled: i32 = gkilled;
        let mut nodkilled: i32 = nkilled;
        maxval = (unsafe { max_1(gdikilled, nodkilled) });
        if !(maxval != 0) {
            maxval = 1;
        }
        gdikilled = (((gdikilled) * (118)) / (maxval));
        nodkilled = (((nodkilled) * (118)) / (maxval));
        if ((maxval) < (20)) {
            gdikilled = ((gkilled) * (5));
            nodkilled = ((nkilled) * (5));
        }
        maxval = (unsafe { max_1(gdikilled, nodkilled) });
        if !(maxval != 0) {
            maxval = 1;
        }
        (unsafe {
            Set_Logic_Page_41(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)))
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                0,
                0,
                ((124) * (1)),
                ((9) * (1)),
                0_u8,
            )
        });
        (unsafe { CC_Draw_Shape_43(redptr, 119, 0, 0, 0, 16, std::ptr::null(), std::ptr::null()) });
        (unsafe {
            Set_Logic_Page_41(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)))
        });
        (unsafe {
            Set_Font_Palette_48(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_58)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        i = 1;
        'loop_: while ((i) <= (gdikilled)) {
            'for_body: {
                if ((i) != (gdikilled)) {
                    (unsafe {
                        CC_Draw_Shape_43(
                            yellowptr,
                            i,
                            ((xpos) * (1)),
                            ((ypos) * (1)),
                            0,
                            16,
                            std::ptr::null(),
                            std::ptr::null(),
                        )
                    });
                } else {
                    (unsafe {
                        GraphicViewPortClass::Blit_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                            0,
                            0,
                            ((xpos) * (1)),
                            ((ypos) * (1)),
                            (((3) + (gdikilled)) * (1)),
                            ((8) * (1)),
                        )
                    });
                }
                (unsafe {
                    let _percent: i32 = (((i) * (gkilled)) / (maxval));
                    let _max: i32 = gkilled;
                    ScoreClass::Count_Up_Print(
                        this,
                        (c"%d".as_ptr()).cast_mut(),
                        _percent,
                        _max,
                        297,
                        ((ypos) + (2)),
                    )
                });
                (unsafe {
                    Play_Sample_42(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_53)),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Volume(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_32,
                                )),
                                60,
                            )
                        }),
                    )
                });
                (unsafe { Call_Back_Delay_63(2) });
            }
            i.postfix_inc();
        }
        (unsafe {
            CC_Draw_Shape_43(
                yellowptr,
                gdikilled,
                ((xpos) * (1)),
                ((ypos) * (1)),
                0,
                16,
                std::ptr::null(),
                std::ptr::null(),
            )
        });
        (unsafe {
            let _percent: i32 = gkilled;
            let _max: i32 = gkilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                297,
                ((ypos) + (2)),
            )
        });
        (unsafe { Call_Back_Delay_63(40) });
        (unsafe {
            Set_Font_Palette_48(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        i = 1;
        'loop_: while ((i) <= (nodkilled)) {
            'for_body: {
                if ((i) != (nodkilled)) {
                    (unsafe {
                        CC_Draw_Shape_43(
                            redptr,
                            i,
                            ((xpos) * (1)),
                            (((ypos) + (12)) * (1)),
                            0,
                            16,
                            std::ptr::null(),
                            std::ptr::null(),
                        )
                    });
                } else {
                    (unsafe {
                        GraphicViewPortClass::Blit_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                            0,
                            0,
                            ((xpos) * (1)),
                            (((ypos) + (12)) * (1)),
                            (((3) + (nodkilled)) * (1)),
                            ((8) * (1)),
                        )
                    });
                }
                (unsafe {
                    let _percent: i32 = (((i) * (nkilled)) / (maxval));
                    let _max: i32 = nkilled;
                    ScoreClass::Count_Up_Print(
                        this,
                        (c"%d".as_ptr()).cast_mut(),
                        _percent,
                        _max,
                        297,
                        ((ypos) + (14)),
                    )
                });
                (unsafe {
                    Play_Sample_42(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_53)),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Volume(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_32,
                                )),
                                60,
                            )
                        }),
                    )
                });
                (unsafe { Call_Back_Delay_63(2) });
            }
            i.postfix_inc();
        }
        (unsafe {
            CC_Draw_Shape_43(
                redptr,
                nodkilled,
                ((xpos) * (1)),
                (((ypos) + (12)) * (1)),
                0,
                16,
                std::ptr::null(),
                std::ptr::null(),
            )
        });
        (unsafe {
            let _percent: i32 = nkilled;
            let _max: i32 = nkilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                297,
                ((ypos) + (14)),
            )
        });
        (unsafe { Call_Back_Delay_63(40) });
    }
}
impl ScoreClass {
    unsafe fn Do_Nod_Casualties_Graph(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut gdikilled: i32 = 0_i32;
        let mut nodkilled: i32 = 0_i32;
        let mut maxval: i32 = 0_i32;
        let mut e1ptr: *const ::libc::c_void = (unsafe { MFCD::Retrieve(c"E1.SHP".as_ptr()) });
        gdikilled = (*this).GKilled;
        nodkilled = (*this).NKilled;
        maxval = (unsafe { max_1(gdikilled, nodkilled) });
        if !(maxval != 0) {
            maxval = 1;
        }
        if ((gdikilled) > ((318) - (266))) || ((nodkilled) > ((318) - (266))) {
            gdikilled = (((gdikilled) * ((318) - (266))) / (maxval));
            nodkilled = (((nodkilled) * ((318) - (266))) / (maxval));
        }
        maxval = (unsafe { max_1(gdikilled, nodkilled) });
        if !(maxval != 0) {
            maxval = 1;
        }
        let mut r: i32 = ((10) / (2));
        i = 0;
        'loop_: while ((i) < ((10) / (2))) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (0)) as usize]
                    .xpos = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .xpos = (((i) * (10)) + (7));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .xpos
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (0)) as usize]
                    .ypos = 11;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (r)) as usize]
                    .ypos = 21;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (0)) as usize]
                    .shapefile = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .shapefile = e1ptr;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .shapefile
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (0)) as usize]
                    .remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                    [(PlayerColorType_PCOLOR_RED) as usize]
                    .RemapTable;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (r)) as usize]
                    .remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                    [(PlayerColorType_PCOLOR_BLUE) as usize]
                    .RemapTable;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (0)) as usize]
                    .anim = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .anim = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .anim
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (0)) as usize]
                    .stage = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .stage = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .stage
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (0)) as usize]
                    .delay = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .delay = (((unsafe {
                        NonCriticalRandomClass::to_u32(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut NonCriticalRandomNumber_37,
                            )),
                        )
                    }) & (31_u32)) as libc::c_char);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .delay
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [((i) + (0)) as usize]
                    .Class = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .Class =
                        (unsafe { InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E1) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [((i) + (r)) as usize]
                        .Class
                };
            }
            i.postfix_inc();
        }
        (unsafe { Draw_InfantryMen_67() });
        (unsafe {
            GraphicViewPortClass::Blit_9(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                0,
                0,
                266,
                88,
                ((320) - (266)),
                34,
            )
        });
        (unsafe { Call_Back_Delay_63(40) });
        i = 1;
        'loop_: while ((i) <= (maxval)) {
            'for_body: {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (3)) {
                        'for_body: {
                            (unsafe { Draw_InfantryMen_67() });
                            (unsafe { Draw_Bar_Graphs_68(i, nodkilled, gdikilled) });
                            (unsafe {
                                GraphicViewPortClass::Blit_9(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_19,
                                    )),
                                    &mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut SeenPage_24,
                                    )),
                                    0,
                                    0,
                                    266,
                                    88,
                                    ((320) - (266)),
                                    34,
                                )
                            });
                            (unsafe {
                                Set_Font_Palette_48(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60))
                                        .as_ptr()
                                        as *const ::libc::c_void),
                                )
                            });
                            (unsafe {
                                let _percent: i32 = (((i) * ((*this).NKilled)) / (maxval));
                                let _max: i32 = (*this).NKilled;
                                ScoreClass::Count_Up_Print(
                                    this,
                                    (c"%d".as_ptr()).cast_mut(),
                                    _percent,
                                    _max,
                                    ((184) + (64)),
                                    ((88) + (2)),
                                )
                            });
                            (unsafe {
                                Set_Font_Palette_48(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_58))
                                        .as_ptr()
                                        as *const ::libc::c_void),
                                )
                            });
                            (unsafe {
                                let _percent: i32 = (((i) * ((*this).GKilled)) / (maxval));
                                let _max: i32 = (*this).GKilled;
                                ScoreClass::Count_Up_Print(
                                    this,
                                    (c"%d".as_ptr()).cast_mut(),
                                    _percent,
                                    _max,
                                    ((184) + (64)),
                                    ((88) + (14)),
                                )
                            });
                            (unsafe { Call_Back_Delay_63(3) });
                        }
                        index.postfix_inc();
                    }
                }
                (unsafe {
                    Play_Sample_42(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_53)),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Volume(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_32,
                                )),
                                60,
                            )
                        }),
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe {
            Set_Font_Palette_48(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).NKilled;
            let _max: i32 = (*this).NKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((184) + (64)),
                ((88) + (2)),
            )
        });
        (unsafe {
            Set_Font_Palette_48(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_58)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).GKilled;
            let _max: i32 = (*this).GKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((184) + (64)),
                ((88) + (14)),
            )
        });
        let mut k: i32 = 1;
        'loop_: while (k != 0) {
            i = {
                k = 0;
                k
            };
            'loop_: while ((i) < (10)) {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                        [(i) as usize]
                        .anim)
                        >= (DoType_DO_GUN_DEATH as i32))
                    {
                        k = 1;
                    }
                }
                i.postfix_inc();
            }
            if (k != 0) {
                (unsafe { Draw_InfantryMen_67() });
            }
            (unsafe { Draw_Bar_Graphs_68(maxval, nodkilled, gdikilled) });
            (unsafe {
                GraphicViewPortClass::Blit_9(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                    0,
                    0,
                    266,
                    88,
                    ((320) - (266)),
                    34,
                )
            });
            (unsafe { Call_Back_Delay_63(1) });
        }
    }
}
impl ScoreClass {
    unsafe fn Show_Credits(this: *mut Self, mut house: i32, mut pal: *const libc::c_char) {
        let mut credobj: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut minval: i32 = 0_i32;
        let mut add: i32 = 0_i32;
        let mut credshape: *const ::libc::c_void = (unsafe {
            MFCD::Retrieve(
                (*if (house != 0) {
                    (&c"CREDSU.SHP" as *const [libc::c_char; 11])
                } else {
                    (&c"CREDSA.SHP" as *const [libc::c_char; 11])
                })
                .as_ptr(),
            )
        });
        (unsafe {
            Alloc_Object_57({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    281,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credtx_73))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credty_74))[(house) as usize],
                    (pal as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_63(15) });
        credobj = (unsafe {
            Alloc_Object_57({
                let __p: *mut ScoreCredsClass = Box::leak(Box::new(<ScoreCredsClass>::zero_init()));
                ScoreCredsClass::construct(
                    __p,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credsx_69))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credsy_70))[(house) as usize],
                    credshape,
                    32,
                    2,
                );
                __p
            })
        });
        minval = ((unsafe {
            HouseClass::Available_Money(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_30))
                    .cast_const()),
            )
        }) / (100));
        i = -50_i32;
        let mut __do_while = true;
        'loop_: while __do_while
            || ((i)
                < (unsafe {
                    HouseClass::Available_Money(
                        &raw const (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PlayerPtr_30,
                        ))
                        .cast_const()),
                    )
                }))
        {
            __do_while = false;
            add = 5;
            if (((unsafe {
                HouseClass::Available_Money(
                    &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_30))
                        .cast_const()),
                )
            }) - (i))
                > (100))
            {
                add += 15;
            }
            if (((unsafe {
                HouseClass::Available_Money(
                    &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_30))
                        .cast_const()),
                )
            }) - (i))
                > (500))
            {
                add += 30;
            }
            if (((unsafe {
                HouseClass::Available_Money(
                    &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_30))
                        .cast_const()),
                )
            }) - (i))
                > (1000))
            {
                add += ((unsafe {
                    HouseClass::Available_Money(
                        &raw const (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PlayerPtr_30,
                        ))
                        .cast_const()),
                    )
                }) / (40));
            }
            if ((add) < (minval)) {
                add = minval;
            }
            i += add;
            if ((i) < (0)) {
                i = 0;
            }
            (unsafe { Set_Font_Palette_48((pal as *const ::libc::c_void)) });
            (unsafe {
                let _xpos: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credpx_71))[(house) as usize];
                let _ypos: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credpy_72))[(house) as usize];
                ScoreClass::Count_Up_Print(
                    this,
                    (c"%d".as_ptr()).cast_mut(),
                    i,
                    (unsafe {
                        HouseClass::Available_Money(
                            &raw const (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_30,
                            ))
                            .cast_const()),
                        )
                    }),
                    _xpos,
                    _ypos,
                )
            });
            (unsafe { Call_Back_Delay_63(2) });
        }
        {
            let __p =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))[(credobj) as usize];
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))[(credobj) as usize] =
            std::ptr::null_mut();
    }
}
static mut _credsx_69: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [276, 276] });
static mut _credsy_70: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [173, 58] });
static mut _credpx_71: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [228, 236] });
static mut _credpy_72: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [((189) - (12)), 74] });
static mut _credtx_73: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [182, 182] });
static mut _credty_74: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [((179) - (12)), 62] });
impl ScoreClass {
    unsafe fn Print_Minutes(this: *mut Self, mut minutes: i32) {
        let mut str: [libc::c_char; 20] = [(0 as libc::c_char); 20];
        if ((minutes) >= (60)) {
            if (((minutes) / (60)) > (9)) {
                minutes = (((9) * (60)) + (59));
            }
            (unsafe {
                sprintf_75(
                    str.as_mut_ptr(),
                    (unsafe { Text_String_76(282) }),
                    Box::new([((minutes) / (60)).into(), ((minutes) % (60)).into()]),
                )
            });
        } else {
            (unsafe {
                sprintf_75(
                    str.as_mut_ptr(),
                    (unsafe { Text_String_76(283) }),
                    Box::new([(minutes).into()]),
                )
            });
        }
        (unsafe {
            GraphicViewPortClass::Print_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                (str.as_mut_ptr()).cast_const(),
                ((275) * (1)),
                ((9) * (1)),
                0,
                0,
            )
        });
    }
}
impl ScoreClass {
    unsafe fn Count_Up_Print(
        this: *mut Self,
        mut str: *mut libc::c_char,
        mut percent: i32,
        mut maxval: i32,
        mut xpos: i32,
        mut ypos: i32,
    ) {
        let mut destbuf: [libc::c_char; 64] = [(0 as libc::c_char); 64];
        (unsafe {
            sprintf_75(
                destbuf.as_mut_ptr(),
                (str).cast_const(),
                Box::new([(if ((percent) <= (maxval)) {
                    percent
                } else {
                    maxval
                })
                .into()]),
            )
        });
        (unsafe {
            GraphicViewPortClass::Print_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                (destbuf.as_mut_ptr()).cast_const(),
                ((xpos) * (1)),
                ((ypos) * (1)),
                0,
                12,
            )
        });
    }
}
impl ScoreClass {
    unsafe fn Input_Name(
        this: *mut Self,
        mut str: *mut libc::c_char,
        mut xpos: i32,
        mut ypos: i32,
        mut pal: *const libc::c_char,
    ) {
        let mut key: i32 = 0;
        let mut ascii: i32 = 0_i32;
        let mut index: i32 = 0;
        let mut keystrok: *const ::libc::c_void =
            (unsafe { MFCD::Retrieve(c"KEYSTROK.AUD".as_ptr()) });
        (unsafe {
            GraphicViewPortClass::Blit_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
            )
        });
        (unsafe {
            let _dest: *mut GraphicViewPortClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19));
            GraphicViewPortClass::Blit_9(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                _dest,
                0,
                ((100) * (1)),
                0,
                0,
                ((100) * (1)),
                ((100) * (1)),
            )
        });
        let mut __do_while = true;
        'loop_: while __do_while || ((key) != (13)) {
            __do_while = false;
            (unsafe { Call_Back_77() });
            (unsafe { Animate_Score_Objs_78() });
            (unsafe { Animate_Cursor_79(index, ypos) });
            if (unsafe {
                KeyboardClass::Check(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_38))),
                )
            }) {
                key = ((unsafe {
                    let _key: i32 = (unsafe {
                        KeyboardClass::Get(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_38,
                            ))),
                        )
                    });
                    KeyboardClass::To_ASCII(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_38))),
                        _key,
                    )
                }) & (255));
                (unsafe { Call_Back_77() });
                if ((index) == ((11) - (2))) {
                    'loop_: while (unsafe {
                        KeyboardClass::Check(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_38,
                            ))),
                        )
                    }) {
                        (unsafe {
                            KeyboardClass::Get(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_38,
                                ))),
                            )
                        });
                    }
                }
                if ((key) == (8)) && ((index) == ((11) - (2))) {
                    if ((*str.offset((index) as isize)) != 0)
                        && (((*str.offset((index) as isize)) as i32) != (32))
                    {
                        key = 32;
                    }
                }
                if ((key) == (8)) {
                    if (index != 0) {
                        (*str.offset((*index.prefix_dec()) as isize)) = (0 as libc::c_char);
                        let mut xposindex6: i32 = (((xpos) + ((index) * (6))) * (1));
                        (unsafe {
                            let _sx: i32 = xposindex6;
                            let _sy: i32 = (((ypos) - (100)) * (1));
                            let _dx: i32 = xposindex6;
                            let _dy: i32 = ((ypos) * (1));
                            GraphicViewPortClass::Blit_9(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_19,
                                )),
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                ((6) * (1)),
                                ((6) * (1)),
                            )
                        });
                        (unsafe {
                            let _dest: *mut GraphicViewPortClass =
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19));
                            let _sx: i32 = xposindex6;
                            let _sy: i32 = (((ypos) - (100)) * (1));
                            let _dx: i32 = xposindex6;
                            let _dy: i32 = ((ypos) * (1));
                            GraphicViewPortClass::Blit_9(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_19,
                                )),
                                _dest,
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                ((6) * (1)),
                                ((6) * (1)),
                            )
                        });
                    }
                } else if ((key) != (13)) {
                    ascii = key;
                    if ((ascii) >= (('a' as libc::c_char) as i32))
                        && ((ascii) <= (('z' as libc::c_char) as i32))
                    {
                        ascii -= ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32));
                    }
                    if (((ascii) >= (('!' as libc::c_char) as i32)) && ((ascii) <= (126)))
                        || ((ascii) == ((' ' as libc::c_char) as i32))
                    {
                        (unsafe {
                            let _sx: i32 = (((xpos) + ((index) * (6))) * (1));
                            let _sy: i32 = (((ypos) - (100)) * (1));
                            let _dx: i32 = (((xpos) + ((index) * (6))) * (1));
                            let _dy: i32 = ((ypos) * (1));
                            GraphicViewPortClass::Blit_9(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_19,
                                )),
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                ((6) * (1)),
                                ((6) * (1)),
                            )
                        });
                        (unsafe {
                            let _dest: *mut GraphicViewPortClass =
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19));
                            let _sx: i32 = (((xpos) + ((index) * (6))) * (1));
                            let _sy: i32 = (((ypos) - (100)) * (1));
                            let _dx: i32 = (((xpos) + ((index) * (6))) * (1));
                            let _dy: i32 = ((ypos) * (1));
                            GraphicViewPortClass::Blit_9(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_19,
                                )),
                                _dest,
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                ((6) * (1)),
                                ((6) * (1)),
                            )
                        });
                        (*str.offset((index) as isize)) = (ascii as libc::c_char);
                        (*str.offset(((index) + (1)) as isize)) = (0 as libc::c_char);
                        let mut objindex: i32 = 0_i32;
                        (unsafe {
                            Play_Sample_42(
                                keystrok,
                                255,
                                (unsafe {
                                    OptionsClass::Normalize_Volume(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_32,
                                        )),
                                        105,
                                    )
                                }),
                            )
                        });
                        objindex = (unsafe {
                            Alloc_Object_57({
                                let __p: *mut ScoreScaleClass =
                                    Box::leak(Box::new(<ScoreScaleClass>::zero_init()));
                                ScoreScaleClass::construct(
                                    __p,
                                    (str.offset((index) as isize) as *const ::libc::c_void),
                                    ((xpos) + ((index) * (6))),
                                    ypos,
                                    pal,
                                );
                                __p
                            })
                        });
                        'loop_: while !((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ScoreObjs_47,
                        ))[(objindex) as usize])
                            .is_null()
                        {
                            (unsafe { Call_Back_Delay_63(1) });
                        }
                        if ((index) < ((11) - (2))) {
                            index.postfix_inc();
                        }
                    }
                }
            }
        }
    }
}
pub unsafe fn Animate_Cursor_79(mut pos: i32, mut ypos: i32) {
    ypos += 6;
    ypos *= 1;
    if ((pos) != (*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_80))) {
        (unsafe {
            let _sx: i32 = (((11)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_80)) * (6)))
                * (1));
            let _sy: i32 = ((ypos) - ((100) * (1)));
            let _dx: i32 = (((11)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_80)) * (6)))
                * (1));
            let _dy: i32 = ypos;
            GraphicViewPortClass::Blit_9(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                _sx,
                _sy,
                _dx,
                _dy,
                ((6) * (1)),
                ((1) * (1)),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_80)) = pos;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _state_81)) = 0;
    }
    (unsafe {
        let _sx: i32 = (((11) + ((pos) * (6))) * (1));
        let _sy: i32 = ypos;
        let _dx: i32 = ((((11) + ((pos) * (6))) + (5)) * (1));
        let _dy: i32 = ypos;
        GraphicViewPortClass::Draw_Line(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
            _sx,
            _sy,
            _dx,
            _dy,
            (if ((*std::cell::LazyCell::force_mut(&mut *&raw mut _state_81)) != 0) {
                10
            } else {
                0
            } as u8),
        )
    });
    if !((unsafe {
        CDTimerClass_SystemTimerClass_::to_i32(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _timer_82)),
        )
    }) != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _state_81)) ^= 1;
        (unsafe {
            CDTimerClass_SystemTimerClass_::operator_assign_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _timer_82)),
                5,
            )
        });
    }
}
static mut _lastpos_80: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut _state_81: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut _timer_82: std::cell::LazyCell<CDTimerClass_SystemTimerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                <CDTimerClass_SystemTimerClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn Draw_InfantryMen_67() {
    let mut k: i32 = 0_i32;
    (unsafe {
        let _dest: *mut GraphicViewPortClass =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19));
        GraphicViewPortClass::Blit_9(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
            _dest,
            266,
            88,
            0,
            0,
            ((320) - (266)),
            34,
        )
    });
    (unsafe {
        Set_Logic_Page_41(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)))
    });
    k = 0;
    'loop_: while ((k) < (10)) {
        'for_body: {
            (unsafe { Draw_InfantryMan_83(k) });
        }
        k.postfix_inc();
    }
}
pub unsafe fn Draw_InfantryMan_83(mut index: i32) {
    let mut stage: i32 = 0_i32;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize].anim)
        == (-1_i32))
    {
        return;
    }
    stage = (((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize]
        .stage)
        + ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize]
            .Class)
            .DoControls[((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
            [(index) as usize]
            .anim) as usize]
            .Frame));
    (unsafe {
        let _shapefile: *const ::libc::c_void =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize]
                .shapefile;
        let _x: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize].xpos;
        let _y: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize].ypos;
        let _fadingdata: *const ::libc::c_void =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize]
                .remap;
        CC_Draw_Shape_43(
            _shapefile,
            stage,
            _x,
            _y,
            0,
            ((((256) | (32)) | (16)) | (4096)),
            _fadingdata,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_17)).as_mut_ptr()
                as *const ::libc::c_void),
        )
    });
    if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize]
        .delay
        .prefix_dec()) as i32)
        <= (0))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize].delay =
            (3 as libc::c_char);
        if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize]
            .stage
            .prefix_inc())
            >= ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                [(index) as usize]
                .Class)
                .DoControls[((*std::cell::LazyCell::force_mut(
                &mut *&raw mut InfantryMan_52,
            ))[(index) as usize]
                .anim) as usize]
                .Count as i32))
        {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                [(index) as usize]
                .anim)
                >= (DoType_DO_GUN_DEATH as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                    [(index) as usize]
                    .anim = -1_i32;
            } else {
                (unsafe { New_Infantry_Anim_84(index, (DoType_DO_STAND_READY as i32)) });
            }
        }
    }
}
pub unsafe fn New_Infantry_Anim_84(mut index: i32, mut anim: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize].anim = anim;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize].stage = 0;
    if ((anim) >= (DoType_DO_GUN_DEATH as i32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize].delay =
            (1 as libc::c_char);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))[(index) as usize].delay =
            (((unsafe {
                NonCriticalRandomClass::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut NonCriticalRandomNumber_37,
                    )),
                )
            }) & (15_u32)) as libc::c_char);
    }
}
pub unsafe fn Draw_Bar_Graphs_68(mut i: i32, mut gkilled: i32, mut nkilled: i32) {
    if (gkilled != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23))),
                0,
                ((0) + ((4) * (1))),
                ((0) + ((unsafe { min_2(i, gkilled) }) * (1))),
                ((0) + ((5) * (1))),
                8_u8,
            )
        });
        (unsafe {
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23))),
                ((0) + ((1) * (1))),
                ((0) + ((6) * (1))),
                ((((0) + (unsafe { min_2(i, gkilled) })) + (1)) * (1)),
                ((0) + ((6) * (1))),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 =
                ((((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })) + (1)) * (1));
            let _dx: i32 = ((((0) + (unsafe { min_2(i, gkilled) })) + (1)) * (1));
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23))),
                _sx,
                ((0) + ((5) * (1))),
                _dx,
                ((0) + ((5) * (1))),
                0_u8,
            )
        });
        if ((i) <= (gkilled)) {
            let mut anim: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                [((i) / (11)) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_84(
                            ((i) / (11)),
                            (((DoType_DO_GUN_DEATH as u32).wrapping_add(
                                ((unsafe {
                                    NonCriticalRandomClass::to_u32(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut NonCriticalRandomNumber_37,
                                        )),
                                    )
                                }) & (3_u32)),
                            )) as i32),
                        )
                    });
                } else {
                    (unsafe { New_Infantry_Anim_84(((i) / (11)), (DoType_DO_GUN_DEATH as i32)) });
                }
            }
        }
    }
    if (nkilled != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23))),
                0,
                ((0) + ((16) * (1))),
                ((0) + ((unsafe { min_2(i, nkilled) }) * (1))),
                ((0) + ((17) * (1))),
                9_u8,
            )
        });
        (unsafe {
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23))),
                ((0) + ((1) * (1))),
                ((0) + ((18) * (1))),
                ((((0) + (unsafe { min_2(i, nkilled) })) + (1)) * (1)),
                ((0) + ((18) * (1))),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 =
                ((((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })) + (1)) * (1));
            let _dx: i32 = ((((0) + (unsafe { min_2(i, nkilled) })) + (1)) * (1));
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23))),
                _sx,
                ((0) + ((17) * (1))),
                _dx,
                ((0) + ((17) * (1))),
                0_u8,
            )
        });
        if ((i) <= (nkilled)) {
            let mut anim: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_52))
                [(((10) / (2)) + ((i) / (11))) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_84(
                            (((10) / (2)) + ((i) / (11))),
                            (((DoType_DO_GUN_DEATH as u32).wrapping_add(
                                ((unsafe {
                                    NonCriticalRandomClass::to_u32(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut NonCriticalRandomNumber_37,
                                        )),
                                    )
                                }) & (3_u32)),
                            )) as i32),
                        )
                    });
                } else {
                    (unsafe {
                        New_Infantry_Anim_84(
                            (((10) / (2)) + ((i) / (11))),
                            (DoType_DO_GUN_DEATH as i32),
                        )
                    });
                }
            }
        }
    }
}
pub unsafe fn Call_Back_Delay_63(mut time: i32) {
    time;
}
pub unsafe fn Animate_Score_Objs_78() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))[(i) as usize])
                    .is_null()
                {
                    (unsafe {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                            [(i) as usize])
                            .Update()
                    });
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Int_Print_85(mut a: i32) -> *mut libc::c_char {
    (unsafe {
        sprintf_75(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut str_86)).as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(a).into()]),
        )
    });
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut str_86)).as_mut_ptr();
}
static mut str_86: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 10] });
pub unsafe fn Multi_Score_Presentation_88() {}
impl ScoreClass {
    pub unsafe fn Init(this: *mut Self) {
        (*this).Score = 0;
        (*this).NKilled = 0;
        (*this).GKilled = 0;
        (*this).CKilled = 0;
        (*this).NBKilled = 0;
        (*this).GBKilled = 0;
        (*this).CBKilled = 0;
        (*this).NHarvested = 0;
        (*this).GHarvested = 0;
        (*this).CHarvested = 0;
        (*this).ElapsedTime = 0_u32;
        (unsafe { TTimerClass_SystemTimerClass_::operator_assign_8(&raw mut (*this).RealTime, 0) });
        (*this).ChangingGun = std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCFileClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("FileClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("GraphicBufferClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TextBlitClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TextBlitClass::default_constructor is never defined")
    }
}
unsafe impl ScoreAnimClass for ScoreCredsClass {
    unsafe fn Update(&mut self) {
        let oldpage: *mut GraphicBufferClass = std::ptr::null_mut();
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const self.Timer) }) != 0) {
            (unsafe {
                let _value: i32 = self.TimerReset;
                CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, _value)
            });
            if ((*self.Stage.prefix_inc()) >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23));
            (unsafe {
                Set_Logic_Page_41(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
                )
            });
            (unsafe {
                Play_Sample_42(
                    self.Clock1,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Volume(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_32)),
                            50,
                        )
                    }),
                )
            });
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                CC_Draw_Shape_43(
                    _shapefile,
                    _shapenum,
                    _x,
                    _y,
                    0,
                    16,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            });
            (unsafe { Set_Logic_Page_44(oldpage) });
        }
    }
    unsafe fn Update(&mut self) {
        let oldpage: *mut GraphicBufferClass = std::ptr::null_mut();
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const self.Timer) }) != 0) {
            (unsafe {
                let _value: i32 = self.TimerReset;
                CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, _value)
            });
            if ((*self.Stage.prefix_inc()) >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23));
            (unsafe {
                Set_Logic_Page_41(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
                )
            });
            (unsafe {
                Play_Sample_42(
                    self.Clock1,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Volume(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_32)),
                            50,
                        )
                    }),
                )
            });
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                CC_Draw_Shape_43(
                    _shapefile,
                    _shapenum,
                    _x,
                    _y,
                    0,
                    16,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            });
            (unsafe { Set_Logic_Page_44(oldpage) });
        }
    }
}
unsafe impl ScoreAnimClass for ScorePrintClass {
    unsafe fn Update(&mut self) {
        if (self.Stage != 0)
            && (((*(self.DataPtr as *mut libc::c_char).offset(((self.Stage) - (1)) as isize))
                as i32)
                == (0))
        {
            {
                let i: i32 = 0;
                'loop_: while ((i) < (8)) {
                    'for_body: {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                            [(i) as usize])
                            == (self as *mut ScorePrintClass))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            {
                let __p = (self as *mut ScorePrintClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const self.Timer) }) != 0) {
            (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, 1) });
            let pos: i32 = ((self.XPos) + ((self.Stage) * ((6) * (1))));
            if (self.Stage != 0) {
                (unsafe { Set_Font_Palette_48(self.PrimaryPalette) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))[(0) as usize] =
                    (*(self.DataPtr as *mut libc::c_char).offset(((self.Stage) - (1)) as isize));
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) - ((6) * (1))),
                        self.YPos,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _sx: i32 = ((pos) - ((6) * (1)));
                    let _sy: i32 = ((self.YPos) - ((1) * (1)));
                    let _dx: i32 = ((pos) - ((6) * (1)));
                    let _dy: i32 = ((self.YPos) - ((1) * (1)));
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((7) * (1)),
                        ((8) * (1)),
                    )
                });
            }
            if ((*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize)) != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))[(0) as usize] =
                    (*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize));
                (unsafe {
                    Set_Font_Palette_48(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _whitepal_46)).as_mut_ptr()
                            as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))
                            .as_mut_ptr())
                        .cast_const(),
                        pos,
                        ((self.YPos) - (1)),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))
                            .as_mut_ptr())
                        .cast_const(),
                        pos,
                        ((self.YPos) + (1)),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) + (1)),
                        self.YPos,
                        0,
                        0,
                    )
                });
            }
            self.Stage.postfix_inc();
        }
    }
    unsafe fn Update(&mut self) {
        if (self.Stage != 0)
            && (((*(self.DataPtr as *mut libc::c_char).offset(((self.Stage) - (1)) as isize))
                as i32)
                == (0))
        {
            {
                let i: i32 = 0;
                'loop_: while ((i) < (8)) {
                    'for_body: {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                            [(i) as usize])
                            == (self as *mut ScorePrintClass))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            {
                let __p = (self as *mut ScorePrintClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const self.Timer) }) != 0) {
            (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, 1) });
            let pos: i32 = ((self.XPos) + ((self.Stage) * ((6) * (1))));
            if (self.Stage != 0) {
                (unsafe { Set_Font_Palette_48(self.PrimaryPalette) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))[(0) as usize] =
                    (*(self.DataPtr as *mut libc::c_char).offset(((self.Stage) - (1)) as isize));
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) - ((6) * (1))),
                        self.YPos,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _sx: i32 = ((pos) - ((6) * (1)));
                    let _sy: i32 = ((self.YPos) - ((1) * (1)));
                    let _dx: i32 = ((pos) - ((6) * (1)));
                    let _dy: i32 = ((self.YPos) - ((1) * (1)));
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((7) * (1)),
                        ((8) * (1)),
                    )
                });
            }
            if ((*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize)) != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))[(0) as usize] =
                    (*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize));
                (unsafe {
                    Set_Font_Palette_48(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _whitepal_46)).as_mut_ptr()
                            as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))
                            .as_mut_ptr())
                        .cast_const(),
                        pos,
                        ((self.YPos) - (1)),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))
                            .as_mut_ptr())
                        .cast_const(),
                        pos,
                        ((self.YPos) + (1)),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_45))
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) + (1)),
                        self.YPos,
                        0,
                        0,
                    )
                });
            }
            self.Stage.postfix_inc();
        }
    }
}
unsafe impl ScoreAnimClass for ScoreScaleClass {
    unsafe fn Update(&mut self) {
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const self.Timer) }) != 0) {
            (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, 1) });
            if ((self.Stage) != (5)) {
                let destx: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_49))
                    [((self.Stage) + (1)) as usize])
                    * (1));
                let destw: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_50))
                    [((self.Stage) + (1)) as usize])
                    * (1));
                (unsafe {
                    let _sx: i32 = destx;
                    let _sy: i32 = self.YPos;
                    let _dx: i32 = destx;
                    let _dy: i32 = self.YPos;
                    let _w: i32 = if (((destx) + (destw)) <= ((320) * (1))) {
                        destw
                    } else {
                        (((320) * (1)) - (destx))
                    };
                    let _h: i32 = if (((self.YPos) + (destw)) <= ((200) * (1))) {
                        destw
                    } else {
                        (((200) * (1)) - (self.YPos))
                    };
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        _w,
                        _h,
                    )
                });
            }
            if (self.Stage != 0) {
                (unsafe { Set_Font_Palette_48((self.Palette as *const ::libc::c_void)) });
                (unsafe {
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        0,
                        0,
                        ((7) * (1)),
                        ((7) * (1)),
                        0_u8,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        (self.DataPtr as *mut libc::c_char).cast_const(),
                        0,
                        0,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _dst_x: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_49))
                            [(self.Stage) as usize])
                            * (1));
                    let _dst_y: i32 = self.YPos;
                    let _dst_w: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_50))
                            [(self.Stage) as usize])
                            * (1));
                    let _dst_h: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_50))
                            [(self.Stage) as usize])
                            * (1));
                    GraphicViewPortClass::Scale(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        0,
                        0,
                        _dst_x,
                        _dst_y,
                        ((5) * (1)),
                        ((6) * (1)),
                        _dst_w,
                        _dst_h,
                        true,
                    )
                });
                self.Stage.postfix_dec();
            } else {
                (unsafe { Set_Font_Palette_48((self.Palette as *const ::libc::c_void)) });
                {
                    let i: i32 = 0;
                    'loop_: while ((i) < (8)) {
                        'for_body: {
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                                [(i) as usize])
                                == (self as *mut ScoreScaleClass))
                            {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                                    [(i) as usize] = std::ptr::null_mut();
                            }
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    let _string: *const libc::c_char =
                        (self.DataPtr as *mut libc::c_char).cast_const();
                    let _x: i32 = self.XPos;
                    let _y: i32 = self.YPos;
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        _string,
                        _x,
                        _y,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _sx: i32 = self.XPos;
                    let _sy: i32 = self.YPos;
                    let _dx: i32 = self.XPos;
                    let _dy: i32 = self.YPos;
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((6) * (1)),
                        ((6) * (1)),
                    )
                });
                {
                    let __p = (self as *mut ScoreScaleClass);
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                return;
            }
        }
    }
    unsafe fn Update(&mut self) {
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const self.Timer) }) != 0) {
            (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, 1) });
            if ((self.Stage) != (5)) {
                let destx: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_49))
                    [((self.Stage) + (1)) as usize])
                    * (1));
                let destw: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_50))
                    [((self.Stage) + (1)) as usize])
                    * (1));
                (unsafe {
                    let _sx: i32 = destx;
                    let _sy: i32 = self.YPos;
                    let _dx: i32 = destx;
                    let _dy: i32 = self.YPos;
                    let _w: i32 = if (((destx) + (destw)) <= ((320) * (1))) {
                        destw
                    } else {
                        (((320) * (1)) - (destx))
                    };
                    let _h: i32 = if (((self.YPos) + (destw)) <= ((200) * (1))) {
                        destw
                    } else {
                        (((200) * (1)) - (self.YPos))
                    };
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        _w,
                        _h,
                    )
                });
            }
            if (self.Stage != 0) {
                (unsafe { Set_Font_Palette_48((self.Palette as *const ::libc::c_void)) });
                (unsafe {
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        0,
                        0,
                        ((7) * (1)),
                        ((7) * (1)),
                        0_u8,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        (self.DataPtr as *mut libc::c_char).cast_const(),
                        0,
                        0,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _dst_x: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_49))
                            [(self.Stage) as usize])
                            * (1));
                    let _dst_y: i32 = self.YPos;
                    let _dst_w: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_50))
                            [(self.Stage) as usize])
                            * (1));
                    let _dst_h: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_50))
                            [(self.Stage) as usize])
                            * (1));
                    GraphicViewPortClass::Scale(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        0,
                        0,
                        _dst_x,
                        _dst_y,
                        ((5) * (1)),
                        ((6) * (1)),
                        _dst_w,
                        _dst_h,
                        true,
                    )
                });
                self.Stage.postfix_dec();
            } else {
                (unsafe { Set_Font_Palette_48((self.Palette as *const ::libc::c_void)) });
                {
                    let i: i32 = 0;
                    'loop_: while ((i) < (8)) {
                        'for_body: {
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                                [(i) as usize])
                                == (self as *mut ScoreScaleClass))
                            {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_47))
                                    [(i) as usize] = std::ptr::null_mut();
                            }
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    let _string: *const libc::c_char =
                        (self.DataPtr as *mut libc::c_char).cast_const();
                    let _x: i32 = self.XPos;
                    let _y: i32 = self.YPos;
                    GraphicViewPortClass::Print_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        _string,
                        _x,
                        _y,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _sx: i32 = self.XPos;
                    let _sy: i32 = self.YPos;
                    let _dx: i32 = self.XPos;
                    let _dy: i32 = self.YPos;
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_24)),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((6) * (1)),
                        ((6) * (1)),
                    )
                });
                {
                    let __p = (self as *mut ScoreScaleClass);
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                return;
            }
        }
    }
}
unsafe impl ScoreAnimClass for ScoreTimeClass {
    unsafe fn Update(&mut self) {
        let oldpage: *mut GraphicBufferClass = std::ptr::null_mut();
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const self.Timer) }) != 0) {
            (unsafe {
                let _value: i32 = self.TimerReset;
                CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, _value)
            });
            if ((*self.Stage.prefix_inc()) >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23));
            (unsafe {
                Set_Logic_Page_41(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
                )
            });
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                CC_Draw_Shape_43(
                    _shapefile,
                    _shapenum,
                    _x,
                    _y,
                    0,
                    16,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            });
            (unsafe { Set_Logic_Page_44(oldpage) });
        }
    }
    unsafe fn Update(&mut self) {
        let oldpage: *mut GraphicBufferClass = std::ptr::null_mut();
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const self.Timer) }) != 0) {
            (unsafe {
                let _value: i32 = self.TimerReset;
                CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, _value)
            });
            if ((*self.Stage.prefix_inc()) >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_23));
            (unsafe {
                Set_Logic_Page_41(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
                )
            });
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                CC_Draw_Shape_43(
                    _shapefile,
                    _shapenum,
                    _x,
                    _y,
                    0,
                    16,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            });
            (unsafe { Set_Logic_Page_44(oldpage) });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PseudoSeenBuff_51);
    std::cell::LazyCell::force(&*&raw const InfantryMan_52);
    std::cell::LazyCell::force(&*&raw const Beepy6_53);
    std::cell::LazyCell::force(&*&raw const ControlQ_54);
    std::cell::LazyCell::force(&*&raw const StillUpdating_55);
    std::cell::LazyCell::force(&*&raw const ScreenNames_56);
    std::cell::LazyCell::force(&*&raw const ScoreObjs_47);
    std::cell::LazyCell::force(&*&raw const _bluepal_58);
    std::cell::LazyCell::force(&*&raw const _greenpal_59);
    std::cell::LazyCell::force(&*&raw const _redpal_60);
    std::cell::LazyCell::force(&*&raw const _yellowpal_61);
}
