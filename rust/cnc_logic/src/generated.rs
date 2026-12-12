use std::ffi::{c_char};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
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
pub type HousesType = c_char;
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
pub type TEventType = u8;
pub const TEventType_TEVENT_NONE: TEventType = 0;
pub const TEventType_TEVENT_PLAYER_ENTERED: TEventType = 1;
pub const TEventType_TEVENT_SPIED: TEventType = 2;
pub const TEventType_TEVENT_THIEVED: TEventType = 3;
pub const TEventType_TEVENT_DISCOVERED: TEventType = 4;
pub const TEventType_TEVENT_HOUSE_DISCOVERED: TEventType = 5;
pub const TEventType_TEVENT_ATTACKED: TEventType = 6;
pub const TEventType_TEVENT_DESTROYED: TEventType = 7;
pub const TEventType_TEVENT_ANY: TEventType = 8;
pub const TEventType_TEVENT_UNITS_DESTROYED: TEventType = 9;
pub const TEventType_TEVENT_BUILDINGS_DESTROYED: TEventType = 10;
pub const TEventType_TEVENT_ALL_DESTROYED: TEventType = 11;
pub const TEventType_TEVENT_CREDITS: TEventType = 12;
pub const TEventType_TEVENT_TIME: TEventType = 13;
pub const TEventType_TEVENT_MISSION_TIMER_EXPIRED: TEventType = 14;
pub const TEventType_TEVENT_NBUILDINGS_DESTROYED: TEventType = 15;
pub const TEventType_TEVENT_NUNITS_DESTROYED: TEventType = 16;
pub const TEventType_TEVENT_NOFACTORIES: TEventType = 17;
pub const TEventType_TEVENT_EVAC_CIVILIAN: TEventType = 18;
pub const TEventType_TEVENT_BUILD: TEventType = 19;
pub const TEventType_TEVENT_BUILD_UNIT: TEventType = 20;
pub const TEventType_TEVENT_BUILD_INFANTRY: TEventType = 21;
pub const TEventType_TEVENT_BUILD_AIRCRAFT: TEventType = 22;
pub const TEventType_TEVENT_LEAVES_MAP: TEventType = 23;
pub const TEventType_TEVENT_ENTERS_ZONE: TEventType = 24;
pub const TEventType_TEVENT_CROSS_HORIZONTAL: TEventType = 25;
pub const TEventType_TEVENT_CROSS_VERTICAL: TEventType = 26;
pub const TEventType_TEVENT_GLOBAL_SET: TEventType = 27;
pub const TEventType_TEVENT_GLOBAL_CLEAR: TEventType = 28;
pub const TEventType_TEVENT_FAKES_DESTROYED: TEventType = 29;
pub const TEventType_TEVENT_LOW_POWER: TEventType = 30;
pub const TEventType_TEVENT_ALL_BRIDGES_DESTROYED: TEventType = 31;
pub const TEventType_TEVENT_BUILDING_EXISTS: TEventType = 32;
pub const TEventType_TEVENT_COUNT: TEventType = 33;
pub const TEventType_TEVENT_FIRST: TEventType = 0;
pub type VoxType = c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_TIME_40: VoxType = 77;
pub const VoxType_VOX_TIME_30: VoxType = 78;
pub const VoxType_VOX_TIME_20: VoxType = 79;
pub const VoxType_VOX_TIME_10: VoxType = 80;
pub const VoxType_VOX_TIME_5: VoxType = 81;
pub const VoxType_VOX_TIME_4: VoxType = 82;
pub const VoxType_VOX_TIME_3: VoxType = 83;
pub const VoxType_VOX_TIME_2: VoxType = 84;
pub const VoxType_VOX_TIME_1: VoxType = 85;
pub type VocType = c_char;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_KABOOM15: VocType = 51;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_0_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_0_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_0_SyncCell<T> {}

unsafe fn __static_init_PRECISION_0() -> PRECISION_0_SyncCell<u32> {
    PRECISION_0_SyncCell(unsafe {  (((1) << (16)) as u32)
    })
}

