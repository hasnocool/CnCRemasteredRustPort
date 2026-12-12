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
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E7: InfantryType = 5;
pub const InfantryType_INFANTRY_RAMBO: InfantryType = 6;
pub const InfantryType_INFANTRY_C1: InfantryType = 7;
pub const InfantryType_INFANTRY_C2: InfantryType = 8;
pub const InfantryType_INFANTRY_C3: InfantryType = 9;
pub const InfantryType_INFANTRY_C4: InfantryType = 10;
pub const InfantryType_INFANTRY_C5: InfantryType = 11;
pub const InfantryType_INFANTRY_C6: InfantryType = 12;
pub const InfantryType_INFANTRY_C7: InfantryType = 13;
pub const InfantryType_INFANTRY_C8: InfantryType = 14;
pub const InfantryType_INFANTRY_C9: InfantryType = 15;
pub const InfantryType_INFANTRY_C10: InfantryType = 16;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 17;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 18;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 19;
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
pub const DoType_DO_ON_GUARD: DoType = 11;
pub const DoType_DO_FIGHT_READY: DoType = 12;
pub const DoType_DO_PUNCH: DoType = 13;
pub const DoType_DO_KICK: DoType = 14;
pub const DoType_DO_PUNCH_HIT1: DoType = 15;
pub const DoType_DO_PUNCH_HIT2: DoType = 16;
pub const DoType_DO_PUNCH_DEATH: DoType = 17;
pub const DoType_DO_KICK_HIT1: DoType = 18;
pub const DoType_DO_KICK_HIT2: DoType = 19;
pub const DoType_DO_KICK_DEATH: DoType = 20;
pub const DoType_DO_READY_WEAPON: DoType = 21;
pub const DoType_DO_GUN_DEATH: DoType = 22;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 23;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 24;
pub const DoType_DO_GRENADE_DEATH: DoType = 25;
pub const DoType_DO_FIRE_DEATH: DoType = 26;
pub const DoType_DO_GESTURE1: DoType = 27;
pub const DoType_DO_SALUTE1: DoType = 28;
pub const DoType_DO_GESTURE2: DoType = 29;
pub const DoType_DO_SALUTE2: DoType = 30;
pub const DoType_DO_PULL_GUN: DoType = 31;
pub const DoType_DO_PLEAD: DoType = 32;
pub const DoType_DO_PLEAD_DEATH: DoType = 33;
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
pub unsafe fn Cardinal_To_Fixed_8(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_9(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TimerClass {
    pub Accumulated: i32,
    pub StartedTick: i32,
    pub StartedFlag: i32,
}
impl TimerClass {
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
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
)]
pub struct InfantryTypeClass {
    pub DoControls: [DoInfoStruct; 35],
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            InfantryTypeClass {
                DoControls: [<DoInfoStruct>::default(); 35],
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
}
impl OptionsClass {
    pub unsafe fn Normalize_Sound(this: *const Self, mut volume: i32) -> i32 {
        return ((unsafe { Fixed_To_Cardinal_9((volume as u32), ((*this).Volume as u32)) }) as i32);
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
pub struct Keyboard {}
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
impl DefaultConstructibleUnsafe for TextBlitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).BlitListo).write([<TextBlitClass_BlitEntryType>::default(); 128]);
        (&raw mut (*this).Count).write(0_i32);
        (unsafe { TextBlitClass::Clear(this) });
    }
}
impl DestructibleUnsafe for TextBlitClass {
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
    ChangingGun: *mut u8,
}
impl ScoreClass {
    pub unsafe fn Init(this: *mut Self) {
        {
            let mut __tmp_0 = { (this as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<ScoreClass>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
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
    pub Timer: CountDownTimerClass,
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
        (unsafe {
            let _x: i32 = ((x) * (2));
            let _y: i32 = ((y) * (2));
            let _dx: i32 = ((x) * (2));
            let _dy: i32 = ((y) * (2));
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                _x,
                _y,
                _dx,
                _dy,
                ((2) * (unsafe {
                    String_Pixel_Width_32((data as *mut libc::c_char).cast_const())
                })),
                16,
            )
        });
        (*this).XPos = x;
        (*this).YPos = y;
        (unsafe { CountDownTimerClass::Set(&raw mut (*this).Timer, 0, 1) });
        (unsafe { CountDownTimerClass::Start(&raw mut (*this).Timer) });
        (*this).DataPtr = data;
    }
}
impl DestructibleUnsafe for ScoreAnimClass {
    unsafe fn destroy(this: *mut Self) {}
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
        mut max: i32,
        mut timer: i32,
    ) {
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).MaxStage).write(0_i32);
        (&raw mut (*this).TimerReset).write(0_i32);
        (&raw mut (*this).CashTurn).write(std::ptr::null());
        (&raw mut (*this).Clock1).write(std::ptr::null());
        (*this).Stage = 0;
        (*this).MaxStage = max;
        (*this).TimerReset = timer;
        (*this).Clock1 = (unsafe { MixFileClass::Retrieve(c"CLOCK1.AUD".as_ptr()) });
        (*this).CashTurn = (unsafe { MixFileClass::Retrieve(c"CASHTURN.AUD".as_ptr()) });
    }
}
impl DestructibleUnsafe for ScoreCredsClass {
    unsafe fn destroy(this: *mut Self) {}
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
        mut max: i32,
        mut timer: i32,
    ) {
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).MaxStage).write(0_i32);
        (&raw mut (*this).TimerReset).write(0_i32);
        (*this).Stage = 0;
        (*this).MaxStage = max;
        (*this).TimerReset = timer;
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
    unsafe fn destroy(this: *mut Self) {}
}
static mut localstr_37: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char), (0 as libc::c_char)] });
static mut _whitepal_38: std::cell::LazyCell<[libc::c_char; 16]> =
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
static mut _blackpal_41: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
        ]
    });
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct MultiStagePrintClass {
    pub Background: i32,
    pub Stage: i32,
    pub PrimaryPalette: *const ::libc::c_void,
}
impl MultiStagePrintClass {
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
impl DestructibleUnsafe for MultiStagePrintClass {
    unsafe fn destroy(this: *mut Self) {}
}
static mut localstr_43: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char), (0 as libc::c_char)] });
static mut _whitepal_44: std::cell::LazyCell<[libc::c_char; 16]> =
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
static mut _blackpal_45: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
            (12 as libc::c_char),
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
    unsafe fn destroy(this: *mut Self) {}
}
static mut _destx_46: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 80, 107, 134, 180, 228] });
static mut _destw_47: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [6, 20, 30, 40, 60, 80] });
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
pub static mut InfantryMan_48: std::cell::LazyCell<[InfantryAnim; 15]> =
    std::cell::LazyCell::new(|| unsafe { [<InfantryAnim>::default(); 15] });
pub static mut ScorePass_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Beepy6_50: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ControlQ_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StillUpdating_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PseudoSeenBuff_34: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TextPrintBuffer_30: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut RemapCiv_52: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 208_u8, 24_u8, 25_u8,
        209_u8, 210_u8, 211_u8, 212_u8, 30_u8, 213_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
        38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8,
        51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8,
        64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8,
        77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8,
        90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8,
        102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8,
        113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 214_u8, 215_u8,
        216_u8, 217_u8, 126_u8, 218_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8,
        135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8,
        146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8,
        157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8,
        168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8,
        179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 187_u8, 188_u8, 189_u8,
        190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8,
        201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8,
        212_u8, 213_u8, 214_u8, 219_u8, 220_u8, 221_u8, 222_u8, 219_u8, 220_u8, 221_u8, 222_u8,
        223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8,
        234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8,
        245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut ScoreRemapGrey_53: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 176_u8, 22_u8, 208_u8, 24_u8, 25_u8,
            209_u8, 210_u8, 211_u8, 212_u8, 30_u8, 213_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8,
            119_u8, 120_u8, 121_u8, 214_u8, 215_u8, 216_u8, 217_u8, 149_u8, 218_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 108_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8,
            201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 219_u8, 220_u8, 221_u8,
            222_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut ScoreRemapYellow_54: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 176_u8, 22_u8, 208_u8, 24_u8, 25_u8,
            209_u8, 210_u8, 211_u8, 212_u8, 30_u8, 213_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8,
            119_u8, 120_u8, 121_u8, 214_u8, 215_u8, 216_u8, 217_u8, 149_u8, 218_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 108_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 219_u8, 220_u8, 221_u8,
            222_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut ScoreRemapBldg_55: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8,
            26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
            38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8,
            50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8,
            62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8,
            74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8,
            86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8,
            98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8,
            109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 206_u8, 197_u8, 73_u8, 72_u8, 71_u8, 119_u8,
            120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8, 184_u8,
            131_u8, 124_u8, 122_u8, 118_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8,
            142_u8, 143_u8, 116_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 181_u8, 151_u8, 152_u8,
            207_u8, 75_u8, 127_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8, 131_u8,
            121_u8, 165_u8, 166_u8, 167_u8, 67_u8, 153_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8,
            175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8,
            186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 187_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut ScoreRemapFBall_56: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 176_u8, 229_u8, 130_u8, 228_u8, 227_u8, 226_u8, 177_u8, 208_u8, 225_u8,
            224_u8, 209_u8, 210_u8, 211_u8, 212_u8, 223_u8, 213_u8, 32_u8, 33_u8, 34_u8, 35_u8,
            36_u8, 37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 230_u8, 231_u8, 160_u8, 232_u8, 46_u8, 47_u8,
            48_u8, 49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8,
            60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8,
            72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8,
            84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8,
            96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8,
            107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8,
            118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8,
            129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8,
            140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8,
            151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8,
            162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8,
            173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8,
            184_u8, 185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8,
            195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8,
            206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8,
            217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8,
            228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8,
            239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8,
            250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut BlitList_31: std::cell::LazyCell<TextBlitClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: TextBlitClass = <TextBlitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut BlitList_31,
                ))
            });
            __static
        }
    });
pub static mut ScreenNames_57: std::cell::LazyCell<[*mut libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"S-GDIIN2.WSA".as_ptr()).cast_mut(),
            (c"SCRSCN1.WSA".as_ptr()).cast_mut(),
        ]
    });
