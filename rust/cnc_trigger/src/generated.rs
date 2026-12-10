use std::ffi::{c_char, c_void};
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
pub type HousesType = i8;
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
pub type TActionType = u8;
pub const TActionType_TACTION_NONE: TActionType = 0;
pub const TActionType_TACTION_WIN: TActionType = 1;
pub const TActionType_TACTION_LOSE: TActionType = 2;
pub const TActionType_TACTION_BEGIN_PRODUCTION: TActionType = 3;
pub const TActionType_TACTION_CREATE_TEAM: TActionType = 4;
pub const TActionType_TACTION_DESTROY_TEAM: TActionType = 5;
pub const TActionType_TACTION_ALL_HUNT: TActionType = 6;
pub const TActionType_TACTION_REINFORCEMENTS: TActionType = 7;
pub const TActionType_TACTION_DZ: TActionType = 8;
pub const TActionType_TACTION_FIRE_SALE: TActionType = 9;
pub const TActionType_TACTION_PLAY_MOVIE: TActionType = 10;
pub const TActionType_TACTION_TEXT_TRIGGER: TActionType = 11;
pub const TActionType_TACTION_DESTROY_TRIGGER: TActionType = 12;
pub const TActionType_TACTION_AUTOCREATE: TActionType = 13;
pub const TActionType_TACTION_WINLOSE: TActionType = 14;
pub const TActionType_TACTION_ALLOWWIN: TActionType = 15;
pub const TActionType_TACTION_REVEAL_ALL: TActionType = 16;
pub const TActionType_TACTION_REVEAL_SOME: TActionType = 17;
pub const TActionType_TACTION_REVEAL_ZONE: TActionType = 18;
pub const TActionType_TACTION_PLAY_SOUND: TActionType = 19;
pub const TActionType_TACTION_PLAY_MUSIC: TActionType = 20;
pub const TActionType_TACTION_PLAY_SPEECH: TActionType = 21;
pub const TActionType_TACTION_FORCE_TRIGGER: TActionType = 22;
pub const TActionType_TACTION_START_TIMER: TActionType = 23;
pub const TActionType_TACTION_STOP_TIMER: TActionType = 24;
pub const TActionType_TACTION_ADD_TIMER: TActionType = 25;
pub const TActionType_TACTION_SUB_TIMER: TActionType = 26;
pub const TActionType_TACTION_SET_TIMER: TActionType = 27;
pub const TActionType_TACTION_SET_GLOBAL: TActionType = 28;
pub const TActionType_TACTION_CLEAR_GLOBAL: TActionType = 29;
pub const TActionType_TACTION_BASE_BUILDING: TActionType = 30;
pub const TActionType_TACTION_CREEP_SHADOW: TActionType = 31;
pub const TActionType_TACTION_DESTROY_OBJECT: TActionType = 32;
pub const TActionType_TACTION_1_SPECIAL: TActionType = 33;
pub const TActionType_TACTION_FULL_SPECIAL: TActionType = 34;
pub const TActionType_TACTION_PREFERRED_TARGET: TActionType = 35;
pub const TActionType_TACTION_LAUNCH_NUKES: TActionType = 36;
pub const TActionType_TACTION_COUNT: TActionType = 37;
pub const TActionType_TACTION_FIRST: TActionType = 0;
pub type AttachType = u8;
pub const AttachType_ATTACH_NONE: AttachType = 0;
pub const AttachType_ATTACH_CELL: AttachType = 1;
pub const AttachType_ATTACH_OBJECT: AttachType = 2;
pub const AttachType_ATTACH_MAP: AttachType = 4;
pub const AttachType_ATTACH_HOUSE: AttachType = 8;
pub const AttachType_ATTACH_GENERAL: AttachType = 16;
pub const AttachType_ATTACH_TEAM: AttachType = 32;
pub type MultiStyleType = u8;
pub const MultiStyleType_MULTI_ONLY: MultiStyleType = 0;
pub const MultiStyleType_MULTI_AND: MultiStyleType = 1;
pub const MultiStyleType_MULTI_OR: MultiStyleType = 2;
pub const MultiStyleType_MULTI_LINKED: MultiStyleType = 3;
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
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
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
        (*this).Started = (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) })
            - (0 as i32)) as u32);
    }
    pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
        (*this).Started = 0_u32;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TDEventClass {
    pub IsTripped: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
}
impl TDEventClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsTripped).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TEventClass {
    pub Event: TEventType,
    pub Result: u32,
    pub Calls: i32,
    pub LastEvent: TEventType,
    pub LastHouse: HousesType,
    pub LastObject: i32,
    pub LastForced: i32,
    pub LastTripped: i32,
}
impl TEventClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Event).write(TEventType_TEVENT_NONE);
        (&raw mut (*this).Result).write(0_u32);
        (&raw mut (*this).Calls).write(0);
        (&raw mut (*this).LastEvent).write(TEventType_TEVENT_NONE);
        (&raw mut (*this).LastHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).LastObject).write(0);
        (&raw mut (*this).LastForced).write(0);
        (&raw mut (*this).LastTripped).write(0);
    }
    pub unsafe fn Reset(this: *const Self, td: *mut TDEventClass) {
        (*td).IsTripped = 0_u32;
        (unsafe {
            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                std::mem::zeroed();
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut _arg0, 0_u32);
            (*td).Timer = _arg0;
        });
    }
    pub unsafe fn operator_call(
        this: *mut Self,
        td: *mut TDEventClass,
        mut event: TEventType,
        mut house: HousesType,
        mut object: *const ObjectClass,
        mut forced: bool,
    ) -> bool {
        (*this).Calls.postfix_inc();
        (*this).LastEvent = event;
        (*this).LastHouse = house;
        (*this).LastObject = ((!((object).is_null())) as i32);
        (*this).LastForced = if forced { 1 } else { 0 };
        (*this).LastTripped = if ((*td).IsTripped != 0) { 1 } else { 0 };
        return (((*this).Result) != (0_u32));
    }
}
impl Default for TEventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TEventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TActionClass {
    pub Action: TActionType,
    pub Result: u32,
    pub Calls: i32,
    pub LastHouse: HousesType,
    pub LastObject: i32,
    pub LastId: i32,
    pub LastCell: i32,
}
impl TActionClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Action).write(TActionType_TACTION_NONE);
        (&raw mut (*this).Result).write(0_u32);
        (&raw mut (*this).Calls).write(0);
        (&raw mut (*this).LastHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).LastObject).write(0);
        (&raw mut (*this).LastId).write(0);
        (&raw mut (*this).LastCell).write(0);
    }
    pub unsafe fn operator_call(
        this: *mut Self,
        mut house: HousesType,
        mut object: *mut ObjectClass,
        mut id: i32,
        mut cell: i16,
    ) -> bool {
        (*this).Calls.postfix_inc();
        (*this).LastHouse = house;
        (*this).LastObject = ((!((object).is_null())) as i32);
        (*this).LastId = id;
        (*this).LastCell = (cell as i32);
        return (((*this).Result) != (0_u32));
    }
}
impl Default for TActionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TActionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type TriggerTypeClass_PersistantType = u8;
pub const TriggerTypeClass_PersistantType_VOLATILE: TriggerTypeClass_PersistantType = 0;
pub const TriggerTypeClass_PersistantType_SEMIPERSISTANT: TriggerTypeClass_PersistantType = 1;
pub const TriggerTypeClass_PersistantType_PERSISTANT: TriggerTypeClass_PersistantType = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {
    pub IsActive: u32,
    pub IsPersistant: TriggerTypeClass_PersistantType,
    pub House: HousesType,
    pub Event1: TEventClass,
    pub Event2: TEventClass,
    pub EventControl: MultiStyleType,
    pub Action1: TActionClass,
    pub Action2: TActionClass,
    pub ActionControl: MultiStyleType,
    pub Attach: AttachType,
    pub Desc: *const c_char,
}
impl TriggerTypeClass {
    pub unsafe fn Attaches_To(this: *const Self) -> AttachType {
        return ((*this).Attach);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).Desc);
    }
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TriggerTypeClass_ {
    Ptr: *mut TriggerTypeClass,
}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut TriggerTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutTriggerTypeClass(this: *const Self) -> *mut TriggerTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TriggerTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Trigger: *mut TriggerClass,
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Blockage: i32,
    pub BorrowedTime: u32,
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
#[derive(Copy, Clone, Default)]
pub struct HouseHeap {
    pub Slots: [HouseClass; 20],
}
impl HouseHeap {
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut HouseClass {
        if ((index) < (0)) || ((index) >= (HousesType_HOUSE_COUNT as i32)) {
            index = 0;
        }
        return (&mut (*this).Slots[(index) as usize] as *mut HouseClass);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CAPACITY_1_SyncCell<T>(T);
impl<T> std::ops::Deref for CAPACITY_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CAPACITY_1_SyncCell<T> {}
unsafe impl<T> Send for CAPACITY_1_SyncCell<T> {}

unsafe fn __static_init_CAPACITY_1() -> CAPACITY_1_SyncCell<i32> {
    CAPACITY_1_SyncCell(unsafe {  64 
    })
}

/// The static, initialised exactly once.
pub static CAPACITY_1: std::sync::OnceLock<CAPACITY_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_1_get() -> &'static i32 {
    &CAPACITY_1.get_or_init(|| unsafe { __static_init_CAPACITY_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_1_get_mut() -> &'static mut i32 {
    let cell = CAPACITY_1.get_or_init(|| unsafe { __static_init_CAPACITY_1() });
    &mut (*(cell as *const CAPACITY_1_SyncCell<i32> as *mut CAPACITY_1_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
struct TriggerHeap_Slot {
    pub Align: u64,
    pub Storage: [u8; 256],
}
impl Default for TriggerHeap_Slot {
    fn default() -> Self {
        unsafe {
            TriggerHeap_Slot {
                Align: 0_u64,
                Storage: [0_u8; 256],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerHeap {
    Slots: [TriggerHeap_Slot; 64],
    Pointers: [*mut TriggerClass; 64],
    ActiveCount: i32,
}
impl TriggerHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *const TriggerClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((((*this).Pointers[(i) as usize]).cast_const()) == (pointer)) {
                        return (i);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        if (((*this).ActiveCount) >= (*CAPACITY_1_get_mut())) {
            return std::ptr::null_mut();
        }
        let mut slot: i32 = (*this).ActiveCount;
        (*this).Pointers[((*this).ActiveCount.postfix_inc()) as usize] =
            ((&mut (*this).Slots[(slot) as usize].Storage as *mut [u8; 256]) as *mut TriggerClass);
        return ((&mut (*this).Slots[(slot) as usize].Storage as *mut [u8; 256])
            as *mut c_void);
    }
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((*this).Pointers[(i) as usize] as *mut c_void) == (pointer)) {
                        {
                            let mut j: i32 = i;
                            'loop__2: while ((j) < (((*this).ActiveCount) - (1))) {
                                'for_body_2: {
                                    (*this).Pointers[(j) as usize] =
                                        (*this).Pointers[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).ActiveCount.postfix_dec();
                        (*this).Pointers[((*this).ActiveCount) as usize] = std::ptr::null_mut();
                        return (0);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn Free_All(this: *mut Self) -> i32 {
        let mut count: i32 = (*this).ActiveCount;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    (*this).Pointers[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount = 0;
        return (count);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerClass {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return std::ptr::null_mut();
        }
        return ((*this).Pointers[(index) as usize]);
    }
}
impl Default for TriggerHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CAPACITY_2_SyncCell<T>(T);
impl<T> std::ops::Deref for CAPACITY_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CAPACITY_2_SyncCell<T> {}
unsafe impl<T> Send for CAPACITY_2_SyncCell<T> {}

unsafe fn __static_init_CAPACITY_2() -> CAPACITY_2_SyncCell<i32> {
    CAPACITY_2_SyncCell(unsafe {  64 
    })
}

/// The static, initialised exactly once.
pub static CAPACITY_2: std::sync::OnceLock<CAPACITY_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_2_get() -> &'static i32 {
    &CAPACITY_2.get_or_init(|| unsafe { __static_init_CAPACITY_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_2_get_mut() -> &'static mut i32 {
    let cell = CAPACITY_2.get_or_init(|| unsafe { __static_init_CAPACITY_2() });
    &mut (*(cell as *const CAPACITY_2_SyncCell<i32> as *mut CAPACITY_2_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerVector {
    Items: [*mut TriggerClass; 64],
    ActiveCount: i32,
}
impl TriggerVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *mut TriggerClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (pointer)) {
                        return (i);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerClass {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return std::ptr::null_mut();
        }
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Fixture_Set(this: *mut Self, mut index: i32, mut pointer: *mut TriggerClass) {
        if ((index) < (0))
            || ((index) >= (*CAPACITY_2_get_mut()))
        {
            return;
        }
        (*this).Items[(index) as usize] = pointer;
        if ((index) >= ((*this).ActiveCount)) {
            (*this).ActiveCount = ((index) + (1));
        }
    }
    pub unsafe fn Fixture_Clear(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*CAPACITY_2_get_mut())) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount = 0;
    }
}
impl Default for TriggerVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerVector = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Trigger: *mut TriggerClass,
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub Cells: [CellClass; 16384],
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(((cell as u16) as i32) & ((16384) - (1))) as usize]);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn Build_Target_3(mut kind: RTTIType, mut value: i32) -> i32 {
    return ((((kind as u32) << (24)) | ((value as u32) & (16777215_u32))) as i32);
}
pub unsafe fn Target_Kind_4(mut target: i32) -> RTTIType {
    return ((((target as u32) >> (24)) & (255_u32)) as RTTIType);
}
pub unsafe fn Is_Target_TriggerType_5(mut target: i32) -> bool {
    return (((unsafe { Target_Kind_4(target) }) as i32) == (RTTIType_RTTI_TRIGGERTYPE as i32));
}
#[repr(C)]
#[derive(Clone)]
pub struct TriggerClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Class: CCPtr_TriggerTypeClass_,
    pub Event1: TDEventClass,
    pub Event2: TDEventClass,
    pub IsActive: u32,
    pub AttachCount: i32,
    pub Cell: i16,
    pub SaveLoadPadding: [u8; 32],
}
impl TriggerClass {
pub unsafe fn construct_1(this: *mut Self, mut trigtype: *mut TriggerTypeClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_TRIGGER);
        (&raw mut (*this).ID).write(
            (unsafe {
                TriggerHeap::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_8)),
                    (this).cast_const(),
                )
            }),
        );
        CCPtr_TriggerTypeClass_::construct_2(&raw mut (*this).Class, trigtype);
        
        
        /* `IsActive` is set by the pool's `operator new` before construction. */
        (&raw mut (*this).AttachCount).write(0);
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (unsafe {
            let _td: *mut TDEventClass = &mut (*this).Event1;
            TEventClass::Reset(
                &raw const (*(unsafe {
                    CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Event1,
                _td,
            )
        });
        (unsafe {
            let _td: *mut TDEventClass = &mut (*this).Event2;
            TEventClass::Reset(
                &raw const (*(unsafe {
                    CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Event2,
                _td,
            )
        });
    }
pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        CCPtr_TriggerTypeClass_::construct_1(&raw mut (*this).Class, x);
        TDEventClass::construct_1(&raw mut (*this).Event1, x);
        TDEventClass::construct_1(&raw mut (*this).Event2, x);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).AttachCount).write(0_i32);
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return (unsafe {
            TriggerTypeClass::Name(
                &raw const (*(unsafe {
                    CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                })
                .cast_const()),
            )
        });
    }
pub unsafe fn operator_new_16(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn Init() {
        (unsafe {
            TriggerHeap::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_8)),
            )
        });
    }
pub unsafe fn Spring(
        this: *mut Self,
        mut event: TEventType,
        mut obj: *mut ObjectClass,
        mut cell: i16,
        mut forced: bool,
    ) -> bool {
        ();
        let mut e1: bool = (unsafe {
            let _td: *mut TDEventClass = &mut (*this).Event1;
            let _house: HousesType =
                (*(unsafe { CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .House;
            TEventClass::operator_call(
                &raw mut (*(unsafe {
                    CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Event1,
                _td,
                event,
                _house,
                (obj).cast_const(),
                forced,
            )
        });
        let mut e2: bool = false;
        let mut execute: bool = false;
        if forced {
            cell = (*this).Cell;
        } else {
            'switch: {
                match {
                    ((*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .EventControl as i32)
                } {
                    __v if __v == (MultiStyleType_MULTI_ONLY as i32) => {
                        execute = e1;
                        break 'switch;
                    }
                    __v if __v == (MultiStyleType_MULTI_AND as i32) => {
                        e2 = (unsafe {
                            let _td: *mut TDEventClass = &mut (*this).Event2;
                            let _house: HousesType = (*(unsafe {
                                CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .House;
                            TEventClass::operator_call(
                                &raw mut (*(unsafe {
                                    CCPtr_TriggerTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Event2,
                                _td,
                                event,
                                _house,
                                (obj).cast_const(),
                                forced,
                            )
                        });
                        execute = ((e1) && (e2));
                        break 'switch;
                    }
                    __v if __v == (MultiStyleType_MULTI_LINKED as i32)
                        || __v == (MultiStyleType_MULTI_OR as i32) =>
                    {
                        e2 = (unsafe {
                            let _td: *mut TDEventClass = &mut (*this).Event2;
                            let _house: HousesType = (*(unsafe {
                                CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .House;
                            TEventClass::operator_call(
                                &raw mut (*(unsafe {
                                    CCPtr_TriggerTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Event2,
                                _td,
                                event,
                                _house,
                                (obj).cast_const(),
                                forced,
                            )
                        });
                        execute = ((e1) || (e2));
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        if (execute) || (forced) {
            if (((*(unsafe { CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .IsPersistant as i32)
                == (TriggerTypeClass_PersistantType_SEMIPERSISTANT as i32))
            {
                if !(obj).is_null() {
                    (*obj).Trigger = std::ptr::null_mut();
                }
                if (cell != 0) {
                    (*(unsafe {
                        MapClass::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                            cell,
                        )
                    }))
                    .Trigger = std::ptr::null_mut();
                }
                (*this).AttachCount.postfix_dec();
                if (((*this).AttachCount) > (0)) {
                    return (false);
                }
            }
            let mut ok: bool = false;
            let mut hh: HousesType =
                (*(unsafe { CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .House;
            if (((*(unsafe { CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .EventControl as i32)
                == (MultiStyleType_MULTI_LINKED as i32))
            {
                if (e1) || (forced) {
                    ok = ((ok as i32)
                        | ((unsafe {
                            let _id: i32 = (*this).ID;
                            TActionClass::operator_call(
                                &raw mut (*(unsafe {
                                    CCPtr_TriggerTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Action1,
                                hh,
                                obj,
                                _id,
                                cell,
                            )
                        }) as i32))
                        != 0;
                }
                if (e2) && (!(forced)) {
                    ok = ((ok as i32)
                        | ((unsafe {
                            let _id: i32 = (*this).ID;
                            TActionClass::operator_call(
                                &raw mut (*(unsafe {
                                    CCPtr_TriggerTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Action2,
                                hh,
                                obj,
                                _id,
                                cell,
                            )
                        }) as i32))
                        != 0;
                }
            } else {
                'switch: {
                    match {
                        ((*(unsafe {
                            CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .ActionControl as i32)
                    } {
                        __v if __v == (MultiStyleType_MULTI_ONLY as i32) => {
                            ok = ((ok as i32)
                                | ((unsafe {
                                    let _id: i32 = (*this).ID;
                                    TActionClass::operator_call(
                                        &raw mut (*(unsafe {
                                            CCPtr_TriggerTypeClass_::operator_arrow(
                                                &raw const (*this).Class,
                                            )
                                        }))
                                        .Action1,
                                        hh,
                                        obj,
                                        _id,
                                        cell,
                                    )
                                }) as i32))
                                != 0;
                            break 'switch;
                        }
                        _ => {
                            ok = ((ok as i32)
                                | ((unsafe {
                                    let _id: i32 = (*this).ID;
                                    TActionClass::operator_call(
                                        &raw mut (*(unsafe {
                                            CCPtr_TriggerTypeClass_::operator_arrow(
                                                &raw const (*this).Class,
                                            )
                                        }))
                                        .Action1,
                                        hh,
                                        obj,
                                        _id,
                                        cell,
                                    )
                                }) as i32))
                                != 0;
                            ok = ((ok as i32)
                                | ((unsafe {
                                    let _id: i32 = (*this).ID;
                                    TActionClass::operator_call(
                                        &raw mut (*(unsafe {
                                            CCPtr_TriggerTypeClass_::operator_arrow(
                                                &raw const (*this).Class,
                                            )
                                        }))
                                        .Action2,
                                        hh,
                                        obj,
                                        _id,
                                        cell,
                                    )
                                }) as i32))
                                != 0;
                            break 'switch;
                        }
                    }
                };
            }
            if !((*this).IsActive != 0) {
                return (true);
            }
            if ok {
                if (((*(unsafe {
                    CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .IsPersistant as i32)
                    == (TriggerTypeClass_PersistantType_VOLATILE as i32))
                    || ((((*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .IsPersistant as i32)
                        == (TriggerTypeClass_PersistantType_SEMIPERSISTANT as i32))
                        && (((*this).AttachCount) <= (1)))
                {
                    (unsafe {
                        Detach_This_From_All_14(
                            (unsafe { TriggerClass::As_Target((this).cast_const()) }),
                            true,
                        )
                    });
                    TriggerClass::destroy(this);
                    TriggerClass::operator_delete(this as *mut c_void);
                    return (true);
                } else {
                    (unsafe {
                        let _td: *mut TDEventClass = &mut (*this).Event1;
                        TEventClass::Reset(
                            &raw const (*(unsafe {
                                CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .Event1,
                            _td,
                        )
                    });
                    (unsafe {
                        let _td: *mut TDEventClass = &mut (*this).Event2;
                        TEventClass::Reset(
                            &raw const (*(unsafe {
                                CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .Event2,
                            _td,
                        )
                    });
                }
            }
        }
        return (false);
    }
pub unsafe fn operator_new_15(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TriggerHeap::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_8)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TriggerClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        if !(pointer).is_null() {
            (*(pointer as *mut TriggerClass)).IsActive = (false as u32);
        }
        (unsafe {
            TriggerHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_8)),
                ((pointer as *mut TriggerClass) as *mut c_void),
            )
        });
    }
pub unsafe fn As_Target(this: *const Self) -> i32 {
        ();
        return (unsafe { Build_Target_3(RTTIType_RTTI_TRIGGER, (*this).ID) });
    }
pub unsafe fn Detach(this: *mut Self, mut target: i32, mut _a1: bool) {
        if (unsafe { Is_Target_TriggerType_5(target) }) {
            ();
        }
    }
}

pub unsafe fn Find_Or_Make_15(mut trigtype: *mut TriggerTypeClass) -> *mut TriggerClass {
    if !(!(trigtype).is_null()) {
        return std::ptr::null_mut();
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                TriggerHeap::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_8)),
                )
            }))
        {
            'for_body: {
                if ((trigtype)
                    == (unsafe {
                        CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(
                            &raw const (*(unsafe {
                                TriggerHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Triggers_8,
                                    )),
                                    index,
                                )
                            }))
                            .Class,
                        )
                    }))
                {
                    return (unsafe {
                        TriggerHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_8)),
                            index,
                        )
                    });
                }
            }
            index.postfix_inc();
        }
    }
    let mut trig: *mut TriggerClass = {
        let mut __p: *mut TriggerClass = TriggerClass::operator_new_15(
            ::std::mem::size_of::<TriggerClass>(),
        ) as *mut TriggerClass;
        if !__p.is_null() {
            TriggerClass::construct_1(__p, trigtype);
        }
        __p
    };
    return (trig);
}

impl TriggerClass {
    /// `TRIGGER.CPP:236-269`: the shipped destructor. The translator's
    /// normaliser dropped the `DestructibleUnsafe` impl; the body is restored
    /// here verbatim apart from the two empty member destructors.
    pub unsafe fn destroy(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_13))
            && (unsafe { CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*this).Class) }))
            && ((((unsafe {
                TriggerTypeClass::Attaches_To(
                    &raw const (*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    })
                    .cast_const()),
                )
            }) as i32)
                & (AttachType_ATTACH_GENERAL as i32))
                != (0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_7))
                >= (unsafe {
                    TriggerVector::ID(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut LogicTriggers_9,
                        )),
                        this,
                    )
                }))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_7)).postfix_dec();
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_7)) < (0))
                    && ((unsafe {
                        TriggerVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicTriggers_9,
                            )),
                        )
                    }) == (0))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_7)) = 0;
                }
            }
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_13))
            && (unsafe { CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*this).Class) }))
            && ((((unsafe {
                TriggerTypeClass::Attaches_To(
                    &raw const (*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    })
                    .cast_const()),
                )
            }) as i32)
                & (AttachType_ATTACH_MAP as i32))
                != (0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggerID_6))
                >= (unsafe {
                    TriggerVector::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_10)),
                        this,
                    )
                }))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggerID_6)).postfix_dec();
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggerID_6)) < (0))
                    && ((unsafe {
                        TriggerVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MapTriggers_10,
                            )),
                        )
                    }) == (0))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggerID_6)) = 0;
                }
            }
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_13))
            && (((*(unsafe { CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .House as i32)
                != (HousesType_HOUSE_NONE as i32)))
            && (((*(unsafe { CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .Action1
                .Action as i32)
                == (TActionType_TACTION_ALLOWWIN as i32))
        {
            if ((*(unsafe {
                HouseHeap::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_11)),
                    ((*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .House as i32),
                )
            }))
            .Blockage
                != 0)
            {
                (*(unsafe {
                    HouseHeap::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_11)),
                        ((*(unsafe {
                            CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .House as i32),
                    )
                }))
                .Blockage
                .postfix_dec();
            }
            (*(unsafe {
                HouseHeap::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_11)),
                    ((*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .House as i32),
                )
            }))
            .BorrowedTime = (((15) * (4)) as u32);
        }
        (*this).ID = -1_i32;
    }
}

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TRIGGER.CPP` names the frame clock, the two trigger-ID counters, the three
// trigger pools, the house heap, the map, the game-active flag and
// `Detach_This_From_All`; `function.h`/`EXTERNS.H` supply them in the shipped
// tree. They are defined here so the shipped bodies keep their spelling;
// `lib.rs` drives them through the accessors below, and the C++ harness drives
// its own definitions from `cpp/extracted/trigger/triggerstub.cpp`.
// ---------------------------------------------------------------------------

/// `JSHELL.H:342`'s frame clock, the shipped four-byte `long`.
pub static mut Frame_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H:155-156`.
pub static mut MapTriggerID_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LogicTriggerID_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H:219,251-252`.
pub static mut Triggers_8: std::cell::LazyCell<TriggerHeap> =
    std::cell::LazyCell::new(|| TriggerHeap::default());
pub static mut LogicTriggers_9: std::cell::LazyCell<TriggerVector> =
    std::cell::LazyCell::new(|| TriggerVector::default());
pub static mut MapTriggers_10: std::cell::LazyCell<TriggerVector> =
    std::cell::LazyCell::new(|| TriggerVector::default());

/// `EXTERNS.H:211`.
pub static mut Houses_11: std::cell::LazyCell<HouseHeap> =
    std::cell::LazyCell::new(|| HouseHeap::default());

/// `EXTERNS.H:187-191`.
pub static mut Map_12: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// `FUNCTION.H:275`.
pub static mut GameActive_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);

/// `FUNCTION.H`'s detach helper, outside this unit's closure: the recorder
/// the differential compares. The C++ side is
/// `cpp/extracted/trigger/triggerstub.cpp`.
pub unsafe fn Detach_This_From_All_14(target: i32, all: bool) {
    crate::fx_detach(target, all)
}

pub unsafe fn __cpp2rust_init_globals() {
    *CAPACITY_1_get();
    *CAPACITY_2_get();
}