/// The static, initialised exactly once.
pub static PRECISION_0: std::sync::OnceLock<PRECISION_0_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get() -> &'static u32 {
    &PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get_mut() -> &'static mut u32 {
    let cell = PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() });
    &mut (*(cell as *const PRECISION_0_SyncCell<u32> as *mut PRECISION_0_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_1(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return (unsafe { fixed::operator_mul(&raw const (*rvalue), lvalue) });
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = ((value as u32) << (16));
    }
    pub unsafe fn operator_mul(this: *const Self, mut rvalue: i32) -> i32 {
        let mut result: fixed = (*this);
        result.Raw = (result.Raw).wrapping_mul((rvalue as u32));
        return ((((result.Raw as u64).wrapping_add(
            (((*PRECISION_0_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_0_get_mut()) as u64)))
            as i32);
    }
    pub unsafe fn operator_eq(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Raw) == ((rvalue as u32) << (16)));
    }
    pub unsafe fn operator_ne(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Raw) != ((rvalue as u32) << (16)));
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_2));
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_2));
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub Timer: FrameTimerClass,
    pub Started: u32,
    pub DelayTime: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
        (*this).Started = (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) })
            - (0 as i32)) as u32);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) })
                    - ((*this).Started as i32)) as u32);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
    pub unsafe fn Stop(this: *mut Self) {
        if (((*this).Started) != (4294967295_u32)) {
            (*this).DelayTime =
                (unsafe { CDTimerClass_FrameTimerClass_::Value((this).cast_const()) });
            (*this).Started = 4294967295_u32;
        }
    }
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (((*this).Started) != (4294967295_u32));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {
    pub MaxStrength: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {
    pub IsActive: u32,
    pub IsInLimbo: u32,
    pub IsRecentlyCreated: u32,
    pub Strength: i16,
    pub Type: ObjectTypeClass,
    pub FixtureId: i32,
}
impl ObjectClass {
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return &((*this).Type);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_NodeNameType_ptr_ {
    pub Items: [*mut NodeNameType; 64],
    pub ActiveCount: i32,
}
impl DynamicVectorClass_NodeNameType_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: u32) -> *mut *mut NodeNameType {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_NodeNameType_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub Items: [*mut TriggerClass; 64],
    pub ActiveCount: i32,
}
impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: u32) -> *mut *mut TriggerClass {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return;
        }
        {
            let mut i: i32 = index;
            'loop_: while ((i) < (((*this).ActiveCount) - (1))) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount.postfix_dec();
    }
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_TriggerClass_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerClass {
    pub FixtureId: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamClass {
    pub FixtureId: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FactoryClass {
    pub FixtureId: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub IsActive: u32,
    pub IsHuman: u32,
    pub FixtureId: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {
    pub FlasherTimer: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ChronalVortexClass {}
#[repr(C)]
#[derive(Clone)]
pub struct ScenarioClass {
    pub MissionTimer: CDTimerClass_FrameTimerClass_,
    pub ShroudTimer: CDTimerClass_FrameTimerClass_,
    pub IsBridgeChanged: u32,
    pub IsGlobalChanged: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsShadowGrow: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RulesClass {
    pub QuakeDamagePercent: fixed,
    pub ShroudRate: fixed,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodeNameType_PlayerStruct {
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodeNameType {
    pub Player: NodeNameType_PlayerStruct,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionClass {
    pub Type: GameEnum,
    pub Players: DynamicVectorClass_NodeNameType_ptr_,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct LayerClass {}
pub unsafe fn Build_Target_3(mut kind: RTTIType, mut value: i32) -> i32 {
    return ((((kind as u32) << (24)) | ((value as u32) & (16777215_u32))) as i32);
}
pub unsafe fn Target_Kind_4(mut a: i32) -> RTTIType {
    return ((((a as u32) >> (24)) & (255_u32)) as RTTIType);
}
pub unsafe fn Is_Target_Trigger_5(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_4(a) }) as i32) == (RTTIType_RTTI_TRIGGER as i32));
}
pub type LogicClass = DynamicVectorClass_ObjectClass_ptr_;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FramesPerSecond_18_SyncCell<T>(T);
impl<T> std::ops::Deref for FramesPerSecond_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FramesPerSecond_18_SyncCell<T> {}
unsafe impl<T> Send for FramesPerSecond_18_SyncCell<T> {}

unsafe fn __static_init_FramesPerSecond_18() -> FramesPerSecond_18_SyncCell<u32> {
    FramesPerSecond_18_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static FramesPerSecond_18: std::sync::OnceLock<FramesPerSecond_18_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FramesPerSecond_18_get() -> &'static u32 {
    &FramesPerSecond_18.get_or_init(|| unsafe { __static_init_FramesPerSecond_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FramesPerSecond_18_get_mut() -> &'static mut u32 {
    let cell = FramesPerSecond_18.get_or_init(|| unsafe { __static_init_FramesPerSecond_18() });
    &mut (*(cell as *const FramesPerSecond_18_SyncCell<u32> as *mut FramesPerSecond_18_SyncCell<u32>)).0
}
impl LogicClass {
pub unsafe fn AI(this: *mut Self) {
        let mut index: i32 = 0_i32;
        (*FramesPerSecond_18_get_mut()).postfix_inc();
        (unsafe {
            ScenarioClass::Do_Fade_AI(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_6)) = 0;
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_6))
            < (unsafe {
                DynamicVectorClass_TriggerClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_10)),
                )
            }))
        {
            'for_body: {
                let mut trig: *mut TriggerClass = (*(unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_10)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_6)) as u32),
                    )
                }));
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).IsGlobalChanged != 0) {
                    if (unsafe {
                        TriggerClass::Spring(&raw mut (*trig), TEventType_TEVENT_GLOBAL_SET)
                    }) {
                        break 'for_body;
                    }
                    if (unsafe {
                        TriggerClass::Spring(&raw mut (*trig), TEventType_TEVENT_GLOBAL_CLEAR)
                    }) {
                        break 'for_body;
                    }
                }
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).IsBridgeChanged != 0) {
                    if (unsafe {
                        TriggerClass::Spring(
                            &raw mut (*trig),
                            TEventType_TEVENT_ALL_BRIDGES_DESTROYED,
                        )
                    }) {
                        break 'for_body;
                    }
                }
                if (unsafe { TriggerClass::Spring(&raw mut (*trig), TEventType_TEVENT_TIME) }) {
                    break 'for_body;
                }
                if (unsafe {
                    CDTimerClass_FrameTimerClass_::Is_Active(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                            .MissionTimer,
                    )
                }) && ((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                            .MissionTimer,
                    )
                }) == (0_u32))
                {
                    if (unsafe {
                        TriggerClass::Spring(
                            &raw mut (*trig),
                            TEventType_TEVENT_MISSION_TIMER_EXPIRED,
                        )
                    }) {
                        break 'for_body;
                    }
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_6)).postfix_inc();
        }
        if (unsafe {
            CDTimerClass_FrameTimerClass_::Is_Active(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).MissionTimer,
            )
        }) {
            let mut secs: i32 = (((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            })
            .wrapping_div(15_u32)) as i32);
            let mut mins: i32 = ((secs) / (60));
            let mut hours: i32 = ((mins) / (60));
            secs %= 60;
            mins %= 60;
            let mut vox: VoxType = VoxType_VOX_NONE;
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((1) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_1;
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((2) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_2;
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((3) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_3;
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((4) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_4;
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((5) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_5;
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((10) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_10;
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((20) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_20;
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((30) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_30;
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7))
                        .MissionTimer,
                )
            }) == (((40) * ((15) * (60))) as u32))
            {
                vox = VoxType_VOX_TIME_40;
            }
            if ((vox as i32) != (VoxType_VOX_NONE as i32)) {
                (unsafe { Speak_19(vox) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).FlasherTimer = 7;
            }
        }
        if (unsafe {
            CDTimerClass_FrameTimerClass_::Is_Active(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).MissionTimer,
            )
        }) && ((unsafe {
            CDTimerClass_FrameTimerClass_::to_u32(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).MissionTimer,
            )
        }) == (0_u32))
        {
            (unsafe {
                CDTimerClass_FrameTimerClass_::Stop(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).MissionTimer,
                )
            });
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)),
                    true,
                )
            });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).IsGlobalChanged = (false as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).IsBridgeChanged = (false as u32);
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_8)).IsShadowGrow != 0)
            && (unsafe {
                fixed::operator_ne(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_9)).ShroudRate,
                    0,
                )
            }))
            && ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).ShroudTimer,
                )
            }) == (0_u32))
        {
            (unsafe {
                let mut _arg0: CDTimerClass_FrameTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_FrameTimerClass_::construct(
                    &raw mut _arg0,
                    ((unsafe {
                        operator_mul_1(
                            ((15) * (60)),
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_9)).ShroudRate,
                        )
                    }) as u32),
                );

                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_7)).ShroudTimer = _arg0

            });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_14)).Type as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                (unsafe {
                    MapClass::Encroach_Shadow(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_13)),
                    )
                });
            } else {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_14,
                                ))
                                .Players,
                            )
                        }))
                    {
                        'for_body: {
                            let mut player_ptr: *mut HouseClass = (unsafe {
                                HouseClass::As_Pointer(
                                    (*(*(unsafe {
                                        DynamicVectorClass_NodeNameType_ptr_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_14,
                                            ))
                                            .Players,
                                            (i as u32),
                                        )
                                    })))
                                    .Player
                                    .ID,
                                )
                            });
                            if (!(player_ptr).is_null()) && ((*player_ptr).IsHuman != 0) {
                                (unsafe {
                                    MapClass::Encroach_Shadow(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_15,
                                        )),
                                        player_ptr,
                                    )
                                });
                            }
                        }
                        i.postfix_inc();
                    }
                }
            }
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_TeamClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_16)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TeamClass::AI(
                        &raw mut (*(unsafe {
                            TFixedIHeapClass_TeamClass_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_16)),
                                index,
                            )
                        })),
                    )
                });
            }
            index.postfix_inc();
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuake_11)) {
            (unsafe { Sound_Effect_20(VocType_VOC_KABOOM15) });
            (unsafe { Shake_The_Screen_21(8) });
        }
        (unsafe {
            ChronalVortexClass::AI(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_12)),
            )
        });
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
                (unsafe { ObjectClass::AI(&raw mut (*obj)) });
                if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuake_11))
                    && (!((obj).is_null())))
                    && ((*obj).IsActive != 0))
                    && (!((*obj).IsInLimbo != 0)))
                    && ((*obj).Strength != 0)
                {
                    let mut damage: i32 = (unsafe {
                        let _lvalue: i32 = ((*(unsafe {
                            ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                        }))
                        .MaxStrength as i32);
                        operator_mul_1(
                            _lvalue,
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_9))
                                .QuakeDamagePercent,
                        )
                    });
                    (unsafe {
                        ObjectClass::Take_Damage(
                            &raw mut (*obj),
                            &mut damage,
                            0,
                            WarheadType_WARHEAD_AP,
                            std::ptr::null_mut(),
                            true,
                        )
                    });
                }
                let mut count_diff: i32 =
                    ((unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(this) }) - (count));
                if ((count_diff) < (0)) {
                    index += count_diff;
                }
            }
            index.postfix_inc();
        }
        (unsafe { HouseClass::Recalc_Attributes() });
        (unsafe {
            MapClass::Logic(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)))
        });
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_FactoryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_17)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    FactoryClass::AI(
                        &raw mut (*(unsafe {
                            TFixedIHeapClass_FactoryClass_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Factories_17,
                                )),
                                index,
                            )
                        })),
                    )
                });
            }
            index.postfix_inc();
        }
        {
            let mut house: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                    if (!(hptr).is_null()) && ((*hptr).IsActive != 0) {
                        (unsafe { HouseClass::AI(&raw mut (*hptr)) });
                    }
                }
                house = (((house as i32) + (1)) as HousesType);
            }
        }
    }