pub static mut StreamLowImpact_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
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
    pub name: [libc::c_char; 12],
    pub score: i32,
    pub level: i32,
}
pub static mut ScoreObjs_39: std::cell::LazyCell<[*mut ScoreAnimClass; 8]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 8] });
impl ScoreAnimClass {}
impl ScoreTimeClass {}
impl ScoreCredsClass {}
impl ScorePrintClass {}
impl ScorePrintClass {}
impl MultiStagePrintClass {}
impl MultiStagePrintClass {}
impl ScoreScaleClass {}
pub unsafe fn Alloc_Object_59(mut obj: *mut ScoreAnimClass) -> i32 {
    let mut i: i32 = 0_i32;
    let mut ret: i32 = 0_i32;
    i = {
        ret = 0;
        ret
    };
    'loop_: while ((i) < (8)) {
        'for_body: {
            if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(i) as usize])
                .is_null())
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(i) as usize] = obj;
                ret = i;
                break 'loop_;
            }
        }
        i.postfix_inc();
    }
    return (ret);
}
impl TextBlitClass {
    pub unsafe fn Add(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
    ) {
        if (((*this).Count) < (128)) {
            (*this).BlitListo[((*this).Count) as usize].SourceX = x;
            (*this).BlitListo[((*this).Count) as usize].SourceY = y;
            (*this).BlitListo[((*this).Count) as usize].DestX = dx;
            (*this).BlitListo[((*this).Count) as usize].DestY = dy;
            (*this).BlitListo[((*this).Count) as usize].Width = w;
            (*this).BlitListo[((*this).Count) as usize].Height = h;
            (*this).Count.postfix_inc();
        }
    }
}
impl TextBlitClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Count = 0;
    }
}
impl TextBlitClass {
    pub unsafe fn Update(this: *mut Self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30)).is_null() {
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13)),
                )
            }) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < ((*this).Count)) {
                        'for_body: {
                            (unsafe {
                                let _sx: i32 = (*this).BlitListo[(i) as usize].SourceX;
                                let _sy: i32 = (*this).BlitListo[(i) as usize].SourceY;
                                let _dx: i32 = (*this).BlitListo[(i) as usize].DestX;
                                let _dy: i32 = (*this).BlitListo[(i) as usize].DestY;
                                let _w: i32 = (*this).BlitListo[(i) as usize].Width;
                                let _h: i32 = (*this).BlitListo[(i) as usize].Height;
                                GraphicViewPortClass::Blit_10(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    &mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_13,
                                    )),
                                    _sx,
                                    _sy,
                                    _dx,
                                    _dy,
                                    _w,
                                    _h,
                                    true,
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13)),
                    )
                });
            }
        }
    }
}
impl ScoreClass {
    pub unsafe fn Presentation(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut max: i32 = 0_i32;
        let mut yellowptr: *const ::libc::c_void = std::ptr::null();
        let mut redptr: *const ::libc::c_void = std::ptr::null();
        object_unsafe!(file, CCFileClass::construct_1(c"HALLFAME.DAT".as_ptr()));
        let mut hallfame: [Fame; 7] = [<Fame>::default(); 7];
        let mut anim: *mut ::libc::c_void = std::ptr::null_mut();
        let mut oldfont: *mut ::libc::c_void = std::ptr::null_mut();
        let mut oldfontxspacing: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_6));
        let mut house: i32 = ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_23)))
            .Class)
            .House as i32);
        let mut inter_pal: [libc::c_char; 15] = [(0 as libc::c_char); 15];
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe {
                sprintf_72(
                    inter_pal.as_mut_ptr(),
                    c"SCORPAL1.PAL".as_ptr(),
                    Box::new([]),
                )
            });
        } else {
            (unsafe {
                sprintf_72(
                    inter_pal.as_mut_ptr(),
                    c"SNODPAL1.PAL".as_ptr(),
                    Box::new([]),
                )
            });
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_28)).IsJurassic != 0)
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_5)) != 0)
        {
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)) = {
            let __p: *mut GraphicBufferClass =
                Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
            GraphicBufferClass::construct_1(__p, 320, 200, std::ptr::null_mut());
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30)) = {
            let __p: *mut GraphicBufferClass =
                Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
            GraphicBufferClass::construct_1(
                __p,
                (unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12)),
                    )
                }),
                (unsafe {
                    GraphicViewPortClass::Get_Height(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12)),
                    )
                }),
                std::ptr::null_mut(),
            );
            __p
        };
        (unsafe {
            GraphicViewPortClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
                0_u8,
            )
        });
        (unsafe {
            TextBlitClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
            )
        });
        (unsafe { Disable_Uncompressed_Shapes_73() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_51)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_6)) = 0;
        (unsafe {
            MapClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                0,
            )
        });
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_26)),
                34,
            )
        });
        (unsafe {
            GraphicViewPortClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_14)),
                0_u8,
            )
        });
        (unsafe {
            GraphicViewPortClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                0_u8,
            )
        });
        (unsafe {
            GraphicViewPortClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
                0_u8,
            )
        });
        (unsafe {
            MouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_29))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                    as *mut GraphicViewPortClass),
                1,
            )
        });
        (unsafe {
            GraphicViewPortClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_15)),
                0_u8,
            )
        });
        (unsafe {
            Set_Palette_74((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_19)))
        });
        (unsafe {
            Set_Logic_Page_75(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)))
        });
        let mut country4: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"COUNTRY4.AUD".as_ptr()) });
        let mut sfx4: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"SFX4.AUD".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_50)) =
            (unsafe { MixFileClass::Retrieve(c"BEEPY6.AUD".as_ptr()) });
        anim = (unsafe {
            Open_Animation_76(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenNames_57))
                    [(house) as usize])
                    .cast_const(),
                std::ptr::null_mut(),
                0_i32,
                (((0) | (2)) as i32),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
            )
        });
        let mut minutes: u32 = ((((*this).ElapsedTime)
            .wrapping_div(((((60) * (60)) as i32) as u32))) as u32)
            .wrapping_add(1_u32);
        let mut leadership: u32 = 0_u32;
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                LogicClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_24)),
                )
            }))
        {
            'for_body: {
                let mut object: *mut ObjectClass = (unsafe {
                    LogicClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_24)),
                        index,
                    )
                });
                if ((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) }) == (house))
                {
                    leadership.postfix_inc();
                }
            }
            index.postfix_inc();
        }
        let mut houses: [*mut HouseClass; 3] = [std::ptr::null_mut(); 3];
        index = 0;
        'loop_: while ((index) < (3)) {
            'for_body: {
                houses[(index) as usize] = (unsafe {
                    HouseClass::As_Pointer(
                        (((HousesType_HOUSE_GOOD as i32) + (index)) as HousesType),
                    )
                });
            }
            index.postfix_inc();
        }
        (*this).GKilled =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) })).UnitsLost as i32);
        (*this).NKilled =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) })).UnitsLost as i32);
        (*this).CKilled =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_NEUTRAL) })).UnitsLost as i32);
        (*this).GBKilled =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) })).BuildingsLost as i32);
        (*this).NBKilled =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) })).BuildingsLost as i32);
        (*this).CBKilled =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_NEUTRAL) })).BuildingsLost as i32);
        (*this).GHarvested =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) })).HarvestedCredits as i32);
        (*this).NHarvested =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) })).HarvestedCredits as i32);
        if !(leadership != 0) {
            leadership.postfix_inc();
        }
        leadership = (unsafe {
            let _base: u32 =
                ((((*this).GKilled) + ((*this).GBKilled)) as u32).wrapping_add(leadership);
            let _cardinal: u32 = leadership;
            Cardinal_To_Fixed_8(_base, _cardinal)
        });
        leadership = (unsafe { Fixed_To_Cardinal_9(100_u32, leadership) });
        if ((leadership) > (100_u32)) {
            leadership = 100_u32;
        }
        let mut gharv: i32 = (*this).GHarvested;
        let mut init: i32 =
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_23))).InitialCredits;
        let mut cred: i32 = (unsafe {
            HouseClass::Available_Money(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_23))
                    .cast_const()),
            )
        });
        let mut efficiency: u32 = (unsafe {
            let _base: u32 = (((if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                (*this).GHarvested
            } else {
                (*this).NHarvested
            }) as u32)
                .wrapping_add(
                    ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_23)))
                        .InitialCredits as u32),
                ))
            .wrapping_add(1_u32);
            let _cardinal: u32 = ((unsafe {
                HouseClass::Available_Money(
                    &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_23))
                        .cast_const()),
                )
            }) as u32)
                .wrapping_add(1_u32);
            Cardinal_To_Fixed_8(_base, _cardinal)
        });
        if !(efficiency != 0) {
            efficiency.postfix_inc();
        }
        efficiency = (unsafe { Fixed_To_Cardinal_9(100_u32, efficiency) });
        if ((efficiency) > (100_u32)) {
            efficiency = 100_u32;
        }
        let mut total: i32 = ((((((leadership).wrapping_mul(40_u32))
            .wrapping_add(((4600) as u32)))
        .wrapping_add(((efficiency).wrapping_mul(14_u32))))
        .wrapping_div(100_u32)) as i32);
        if !(total != 0) {
            total.postfix_inc();
        }
        total = ((total as u32).wrapping_mul(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_3)).wrapping_add(1_u32)),
        )) as i32;
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            yellowptr = (unsafe { MixFileClass::Retrieve(c"BAR3YLW.SHP".as_ptr()) });
            redptr = (unsafe { MixFileClass::Retrieve(c"BAR3RED.SHP".as_ptr()) });
        }
        oldfont = (unsafe {
            Set_Font_77((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreFontPtr_7)))
        });
        (unsafe { Call_Back_78() });
        (unsafe { Hide_Mouse_79() });
        (unsafe {
            Animate_Frame_80(
                anim,
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
                1,
            )
        });
        (unsafe {
            GraphicViewPortClass::Blit_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
            )
        });
        (unsafe {
            Increase_Palette_Luminance_81(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
                30,
                30,
                30,
                63,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_21)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_22)) = 1;
        (unsafe { Read_Interpolation_Palette_82((inter_pal.as_mut_ptr()).cast_const()) });
        (unsafe {
            Interpolate_2X_Scale_83(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12))
                    as *mut GraphicViewPortClass),
                (inter_pal.as_mut_ptr()).cast_const(),
            )
        });
        (unsafe {
            Fade_Palette_To_84(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
                ((60) / (8)),
                Some(Call_Back_78),
            )
        });
        (unsafe {
            Play_Sample_35(
                country4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_25)),
                        90,
                    )
                }),
            )
        });
        let mut frame: i32 = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StreamLowImpact_58)) = (true as i32);
        'loop_: while ((frame) < (unsafe { Get_Animation_Frame_Count_85(anim) })) {
            (unsafe {
                Animate_Frame_80(
                    anim,
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                    frame.postfix_inc(),
                )
            });
            (unsafe { Call_Back_Delay_86(2) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StreamLowImpact_58)) = (false as i32);
        (unsafe { Call_Back_78() });
        (unsafe { Close_Animation_87(anim) });
        let mut timeshape: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"TIME.SHP".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(0) as usize] = {
            let __p: *mut ScoreTimeClass = Box::leak(Box::new(<ScoreTimeClass>::zero_init()));
            ScoreTimeClass::construct(__p, 233, 2, timeshape, 30, 4);
            __p
        };
        let mut hiscore1shape: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"HISCORE1.SHP".as_ptr()) });
        let mut hiscore2shape: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"HISCORE2.SHP".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(1) as usize] = {
            let __p: *mut ScoreTimeClass = Box::leak(Box::new(<ScoreTimeClass>::zero_init()));
            ScoreTimeClass::construct(__p, 4, 97, hiscore1shape, 10, 4);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(2) as usize] = {
            let __p: *mut ScoreTimeClass = Box::leak(Box::new(<ScoreTimeClass>::zero_init()));
            ScoreTimeClass::construct(__p, 8, 172, hiscore2shape, 10, 4);
            __p
        };
        (unsafe {
            GraphicViewPortClass::Blit_8(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
            )
        });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            let mut logoptr: *const ::libc::c_void =
                (unsafe { MixFileClass::Retrieve(c"LOGOS.SHP".as_ptr()) });
            (unsafe {
                CC_Draw_Shape_36(logoptr, 1, 0, 0, 0, 16, std::ptr::null(), std::ptr::null())
            });
            (unsafe {
                Bit_It_In_Scale_88(
                    0,
                    0,
                    128,
                    ((104) - (16)),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16))
                        as *mut GraphicBufferClass),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12))
                        as *mut GraphicViewPortClass),
                    1,
                )
            });
        }
        (unsafe {
            Set_Logic_Page_33((*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)))
        });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    580,
                    206,
                    3,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    581,
                    182,
                    26,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    582,
                    182,
                    38,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    583,
                    182,
                    50,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Play_Sample_35(
                sfx4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_25)),
                        120,
                    )
                }),
            )
        });
        (unsafe { Call_Back_Delay_86(13) });
        max = (if ((leadership as i32) > (efficiency as i32)) {
            (leadership as i32)
        } else {
            (efficiency as i32)
        });
        let mut scorecounter: i32 = 0;
        (unsafe { Keyboard::Clear() });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((264) * (2)),
                ((26) * (2)),
                ((264) * (2)),
                ((26) * (2)),
                ((4) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((264) * (2)),
                ((38) * (2)),
                ((264) * (2)),
                ((38) * (2)),
                ((4) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((264) * (2)),
                ((50) * (2)),
                ((264) * (2)),
                ((50) * (2)),
                ((4) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((275) * (2)),
                ((9) * (2)),
                ((275) * (2)),
                ((9) * (2)),
                64,
                12,
            )
        });
        i = 0;
        'loop_: while ((i) <= (160)) {
            'for_body: {
                (unsafe {
                    Set_Font_Palette_42(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                            as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    ScoreClass::Count_Up_Print(
                        this,
                        (c"%3d%%".as_ptr()).cast_mut(),
                        i,
                        (leadership as i32),
                        264,
                        26,
                    )
                });
                if ((i) >= (30)) {
                    (unsafe {
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%3d%%".as_ptr()).cast_mut(),
                            ((i) - (30)),
                            (efficiency as i32),
                            264,
                            38,
                        )
                    });
                }
                if ((i) >= (60)) {
                    (unsafe {
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%3d".as_ptr()).cast_mut(),
                            scorecounter,
                            total,
                            264,
                            50,
                        )
                    });
                    scorecounter += ((total) / (100));
                }
                (unsafe { ScoreClass::Print_Minutes(this, (minutes as i32)) });
                (unsafe { Call_Back_Delay_86(1) });
                (unsafe {
                    Play_Sample_35(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_50)),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_25,
                                )),
                                60,
                            )
                        }),
                    )
                });
                if (unsafe { Check_Key_89() }) && ((i) < ((max) - (5))) {
                    i = 158;
                    (unsafe { Keyboard::Clear() });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            let _percent: i32 = total;
            let _max: i32 = total;
            ScoreClass::Count_Up_Print(this, (c"%3d".as_ptr()).cast_mut(), _percent, _max, 264, 50)
        });
        (unsafe { Call_Back_Delay_86(60) });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            (unsafe {
                ScoreClass::Show_Credits(
                    this,
                    house,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr(),
                )
            });
        }
        (unsafe { Call_Back_Delay_86(60) });
        (unsafe {
            Set_Logic_Page_75(
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
            )
        });
        (unsafe {
            Play_Sample_35(
                sfx4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_25)),
                        90,
                    )
                }),
            )
        });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    584,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _casuax_64))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _casuay_65))[(house) as usize],
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(9) });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            (unsafe {
                Alloc_Object_59({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct_3(
                        __p,
                        585,
                        200,
                        114,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                            as *const ::libc::c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Call_Back_Delay_86(4) });
        }
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    586,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _gditxx_66))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _gditxy_67))[(house) as usize],
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    594,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _nodtxx_68))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _nodtxy_69))[(house) as usize],
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(6) });
        (unsafe {
            Set_Font_Palette_42(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_60)).as_ptr()
                    as *const ::libc::c_void),
            )
        });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            (unsafe { ScoreClass::Do_Nod_Casualties_Graph(this) });
        } else {
            (unsafe {
                let _gdikilled: i32 = (((*this).GKilled) + ((*this).CKilled));
                let _nodkilled: i32 = (*this).NKilled;
                ScoreClass::Do_GDI_Graph(this, yellowptr, redptr, _gdikilled, _nodkilled, 88)
            });
        }
        (unsafe {
            Set_Logic_Page_75(
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
            )
        });
        (unsafe {
            Play_Sample_35(
                sfx4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_25)),
                        90,
                    )
                }),
            )
        });
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe {
                Alloc_Object_59({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct_3(
                        __p,
                        587,
                        144,
                        126,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                            as *const ::libc::c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Call_Back_Delay_86(9) });
        } else {
            (unsafe {
                Alloc_Object_59({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct_3(
                        __p,
                        588,
                        146,
                        128,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                            as *const ::libc::c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe {
                Alloc_Object_59({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct_3(
                        __p,
                        589,
                        146,
                        136,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                            as *const ::libc::c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Call_Back_Delay_86(9) });
            (unsafe {
                Alloc_Object_59({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct_3(
                        __p,
                        585,
                        200,
                        152,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                            as *const ::libc::c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Call_Back_Delay_86(4) });
        }
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    586,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _gditxx_66))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _bldggy_70))[(house) as usize],
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    594,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _gditxx_66))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _bldgny_71))[(house) as usize],
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(7) });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            (unsafe { Call_Back_Delay_86(6) });
            (unsafe {
                Set_Font_Palette_42(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr()
                        as *const ::libc::c_void),
                )
            });
            (unsafe { ScoreClass::Do_Nod_Buildings_Graph(this) });
        } else {
            (unsafe {
                let _gdikilled: i32 = (((*this).GBKilled) + ((*this).CBKilled));
                let _nodkilled: i32 = (*this).NBKilled;
                ScoreClass::Do_GDI_Graph(this, yellowptr, redptr, _gdikilled, _nodkilled, 136)
            });
        }
        'loop_: while (*std::cell::LazyCell::force_mut(&mut *&raw mut StillUpdating_40)) {
            (unsafe { Call_Back_Delay_86(1) });
        }
        if (unsafe { Keyboard::Check() }) {
            (unsafe { Keyboard::Clear() });
        }
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe {
                ScoreClass::Show_Credits(
                    this,
                    house,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_61)).as_ptr(),
                )
            });
        }
        (unsafe {
            Play_Sample_35(
                sfx4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_25)),
                        90,
                    )
                }),
            )
        });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    590,
                    28,
                    110,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_62)).as_ptr()
                        as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(9) });
        if !((unsafe { file.Is_Available((false as i32)) }) != 0) {
            (unsafe { file.Open(2) });
            i = 0;
            'loop_: while ((i) < (7)) {
                'for_body: {
                    hallfame[(i) as usize].name[(0) as usize] = ({
                        hallfame[(i) as usize].score = {
                            hallfame[(i) as usize].level = 0;
                            hallfame[(i) as usize].level
                        };
                        hallfame[(i) as usize].score
                    }
                        as libc::c_char);
                    (unsafe {
                        file.Write(
                            ((&mut hallfame[(i) as usize] as *mut Fame) as *const ::libc::c_void),
                            (::std::mem::size_of::<Fame>() as i32),
                        )
                    });
                }
                i.postfix_inc();
            }
            (unsafe { file.Close() });
        }
        (unsafe { file.Open(1) });
        i = 0;
        'loop_: while ((i) < (7)) {
            'for_body: {
                (unsafe {
                    file.Read(
                        ((&mut hallfame[(i) as usize] as *mut Fame) as *mut ::libc::c_void),
                        (::std::mem::size_of::<Fame>() as i32),
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe { file.Close() });
        if ((hallfame[((7) - (1)) as usize].score) >= (total)) {
            hallfame[((7) - (1)) as usize].score = 0;
        }
        index = 0;
        'loop_: while ((index) < (7)) {
            'for_body: {
                if ((total) > (hallfame[(index) as usize].score)) {
                    if ((index) < ((7) - (1))) {
                        i = ((7) - (1));
                        'loop_: while ((i) > (index)) {
                            'for_body: {
                                hallfame[(i) as usize] = hallfame[((i) - (1)) as usize];
                            }
                            i.postfix_dec();
                        }
                    }
                    hallfame[(index) as usize].score = total;
                    hallfame[(index) as usize].level =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_4)) as i32);
                    {
                        let mut __tmp_1 = {
                            (hallfame[(index) as usize].name.as_mut_ptr() as *mut ::libc::c_void)
                        };
                        let byte_0 = __tmp_1 as *mut u8;
                        for offset in 0..(::std::mem::size_of::<[libc::c_char; 12]>() as usize)
                            .wrapping_sub(1_usize)
                        {
                            *byte_0.offset(offset as isize) = ((' ' as libc::c_char) as i32) as u8;
                        }
                        __tmp_1
                    };
                    hallfame[(index) as usize].name
                        [((::std::mem::size_of::<[libc::c_char; 12]>() as usize)
                            .wrapping_sub(1_usize))] = (0 as libc::c_char);
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        (unsafe {
            Set_Logic_Page_75(
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
            )
        });
        i = 0;
        'loop_: while ((i) < (7)) {
            'for_body: {
                (unsafe {
                    Alloc_Object_59({
                        let __p: *mut ScorePrintClass =
                            Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                        ScorePrintClass::construct_4(
                            __p,
                            (hallfame[(i) as usize].name.as_mut_ptr() as *const ::libc::c_void),
                            19,
                            ((120) + ((i) * (8))),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_62)).as_ptr()
                                as *const ::libc::c_void),
                            0,
                        );
                        __p
                    })
                });
                if (hallfame[(i) as usize].score != 0) {
                    let mut str: *mut libc::c_char = ((unsafe {
                        GraphicViewPortClass::Get_Buffer(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SysMemPage_16,
                            )),
                        )
                    }) as *mut libc::c_char)
                        .offset(((i) * (32)) as isize);
                    (unsafe {
                        sprintf_72(
                            str,
                            c"%d".as_ptr(),
                            Box::new([(hallfame[(i) as usize].score).into()]),
                        )
                    });
                    (unsafe {
                        Alloc_Object_59({
                            let __p: *mut ScorePrintClass =
                                Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                            ScorePrintClass::construct_4(
                                __p,
                                (str as *const ::libc::c_void),
                                ((19) + ((6) * (15))),
                                ((120) + ((i) * (8))),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_62))
                                    .as_ptr()
                                    as *const ::libc::c_void),
                                12,
                            );
                            __p
                        })
                    });
                    if ((hallfame[(i) as usize].level) < (20)) {
                        (unsafe {
                            sprintf_72(
                                str.offset((16) as isize),
                                c"%d".as_ptr(),
                                Box::new([(hallfame[(i) as usize].level).into()]),
                            )
                        });
                    } else {
                        (unsafe { strcpy_90(str.offset((16) as isize), c"**".as_ptr()) });
                    }
                    (unsafe {
                        Alloc_Object_59({
                            let __p: *mut ScorePrintClass =
                                Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                            ScorePrintClass::construct_4(
                                __p,
                                (str.offset((16) as isize) as *const ::libc::c_void),
                                ((19) + ((6) * (12))),
                                ((120) + ((i) * (8))),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_62))
                                    .as_ptr()
                                    as *const ::libc::c_void),
                                12,
                            );
                            __p
                        })
                    });
                    (unsafe { Call_Back_Delay_86(13) });
                }
            }
            i.postfix_inc();
        }
        'loop_: while (*std::cell::LazyCell::force_mut(&mut *&raw mut StillUpdating_40)) {
            (unsafe { Call_Back_Delay_86(1) });
        }
        (unsafe { Keyboard::Clear() });
        if ((index) < (7)) {
            (unsafe {
                let _str: *mut libc::c_char = hallfame[(index) as usize].name.as_mut_ptr();
                let _ypos: i32 = ((120) + ((index) * (8)));
                ScoreClass::Input_Name(
                    this,
                    _str,
                    19,
                    _ypos,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_62)).as_ptr(),
                )
            });
            (unsafe { file.Open(2) });
            i = 0;
            'loop_: while ((i) < (7)) {
                'for_body: {
                    (unsafe {
                        file.Write(
                            ((&mut hallfame[(i) as usize] as *mut Fame) as *const ::libc::c_void),
                            (::std::mem::size_of::<Fame>() as i32),
                        )
                    });
                }
                i.postfix_inc();
            }
            (unsafe { file.Close() });
        } else {
            (unsafe {
                Alloc_Object_59({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct_3(
                        __p,
                        576,
                        149,
                        190,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _yellowpal_63)).as_ptr()
                            as *const ::libc::c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Cycle_Wait_Click_91() });
        }
        (unsafe { Keyboard::Clear() });
        i = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(i) as usize])
                    .is_null()
                {
                    {
                        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                            [(i) as usize];
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(i) as usize] =
                        std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Fade_Palette_To_84(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_19)),
                ((60) / (8)),
                None,
            )
        });
        (unsafe {
            GraphicViewPortClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_14)),
                0_u8,
            )
        });
        (unsafe { Show_Mouse_92() });
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_26)),
                (-1_i32),
            )
        });
        (unsafe {
            Fade_Palette_To_84(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_19)),
                ((60) / (8)),
                None,
            )
        });
        (unsafe {
            GraphicViewPortClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_14)),
                0_u8,
            )
        });
        (unsafe {
            Set_Palette_74((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_20)))
        });
        (unsafe { Set_Font_77((oldfont).cast_const()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_6)) = oldfontxspacing;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_51)) = 0;
        (unsafe {
            Set_Logic_Page_75(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12)))
        });
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34));
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30));
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30)) = std::ptr::null_mut();
        (unsafe {
            TextBlitClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
            )
        });
        (unsafe { Enable_Uncompressed_Shapes_93() });
    }
}
static mut _redpal_60: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (32 as libc::c_char),
            (34 as libc::c_char),
            (36 as libc::c_char),
            (38 as libc::c_char),
            (40 as libc::c_char),
            (40 as libc::c_char),
            (40 as libc::c_char),
            (40 as libc::c_char),
            (40 as libc::c_char),
            (41 as libc::c_char),
            (42 as libc::c_char),
            (43 as libc::c_char),
            (44 as libc::c_char),
            (45 as libc::c_char),
            (33 as libc::c_char),
            (47 as libc::c_char),
        ]
    });
