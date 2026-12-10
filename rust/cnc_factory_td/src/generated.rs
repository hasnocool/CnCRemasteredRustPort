use std::ffi::{c_char, c_void};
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
pub type HousesType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (*Frame_0_get_mut());
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*Frame_0_get_mut());
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_4_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_4_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_4_SyncCell<T> {}

unsafe fn __static_init_PRECISION_4() -> PRECISION_4_SyncCell<u32> {
    PRECISION_4_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_4: std::sync::OnceLock<PRECISION_4_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_4_get() -> &'static u32 {
    &PRECISION_4.get_or_init(|| unsafe { __static_init_PRECISION_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_4_get_mut() -> &'static mut u32 {
    let cell = PRECISION_4.get_or_init(|| unsafe { __static_init_PRECISION_4() });
    &mut (*(cell as *const PRECISION_4_SyncCell<u32> as *mut PRECISION_4_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_5(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = std::mem::zeroed();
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
#[derive(Copy, Clone)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write((((value as u16) as u32) << (16)));
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*PRECISION_4_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_4_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*PRECISION_4_get_mut()) as u64)))
            as u32);
        return &mut (*this);
    }
    /// `fixed(*this) *= rvalue`, on a copy.
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut copy: fixed = *this;
        fixed::operator_mul_assign(&mut copy, rvalue);
        return copy;
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();
                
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
#[derive(Copy, Clone)]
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
                std::mem::zeroed();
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
                    std::mem::zeroed();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, ((*this).Rate as u32));
                __v
            };
            return (true);
        }
        return (false);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl HouseTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
        (&raw mut (*this).House).write(house);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TechnoClass {
    pub House: *mut HouseClass,
    pub PurchasePrice: i32,
    pub Type: *const TechnoTypeClass,
    pub RTTI: RTTIType,
    pub IsToRebuild: bool,
    pub DeletedCount: i32,
}
impl TechnoClass {
    pub unsafe fn operator_delete(mut ptr: *mut c_void) {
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

#[repr(C)]
#[derive(Copy, Clone)]
pub struct FactoryPoolClass {
    pub AllocateCalls: i32,
    pub FreeCalls: i32,
    pub FreeAllCalls: i32,
}
impl Default for FactoryPoolClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryPoolClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type FactoryClass_StepCountEnum = u32;
pub const FactoryClass_StepCountEnum_STEP_COUNT: FactoryClass_StepCountEnum = 108;
#[repr(C)]
#[derive(Clone)]
pub struct FactoryClass {
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub IsActive: u32,
    pub IsSuspended: u32,
    pub IsDifferent: u32,
    pub IsBlocked: u32,
    pub Balance: i32,
    pub OriginalBalance: i32,
    pub Object: *mut TechnoClass,
    pub SpecialItem: i32,
    pub House: *mut HouseClass,
    SaveLoadPadding: [u8; 32],
}
impl FactoryClass {
    /// Shipped `FactoryClass(void)` (TD FACTORY.CPP): field writes then
    /// Set_Rate(0)/Set_Stage(0). IsActive zero write dropped (operator new
    /// sets it; ctor leaves it), as in the RA patch.
    pub unsafe fn construct_default(this: *mut Self) {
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
        (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
        (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
    }
    /// Shipped `~FactoryClass`: abandon only while game active.
    pub unsafe fn destroy(this: *mut Self) {
        if (*GameActive_1_get_mut()) {
            (unsafe { FactoryClass::Abandon(this) });
        }
    }
pub unsafe fn Is_Building(this: *const Self) -> bool {
        return ((unsafe { StageClass::Fetch_Rate(this as *const StageClass) }) != (0));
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
pub unsafe fn Init() {
        (unsafe {
            FactoryPoolClass::Free_All(
                &raw mut (*Factories_8_get_mut()),
            )
        });
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            FactoryPoolClass::Allocate(
                &raw mut (*Factories_8_get_mut()),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut FactoryClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut FactoryClass)).IsActive = (false as u32);
        }
        (unsafe {
            FactoryPoolClass::Free(
                &raw mut (*Factories_8_get_mut()),
                (ptr as *mut FactoryClass),
            )
        });
    }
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
                            && (unsafe { StageClass::Graphic_Logic(this as *mut StageClass) })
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
                                        ((unsafe { StageClass::Fetch_Stage(this as *const StageClass) }) - (1));
                                    StageClass::Set_Stage(this as *mut StageClass, _stage)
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
                            if (*Debug_Instant_Build_3_get_mut()) {
                                (unsafe {
                                    StageClass::Set_Stage(this as *mut StageClass,
                                        (FactoryClass_StepCountEnum_STEP_COUNT as i32),
                                    )
                                });
                            }
                            if ((unsafe { StageClass::Fetch_Stage(this as *const StageClass) })
                                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
                            {
                                (*this).IsSuspended = (true as u32);
                                (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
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
pub unsafe fn Force_Complete(this: *mut Self) {
        if (!((*this).IsSuspended != 0))
            && ((!(((*this).Object).is_null())) || ((*this).SpecialItem != 0))
        {
            (unsafe {
                StageClass::Set_Stage(this as *mut StageClass, (FactoryClass_StepCountEnum_STEP_COUNT as i32))
            });
            (*this).IsSuspended = (true as u32);
            (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
            (*this).Balance = 0;
            (*this).IsDifferent = (true as u32);
        }
    }
pub unsafe fn Has_Changed(this: *mut Self) -> bool {
        let mut changed: bool = ((*this).IsDifferent != 0);
        (*this).IsDifferent = (false as u32);
        return (changed);
    }
pub unsafe fn Set_15(
        this: *mut Self,
        object: *const TechnoTypeClass,
        house: *mut HouseClass,
    ) -> bool {
        (unsafe { FactoryClass::Abandon(this) });
        (*this).IsDifferent = (true as u32);
        (*this).IsSuspended = (true as u32);
        (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
        (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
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
pub unsafe fn Set_16(this: *mut Self, type_: *const i32, house: *mut HouseClass) -> bool {
        (unsafe { FactoryClass::Abandon(this) });
        (*this).IsDifferent = (true as u32);
        (*this).IsSuspended = (true as u32);
        (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
        (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
        (*this).SpecialItem = (*type_);
        (*this).House = (house);
        (*this).Balance = 0;
        return (((*this).SpecialItem) != (SpecialWeaponType_SPC_NONE as i32));
    }
pub unsafe fn Set_23(this: *mut Self, object: *mut TechnoClass) {
        (unsafe { FactoryClass::Abandon(this) });
        (*this).Object = (object);
        (*this).House = (*(*this).Object).House;
        (*this).Balance = 0;
        (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
        (unsafe { StageClass::Set_Stage(this as *mut StageClass, (FactoryClass_StepCountEnum_STEP_COUNT as i32)) });
        (*this).IsDifferent = (true as u32);
        (*this).IsSuspended = (true as u32);
    }
pub unsafe fn Suspend(this: *mut Self) -> bool {
        if !((*this).IsSuspended != 0) {
            (*this).IsSuspended = (true as u32);
            (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
            return (true);
        }
        return (false);
    }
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
                (unsafe { StageClass::Set_Rate(this as *mut StageClass, time) });
                (*this).IsSuspended = (false as u32);
                return (true);
            }
        }
        return (false);
    }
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
                (*ScenarioInit_2_get_mut()).postfix_inc();
                {
                    TechnoClass::operator_delete((*this).Object as *mut c_void);
                }
                (*this).Object = std::ptr::null_mut();
                (*ScenarioInit_2_get_mut()).postfix_dec();
            }
            if ((*this).SpecialItem != 0) {
                (*this).SpecialItem = (SpecialWeaponType_SPC_NONE as i32);
            }
            (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
            (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
            (*this).IsSuspended = (true as u32);
            (*this).IsDifferent = (true as u32);
            return (true);
        }
        return (false);
    }
pub unsafe fn Completion(this: *mut Self) -> i32 {
        return (unsafe { StageClass::Fetch_Stage(this as *const StageClass) });
    }
pub unsafe fn Has_Completed(this: *mut Self) -> bool {
        if (!((*this).Object).is_null())
            && ((unsafe { StageClass::Fetch_Stage(this as *const StageClass) })
                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
        {
            return (true);
        }
        if ((*this).SpecialItem != 0)
            && ((unsafe { StageClass::Fetch_Stage(this as *const StageClass) })
                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Get_Object(this: *const Self) -> *mut TechnoClass {
        return ((*this).Object);
    }
pub unsafe fn Get_Special_Item(this: *const Self) -> i32 {
        return ((*this).SpecialItem);
    }
pub unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {
        if !((*this).Object).is_null() {
            let mut steps: i32 = ((FactoryClass_StepCountEnum_STEP_COUNT as i32)
                - (unsafe { StageClass::Fetch_Stage(this as *const StageClass) }));
            if (steps != 0) {
                return (((*this).Balance) / (steps));
            }
            return ((*this).Balance);
        }
        return (0);
    }
pub unsafe fn Completed(this: *mut Self) -> bool {
        if (!((*this).Object).is_null())
            && ((unsafe { StageClass::Fetch_Stage(this as *const StageClass) })
                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
        {
            (*this).Object = std::ptr::null_mut();
            (*this).IsSuspended = (true as u32);
            (*this).IsDifferent = (true as u32);
            (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
            (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
            return (true);
        }
        if ((*this).SpecialItem != 0)
            && ((unsafe { StageClass::Fetch_Stage(this as *const StageClass) })
                == (FactoryClass_StepCountEnum_STEP_COUNT as i32))
        {
            (*this).SpecialItem = (SpecialWeaponType_SPC_NONE as i32);
            (*this).IsSuspended = (true as u32);
            (*this).IsDifferent = (true as u32);
            (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
            (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
            return (true);
        }
        return (false);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_0_SyncCell<T> {}
unsafe impl<T> Send for Frame_0_SyncCell<T> {}

unsafe fn __static_init_Frame_0() -> Frame_0_SyncCell<i32> {
    Frame_0_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Frame_0: std::sync::OnceLock<Frame_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_0_get() -> &'static i32 {
    &Frame_0.get_or_init(|| unsafe { __static_init_Frame_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_0_get_mut() -> &'static mut i32 {
    let cell = Frame_0.get_or_init(|| unsafe { __static_init_Frame_0() });
    &mut (*(cell as *const Frame_0_SyncCell<i32> as *mut Frame_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_1_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_1_SyncCell<T> {}
unsafe impl<T> Send for GameActive_1_SyncCell<T> {}

unsafe fn __static_init_GameActive_1() -> GameActive_1_SyncCell<bool> {
    GameActive_1_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameActive_1: std::sync::OnceLock<GameActive_1_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_1_get() -> &'static bool {
    &GameActive_1.get_or_init(|| unsafe { __static_init_GameActive_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_1_get_mut() -> &'static mut bool {
    let cell = GameActive_1.get_or_init(|| unsafe { __static_init_GameActive_1() });
    &mut (*(cell as *const GameActive_1_SyncCell<bool> as *mut GameActive_1_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_2_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_2_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_2_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_2() -> ScenarioInit_2_SyncCell<i32> {
    ScenarioInit_2_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_2: std::sync::OnceLock<ScenarioInit_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_2_get() -> &'static i32 {
    &ScenarioInit_2.get_or_init(|| unsafe { __static_init_ScenarioInit_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_2_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_2.get_or_init(|| unsafe { __static_init_ScenarioInit_2() });
    &mut (*(cell as *const ScenarioInit_2_SyncCell<i32> as *mut ScenarioInit_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Instant_Build_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Instant_Build_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Instant_Build_3_SyncCell<T> {}
unsafe impl<T> Send for Debug_Instant_Build_3_SyncCell<T> {}

unsafe fn __static_init_Debug_Instant_Build_3() -> Debug_Instant_Build_3_SyncCell<bool> {
    Debug_Instant_Build_3_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Instant_Build_3: std::sync::OnceLock<Debug_Instant_Build_3_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Instant_Build_3_get() -> &'static bool {
    &Debug_Instant_Build_3.get_or_init(|| unsafe { __static_init_Debug_Instant_Build_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Instant_Build_3_get_mut() -> &'static mut bool {
    let cell = Debug_Instant_Build_3.get_or_init(|| unsafe { __static_init_Debug_Instant_Build_3() });
    &mut (*(cell as *const Debug_Instant_Build_3_SyncCell<bool> as *mut Debug_Instant_Build_3_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_8_SyncCell<T> {}
unsafe impl<T> Send for Factories_8_SyncCell<T> {}

unsafe fn __static_init_Factories_8() -> Factories_8_SyncCell<FactoryPoolClass> {
    Factories_8_SyncCell(unsafe { 
        {
            let mut __v: FactoryPoolClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Factories_8: std::sync::OnceLock<Factories_8_SyncCell<FactoryPoolClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_8_get() -> &'static FactoryPoolClass {
    &Factories_8.get_or_init(|| unsafe { __static_init_Factories_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_8_get_mut() -> &'static mut FactoryPoolClass {
    let cell = Factories_8.get_or_init(|| unsafe { __static_init_Factories_8() });
    &mut (*(cell as *const Factories_8_SyncCell<FactoryPoolClass> as *mut Factories_8_SyncCell<FactoryPoolClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACTORY_POOL_SLOTS_9_SyncCell<T>(T);
impl<T> std::ops::Deref for FACTORY_POOL_SLOTS_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACTORY_POOL_SLOTS_9_SyncCell<T> {}
unsafe impl<T> Send for FACTORY_POOL_SLOTS_9_SyncCell<T> {}

unsafe fn __static_init_FACTORY_POOL_SLOTS_9() -> FACTORY_POOL_SLOTS_9_SyncCell<i32> {
    FACTORY_POOL_SLOTS_9_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static FACTORY_POOL_SLOTS_9: std::sync::OnceLock<FACTORY_POOL_SLOTS_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACTORY_POOL_SLOTS_9_get() -> &'static i32 {
    &FACTORY_POOL_SLOTS_9.get_or_init(|| unsafe { __static_init_FACTORY_POOL_SLOTS_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACTORY_POOL_SLOTS_9_get_mut() -> &'static mut i32 {
    let cell = FACTORY_POOL_SLOTS_9.get_or_init(|| unsafe { __static_init_FACTORY_POOL_SLOTS_9() });
    &mut (*(cell as *const FACTORY_POOL_SLOTS_9_SyncCell<i32> as *mut FACTORY_POOL_SLOTS_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FactoryStorage_10_SyncCell<T>(T);
impl<T> std::ops::Deref for FactoryStorage_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FactoryStorage_10_SyncCell<T> {}
unsafe impl<T> Send for FactoryStorage_10_SyncCell<T> {}

unsafe fn __static_init_FactoryStorage_10() -> FactoryStorage_10_SyncCell<[[u8; 256]; 32]> {
    FactoryStorage_10_SyncCell(unsafe {  [[0_u8; 256]; 32] 
    })
}

/// The static, initialised exactly once.
pub static FactoryStorage_10: std::sync::OnceLock<FactoryStorage_10_SyncCell<[[u8; 256]; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FactoryStorage_10_get() -> &'static [[u8; 256]; 32] {
    &FactoryStorage_10.get_or_init(|| unsafe { __static_init_FactoryStorage_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FactoryStorage_10_get_mut() -> &'static mut [[u8; 256]; 32] {
    let cell = FactoryStorage_10.get_or_init(|| unsafe { __static_init_FactoryStorage_10() });
    &mut (*(cell as *const FactoryStorage_10_SyncCell<[[u8; 256]; 32]> as *mut FactoryStorage_10_SyncCell<[[u8; 256]; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FactorySlotUsed_11_SyncCell<T>(T);
impl<T> std::ops::Deref for FactorySlotUsed_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FactorySlotUsed_11_SyncCell<T> {}
unsafe impl<T> Send for FactorySlotUsed_11_SyncCell<T> {}

unsafe fn __static_init_FactorySlotUsed_11() -> FactorySlotUsed_11_SyncCell<[bool; 32]> {
    FactorySlotUsed_11_SyncCell(unsafe {  [false; 32] 
    })
}

/// The static, initialised exactly once.
pub static FactorySlotUsed_11: std::sync::OnceLock<FactorySlotUsed_11_SyncCell<[bool; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FactorySlotUsed_11_get() -> &'static [bool; 32] {
    &FactorySlotUsed_11.get_or_init(|| unsafe { __static_init_FactorySlotUsed_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FactorySlotUsed_11_get_mut() -> &'static mut [bool; 32] {
    let cell = FactorySlotUsed_11.get_or_init(|| unsafe { __static_init_FactorySlotUsed_11() });
    &mut (*(cell as *const FactorySlotUsed_11_SyncCell<[bool; 32]> as *mut FactorySlotUsed_11_SyncCell<[bool; 32]>)).0
}
pub unsafe fn Slot_Index_12(mut ptr: *const FactoryClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*FACTORY_POOL_SLOTS_9_get_mut()))
        {
            'for_body: {
                if ((raw_)
                    == (((*FactoryStorage_10_get_mut())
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
pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*FACTORY_POOL_SLOTS_9_get_mut()))
            {
                'for_body: {
                    if !((*FactorySlotUsed_11_get_mut())
                        [(i) as usize])
                    {
                        (*FactorySlotUsed_11_get_mut())
                            [(i) as usize] = true;
                        return ((*FactoryStorage_10_get_mut())
                            [(i) as usize]
                            .as_mut_ptr() as *mut c_void);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free_All(this: *mut Self) -> i32 {
        (*this).FreeAllCalls.postfix_inc();
        let mut freed: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*FACTORY_POOL_SLOTS_9_get_mut()))
            {
                'for_body: {
                    if (*FactorySlotUsed_11_get_mut())
                        [(i) as usize]
                    {
                        (*FactorySlotUsed_11_get_mut())
                            [(i) as usize] = false;
                        freed.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (freed);
    }
pub unsafe fn Free(this: *mut Self, mut ptr: *mut FactoryClass) {
        (*this).FreeCalls.postfix_inc();
        let mut slot: i32 = (unsafe { Slot_Index_12((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*FactorySlotUsed_11_get_mut())[(slot) as usize] =
                false;
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_4_get();
    *Frame_0_get();
    *GameActive_1_get();
    *ScenarioInit_2_get();
    *Debug_Instant_Build_3_get();
    *Factories_8_get();
    *FACTORY_POOL_SLOTS_9_get();
    *FactoryStorage_10_get();
    *FactorySlotUsed_11_get();
}