pub unsafe fn Detach(this: *mut Self, mut target: i32, mut _a1: bool) {
        if (unsafe { Is_Target_Trigger_5(target) }) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicTriggers_10,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe { As_Trigger_22(target) })
                            == (*(unsafe {
                                DynamicVectorClass_TriggerClass_ptr_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicTriggers_10,
                                    )),
                                    (index as u32),
                                )
                            })))
                        {
                            (unsafe {
                                DynamicVectorClass_TriggerClass_ptr_::Delete(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicTriggers_10,
                                    )),
                                    index,
                                )
                            });
                            index.postfix_dec();
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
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

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_0_get();
    *FramesPerSecond_18_get();
}

// ---------------------------------------------------------------------------
// The external globals the shipped unit reads. Their initial values are the
// fixture defaults; the differential harness sets every one it exercises
// through the C ABI in `src/lib.rs`. `FramesPerSecond` and `PRECISION` are
// emitted by the translator and are not repeated here.
// ---------------------------------------------------------------------------

pub static mut Frame_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LogicTriggerID_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Scen_7: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| ScenarioClass {
        MissionTimer: CDTimerClass_FrameTimerClass_ {
            Timer: FrameTimerClass {},
            Started: 0xFFFFFFFFu32,
            DelayTime: 0,
            WasStarted: false,
        },
        ShroudTimer: CDTimerClass_FrameTimerClass_ {
            Timer: FrameTimerClass {},
            Started: 0xFFFFFFFFu32,
            DelayTime: 0,
            WasStarted: false,
        },
        IsBridgeChanged: 0,
        IsGlobalChanged: 0,
    });
