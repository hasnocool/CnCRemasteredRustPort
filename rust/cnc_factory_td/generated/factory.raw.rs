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
pub type SpecialWeaponType = u8;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ION_CANNON: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 3;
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
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(i32, to_i32)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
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
#[cpp_from(u32, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_FrameTimerClass_ {
    Timer: FrameTimerClass,
    Started: u32,
    DelayTime: u32,
    WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started)
            .write(((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32));
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
                    .wrapping_sub((*this).Started);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            }
            return ((0) as u32);
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
}
static mut PRECISION_4: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_5(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = <fixed>::zero_init();
        ((unsafe {
            fixed::to_u32(
                &(unsafe {
                    fixed::operator_mul(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_0, lvalue);
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                }),
            )
        }) as i32)
    };
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_into(u32, to_u32)]
pub struct fixed {
    Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write((((value as u16) as u32) << (16)));
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_4)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_4)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_4)) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        return (*(unsafe { fixed::operator_mul_assign(&mut (*this), rvalue) }));
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn min_6(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn Bound_7(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((original) < (minval)) {
        return (minval);
    }
    if ((original) > (maxval)) {
        return (maxval);
    }
    return (original);
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct StageClass {
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
        (&raw mut (*this).Rate).write(0_i32);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return (((*this).Stage) as i32);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u32);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (*this).Timer = {
            let mut __v: CDTimerClass_FrameTimerClass_ =
                <CDTimerClass_FrameTimerClass_>::zero_init();
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, (rate as u32));
            __v
        };
        (*this).Rate = rate;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return (((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Timer) })
            == (0_u32))
            && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
            (*this).Stage.postfix_inc();
            (*this).Timer = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, ((*this).Rate as u32));
                __v
            };
            return (true);
        }
        return (false);
    }
}
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
        (&raw mut (*this).Rate).write(0);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = <StageClass>::zero_init();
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
#[cpp_from(HousesType, construct_1, value)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl HouseTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
        (&raw mut (*this).House).write(house);
    }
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
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub CostBias: fixed,
    pub IsHuman: u32,
    pub Tiberium: i32,
    pub Credits: i32,
    pub CreditsSpent: i32,
    pub AircraftFactories: i32,
    pub InfantryFactories: i32,
    pub UnitFactories: i32,
    pub BuildingFactories: i32,
    pub SpecialFactories: i32,
}
impl HouseClass {
    pub unsafe fn Available_Money(this: *const Self) -> i32 {
        return (((*this).Tiberium) + ((*this).Credits));
    }
    pub unsafe fn Spend_Money(this: *mut Self, mut money: u32) {
        if ((money) > ((*this).Tiberium as u32)) {
            money = (money).wrapping_sub(((*this).Tiberium as u32));
            (*this).Tiberium = 0;
            (*this).Credits -= (money as i32);
        } else {
            (*this).Tiberium -= (money as i32);
        }
        (*this).CreditsSpent += (money as i32);
    }
    pub unsafe fn Refund_Money(this: *mut Self, mut money: u32) {
        (*this).Credits += (money as i32);
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        fixed::construct_1(&raw mut (*this).CostBias, 0);
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).Tiberium).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).CreditsSpent).write(0);
        (&raw mut (*this).AircraftFactories).write(0);
        (&raw mut (*this).InfantryFactories).write(0);
        (&raw mut (*this).UnitFactories).write(0);
        (&raw mut (*this).BuildingFactories).write(0);
        (&raw mut (*this).SpecialFactories).write(0);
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
pub struct TechnoTypeClass {
    pub Cost: i32,
    pub BuildTime: i32,
    pub CreatedObject: *mut TechnoClass,
    pub CreateCalls: i32,
    pub LastCreateHouse: *mut HouseClass,
    pub TimeCalls: i32,
    pub LastBuildHouse: HousesType,
}
impl TechnoTypeClass {
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
    pub unsafe fn Time_To_Build(this: *const Self, mut house: HousesType) -> i32 {
        (*(&raw const (*this).TimeCalls).cast_mut()).postfix_inc();
        (*(&raw const (*this).LastBuildHouse).cast_mut()) = house;
        return ((*this).BuildTime);
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cost).write(0);
        (&raw mut (*this).BuildTime).write(0);
        (&raw mut (*this).CreatedObject).write(std::ptr::null_mut());
        (&raw mut (*this).CreateCalls).write(0);
        (&raw mut (*this).LastCreateHouse).write(std::ptr::null_mut());
        (&raw mut (*this).TimeCalls).write(0);
        (&raw mut (*this).LastBuildHouse).write(HousesType_HOUSE_NONE);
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
pub struct TechnoClass {
    pub House: *mut HouseClass,
    pub PurchasePrice: i32,
    pub Type: *const TechnoTypeClass,
    pub RTTI: RTTIType,
    pub IsToRebuild: bool,
    pub DeletedCount: i32,
}
impl TechnoClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TechnoClass)).DeletedCount.postfix_inc();
        }
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const TechnoTypeClass {
        return &(*(*this).Type);
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).PurchasePrice).write(0);
        (&raw mut (*this).Type).write(std::ptr::null());
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IsToRebuild).write(false);
        (&raw mut (*this).DeletedCount).write(0);
    }
}
impl DestructibleUnsafe for TechnoClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl TechnoTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut TechnoClass {
        (*(&raw const (*this).CreateCalls).cast_mut()).postfix_inc();
        (*(&raw const (*this).LastCreateHouse).cast_mut()) = house;
        if !((*this).CreatedObject).is_null() {
            (*(*this).CreatedObject).House = house;
            (*(*this).CreatedObject).Type = this;
            (*(*this).CreatedObject).PurchasePrice = 0;
        }
        return ((*this).CreatedObject);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FactoryPoolClass {
    pub AllocateCalls: i32,
    pub FreeCalls: i32,
    pub FreeAllCalls: i32,
}
impl DefaultConstructibleUnsafe for FactoryPoolClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).AllocateCalls).write(0);
        (&raw mut (*this).FreeCalls).write(0);
        (&raw mut (*this).FreeAllCalls).write(0);
    }
}
impl Default for FactoryPoolClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryPoolClass = <FactoryPoolClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type FactoryClass_StepCountEnum = u32;
pub const FactoryClass_StepCountEnum_STEP_COUNT: FactoryClass_StepCountEnum = 108;
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct FactoryClass {
    pub IsActive: u32,
    IsSuspended: u32,
    IsDifferent: u32,
    IsBlocked: u32,
    Balance: i32,
    OriginalBalance: i32,
    Object: *mut TechnoClass,
    SpecialItem: i32,
    House: *mut HouseClass,
    SaveLoadPadding: [u8; 32],
}
impl FactoryClass {
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return ((unsafe { StageClass::Fetch_Rate(this) }) != (0));
    }
    pub unsafe fn Get_House(this: *mut Self) -> *mut HouseClass {
        return ((*this).House);
    }
    pub unsafe fn Is_Blocked(this: *mut Self) -> bool {
        return ((*this).IsBlocked != 0);
    }
    pub unsafe fn Set_Is_Blocked(this: *mut Self, mut set: bool) {
        (*this).IsBlocked = (set as u32);
    }
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsSuspended).write(0_u32);
        (&raw mut (*this).IsDifferent).write(0_u32);
        (&raw mut (*this).IsBlocked).write(0_u32);
        (&raw mut (*this).Balance).write(0_i32);
        (&raw mut (*this).OriginalBalance).write(0_i32);
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SpecialItem).write(0_i32);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).IsSuspended = (false as u32);
        (*this).IsDifferent = (false as u32);
        (*this).IsBlocked = (false as u32);
        (*this).Balance = 0;
        (*this).SpecialItem = (SpecialWeaponType_SPC_NONE as i32);
        (*this).Object = std::ptr::null_mut();
        (*this).House = std::ptr::null_mut();
        (unsafe { StageClass::Set_Rate(this, 0) });
        (unsafe { StageClass::Set_Stage(this, 0) });
    }
}
impl DestructibleUnsafe for FactoryClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_1)) {
            (unsafe { FactoryClass::Abandon(this) });
        }
    }
}
impl FactoryClass {
    pub unsafe fn Init() {
        (unsafe {
            FactoryPoolClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_8)),
            )
        });
    }
}
impl FactoryClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            FactoryPoolClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_8)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut FactoryClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
}
impl FactoryClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut FactoryClass)).IsActive = (false as u32);
        }
        (unsafe {
            FactoryPoolClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_8)),
                (ptr as *mut FactoryClass),
            )
        });
    }
}
impl FactoryClass {
    pub unsafe fn AI(this: *mut Self) {
        if (!((*this).IsSuspended != 0))
            && ((!(((*this).Object).is_null())) || ((*this).SpecialItem != 0))
        {
            let mut stages: i32 = 1;
            if (!((*this).Object).is_null()) && ((*(*this).House).IsHuman != 0) {
                'switch: {
                    match {
                        ((unsafe {
                            TechnoClass::What_Am_I(&raw const (*((*this).Object).cast_const()))
                        }) as i32)
                    } {
                        __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                            stages = (*(*this).House).AircraftFactories;
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                            stages = (*(*this).House).InfantryFactories;
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                            stages = (*(*this).House).UnitFactories;
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                            stages = (*(*this).House).BuildingFactories;
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                stages = (if ((stages) > (1)) { (stages) } else { (1) });
            }
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (stages)) {
                    'for_body: {
                        if (!(unsafe { FactoryClass::Has_Completed(this) }))
                            && (unsafe { StageClass::Graphic_Logic(this) })
                        {
                            (*this).IsDifferent = (true as u32);
                            let mut cost: i32 = (unsafe { FactoryClass::Cost_Per_Tick(this) });
                            cost = (if ((cost) < ((*this).Balance)) {
                                (cost)
                            } else {
                                ((*this).Balance)
                            });
                            if ((cost)
                                > (unsafe {
                                    HouseClass::Available_Money(
                                        &raw const (*((*this).House).cast_const()),
                                    )
                                }))
                            {
                                (unsafe {
                                    let _stage: i32 =
                                        ((unsafe { StageClass::Fetch_Stage(this) }) - (1));
                                    StageClass::Set_Stage(this, _stage)
                                });
                            } else {
                                (unsafe {
                                    HouseClass::Spend_Money(
                                        &raw mut (*(*this).House),
                                        (cost as u32),
                                    )
                                });
                                (*this).Balance -= cost;
                            }
                            if (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Debug_Instant_Build_3,
                            )) {
                                (unsafe {
                                    StageClass::Set_Stage(
                                        this,
                                        (FactoryClass_StepCountEnum_STEP_COUNT as i32),
                                    )
                                });
                            }
                            if ((unsafe { StageClass::Fetch_Stage(this) })
                                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
                            {
                                (*this).IsSuspended = (true as u32);
                                (unsafe { StageClass::Set_Rate(this, 0) });
                                (unsafe {
                                    let _money: u32 = ((*this).Balance as u32);
                                    HouseClass::Spend_Money(&raw mut (*(*this).House), _money)
                                });
                                (*this).Balance = 0;
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
}
impl FactoryClass {
    pub unsafe fn Force_Complete(this: *mut Self) {
        if (!((*this).IsSuspended != 0))
            && ((!(((*this).Object).is_null())) || ((*this).SpecialItem != 0))
        {
            (unsafe {
                StageClass::Set_Stage(this, (FactoryClass_StepCountEnum_STEP_COUNT as i32))
            });
            (*this).IsSuspended = (true as u32);
            (unsafe { StageClass::Set_Rate(this, 0) });
            (*this).Balance = 0;
            (*this).IsDifferent = (true as u32);
        }
    }
}
impl FactoryClass {
    pub unsafe fn Has_Changed(this: *mut Self) -> bool {
        let mut changed: bool = ((*this).IsDifferent != 0);
        (*this).IsDifferent = (false as u32);
        return (changed);
    }
}
impl FactoryClass {
    pub unsafe fn Set_15(
        this: *mut Self,
        object: *const TechnoTypeClass,
        house: *mut HouseClass,
    ) -> bool {
        (unsafe { FactoryClass::Abandon(this) });
        (*this).IsDifferent = (true as u32);
        (*this).IsSuspended = (true as u32);
        (unsafe { StageClass::Set_Rate(this, 0) });
        (unsafe { StageClass::Set_Stage(this, 0) });
        (*this).Object = (unsafe { TechnoTypeClass::Create_One_Of(&raw const (*object), (house)) });
        if !((*this).Object).is_null() {
            (*this).House = (*(*this).Object).House;
            (*this).Balance = (unsafe {
                let _lvalue: i32 = (unsafe { TechnoTypeClass::Cost_Of(&raw const (*object)) });
                operator_mul_5(_lvalue, &(*house).CostBias)
            });
            (*(*this).Object).PurchasePrice = (*this).Balance;
        }
        return (!(((*this).Object).is_null()));
    }
}
impl FactoryClass {
    pub unsafe fn Set_16(this: *mut Self, type_: *const i32, house: *mut HouseClass) -> bool {
        (unsafe { FactoryClass::Abandon(this) });
        (*this).IsDifferent = (true as u32);
        (*this).IsSuspended = (true as u32);
        (unsafe { StageClass::Set_Rate(this, 0) });
        (unsafe { StageClass::Set_Stage(this, 0) });
        (*this).SpecialItem = (*type_);
        (*this).House = (house);
        (*this).Balance = 0;
        return (((*this).SpecialItem) != (SpecialWeaponType_SPC_NONE as i32));
    }
}
impl FactoryClass {
    pub unsafe fn Set_23(this: *mut Self, object: *mut TechnoClass) {
        (unsafe { FactoryClass::Abandon(this) });
        (*this).Object = (object);
        (*this).House = (*(*this).Object).House;
        (*this).Balance = 0;
        (unsafe { StageClass::Set_Rate(this, 0) });
        (unsafe { StageClass::Set_Stage(this, (FactoryClass_StepCountEnum_STEP_COUNT as i32)) });
        (*this).IsDifferent = (true as u32);
        (*this).IsSuspended = (true as u32);
    }
}
impl FactoryClass {
    pub unsafe fn Suspend(this: *mut Self) -> bool {
        if !((*this).IsSuspended != 0) {
            (*this).IsSuspended = (true as u32);
            (unsafe { StageClass::Set_Rate(this, 0) });
            return (true);
        }
        return (false);
    }
}
impl FactoryClass {
    pub unsafe fn Start(this: *mut Self) -> bool {
        if (((!((*this).Object).is_null()) || ((*this).SpecialItem != 0))
            && ((*this).IsSuspended != 0))
            && (!(unsafe { FactoryClass::Has_Completed(this) }))
        {
            if ((*(*this).House).IsHuman != 0)
                || ((unsafe {
                    HouseClass::Available_Money(&raw const (*((*this).House).cast_const()))
                }) >= (unsafe { FactoryClass::Cost_Per_Tick(this) }))
            {
                let mut time: i32 = 0_i32;
                if !((*this).Object).is_null() {
                    time = (unsafe {
                        let _house: HousesType = (*(*(*this).House).Class).House;
                        TechnoTypeClass::Time_To_Build(
                            &raw const (*(unsafe {
                                TechnoClass::Class_Of(&raw const (*((*this).Object).cast_const()))
                            })),
                            _house,
                        )
                    });
                } else {
                    time = (((15) * (60)) * (5));
                }
                time /= (FactoryClass_StepCountEnum_STEP_COUNT as i32);
                time = (unsafe { Bound_7(time, 1, 255) });
                (unsafe { StageClass::Set_Rate(this, time) });
                (*this).IsSuspended = (false as u32);
                return (true);
            }
        }
        return (false);
    }
}
impl FactoryClass {
    pub unsafe fn Abandon(this: *mut Self) -> bool {
        if !((*this).Object).is_null() {
            if !((*this).Object).is_null() {
                let mut money: i32 = (unsafe {
                    let _lvalue: i32 = (unsafe {
                        TechnoTypeClass::Cost_Of(
                            &raw const (*(unsafe {
                                TechnoClass::Class_Of(&raw const (*((*this).Object).cast_const()))
                            })),
                        )
                    });
                    let _rvalue: *const fixed = &(*(*(*this).Object).House).CostBias;
                    operator_mul_5(_lvalue, _rvalue)
                });
                (unsafe {
                    let _money: u32 = (((money) - ((*this).Balance)) as u32);
                    HouseClass::Refund_Money(&raw mut (*(*this).House), _money)
                });
                (*this).Balance = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)).postfix_inc();
                {
                    let __p = (*this).Object;
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*this).Object = std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)).postfix_dec();
            }
            if ((*this).SpecialItem != 0) {
                (*this).SpecialItem = (SpecialWeaponType_SPC_NONE as i32);
            }
            (unsafe { StageClass::Set_Rate(this, 0) });
            (unsafe { StageClass::Set_Stage(this, 0) });
            (*this).IsSuspended = (true as u32);
            (*this).IsDifferent = (true as u32);
            return (true);
        }
        return (false);
    }
}
impl FactoryClass {
    pub unsafe fn Completion(this: *mut Self) -> i32 {
        return (unsafe { StageClass::Fetch_Stage(this) });
    }
}
impl FactoryClass {
    pub unsafe fn Has_Completed(this: *mut Self) -> bool {
        if (!((*this).Object).is_null())
            && ((unsafe { StageClass::Fetch_Stage(this) })
                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
        {
            return (true);
        }
        if ((*this).SpecialItem != 0)
            && ((unsafe { StageClass::Fetch_Stage(this) })
                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
        {
            return (true);
        }
        return (false);
    }
}
impl FactoryClass {
    pub unsafe fn Get_Object(this: *const Self) -> *mut TechnoClass {
        return ((*this).Object);
    }
}
impl FactoryClass {
    pub unsafe fn Get_Special_Item(this: *const Self) -> i32 {
        return ((*this).SpecialItem);
    }
}
impl FactoryClass {
    unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {
        if !((*this).Object).is_null() {
            let mut steps: i32 = ((FactoryClass_StepCountEnum_STEP_COUNT as i32)
                - (unsafe { StageClass::Fetch_Stage(this) }));
            if (steps != 0) {
                return (((*this).Balance) / (steps));
            }
            return ((*this).Balance);
        }
        return (0);
    }
}
impl FactoryClass {
    pub unsafe fn Completed(this: *mut Self) -> bool {
        if (!((*this).Object).is_null())
            && ((unsafe { StageClass::Fetch_Stage(this) })
                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
        {
            (*this).Object = std::ptr::null_mut();
            (*this).IsSuspended = (true as u32);
            (*this).IsDifferent = (true as u32);
            (unsafe { StageClass::Set_Stage(this, 0) });
            (unsafe { StageClass::Set_Rate(this, 0) });
            return (true);
        }
        if ((*this).SpecialItem != 0)
            && ((unsafe { StageClass::Fetch_Stage(this) })
                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
        {
            (*this).SpecialItem = (SpecialWeaponType_SPC_NONE as i32);
            (*this).IsSuspended = (true as u32);
            (*this).IsDifferent = (true as u32);
            (unsafe { StageClass::Set_Stage(this, 0) });
            (unsafe { StageClass::Set_Rate(this, 0) });
            return (true);
        }
        return (false);
    }
}
pub static mut Frame_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameActive_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Debug_Instant_Build_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Factories_8: std::cell::LazyCell<FactoryPoolClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: FactoryPoolClass = <FactoryPoolClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut FACTORY_POOL_SLOTS_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut FactoryStorage_10: std::cell::LazyCell<[[u8; 96]; 32]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 96]; 32] });
pub static mut FactorySlotUsed_11: std::cell::LazyCell<[bool; 32]> =
    std::cell::LazyCell::new(|| unsafe { [false; 32] });
pub unsafe fn Slot_Index_12(mut ptr: *const FactoryClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut FACTORY_POOL_SLOTS_9)))
        {
            'for_body: {
                if ((raw_)
                    == (((*std::cell::LazyCell::force_mut(&mut *&raw mut FactoryStorage_10))
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const()))
                {
                    return (i);
                }
            }
            i.postfix_inc();
        }
    }
    return (-1_i32);
}
impl FactoryPoolClass {
    pub unsafe fn ID(this: *const Self, mut ptr: *const FactoryClass) -> i32 {
        let mut slot: i32 = (unsafe { Slot_Index_12(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
}
impl FactoryPoolClass {
    pub unsafe fn Allocate(this: *mut Self) -> *mut ::libc::c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut FACTORY_POOL_SLOTS_9)))
            {
                'for_body: {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut FactorySlotUsed_11))
                        [(i) as usize])
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut FactorySlotUsed_11))
                            [(i) as usize] = true;
                        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FactoryStorage_10))
                            [(i) as usize]
                            .as_mut_ptr() as *mut ::libc::c_void);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl FactoryPoolClass {
    pub unsafe fn Free_All(this: *mut Self) -> i32 {
        (*this).FreeAllCalls.postfix_inc();
        let mut freed: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut FACTORY_POOL_SLOTS_9)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut FactorySlotUsed_11))
                        [(i) as usize]
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut FactorySlotUsed_11))
                            [(i) as usize] = false;
                        freed.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (freed);
    }
}
impl FactoryPoolClass {
    pub unsafe fn Free(this: *mut Self, mut ptr: *mut FactoryClass) {
        (*this).FreeCalls.postfix_inc();
        let mut slot: i32 = (unsafe { Slot_Index_12((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FactorySlotUsed_11))[(slot) as usize] =
                false;
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_4);
    std::cell::LazyCell::force(&*&raw const Frame_0);
    std::cell::LazyCell::force(&*&raw const GameActive_1);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_2);
    std::cell::LazyCell::force(&*&raw const Debug_Instant_Build_3);
    std::cell::LazyCell::force(&*&raw const Factories_8);
    std::cell::LazyCell::force(&*&raw const FACTORY_POOL_SLOTS_9);
    std::cell::LazyCell::force(&*&raw const FactoryStorage_10);
    std::cell::LazyCell::force(&*&raw const FactorySlotUsed_11);
}
