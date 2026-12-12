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
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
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
pub struct ObjectTypeClass {
    pub Type: i32,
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
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct ObjectClass {
    pub IsLocked: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsInLimbo: u32,
    pub IsRecentlyCreated: u32,
    pub House: *mut HouseClass,
    pub Class: *const ObjectTypeClass,
    pub FixtureId: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct UnitClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct InfantryClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct AircraftClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct BuildingClass {}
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
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct TeamClass {
    pub FixtureId: i32,
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FixtureId).write(0_i32);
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
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct FactoryClass {
    pub FixtureId: i32,
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FixtureId).write(0_i32);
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
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct MapClass {}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct HouseClass {
    pub IsActive: u32,
    pub IsHuman: u32,
    pub NewUScan: u32,
    pub NewActiveUScan: u32,
    pub NewIScan: u32,
    pub NewActiveIScan: u32,
    pub NewAScan: u32,
    pub NewActiveAScan: u32,
    pub NewBScan: u32,
    pub NewActiveBScan: u32,
    pub FixtureId: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct TCountDownTimerClass {
    pub Started: i32,
    pub DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
        (*this).DelayTime = set;
    }
    pub unsafe fn Expired(this: *const Self) -> i32 {
        return (((unsafe { TCountDownTimerClass::Time(this) }) == (0)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
    pub unsafe fn operator_assign_4(this: *mut Self, mut set: i32) -> *mut TCountDownTimerClass {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
        (*this).DelayTime = set;
        return &mut (*this);
    }
}
impl DefaultConstructibleUnsafe for TCountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TCountDownTimerClass::construct(this, 0);
        }
    }
}
impl Default for TCountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TCountDownTimerClass = <TCountDownTimerClass>::zero_init();
                TCountDownTimerClass::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
pub unsafe fn Random_Pick_1(mut a: i32, mut b: i32) -> i32 {
    return ((unsafe { IRandom_2((a as i32), (b as i32)) }) as i32);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    pub Items: [*mut ObjectClass; 64],
    pub ActiveCount: i32,
}
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: u32) -> *mut *mut ObjectClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_ObjectClass_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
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
pub struct LayerClass {}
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
pub struct TFixedIHeapClass_UnitClass_ {
    pub Items: [*mut UnitClass; 64],
    pub ActiveCount: i32,
}
impl TFixedIHeapClass_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl Default for TFixedIHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_UnitClass_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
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
pub struct TFixedIHeapClass_InfantryClass_ {
    pub Items: [*mut InfantryClass; 64],
    pub ActiveCount: i32,
}
impl TFixedIHeapClass_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl Default for TFixedIHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_InfantryClass_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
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
pub struct TFixedIHeapClass_AircraftClass_ {
    pub Items: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl TFixedIHeapClass_AircraftClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl Default for TFixedIHeapClass_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_AircraftClass_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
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
pub struct TFixedIHeapClass_BuildingClass_ {
    pub Items: [*mut BuildingClass; 64],
    pub ActiveCount: i32,
}
impl TFixedIHeapClass_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl Default for TFixedIHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_BuildingClass_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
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
pub struct TFixedIHeapClass_TeamClass_ {
    pub Items: [*mut TeamClass; 64],
    pub ActiveCount: i32,
}
impl TFixedIHeapClass_TeamClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut TeamClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl Default for TFixedIHeapClass_TeamClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_TeamClass_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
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
pub struct TFixedIHeapClass_FactoryClass_ {
    pub Items: [*mut FactoryClass; 64],
    pub ActiveCount: i32,
}
impl TFixedIHeapClass_FactoryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut FactoryClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl Default for TFixedIHeapClass_FactoryClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_FactoryClass_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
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
pub struct LogicClass {}
pub static mut FramesPerSecond_13: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
impl LogicClass {
    pub unsafe fn AI(this: *mut Self) {
        let mut index: i32 = 0_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FramesPerSecond_13)).postfix_inc();
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_3)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
            && (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateMaker_4)))
            && ((unsafe {
                TCountDownTimerClass::Expired(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateTimer_6)),
                )
            }) != 0)
        {
            (unsafe {
                MapClass::Place_Random_Crate(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                )
            });
            (unsafe {
                TCountDownTimerClass::operator_assign_4(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateTimer_6)),
                    (((15) * (60)) * (unsafe { Random_Pick_1(7, 15) })),
                )
            });
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_TeamClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_11)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    (*(unsafe {
                        TFixedIHeapClass_TeamClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_11)),
                            index,
                        )
                    }))
                    .AI()
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index) < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(this) })) {
            'for_body: {
                let mut obj: *mut ObjectClass = (*(unsafe {
                    DynamicVectorClass_ObjectClass_ptr_::operator_index(
                        &raw mut (*this),
                        (index as u32),
                    )
                }));
                let mut count: i32 = (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(this) });
                (unsafe { (*obj).AI() });
                let mut count_diff: i32 =
                    ((unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(this) }) - (count));
                if ((count_diff) < (0)) {
                    index += count_diff;
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_7)),
                )
            }))
        {
            'for_body: {
                let mut unit: *const UnitClass = (unsafe {
                    TFixedIHeapClass_UnitClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_7)),
                        index,
                    )
                })
                .cast_const();
                if ((*unit).IsLocked != 0)
                    && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_3)) as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (!((*(*unit).House).IsHuman != 0)))
                        || ((*unit).IsDiscoveredByPlayer != 0))
                {
                    (*(*unit).House).NewUScan = (((*(*unit).House).NewUScan as i64)
                        | ((1_i64) << ((*(*unit).Class).Type)))
                        as u32;
                    if !((*unit).IsInLimbo != 0) {
                        (*(*unit).House).NewActiveUScan = (((*(*unit).House).NewActiveUScan as i64)
                            | ((1_i64) << ((*(*unit).Class).Type)))
                            as u32;
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_8)),
                )
            }))
        {
            'for_body: {
                let mut infantry: *const InfantryClass = (unsafe {
                    TFixedIHeapClass_InfantryClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_8)),
                        index,
                    )
                })
                .cast_const();
                if ((*infantry).IsLocked != 0)
                    && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_3)) as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (!((*(*infantry).House).IsHuman != 0)))
                        || ((*infantry).IsDiscoveredByPlayer != 0))
                {
                    (*(*infantry).House).NewIScan = (((*(*infantry).House).NewIScan as i64)
                        | ((1_i64) << ((*(*infantry).Class).Type)))
                        as u32;
                    if !((*infantry).IsInLimbo != 0) {
                        (*(*infantry).House).NewActiveIScan = (((*(*infantry).House).NewActiveIScan
                            as i64)
                            | ((1_i64) << ((*(*infantry).Class).Type)))
                            as u32;
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_AircraftClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_9)),
                )
            }))
        {
            'for_body: {
                let mut aircraft: *const AircraftClass = (unsafe {
                    TFixedIHeapClass_AircraftClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_9)),
                        index,
                    )
                })
                .cast_const();
                if ((*aircraft).IsLocked != 0)
                    && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_3)) as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (!((*(*aircraft).House).IsHuman != 0)))
                        || ((*aircraft).IsDiscoveredByPlayer != 0))
                {
                    (*(*aircraft).House).NewAScan = (((*(*aircraft).House).NewAScan as i64)
                        | ((1_i64) << ((*(*aircraft).Class).Type)))
                        as u32;
                    if !((*aircraft).IsInLimbo != 0) {
                        (*(*aircraft).House).NewActiveAScan = (((*(*aircraft).House).NewActiveAScan
                            as i64)
                            | ((1_i64) << ((*(*aircraft).Class).Type)))
                            as u32;
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_BuildingClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_10)),
                )
            }))
        {
            'for_body: {
                let mut building: *const BuildingClass = (unsafe {
                    TFixedIHeapClass_BuildingClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_10)),
                        index,
                    )
                })
                .cast_const();
                if ((*building).IsLocked != 0)
                    && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_3)) as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (!((*(*building).House).IsHuman != 0)))
                        || ((*building).IsDiscoveredByPlayer != 0))
                {
                    (*(*building).House).NewBScan = (((*(*building).House).NewBScan as i64)
                        | ((1_i64) << ((*(*building).Class).Type)))
                        as u32;
                    if !((*building).IsInLimbo != 0) {
                        (*(*building).House).NewActiveBScan = (((*(*building).House).NewActiveBScan
                            as i64)
                            | ((1_i64) << ((*(*building).Class).Type)))
                            as u32;
                    }
                }
            }
            index.postfix_inc();
        }
        (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).Logic() });
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_FactoryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_12)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    (*(unsafe {
                        TFixedIHeapClass_FactoryClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_12)),
                            index,
                        )
                    }))
                    .AI()
                });
            }
            index.postfix_inc();
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_3)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
        {
            {
                let mut house: HousesType = HousesType_HOUSE_MULTI1;
                'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                        if (!(hptr).is_null()) && ((*hptr).IsActive != 0) {
                            (unsafe { (*hptr).AI() });
                        }
                    }
                    house = (((house as i32) + (1)) as HousesType);
                }
            }
            let mut neutral_house: *mut HouseClass =
                (unsafe { HouseClass::As_Pointer(HousesType_HOUSE_NEUTRAL) });
            if (!(neutral_house).is_null()) && ((*neutral_house).IsActive != 0) {
                (unsafe { (*neutral_house).AI() });
            }
            let mut jp_house: *mut HouseClass =
                (unsafe { HouseClass::As_Pointer(HousesType_HOUSE_JP) });
            if (!(jp_house).is_null()) && ((*jp_house).IsActive != 0) {
                (unsafe { (*jp_house).AI() });
            }
        } else {
            {
                let mut house: HousesType = HousesType_HOUSE_FIRST;
                'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                        if (!(hptr).is_null()) && ((*hptr).IsActive != 0) {
                            (unsafe { (*hptr).AI() });
                        }
                    }
                    house = (((house as i32) + (1)) as HousesType);
                }
            }
        }
    }
}
impl LogicClass {
    pub unsafe fn Clear_Recently_Created_Bits(this: *mut Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(this) }))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index(
                            &raw mut (*this),
                            (index as u32),
                        )
                    }));
                    (*obj).IsRecentlyCreated = (false as u32);
                }
                index.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_ObjectClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_ObjectClass_ptr_::default_constructor is never defined")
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const FramesPerSecond_13);
}