static mut _greenpal_61: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (16 as libc::c_char),
            (18 as libc::c_char),
            (20 as libc::c_char),
            (22 as libc::c_char),
            (24 as libc::c_char),
            (24 as libc::c_char),
            (24 as libc::c_char),
            (24 as libc::c_char),
            (24 as libc::c_char),
            (25 as libc::c_char),
            (26 as libc::c_char),
            (27 as libc::c_char),
            (28 as libc::c_char),
            (29 as libc::c_char),
            (16 as libc::c_char),
            (31 as libc::c_char),
        ]
    });
static mut _bluepal_62: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (96 as libc::c_char),
            (98 as libc::c_char),
            (100 as libc::c_char),
            (102 as libc::c_char),
            (104 as libc::c_char),
            (104 as libc::c_char),
            (104 as libc::c_char),
            (104 as libc::c_char),
            (104 as libc::c_char),
            (105 as libc::c_char),
            (106 as libc::c_char),
            (107 as libc::c_char),
            (108 as libc::c_char),
            (109 as libc::c_char),
            (97 as libc::c_char),
            (111 as libc::c_char),
        ]
    });
static mut _yellowpal_63: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 0_u8, 236_u8, 0_u8, 235_u8, 0_u8, 234_u8, 0_u8, 233_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        237_u8, 0_u8,
    ]
});
static mut _casuax_64: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [144, 146] });
static mut _casuay_65: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [78, 90] });
static mut _gditxx_66: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [150, 224] });
static mut _gditxy_67: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [90, 90] });
static mut _nodtxx_68: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [150, 224] });
static mut _nodtxy_69: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [102, 102] });
static mut _bldggy_70: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [138, 128] });
static mut _bldgny_71: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [150, 140] });
pub unsafe fn Cycle_Wait_Click_91() {
    let mut counter: i32 = 0;
    let mut minclicks: i32 = 20;
    let mut timingtime: u32 = ((unsafe {
        TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_11)))
    }) as u32);
    (unsafe { Keyboard::Clear() });
    'loop_: while (minclicks != 0)
        || ((!(unsafe { Check_Key_89() }))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_51)) != 0)))
    {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_0)) == (2))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_0)) == (1))
        {}
        (unsafe { Call_Back_Delay_86(1) });
        if (minclicks != 0) {
            minclicks.postfix_dec();
            (unsafe { Keyboard::Clear() });
        }
        counter = ((*counter.prefix_inc()) & (7));
        if !(counter != 0) {
            let mut r: u8 = 0_u8;
            let mut g: u8 = 0_u8;
            let mut b: u8 = 0_u8;
            r = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                .offset((((233) * (3)) + (0)) as isize));
            g = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                .offset((((233) * (3)) + (1)) as isize));
            b = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                .offset((((233) * (3)) + (2)) as isize));
            {
                let mut i: i32 = 233;
                'loop_: while ((i) < (237)) {
                    'for_body: {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                            .offset((((i) * (3)) + (0)) as isize)) =
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                                .offset(((((i) + (1)) * (3)) + (0)) as isize));
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                            .offset((((i) * (3)) + (1)) as isize)) =
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                                .offset(((((i) + (1)) * (3)) + (1)) as isize));
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                            .offset((((i) * (3)) + (2)) as isize)) =
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                                .offset(((((i) + (1)) * (3)) + (2)) as isize));
                    }
                    i.postfix_inc();
                }
            }
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                .offset((((237) * (3)) + (0)) as isize)) = r;
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                .offset((((237) * (3)) + (1)) as isize)) = g;
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18))
                .offset((((237) * (3)) + (2)) as isize)) = b;
            (unsafe {
                Set_Palette_74((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)))
            });
        }
    }
    (unsafe { Keyboard::Clear() });
}
impl ScoreClass {
    unsafe fn Do_Nod_Buildings_Graph(this: *mut Self) {
        let mut shapenum: i32 = 0_i32;
        let mut ramboclass: *const InfantryTypeClass = std::ptr::null();
        let mut factptr: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"FACT.SHP".as_ptr()) });
        let mut rmboptr: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"RMBO.SHP".as_ptr()) });
        let mut fball1ptr: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"FBALL1.SHP".as_ptr()) });
        ramboclass = (unsafe { InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E5) });
        (unsafe {
            GraphicViewPortClass::Blit_8(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
            )
        });
        (unsafe {
            Set_Logic_Page_75(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)))
        });
        (unsafe { Call_Back_Delay_86(30) });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((2) * ((256) + (8))),
                ((2) * (128)),
                ((2) * ((256) + (8))),
                ((2) * (128)),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((2) * ((256) + (8))),
                ((2) * ((128) + (12))),
                ((2) * ((256) + (8))),
                ((2) * ((128) + (12))),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((2) * ((256) + (8))),
                ((2) * ((128) + (24))),
                ((2) * ((256) + (8))),
                ((2) * ((128) + (24))),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            GraphicViewPortClass::Print_5(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
                0,
                (((256) + (8)) * (2)),
                ((128) * (2)),
                0,
                0,
            )
        });
        (unsafe {
            GraphicViewPortClass::Print_5(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
                0,
                (((256) + (8)) * (2)),
                (((128) + (12)) * (2)),
                0,
                0,
            )
        });
        (unsafe {
            GraphicViewPortClass::Print_5(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
                0,
                (((256) + (8)) * (2)),
                (((128) + (24)) * (2)),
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
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16));
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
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
                    shapenum = ((unsafe { Extract_Shape_Count_94(factptr) }) - (2));
                    if ((i) == (60)) {
                        (unsafe { Shake_The_Screen_95(6) });
                        (unsafe { Sound_Effect_96(39, 255, 0) });
                    }
                    if ((i) > (65)) {
                        shapenum = ((unsafe { Extract_Shape_Count_94(factptr) }) - (1));
                    }
                }
                if ((i) < (68)) {
                    (unsafe {
                        CC_Draw_Shape_36(
                            factptr,
                            shapenum,
                            0,
                            0,
                            0,
                            ((256) | (16)),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreRemapBldg_55))
                                .as_ptr() as *const ::libc::c_void),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27))
                                .UnitShadow
                                .as_mut_ptr()
                                as *const ::libc::c_void),
                        )
                    });
                }
                if ((i) >= (61)) {
                    let mut firecount: i32 = (unsafe { Extract_Shape_Count_94(fball1ptr) });
                    let mut shapeindex: i32 = (((i) - (61)) >> (1));
                    if ((shapeindex) < (firecount)) {
                        (unsafe {
                            CC_Draw_Shape_36(
                                fball1ptr,
                                shapeindex,
                                10,
                                10,
                                0,
                                (((256) | (32)) | (16)),
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut ScoreRemapFBall_56,
                                ))
                                .as_ptr()
                                    as *const ::libc::c_void),
                                std::ptr::null(),
                            )
                        });
                    }
                    if ((i) > (64)) {
                        shapeindex = (((i) - (64)) >> (1));
                        if ((shapeindex) < (firecount)) {
                            (unsafe {
                                CC_Draw_Shape_36(
                                    fball1ptr,
                                    shapeindex,
                                    50,
                                    30,
                                    0,
                                    (((256) | (32)) | (16)),
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScoreRemapFBall_56,
                                    ))
                                    .as_ptr()
                                        as *const ::libc::c_void),
                                    std::ptr::null(),
                                )
                            });
                        }
                    }
                }
                (unsafe {
                    let _shapenum: i32 = ((((*ramboclass).DoControls[(DoType_DO_WALK) as usize]
                        .Frame)
                        + (((*ramboclass).DoControls[(DoType_DO_WALK) as usize].Jump as i32)
                            * (6)))
                        + (((i) >> (1))
                            % ((*ramboclass).DoControls[(DoType_DO_WALK) as usize].Count as i32)));
                    let _x: i32 = ((i) + (32));
                    CC_Draw_Shape_36(
                        rmboptr,
                        _shapenum,
                        _x,
                        40,
                        0,
                        (((256) | (32)) | (16)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreRemapYellow_54))
                            .as_ptr() as *const ::libc::c_void),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27))
                            .UnitShadow
                            .as_mut_ptr() as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
                        &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                        0,
                        0,
                        256,
                        128,
                        ((320) - (256)),
                        48,
                    )
                });
                (unsafe {
                    Interpolate_2X_Scale_83(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                            as *mut GraphicViewPortClass),
                        std::ptr::null(),
                    )
                });
                (unsafe {
                    TextBlitClass::Update(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                    )
                });
                (unsafe {
                    MouseClass::Draw_Mouse(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_29))),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                            as *mut GraphicViewPortClass),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_97() });
                (unsafe {
                    MouseClass::Erase_Mouse(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_29))),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                            as *mut GraphicViewPortClass),
                        1,
                    )
                });
                if !(unsafe { Check_Key_89() }) {
                    (unsafe { Call_Back_Delay_86(1) });
                }
            }
            i.postfix_inc();
        }
        i = (if (((*this).GBKilled) > ((*this).NBKilled)) {
            ((*this).GBKilled)
        } else {
            ((*this).NBKilled)
        });
        i = (if ((i) > ((*this).CBKilled)) {
            (i)
        } else {
            ((*this).CBKilled)
        });
        {
            let mut q: i32 = 0;
            'loop_: while ((q) <= (i)) {
                'for_body: {
                    (unsafe {
                        let _max: i32 = (*this).GBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (8)),
                            128,
                        )
                    });
                    (unsafe {
                        let _max: i32 = (*this).NBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (8)),
                            ((128) + (12)),
                        )
                    });
                    (unsafe {
                        let _max: i32 = (*this).CBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (8)),
                            ((128) + (24)),
                        )
                    });
                    if !(unsafe { Check_Key_89() }) {
                        (unsafe {
                            Play_Sample_35(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_50)),
                                255,
                                (unsafe {
                                    OptionsClass::Normalize_Sound(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_25,
                                        )),
                                        110,
                                    )
                                }),
                            )
                        });
                        (unsafe { Call_Back_Delay_86(1) });
                    }
                }
                q.postfix_inc();
            }
        }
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
        let mut max: i32 = 0_i32;
        let mut gdikilled: i32 = gkilled;
        let mut nodkilled: i32 = nkilled;
        max = (if ((gdikilled) > (nodkilled)) {
            (gdikilled)
        } else {
            (nodkilled)
        });
        if !(max != 0) {
            max = 1;
        }
        gdikilled = (((gdikilled) * (119)) / (max));
        nodkilled = (((nodkilled) * (119)) / (max));
        if ((max) < (20)) {
            gdikilled = ((gkilled) * (5));
            nodkilled = ((nkilled) * (5));
        }
        max = (if ((gdikilled) > (nodkilled)) {
            (gdikilled)
        } else {
            (nodkilled)
        });
        if !(max != 0) {
            max = 1;
        }
        (unsafe {
            Set_Logic_Page_75(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)))
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
                0,
                0,
                124,
                9,
                0_u8,
            )
        });
        (unsafe { CC_Draw_Shape_36(redptr, 120, 0, 0, 0, 16, std::ptr::null(), std::ptr::null()) });
        (unsafe {
            Set_Logic_Page_33((*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)))
        });
        (unsafe {
            let _y: i32 = ((2) * ((ypos) + (2)));
            let _dy: i32 = ((2) * ((ypos) + (2)));
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((2) * (297)),
                _y,
                ((2) * (297)),
                _dy,
                ((5) * (12)),
                12,
            )
        });
        i = 1;
        'loop_: while ((i) <= (gdikilled)) {
            'for_body: {
                if ((i) != (gdikilled)) {
                    (unsafe {
                        CC_Draw_Shape_36(
                            yellowptr,
                            i,
                            172,
                            ypos,
                            0,
                            16,
                            std::ptr::null(),
                            std::ptr::null(),
                        )
                    });
                } else {
                    (unsafe {
                        GraphicViewPortClass::Blit_9(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SysMemPage_16,
                            )),
                            &mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PseudoSeenBuff_34,
                            ))),
                            0,
                            0,
                            172,
                            ypos,
                            ((3) + (gdikilled)),
                            9,
                        )
                    });
                }
                (unsafe {
                    let _percent: i32 = (((i) * (gkilled)) / (max));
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
                if !(unsafe { Check_Key_89() }) {
                    (unsafe {
                        Play_Sample_35(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_50)),
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Sound(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_25,
                                    )),
                                    110,
                                )
                            }),
                        )
                    });
                    (unsafe { Call_Back_Delay_86(2) });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            CC_Draw_Shape_36(
                yellowptr,
                gdikilled,
                172,
                ypos,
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
        if !(unsafe { Check_Key_89() }) {
            (unsafe { Call_Back_Delay_86(40) });
        }
        (unsafe {
            let _y: i32 = ((2) * ((ypos) + (14)));
            let _dy: i32 = ((2) * ((ypos) + (14)));
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((2) * (297)),
                _y,
                ((2) * (297)),
                _dy,
                ((5) * (12)),
                12,
            )
        });
        i = 1;
        'loop_: while ((i) <= (nodkilled)) {
            'for_body: {
                if ((i) != (nodkilled)) {
                    (unsafe {
                        CC_Draw_Shape_36(
                            redptr,
                            i,
                            172,
                            ((ypos) + (12)),
                            0,
                            16,
                            std::ptr::null(),
                            std::ptr::null(),
                        )
                    });
                } else {
                    (unsafe {
                        GraphicViewPortClass::Blit_9(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SysMemPage_16,
                            )),
                            &mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PseudoSeenBuff_34,
                            ))),
                            0,
                            0,
                            172,
                            ((ypos) + (12)),
                            ((3) + (nodkilled)),
                            9,
                        )
                    });
                }
                (unsafe {
                    let _percent: i32 = (((i) * (nkilled)) / (max));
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
                if !(unsafe { Check_Key_89() }) {
                    (unsafe {
                        Play_Sample_35(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_50)),
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Sound(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_25,
                                    )),
                                    110,
                                )
                            }),
                        )
                    });
                    (unsafe { Call_Back_Delay_86(2) });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            CC_Draw_Shape_36(
                redptr,
                nodkilled,
                172,
                ((ypos) + (12)),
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
        if !(unsafe { Check_Key_89() }) {
            (unsafe { Call_Back_Delay_86(40) });
        }
    }
}
impl ScoreClass {
    unsafe fn Do_Nod_Casualties_Graph(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut gdikilled: i32 = 0_i32;
        let mut nodkilled: i32 = 0_i32;
        let mut civkilled: i32 = 0_i32;
        let mut max: i32 = 0_i32;
        let mut e1ptr: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"E1.SHP".as_ptr()) });
        let mut c1ptr: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"C1.SHP".as_ptr()) });
        gdikilled = (*this).GKilled;
        nodkilled = (*this).NKilled;
        civkilled = (*this).CKilled;
        max = (if ((gdikilled) > (nodkilled)) {
            (gdikilled)
        } else {
            (nodkilled)
        });
        max = (if ((max) > (civkilled)) {
            (max)
        } else {
            (civkilled)
        });
        if !(max != 0) {
            max = 1;
        }
        if (((gdikilled) > ((318) - (266))) || ((nodkilled) > ((318) - (266))))
            || ((civkilled) > ((318) - (266)))
        {
            gdikilled = (((gdikilled) * ((318) - (266))) / (max));
            nodkilled = (((nodkilled) * ((318) - (266))) / (max));
            civkilled = (((civkilled) * ((318) - (266))) / (max));
        }
        max = (if ((gdikilled) > (nodkilled)) {
            (gdikilled)
        } else {
            (nodkilled)
        });
        max = (if ((max) > (civkilled)) {
            (max)
        } else {
            (civkilled)
        });
        if !(max != 0) {
            max = 1;
        }
        let mut q: i32 = ((15) / (3));
        let mut r: i32 = ((q) * (2));
        i = 0;
        'loop_: while ((i) < ((15) / (3))) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (0)) as usize]
                    .xpos = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .xpos = {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                            [((i) + (r)) as usize]
                            .xpos = (((i) * (10)) + (7));
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                            [((i) + (r)) as usize]
                            .xpos
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .xpos
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (0)) as usize]
                    .ypos = 11;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (q)) as usize]
                    .ypos = 21;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (r)) as usize]
                    .ypos = 31;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (0)) as usize]
                    .shapefile = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .shapefile = e1ptr;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .shapefile
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (r)) as usize]
                    .shapefile = c1ptr;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (0)) as usize]
                    .remap = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreRemapYellow_54))
                    .as_ptr() as *const ::libc::c_void);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (q)) as usize]
                    .remap = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreRemapGrey_53))
                    .as_ptr() as *const ::libc::c_void);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (r)) as usize]
                    .remap = ((*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv_52))
                    .as_mut_ptr() as *const ::libc::c_void);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (0)) as usize]
                    .anim = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .anim = {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                            [((i) + (r)) as usize]
                            .anim = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                            [((i) + (r)) as usize]
                            .anim
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .anim
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (0)) as usize]
                    .stage = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .stage = {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                            [((i) + (r)) as usize]
                            .stage = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                            [((i) + (r)) as usize]
                            .stage
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .stage
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (0)) as usize]
                    .delay = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .delay = {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                            [((i) + (r)) as usize]
                            .delay = (((unsafe { Random_98() }) & (31)) as libc::c_char);
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                            [((i) + (r)) as usize]
                            .delay
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .delay
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (0)) as usize]
                    .Class = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .Class =
                        (unsafe { InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E1) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                        [((i) + (q)) as usize]
                        .Class
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [((i) + (r)) as usize]
                    .Class = (unsafe { InfantryTypeClass::As_Reference(InfantryType_INFANTRY_C1) });
            }
            i.postfix_inc();
        }
        (unsafe { Draw_InfantryMen_99() });
        (unsafe {
            GraphicViewPortClass::Blit_9(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                0,
                0,
                266,
                88,
                ((320) - (266)),
                34,
            )
        });
        (unsafe {
            Interpolate_2X_Scale_83(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                    as *mut GraphicViewPortClass),
                std::ptr::null(),
            )
        });
        (unsafe {
            TextBlitClass::Update(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
            )
        });
        (unsafe {
            MouseClass::Draw_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_29))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                    as *mut GraphicViewPortClass),
            )
        });
        (unsafe { Blit_Hid_Page_To_Seen_Buff_97() });
        (unsafe {
            MouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_29))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                    as *mut GraphicViewPortClass),
                1,
            )
        });
        (unsafe { Call_Back_Delay_86(40) });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (2))),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (2))),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (14))),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (14))),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (26))),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (26))),
                ((5) * (12)),
                12,
            )
        });
        i = 1;
        'loop_: while ((i) <= (max)) {
            'for_body: {
                {
                    let mut q: i32 = 0;
                    'loop_: while ((q) < (3)) {
                        'for_body: {
                            (unsafe { Draw_InfantryMen_99() });
                            (unsafe { Draw_Bar_Graphs_100(i, gdikilled, nodkilled, civkilled) });
                            (unsafe {
                                GraphicViewPortClass::Blit_9(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut SysMemPage_16,
                                    )),
                                    &mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PseudoSeenBuff_34,
                                    ))),
                                    0,
                                    0,
                                    266,
                                    88,
                                    ((320) - (266)),
                                    34,
                                )
                            });
                            (unsafe {
                                let _percent: i32 = (((i) * ((*this).GKilled)) / (max));
                                let _max: i32 = (*this).GKilled;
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
                                let _percent: i32 = (((i) * ((*this).NKilled)) / (max));
                                let _max: i32 = (*this).NKilled;
                                ScoreClass::Count_Up_Print(
                                    this,
                                    (c"%d".as_ptr()).cast_mut(),
                                    _percent,
                                    _max,
                                    ((184) + (64)),
                                    ((88) + (14)),
                                )
                            });
                            (unsafe {
                                let _percent: i32 = (((i) * ((*this).CKilled)) / (max));
                                let _max: i32 = (*this).CKilled;
                                ScoreClass::Count_Up_Print(
                                    this,
                                    (c"%d".as_ptr()).cast_mut(),
                                    _percent,
                                    _max,
                                    ((184) + (64)),
                                    ((88) + (26)),
                                )
                            });
                            if !(unsafe { Check_Key_89() }) {
                                (unsafe { Call_Back_Delay_86(3) });
                            }
                        }
                        q.postfix_inc();
                    }
                }
                (unsafe {
                    Play_Sample_35(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Beepy6_50)),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_25,
                                )),
                                110,
                            )
                        }),
                    )
                });
            }
            i.postfix_inc();
        }
        if (unsafe { Check_Key_89() }) {
            (unsafe { Keyboard::Clear() });
        }
        (unsafe {
            let _percent: i32 = (*this).GKilled;
            let _max: i32 = (*this).GKilled;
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
            let _percent: i32 = (*this).NKilled;
            let _max: i32 = (*this).NKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((184) + (64)),
                ((88) + (14)),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).CKilled;
            let _max: i32 = (*this).CKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((184) + (64)),
                ((88) + (26)),
            )
        });
        let mut k: i32 = 1;
        'loop_: while (k != 0) {
            i = {
                k = 0;
                k
            };
            'loop_: while ((i) < (15)) {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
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
                (unsafe { Draw_InfantryMen_99() });
            }
            (unsafe { Draw_Bar_Graphs_100(max, gdikilled, nodkilled, civkilled) });
            (unsafe {
                GraphicViewPortClass::Blit_9(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                    0,
                    0,
                    266,
                    88,
                    ((320) - (266)),
                    34,
                )
            });
            (unsafe { Call_Back_Delay_86(1) });
        }
    }
}
impl ScoreClass {
    unsafe fn Show_Credits(this: *mut Self, mut house: i32, mut pal: *const libc::c_char) {
        let mut credobj: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut min: i32 = 0_i32;
        let mut add: i32 = 0_i32;
        let mut credshape: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"CREDS.SHP".as_ptr()) });
        (unsafe {
            Alloc_Object_59({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_3(
                    __p,
                    591,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credtx_105))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credty_106))[(house) as usize],
                    (pal as *const ::libc::c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(15) });
        credobj = (unsafe {
            Alloc_Object_59({
                let __p: *mut ScoreCredsClass = Box::leak(Box::new(<ScoreCredsClass>::zero_init()));
                ScoreCredsClass::construct(
                    __p,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credsx_101))[(house) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credsy_102))[(house) as usize],
                    credshape,
                    32,
                    2,
                );
                __p
            })
        });
        min = ((unsafe {
            HouseClass::Available_Money(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_23))
                    .cast_const()),
            )
        }) / (100));
        i = -50_i32;
        (unsafe {
            let _x: i32 = ((2)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut _credpx_103))
                    [(house) as usize]));
            let _y: i32 = ((2)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut _credpy_104))
                    [(house) as usize]));
            let _dx: i32 = ((2)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut _credpx_103))
                    [(house) as usize]));
            let _dy: i32 = ((2)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut _credpy_104))
                    [(house) as usize]));
            TextBlitClass::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                _x,
                _y,
                _dx,
                _dy,
                ((5) * (12)),
                12,
            )
        });
        let mut __do_while = true;
        'loop_: while __do_while
            || ((i)
                < (unsafe {
                    HouseClass::Available_Money(
                        &raw const (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PlayerPtr_23,
                        ))
                        .cast_const()),
                    )
                }))
        {
            __do_while = false;
            add = 5;
            if (((unsafe {
                HouseClass::Available_Money(
                    &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_23))
                        .cast_const()),
                )
            }) - (i))
                > (100))
            {
                add += 15;
            }
            if (((unsafe {
                HouseClass::Available_Money(
                    &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_23))
                        .cast_const()),
                )
            }) - (i))
                > (1000))
            {
                add += 30;
            }
            if ((add) < (min)) {
                add = min;
            }
            i += add;
            if ((i) < (0)) {
                i = 0;
            }
            (unsafe { Set_Font_Palette_42((pal as *const ::libc::c_void)) });
            (unsafe {
                let _xpos: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credpx_103))[(house) as usize];
                let _ypos: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _credpy_104))[(house) as usize];
                ScoreClass::Count_Up_Print(
                    this,
                    (c"%d".as_ptr()).cast_mut(),
                    i,
                    (unsafe {
                        HouseClass::Available_Money(
                            &raw const (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_23,
                            ))
                            .cast_const()),
                        )
                    }),
                    _xpos,
                    _ypos,
                )
            });
            (unsafe { Call_Back_Delay_86(2) });
            if (unsafe { Check_Key_89() }) {
                i = ((unsafe {
                    HouseClass::Available_Money(
                        &raw const (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PlayerPtr_23,
                        ))
                        .cast_const()),
                    )
                }) - (5));
                (unsafe { Keyboard::Clear() });
            }
        }
        'loop_: while (((*((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
            [(credobj) as usize] as *mut ScoreTimeClass))
            .Stage)
            >= (20))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_51)) != 0))
        {
            (unsafe { Call_Back_Delay_86(1) });
        }
        {
            let __p =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(credobj) as usize];
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(credobj) as usize] =
            std::ptr::null_mut();
    }
}
static mut _credsx_101: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [276, 276] });
static mut _credsy_102: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [173, 58] });
static mut _credpx_103: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [228, 236] });
static mut _credpy_104: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [((189) - (12)), 74] });
static mut _credtx_105: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [182, 182] });
static mut _credty_106: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [((179) - (12)), 62] });
impl ScoreClass {
    unsafe fn Print_Minutes(this: *mut Self, mut minutes: i32) {
        let mut str: [libc::c_char; 20] = [(0 as libc::c_char); 20];
        if ((minutes) >= (60)) {
            if (((minutes) / (60)) > (9)) {
                minutes = (((9) * (60)) + (59));
            }
            (unsafe {
                sprintf_72(
                    str.as_mut_ptr(),
                    (unsafe { Text_String_107(592) }),
                    Box::new([((minutes) / (60)).into(), ((minutes) % (60)).into()]),
                )
            });
        } else {
            (unsafe {
                sprintf_72(
                    str.as_mut_ptr(),
                    (unsafe { Text_String_107(593) }),
                    Box::new([(minutes).into()]),
                )
            });
        }
        (unsafe {
            GraphicViewPortClass::Print_4(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
                (str.as_mut_ptr()).cast_const(),
                ((275) * (2)),
                ((9) * (2)),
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
        mut max: i32,
        mut xpos: i32,
        mut ypos: i32,
    ) {
        let mut destbuf: [libc::c_char; 64] = [(0 as libc::c_char); 64];
        let mut width: i32 = 0_i32;
        (unsafe {
            sprintf_72(
                destbuf.as_mut_ptr(),
                (str).cast_const(),
                Box::new([(if ((percent) <= (max)) { percent } else { max }).into()]),
            )
        });
        width =
            (((libc::strlen((destbuf.as_mut_ptr()).cast_const())).wrapping_mul(7_usize)) as i32);
        (unsafe {
            let _sx: i32 = ((xpos) * (2));
            let _sy: i32 = ((ypos) * (2));
            let _dx: i32 = (((xpos) + (width)) * (2));
            let _dy: i32 = (((ypos) + (7)) * (2));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
                _sx,
                _sy,
                _dx,
                _dy,
                12_u8,
            )
        });
        (unsafe {
            GraphicViewPortClass::Print_4(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
                (destbuf.as_mut_ptr()).cast_const(),
                ((xpos) * (2)),
                ((ypos) * (2)),
                15,
                0,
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
        let mut key: i32 = 0_i32;
        let mut ascii: i32 = 0_i32;
        let mut index: i32 = 0;
        let mut keystrok: *const ::libc::c_void =
            (unsafe { MixFileClass::Retrieve(c"KEYSTROK.AUD".as_ptr()) });
        (unsafe {
            GraphicViewPortClass::Blit_8(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
            )
        });
        let mut __do_while = true;
        'loop_: while __do_while || ((key) != (4109)) {
            __do_while = false;
            (unsafe { Call_Back_78() });
            (unsafe { Animate_Score_Objs_108() });
            (unsafe { Animate_Cursor_109(index, ypos) });
            (unsafe {
                Interpolate_2X_Scale_83(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                        as *mut GraphicViewPortClass),
                    std::ptr::null(),
                )
            });
            (unsafe {
                TextBlitClass::Update(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                )
            });
            (unsafe { Blit_Hid_Page_To_Seen_Buff_97() });
            if (unsafe { Check_Key_89() }) {
                key = (unsafe { Get_Key_110() });
                if ((index) == ((12) - (2))) {
                    'loop_: while (unsafe { Check_Key_89() }) {
                        (unsafe { Get_Key_110() });
                    }
                }
                if ((key) == (4104)) && ((index) == ((12) - (2))) {
                    if ((*str.offset((index) as isize)) != 0)
                        && (((*str.offset((index) as isize)) as i32) != (32))
                    {
                        key = 32;
                    }
                }
                if ((key) == (4104)) {
                    if (index != 0) {
                        (*str.offset((*index.prefix_dec()) as isize)) = (0 as libc::c_char);
                        let mut xposindex6: i32 = ((xpos) + ((index) * (6)));
                        (unsafe {
                            let _sx: i32 = xposindex6;
                            let _sy: i32 = ypos;
                            let _dx: i32 = ((xposindex6) + (6));
                            let _dy: i32 = ((ypos) + (6));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PseudoSeenBuff_34,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                0_u8,
                            )
                        });
                        (unsafe {
                            let _sx: i32 = xposindex6;
                            let _sy: i32 = ypos;
                            let _dx: i32 = ((xposindex6) + (6));
                            let _dy: i32 = ((ypos) + (6));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SysMemPage_16,
                                )),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                0_u8,
                            )
                        });
                        (unsafe {
                            let _sx: i32 = ((xposindex6) * (2));
                            let _sy: i32 = ((ypos) * (2));
                            let _dx: i32 = (((xposindex6) + (6)) * (2));
                            let _dy: i32 = (((ypos) + (6)) * (2));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TextPrintBuffer_30,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                12_u8,
                            )
                        });
                    }
                } else if ((key) != (4109)) {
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
                            let _sx: i32 = ((xpos) + ((index) * (6)));
                            let _sy: i32 = ypos;
                            let _dx: i32 = (((xpos) + ((index) * (6))) + (6));
                            let _dy: i32 = ((ypos) + (5));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PseudoSeenBuff_34,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                0_u8,
                            )
                        });
                        (unsafe {
                            let _sx: i32 = ((xpos) + ((index) * (6)));
                            let _sy: i32 = ypos;
                            let _dx: i32 = (((xpos) + ((index) * (6))) + (6));
                            let _dy: i32 = ((ypos) + (5));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SysMemPage_16,
                                )),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                0_u8,
                            )
                        });
                        (unsafe {
                            let _sx: i32 = ((2) * ((xpos) + ((index) * (6))));
                            let _sy: i32 = ((ypos) * (2));
                            let _dx: i32 = ((2) * (((xpos) + ((index) * (6))) + (6)));
                            let _dy: i32 = ((2) * ((ypos) + (6)));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TextPrintBuffer_30,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                12_u8,
                            )
                        });
                        (*str.offset((index) as isize)) = (ascii as libc::c_char);
                        (*str.offset(((index) + (1)) as isize)) = (0 as libc::c_char);
                        let mut objindex: i32 = 0_i32;
                        (unsafe {
                            Play_Sample_35(
                                keystrok,
                                255,
                                (unsafe {
                                    OptionsClass::Normalize_Sound(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_25,
                                        )),
                                        255,
                                    )
                                }),
                            )
                        });
                        objindex = (unsafe {
                            Alloc_Object_59({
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
                            &mut *&raw mut ScoreObjs_39,
                        ))[(objindex) as usize])
                            .is_null()
                        {
                            (unsafe { Call_Back_Delay_86(1) });
                        }
                        if ((index) < ((12) - (2))) {
                            index.postfix_inc();
                        }
                    }
                }
            }
        }
    }
}
pub unsafe fn Animate_Cursor_109(mut pos: i32, mut ypos: i32) {
    ypos += 7;
    if ((pos) != (*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_111))) {
        (unsafe {
            let _sx: i32 =
                ((19) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_111)) * (6)));
            let _sy: i32 = ypos;
            let _dx: i32 = (((19)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_111)) * (6)))
                + (5));
            let _dy: i32 = ypos;
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                _sx,
                _sy,
                _dx,
                _dy,
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 = ((2)
                * ((19) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_111)) * (6))));
            let _sy: i32 = ((2) * (ypos));
            let _dx: i32 = ((2)
                * (((19)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_111)) * (6)))
                    + (5)));
            let _dy: i32 = (((2) * (ypos)) + (1));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
                _sx,
                _sy,
                _dx,
                _dy,
                12_u8,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _lastpos_111)) = pos;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _state_112)) = 0;
    }
    (unsafe {
        let _sx: i32 = ((19) + ((pos) * (6)));
        let _sy: i32 = ypos;
        let _dx: i32 = (((19) + ((pos) * (6))) + (5));
        let _dy: i32 = ypos;
        GraphicViewPortClass::Draw_Line(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
            _sx,
            _sy,
            _dx,
            _dy,
            (if ((*std::cell::LazyCell::force_mut(&mut *&raw mut _state_112)) != 0) {
                10
            } else {
                0
            } as u8),
        )
    });
    (unsafe {
        let _sx: i32 = ((2) * ((19) + ((pos) * (6))));
        let _sy: i32 = ((2) * (ypos));
        let _dx: i32 = ((2) * (((19) + ((pos) * (6))) + (5)));
        let _dy: i32 = (((2) * (ypos)) + (1));
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
            _sx,
            _sy,
            _dx,
            _dy,
            (if ((*std::cell::LazyCell::force_mut(&mut *&raw mut _state_112)) != 0) {
                10
            } else {
                12
            } as u8),
        )
    });
    if !((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _timer_113)),
        )
    }) != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _state_112)) ^= 1;
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _timer_113)),
                5,
                1,
            )
        });
    }
}
static mut _lastpos_111: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut _state_112: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut _timer_113: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn Draw_InfantryMen_99() {
    let mut k: i32 = 0_i32;
    (unsafe {
        let _dest: *mut GraphicViewPortClass =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16));
        GraphicViewPortClass::Blit_9(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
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
        Set_Logic_Page_75(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)))
    });
    k = 0;
    'loop_: while ((k) < (15)) {
        'for_body: {
            (unsafe { Draw_InfantryMan_114(k) });
        }
        k.postfix_inc();
    }
}
pub unsafe fn Draw_InfantryMan_114(mut index: i32) {
    let mut stage: i32 = 0_i32;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize].anim)
        == (-1_i32))
    {
        return;
    }
    stage = (((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize]
        .stage)
        + ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize]
            .Class)
            .DoControls[((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
            [(index) as usize]
            .anim) as usize]
            .Frame));
    (unsafe {
        let _shapefile: *const ::libc::c_void =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize]
                .shapefile;
        let _x: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize].xpos;
        let _y: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize].ypos;
        let _fadingdata: *const ::libc::c_void =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize]
                .remap;
        CC_Draw_Shape_36(
            _shapefile,
            stage,
            _x,
            _y,
            0,
            (((256) | (32)) | (16)),
            _fadingdata,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27))
                .UnitShadow
                .as_mut_ptr() as *const ::libc::c_void),
        )
    });
    if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize]
        .delay
        .prefix_dec()) as i32)
        < (0))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize].delay =
            (3 as libc::c_char);
        if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize]
            .stage
            .prefix_inc())
            >= ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                [(index) as usize]
                .Class)
                .DoControls[((*std::cell::LazyCell::force_mut(
                &mut *&raw mut InfantryMan_48,
            ))[(index) as usize]
                .anim) as usize]
                .Count as i32))
        {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                [(index) as usize]
                .anim)
                >= (DoType_DO_GUN_DEATH as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                    [(index) as usize]
                    .anim = -1_i32;
            } else {
                (unsafe { New_Infantry_Anim_115(index, (DoType_DO_STAND_READY as i32)) });
            }
        }
    }
}
pub unsafe fn New_Infantry_Anim_115(mut index: i32, mut anim: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize].anim = anim;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize].stage = 0;
    if ((anim) >= (DoType_DO_GUN_DEATH as i32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize].delay =
            (1 as libc::c_char);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))[(index) as usize].delay =
            (((unsafe { Random_98() }) & (15)) as libc::c_char);
    }
}
pub unsafe fn Draw_Bar_Graphs_100(
    mut i: i32,
    mut gkilled: i32,
    mut nkilled: i32,
    mut ckilled: i32,
) {
    if (gkilled != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                0,
                ((0) + (4)),
                ((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })),
                ((0) + (5)),
                9_u8,
            )
        });
        (unsafe {
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                ((0) + (1)),
                ((0) + (6)),
                (((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })) + (1)),
                ((0) + (6)),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 = (((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })) + (1));
            let _dx: i32 = (((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })) + (1));
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                _sx,
                ((0) + (5)),
                _dx,
                ((0) + (5)),
                0_u8,
            )
        });
        if ((i) <= (gkilled)) {
            let mut anim: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                [((i) / (11)) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_115(
                            ((i) / (11)),
                            ((DoType_DO_GUN_DEATH as i32) + ((unsafe { Random_98() }) & (3))),
                        )
                    });
                } else {
                    (unsafe { New_Infantry_Anim_115(((i) / (11)), (DoType_DO_GUN_DEATH as i32)) });
                }
            }
        }
    }
    if (nkilled != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                0,
                ((0) + (16)),
                ((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })),
                ((0) + (17)),
                8_u8,
            )
        });
        (unsafe {
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                ((0) + (1)),
                ((0) + (18)),
                (((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })) + (1)),
                ((0) + (18)),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 = (((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })) + (1));
            let _dx: i32 = (((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })) + (1));
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                _sx,
                ((0) + (17)),
                _dx,
                ((0) + (17)),
                0_u8,
            )
        });
        if ((i) <= (nkilled)) {
            let mut anim: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                [(((15) / (3)) + ((i) / (11))) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_115(
                            (((15) / (3)) + ((i) / (11))),
                            ((DoType_DO_GUN_DEATH as i32) + ((unsafe { Random_98() }) & (3))),
                        )
                    });
                } else {
                    (unsafe {
                        New_Infantry_Anim_115(
                            (((15) / (3)) + ((i) / (11))),
                            (DoType_DO_GUN_DEATH as i32),
                        )
                    });
                }
            }
        }
    }
    if (ckilled != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                0,
                ((0) + (28)),
                ((0) + (if ((i) < (ckilled)) { (i) } else { (ckilled) })),
                ((0) + (29)),
                8_u8,
            )
        });
        (unsafe {
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                ((0) + (1)),
                ((0) + (30)),
                (((0) + (if ((i) < (ckilled)) { (i) } else { (ckilled) })) + (1)),
                ((0) + (30)),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 = (((0) + (if ((i) < (ckilled)) { (i) } else { (ckilled) })) + (1));
            let _dx: i32 = (((0) + (if ((i) < (ckilled)) { (i) } else { (ckilled) })) + (1));
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                _sx,
                ((0) + (29)),
                _dx,
                ((0) + (29)),
                0_u8,
            )
        });
        if ((i) <= (ckilled)) {
            let mut anim: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryMan_48))
                [((((15) * (2)) / (3)) + ((i) / (11))) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_115(
                            ((((15) * (2)) / (3)) + ((i) / (11))),
                            ((DoType_DO_GUN_DEATH as i32) + ((unsafe { Random_98() }) & (3))),
                        )
                    });
                } else {
                    (unsafe {
                        New_Infantry_Anim_115(
                            ((((15) * (2)) / (3)) + ((i) / (11))),
                            (DoType_DO_GUN_DEATH as i32),
                        )
                    });
                }
            }
        }
    }
}
pub unsafe fn Call_Back_Delay_86(mut time: i32) {
    object_unsafe!(cd, CountDownTimerClass);
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_51)) != 0) {
        if (unsafe { Keyboard::Down(4113) }) && (unsafe { Keyboard::Down(113) }) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_51)) = 1;
            (unsafe { Keyboard::Clear() });
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_51)) != 0) {
        time = 0;
    }
    (unsafe { CountDownTimerClass::Set(&raw mut cd, time, 1) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StreamLowImpact_58)) = (true as i32);
    let mut __do_while = true;
    'loop_: while __do_while || ((unsafe { CountDownTimerClass::Time(&raw mut cd) }) != 0) {
        __do_while = false;
        (unsafe { Call_Back_78() });
        (unsafe { Animate_Score_Objs_108() });
        (unsafe {
            Interpolate_2X_Scale_83(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                    as *mut GraphicViewPortClass),
                std::ptr::null(),
            )
        });
        (unsafe {
            TextBlitClass::Update(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
            )
        });
        (unsafe {
            MouseClass::Draw_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_29))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                    as *mut GraphicViewPortClass),
            )
        });
        (unsafe { Blit_Hid_Page_To_Seen_Buff_97() });
        (unsafe {
            MouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_29))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13))
                    as *mut GraphicViewPortClass),
                1,
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StreamLowImpact_58)) = (false as i32);
}
pub unsafe fn Animate_Score_Objs_108() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StillUpdating_40)) = false;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(i) as usize])
                    .is_null()
                {
                    (unsafe {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                            [(i) as usize])
                            .Update()
                    });
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Int_Print_116(mut a: i32) -> *mut libc::c_char {
    (unsafe {
        sprintf_72(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut str_117)).as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(a).into()]),
        )
    });
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut str_117)).as_mut_ptr();
}
static mut str_117: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 10] });
pub unsafe fn Multi_Score_Presentation_118() {
    let mut i: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut oldfont: *mut ::libc::c_void = std::ptr::null_mut();
    let mut anim: *mut ::libc::c_void = std::ptr::null_mut();
    let mut oldfontxspacing: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_6));
    let mut pal: *const libc::c_char = std::ptr::null();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_6)) = 0;
    (unsafe {
        MapClass::Override_Mouse_Shape(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
            0,
        )
    });
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_26)),
            34,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)) = {
        let __p: *mut GraphicBufferClass = Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
        GraphicBufferClass::construct_1(__p, 320, 200, std::ptr::null_mut());
        __p
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30)) = {
        let __p: *mut GraphicBufferClass = Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
        GraphicBufferClass::construct_1(
            __p,
            (unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12)),
                )
            }),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12)),
                )
            }),
            std::ptr::null_mut(),
        );
        __p
    };
    (unsafe {
        TextBlitClass::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)))
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_16)),
            0_u8,
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
            0_u8,
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_15)),
            0_u8,
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30))),
            0_u8,
        )
    });
    (unsafe { Set_Palette_74((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_19))) });
    anim = (unsafe {
        Open_Animation_76(
            c"MLTIPLYR.WSA".as_ptr(),
            std::ptr::null_mut(),
            0_i32,
            (((0) | (2)) as i32),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
        )
    });
    (unsafe { Hide_Mouse_79() });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_14)),
            0_u8,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_22)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_21)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18));
    (unsafe {
        Increase_Palette_Luminance_81(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
            30,
            30,
            30,
            63,
        )
    });
    (unsafe {
        Animate_Frame_80(
            anim,
            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
            1,
        )
    });
    (unsafe {
        Interpolate_2X_Scale_83(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12))
                as *mut GraphicViewPortClass),
            c"MULTSCOR.PAL".as_ptr(),
        )
    });
    (unsafe {
        Fade_Palette_To_84(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
            ((60) / (8)),
            Some(Call_Back_78),
        )
    });
    let mut frame: i32 = 1;
    'loop_: while ((frame) < (unsafe { Get_Animation_Frame_Count_85(anim) })) {
        (unsafe {
            Animate_Frame_80(
                anim,
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
                frame.postfix_inc(),
            )
        });
        (unsafe { Call_Back_Delay_86(2) });
    }
    (unsafe { Close_Animation_87(anim) });
    oldfont =
        (unsafe { Set_Font_77((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreFontPtr_7))) });
    (unsafe { Call_Back_78() });
    (unsafe {
        Set_Logic_Page_75(
            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34))),
        )
    });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_2)) == ((4) - (1))) {
        i = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                k = 0;
                'loop_: while ((k) < ((4) - (1))) {
                    'for_body: {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_1))
                            [(i) as usize]
                            .Kills[(k) as usize] =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_1))
                                [(i) as usize]
                                .Kills[((k) + (1)) as usize];
                    }
                    k.postfix_inc();
                }
            }
            i.postfix_inc();
        }
    }
    let mut y: i32 = 41;
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            if (libc::strlen(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_1))[(i) as usize]
                    .Name
                    .as_mut_ptr())
                .cast_const(),
            ) != 0)
            {
                pal = ((*std::cell::LazyCell::force_mut(&mut *&raw mut _colors_126))
                    [((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_1))
                        [(i) as usize]
                        .Color) as usize] as *const libc::c_char);
                (unsafe {
                    Alloc_Object_59({
                        let __p: *mut ScorePrintClass =
                            Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                        ScorePrintClass::construct_4(
                            __p,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_1))
                                [(i) as usize]
                                .Name
                                .as_mut_ptr()
                                as *const ::libc::c_void),
                            15,
                            y,
                            (pal as *const ::libc::c_void),
                            0,
                        );
                        __p
                    })
                });
                (unsafe { Call_Back_Delay_86(20) });
                (unsafe {
                    Alloc_Object_59({
                        let __p: *mut ScorePrintClass =
                            Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                        ScorePrintClass::construct_4(
                            __p,
                            ((unsafe {
                                Int_Print_116(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerScore_1,
                                    ))[(i) as usize]
                                        .Wins,
                                )
                            }) as *const ::libc::c_void),
                            118,
                            y,
                            (pal as *const ::libc::c_void),
                            0,
                        );
                        __p
                    })
                });
                (unsafe { Call_Back_Delay_86(6) });
                k = 0;
                'loop_: while ((k)
                    <= (if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_2))
                        < ((4) - (2)))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_2))
                    } else {
                        ((4) - (2))
                    }))
                {
                    'for_body: {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_1))
                            [(i) as usize]
                            .Kills[(k) as usize])
                            >= (0))
                        {
                            (unsafe {
                                Alloc_Object_59({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_4(
                                        __p,
                                        ((unsafe {
                                            Int_Print_116(
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut MPlayerScore_1,
                                                ))
                                                    [(i) as usize]
                                                    .Kills
                                                    [(k) as usize],
                                            )
                                        })
                                            as *const ::libc::c_void),
                                        ((225) + ((24) * (k))),
                                        y,
                                        (pal as *const ::libc::c_void),
                                        0,
                                    );
                                    __p
                                })
                            });
                            (unsafe { Call_Back_Delay_86(6) });
                        }
                    }
                    k.postfix_inc();
                }
                y += 12;
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        Alloc_Object_59({
            let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
            ScorePrintClass::construct_3(
                __p,
                576,
                109,
                185,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _cycleyellowpal_119)).as_ptr()
                    as *const ::libc::c_void),
                0,
            );
            __p
        })
    });
    (unsafe { Cycle_Wait_Click_91() });
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(i) as usize])
                .is_null()
            {
                {
                    let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                        [(i) as usize];
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))[(i) as usize] =
                    std::ptr::null_mut();
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_26)),
            (-1_i32),
        )
    });
    (unsafe {
        Fade_Palette_To_84(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_19)),
            ((60) / (8)),
            None,
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_14)),
            0_u8,
        )
    });
    (unsafe { Set_Palette_74((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_20))) });
    (unsafe {
        Set_Logic_Page_75(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_12)))
    });
    {
        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34));
        if !__p.is_null() {
            DestructibleUnsafe::destroy(__p);
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_30));
        if !__p.is_null() {
            DestructibleUnsafe::destroy(__p);
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    (unsafe {
        TextBlitClass::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)))
    });
    (unsafe { Set_Font_77((oldfont).cast_const()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_6)) = oldfontxspacing;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_51)) = 0;
    (unsafe { Show_Mouse_92() });
}
static mut _cycleyellowpal_119: std::cell::LazyCell<[u8; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 236_u8, 235_u8, 234_u8, 233_u8, 233_u8, 233_u8, 0_u8, 233_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 237_u8, 0_u8,
        ]
    });