pub static mut Special_8: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| SpecialClass { IsShadowGrow: 0 });
pub static mut Rule_9: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| RulesClass {
        QuakeDamagePercent: fixed::default(),
        ShroudRate: fixed::default(),
    });
pub static mut LogicTriggers_10: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| DynamicVectorClass_TriggerClass_ptr_::default());
pub static mut TimeQuake_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ChronalVortex_12: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| ChronalVortexClass {});
pub static mut PlayerPtr_13: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Session_14: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| SessionClass {
        Type: GameEnum_GAME_NORMAL,
        Players: DynamicVectorClass_NodeNameType_ptr_::default(),
    });
pub static mut Map_15: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass { FlasherTimer: 0 });
pub static mut Teams_16: std::cell::LazyCell<TFixedIHeapClass_TeamClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_TeamClass_::default());
pub static mut Factories_17: std::cell::LazyCell<TFixedIHeapClass_FactoryClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_FactoryClass_::default());

// ---------------------------------------------------------------------------
// The closure's external entry points. Each is the shipped call; only the body
// is the fixture's, exactly as `cpp/extracted/logic/logicstub.cpp` supplies it
// for the C++ side.
// ---------------------------------------------------------------------------

impl ScenarioClass {
    pub unsafe fn Do_Fade_AI(_this: *mut Self) {
        crate::fx_fade();
    }
}