static mut _greenpal_120: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 18_u8, 20_u8, 22_u8, 24_u8, 24_u8, 24_u8, 0_u8, 24_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        16_u8, 0_u8,
    ]
});
static mut _redpal_121: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 34_u8, 36_u8, 38_u8, 40_u8, 40_u8, 40_u8, 0_u8, 40_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        32_u8, 0_u8,
    ]
});
static mut _graypal_122: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 202_u8, 203_u8, 204_u8, 205_u8, 205_u8, 205_u8, 0_u8, 205_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 200_u8, 0_u8,
    ]
});
static mut _orangepal_123: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 209_u8, 210_u8, 211_u8, 212_u8, 212_u8, 212_u8, 0_u8, 212_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 208_u8, 0_u8,
    ]
});
static mut _bluepal_124: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 2_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 0_u8, 11_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        9_u8, 0_u8,
    ]
});
static mut _yellowpal_125: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 5_u8, 238_u8, 241_u8, 242_u8, 242_u8, 242_u8, 242_u8, 242_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 125_u8, 0_u8,
    ]
});
static mut _colors_126: std::cell::LazyCell<[*const u8; 6]> = std::cell::LazyCell::new(|| unsafe {
    [
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _yellowpal_125)).as_ptr(),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _redpal_121)).as_ptr(),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _bluepal_124)).as_ptr(),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _orangepal_123)).as_ptr(),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_120)).as_ptr(),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _graypal_122)).as_ptr(),
    ]
});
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
unsafe impl ScoreAnimClass for MultiStagePrintClass {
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
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                            [(i) as usize])
                            == (self as *mut MultiStagePrintClass))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            (unsafe {
                let _x: i32 = ((self.XPos) * (2));
                let _y: i32 = ((self.YPos) * (2));
                let _dx: i32 = ((self.XPos) * (2));
                let _dy: i32 = ((self.YPos) * (2));
                let _w: i32 = (((self.Stage) * (6)) + (14));
                TextBlitClass::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                    _x,
                    _y,
                    _dx,
                    _dy,
                    _w,
                    ((8) * (2)),
                )
            });
            {
                let __p = (self as *mut MultiStagePrintClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StillUpdating_40)) = true;
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe { CountDownTimerClass::Set(&raw mut self.Timer, 1, 1) });
            {
                let wibble: i32 = 0;
                'loop_: while ((wibble) < (10)) {
                    'for_body: {
                        let pos: i32 = ((self.XPos) + ((self.Stage) * (6)));
                        if (self.Stage != 0) {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                [(0) as usize] = (*(self.DataPtr as *mut libc::c_char)
                                .offset(((self.Stage) - (1)) as isize));
                            (unsafe {
                                Set_Font_Palette_42(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _blackpal_45))
                                        .as_ptr()
                                        as *const ::libc::c_void),
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * ((self.YPos) - (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * ((self.YPos) + (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * (((pos) - (6)) + (1))),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                            (unsafe { Set_Font_Palette_42(self.PrimaryPalette) });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                        }
                        if ((*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize))
                            != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                [(0) as usize] = (*(self.DataPtr as *mut libc::c_char)
                                .offset((self.Stage) as isize));
                            (unsafe {
                                Set_Font_Palette_42(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _whitepal_44))
                                        .as_mut_ptr()
                                        as *const ::libc::c_void),
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((pos) * (2)),
                                    ((2) * ((self.YPos) - (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((pos) * (2)),
                                    ((2) * ((self.YPos) + (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    (((pos) + (1)) * (2)),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                        }
                        self.Stage.postfix_inc();
                        if (((*(self.DataPtr as *mut libc::c_char)
                            .offset(((self.Stage) - (1)) as isize))
                            as i32)
                            == (0))
                        {
                            break 'loop_;
                        }
                    }
                    wibble.postfix_inc();
                }
            }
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
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                            [(i) as usize])
                            == (self as *mut MultiStagePrintClass))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            (unsafe {
                let _x: i32 = ((self.XPos) * (2));
                let _y: i32 = ((self.YPos) * (2));
                let _dx: i32 = ((self.XPos) * (2));
                let _dy: i32 = ((self.YPos) * (2));
                let _w: i32 = (((self.Stage) * (6)) + (14));
                TextBlitClass::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                    _x,
                    _y,
                    _dx,
                    _dy,
                    _w,
                    ((8) * (2)),
                )
            });
            {
                let __p = (self as *mut MultiStagePrintClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StillUpdating_40)) = true;
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe { CountDownTimerClass::Set(&raw mut self.Timer, 1, 1) });
            {
                let wibble: i32 = 0;
                'loop_: while ((wibble) < (10)) {
                    'for_body: {
                        let pos: i32 = ((self.XPos) + ((self.Stage) * (6)));
                        if (self.Stage != 0) {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                [(0) as usize] = (*(self.DataPtr as *mut libc::c_char)
                                .offset(((self.Stage) - (1)) as isize));
                            (unsafe {
                                Set_Font_Palette_42(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _blackpal_45))
                                        .as_ptr()
                                        as *const ::libc::c_void),
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * ((self.YPos) - (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * ((self.YPos) + (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * (((pos) - (6)) + (1))),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                            (unsafe { Set_Font_Palette_42(self.PrimaryPalette) });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                        }
                        if ((*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize))
                            != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                [(0) as usize] = (*(self.DataPtr as *mut libc::c_char)
                                .offset((self.Stage) as isize));
                            (unsafe {
                                Set_Font_Palette_42(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _whitepal_44))
                                        .as_mut_ptr()
                                        as *const ::libc::c_void),
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((pos) * (2)),
                                    ((2) * ((self.YPos) - (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((pos) * (2)),
                                    ((2) * ((self.YPos) + (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Print_4(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_30,
                                    ))),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_43))
                                        .as_mut_ptr())
                                    .cast_const(),
                                    (((pos) + (1)) * (2)),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                        }
                        self.Stage.postfix_inc();
                        if (((*(self.DataPtr as *mut libc::c_char)
                            .offset(((self.Stage) - (1)) as isize))
                            as i32)
                            == (0))
                        {
                            break 'loop_;
                        }
                    }
                    wibble.postfix_inc();
                }
            }
        }
    }
}
unsafe impl ScoreAnimClass for ScoreCredsClass {
    unsafe fn Update(&mut self) {
        let oldpage: *mut GraphicViewPortClass = std::ptr::null_mut();
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe {
                let _value: i32 = self.TimerReset;
                CountDownTimerClass::Set(&raw mut self.Timer, _value, 1)
            });
            if ((*self.Stage.prefix_inc()) >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17));
            (unsafe {
                Set_Logic_Page_33(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                )
            });
            if ((self.Stage) < (22)) {
                (unsafe {
                    Play_Sample_35(
                        self.Clock1,
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_25,
                                )),
                                70,
                            )
                        }),
                    )
                });
            } else {
                if ((self.Stage) == (24)) {
                    (unsafe {
                        Play_Sample_35(
                            self.CashTurn,
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Sound(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_25,
                                    )),
                                    70,
                                )
                            }),
                        )
                    });
                }
            }
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                CC_Draw_Shape_36(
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
            (unsafe { Set_Logic_Page_33(oldpage) });
        }
    }
    unsafe fn Update(&mut self) {
        let oldpage: *mut GraphicViewPortClass = std::ptr::null_mut();
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe {
                let _value: i32 = self.TimerReset;
                CountDownTimerClass::Set(&raw mut self.Timer, _value, 1)
            });
            if ((*self.Stage.prefix_inc()) >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17));
            (unsafe {
                Set_Logic_Page_33(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                )
            });
            if ((self.Stage) < (22)) {
                (unsafe {
                    Play_Sample_35(
                        self.Clock1,
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_25,
                                )),
                                70,
                            )
                        }),
                    )
                });
            } else {
                if ((self.Stage) == (24)) {
                    (unsafe {
                        Play_Sample_35(
                            self.CashTurn,
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Sound(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_25,
                                    )),
                                    70,
                                )
                            }),
                        )
                    });
                }
            }
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                CC_Draw_Shape_36(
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
            (unsafe { Set_Logic_Page_33(oldpage) });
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
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                            [(i) as usize])
                            == (self as *mut ScorePrintClass))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            (unsafe {
                let _x: i32 = ((self.XPos) * (2));
                let _y: i32 = ((self.YPos) * (2));
                let _dx: i32 = ((self.XPos) * (2));
                let _dy: i32 = ((self.YPos) * (2));
                let _w: i32 = (((self.Stage) * (6)) + (14));
                TextBlitClass::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                    _x,
                    _y,
                    _dx,
                    _dy,
                    _w,
                    ((8) * (2)),
                )
            });
            {
                let __p = (self as *mut ScorePrintClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StillUpdating_40)) = true;
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe { CountDownTimerClass::Set(&raw mut self.Timer, 1, 1) });
            let pos: i32 = ((self.XPos) + ((self.Stage) * (6)));
            if (self.Stage != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))[(0) as usize] =
                    (*(self.DataPtr as *mut libc::c_char).offset(((self.Stage) - (1)) as isize));
                (unsafe {
                    Set_Font_Palette_42(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _blackpal_41)).as_ptr()
                            as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * ((self.YPos) - (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * ((self.YPos) + (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * (((pos) - (6)) + (1))),
                        ((2) * (self.YPos)),
                        0,
                        0,
                    )
                });
                (unsafe { Set_Font_Palette_42(self.PrimaryPalette) });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * (self.YPos)),
                        0,
                        0,
                    )
                });
            }
            if ((*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize)) != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))[(0) as usize] =
                    (*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize));
                (unsafe {
                    Set_Font_Palette_42(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _whitepal_38)).as_mut_ptr()
                            as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) * (2)),
                        ((2) * ((self.YPos) - (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) * (2)),
                        ((2) * ((self.YPos) + (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        (((pos) + (1)) * (2)),
                        ((2) * (self.YPos)),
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
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                            [(i) as usize])
                            == (self as *mut ScorePrintClass))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            (unsafe {
                let _x: i32 = ((self.XPos) * (2));
                let _y: i32 = ((self.YPos) * (2));
                let _dx: i32 = ((self.XPos) * (2));
                let _dy: i32 = ((self.YPos) * (2));
                let _w: i32 = (((self.Stage) * (6)) + (14));
                TextBlitClass::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_31)),
                    _x,
                    _y,
                    _dx,
                    _dy,
                    _w,
                    ((8) * (2)),
                )
            });
            {
                let __p = (self as *mut ScorePrintClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StillUpdating_40)) = true;
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe { CountDownTimerClass::Set(&raw mut self.Timer, 1, 1) });
            let pos: i32 = ((self.XPos) + ((self.Stage) * (6)));
            if (self.Stage != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))[(0) as usize] =
                    (*(self.DataPtr as *mut libc::c_char).offset(((self.Stage) - (1)) as isize));
                (unsafe {
                    Set_Font_Palette_42(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _blackpal_41)).as_ptr()
                            as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * ((self.YPos) - (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * ((self.YPos) + (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * (((pos) - (6)) + (1))),
                        ((2) * (self.YPos)),
                        0,
                        0,
                    )
                });
                (unsafe { Set_Font_Palette_42(self.PrimaryPalette) });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * (self.YPos)),
                        0,
                        0,
                    )
                });
            }
            if ((*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize)) != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))[(0) as usize] =
                    (*(self.DataPtr as *mut libc::c_char).offset((self.Stage) as isize));
                (unsafe {
                    Set_Font_Palette_42(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _whitepal_38)).as_mut_ptr()
                            as *const ::libc::c_void),
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) * (2)),
                        ((2) * ((self.YPos) - (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) * (2)),
                        ((2) * ((self.YPos) + (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut localstr_37))
                            .as_mut_ptr())
                        .cast_const(),
                        (((pos) + (1)) * (2)),
                        ((2) * (self.YPos)),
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
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe { CountDownTimerClass::Set(&raw mut self.Timer, 1, 1) });
            if ((self.Stage) != (5)) {
                (unsafe {
                    let _sx: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_46))
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _sy: i32 = ((self.YPos) * (2));
                    let _dx: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_46))
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _dy: i32 = ((self.YPos) * (2));
                    let _w: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_47))
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _h: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_47))
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13)),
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
                (unsafe { Set_Font_Palette_42((self.Palette as *const ::libc::c_void)) });
                (unsafe {
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        0,
                        0,
                        ((7) * (2)),
                        ((7) * (2)),
                        0_u8,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        (self.DataPtr as *mut libc::c_char).cast_const(),
                        0,
                        0,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _dst_x: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_46))
                            [(self.Stage) as usize])
                            * (2));
                    let _dst_y: i32 = ((self.YPos) * (2));
                    let _dst_w: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_47))
                            [(self.Stage) as usize])
                            * (2));
                    let _dst_h: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_47))
                            [(self.Stage) as usize])
                            * (2));
                    GraphicViewPortClass::Scale(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13)),
                        0,
                        0,
                        _dst_x,
                        _dst_y,
                        ((5) * (2)),
                        ((5) * (2)),
                        _dst_w,
                        _dst_h,
                        true,
                    )
                });
                self.Stage.postfix_dec();
            } else {
                (unsafe { Set_Font_Palette_42((self.Palette as *const ::libc::c_void)) });
                {
                    let i: i32 = 0;
                    'loop_: while ((i) < (8)) {
                        'for_body: {
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                                [(i) as usize])
                                == (self as *mut ScoreScaleClass))
                            {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                                    [(i) as usize] = std::ptr::null_mut();
                            }
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    let _string: *const libc::c_char =
                        (self.DataPtr as *mut libc::c_char).cast_const();
                    let _x: i32 = ((self.XPos) * (2));
                    let _y: i32 = ((self.YPos) * (2));
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        _string,
                        _x,
                        _y,
                        0,
                        0,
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
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe { CountDownTimerClass::Set(&raw mut self.Timer, 1, 1) });
            if ((self.Stage) != (5)) {
                (unsafe {
                    let _sx: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_46))
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _sy: i32 = ((self.YPos) * (2));
                    let _dx: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_46))
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _dy: i32 = ((self.YPos) * (2));
                    let _w: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_47))
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _h: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_47))
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    GraphicViewPortClass::Blit_9(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13)),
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
                (unsafe { Set_Font_Palette_42((self.Palette as *const ::libc::c_void)) });
                (unsafe {
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        0,
                        0,
                        ((7) * (2)),
                        ((7) * (2)),
                        0_u8,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        (self.DataPtr as *mut libc::c_char).cast_const(),
                        0,
                        0,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _dst_x: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destx_46))
                            [(self.Stage) as usize])
                            * (2));
                    let _dst_y: i32 = ((self.YPos) * (2));
                    let _dst_w: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_47))
                            [(self.Stage) as usize])
                            * (2));
                    let _dst_h: i32 =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut _destw_47))
                            [(self.Stage) as usize])
                            * (2));
                    GraphicViewPortClass::Scale(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_13)),
                        0,
                        0,
                        _dst_x,
                        _dst_y,
                        ((5) * (2)),
                        ((5) * (2)),
                        _dst_w,
                        _dst_h,
                        true,
                    )
                });
                self.Stage.postfix_dec();
            } else {
                (unsafe { Set_Font_Palette_42((self.Palette as *const ::libc::c_void)) });
                {
                    let i: i32 = 0;
                    'loop_: while ((i) < (8)) {
                        'for_body: {
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                                [(i) as usize])
                                == (self as *mut ScoreScaleClass))
                            {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_39))
                                    [(i) as usize] = std::ptr::null_mut();
                            }
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    let _string: *const libc::c_char =
                        (self.DataPtr as *mut libc::c_char).cast_const();
                    let _x: i32 = ((self.XPos) * (2));
                    let _y: i32 = ((self.YPos) * (2));
                    GraphicViewPortClass::Print_4(
                        &raw mut (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TextPrintBuffer_30,
                        ))),
                        _string,
                        _x,
                        _y,
                        0,
                        0,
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
        let oldpage: *mut GraphicViewPortClass = std::ptr::null_mut();
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe {
                let _value: i32 = self.TimerReset;
                CountDownTimerClass::Set(&raw mut self.Timer, _value, 1)
            });
            if ((*self.Stage.prefix_inc()) >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17));
            (unsafe {
                Set_Logic_Page_33(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                )
            });
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                CC_Draw_Shape_36(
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
            (unsafe { Set_Logic_Page_33(oldpage) });
        }
    }
    unsafe fn Update(&mut self) {
        let oldpage: *mut GraphicViewPortClass = std::ptr::null_mut();
        if !((unsafe { CountDownTimerClass::Time(&raw mut self.Timer) }) != 0) {
            (unsafe {
                let _value: i32 = self.TimerReset;
                CountDownTimerClass::Set(&raw mut self.Timer, _value, 1)
            });
            if ((*self.Stage.prefix_inc()) >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17));
            (unsafe {
                Set_Logic_Page_33(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_34)),
                )
            });
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                CC_Draw_Shape_36(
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
            (unsafe { Set_Logic_Page_33(oldpage) });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const InfantryMan_48);
    std::cell::LazyCell::force(&*&raw const ScorePass_49);
    std::cell::LazyCell::force(&*&raw const Beepy6_50);
    std::cell::LazyCell::force(&*&raw const ControlQ_51);
    std::cell::LazyCell::force(&*&raw const StillUpdating_40);
    std::cell::LazyCell::force(&*&raw const PseudoSeenBuff_34);
    std::cell::LazyCell::force(&*&raw const TextPrintBuffer_30);
    std::cell::LazyCell::force(&*&raw const RemapCiv_52);
    std::cell::LazyCell::force(&*&raw const ScoreRemapGrey_53);
    std::cell::LazyCell::force(&*&raw const ScoreRemapYellow_54);
    std::cell::LazyCell::force(&*&raw const ScoreRemapBldg_55);
    std::cell::LazyCell::force(&*&raw const ScoreRemapFBall_56);
    std::cell::LazyCell::force(&*&raw const BlitList_31);
    std::cell::LazyCell::force(&*&raw const ScreenNames_57);
    std::cell::LazyCell::force(&*&raw const StreamLowImpact_58);
    std::cell::LazyCell::force(&*&raw const ScoreObjs_39);
}