impl TriggerClass {
    pub unsafe fn Spring(this: *mut Self, event: TEventType) -> bool {
        crate::fx_spring((*this).FixtureId, event)
    }
}

impl TeamClass {
    pub unsafe fn AI(this: *mut Self) {
        crate::fx_team_ai((*this).FixtureId);
    }
}

impl FactoryClass {
    pub unsafe fn AI(this: *mut Self) {
        crate::fx_factory_ai((*this).FixtureId);
    }
}

impl HouseClass {
    pub unsafe fn AI(this: *mut Self) {
        crate::fx_house_ai((*this).FixtureId);
    }

    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        crate::fx_as_pointer(house)
    }

    pub unsafe fn Recalc_Attributes() {
        crate::fx_recalc();
    }
}

impl MapClass {
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, complete: bool) {
        crate::fx_map_redraw(complete);
    }

    pub unsafe fn Encroach_Shadow(_this: *mut Self, house: *mut HouseClass) {
        crate::fx_encroach(house);
    }

    pub unsafe fn Logic(_this: *mut Self) {
        crate::fx_map_logic();
    }
}

impl ChronalVortexClass {
    pub unsafe fn AI(_this: *mut Self) {
        crate::fx_vortex();
    }
}

impl ObjectClass {
    pub unsafe fn AI(this: *mut Self) {
        crate::fx_object_ai(this);
    }

    pub unsafe fn Take_Damage(
        _this: *mut Self,
        damage: *mut i32,
        _distance: i32,
        _warhead: WarheadType,
        _source: *mut u8,
        _forced: bool,
    ) -> i32 {
        crate::fx_take_damage(*damage)
    }
}

pub unsafe fn Speak_19(voice: VoxType) {
    crate::fx_speak(voice);
}

pub unsafe fn Sound_Effect_20(voc: VocType) -> i32 {
    crate::fx_sound(voc)
}

pub unsafe fn Shake_The_Screen_21(shakes: i32) {
    crate::fx_shake(shakes);
}

pub unsafe fn As_Trigger_22(target: i32) -> *mut TriggerClass {
    crate::fx_as_trigger(target)
}
