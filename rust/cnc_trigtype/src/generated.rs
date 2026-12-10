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
pub unsafe fn operator_bitor_0(mut a: AttachType, mut b: AttachType) -> AttachType {
    return ((((a as u8) as i32) | ((b as u8) as i32)) as AttachType);
}
pub type MultiStyleType = u8;
pub const MultiStyleType_MULTI_ONLY: MultiStyleType = 0;
pub const MultiStyleType_MULTI_AND: MultiStyleType = 1;
pub const MultiStyleType_MULTI_OR: MultiStyleType = 2;
pub const MultiStyleType_MULTI_LINKED: MultiStyleType = 3;
pub unsafe fn stricmp_2(mut a: *const c_char, mut b: *const c_char) -> i32 {
    return (cnc_strcasecmp(a, b));
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
pub unsafe fn Build_Target_3(mut kind: RTTIType, mut value: i32) -> i32 {
    return ((((kind as u32) << (24)) | ((value as u32) & (16777215_u32))) as i32);
}
pub unsafe fn Target_Kind_4(mut target: i32) -> RTTIType {
    return ((((target as u32) >> (24)) & (255_u32)) as RTTIType);
}
pub unsafe fn Target_ID_5(mut target: i32) -> i32 {
    return (((target as u32) & (16777215_u32)) as i32);
}
pub unsafe fn Is_Target_TeamType_6(mut target: i32) -> bool {
    return (((unsafe { Target_Kind_4(target) }) as i32) == (RTTIType_RTTI_TEAM as i32));
}
pub unsafe fn Is_Target_TriggerType_7(mut target: i32) -> bool {
    return (((unsafe { Target_Kind_4(target) }) as i32) == (RTTIType_RTTI_TRIGGERTYPE as i32));
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = ((*this).IniName.as_ptr() as *mut c_char);
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as c_char);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub ID: i32,
    pub IniName: [c_char; 24],
}
impl TeamTypeClass {
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
pub unsafe fn From_Name(mut name: *const c_char) -> *mut TeamTypeClass {
        if !((name).is_null()) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TeamHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_10,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe {
                            stricmp_2(
                                (unsafe {
                                    TeamTypeClass::Name(
                                        &raw const (*(unsafe {
                                            TeamHeap::Ptr(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut TeamTypes_10,
                                                )),
                                                index,
                                            )
                                        })
                                        .cast_const()),
                                    )
                                }),
                                name,
                            )
                        }) == (0))
                        {
                            return (unsafe {
                                TeamHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_10,
                                    )),
                                    index,
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CAPACITY_9_SyncCell<T>(T);
impl<T> std::ops::Deref for CAPACITY_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CAPACITY_9_SyncCell<T> {}
unsafe impl<T> Send for CAPACITY_9_SyncCell<T> {}

unsafe fn __static_init_CAPACITY_9() -> CAPACITY_9_SyncCell<i32> {
    CAPACITY_9_SyncCell(unsafe {  64 
    })
}

/// The static, initialised exactly once.
pub static CAPACITY_9: std::sync::OnceLock<CAPACITY_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_9_get() -> &'static i32 {
    &CAPACITY_9.get_or_init(|| unsafe { __static_init_CAPACITY_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_9_get_mut() -> &'static mut i32 {
    let cell = CAPACITY_9.get_or_init(|| unsafe { __static_init_CAPACITY_9() });
    &mut (*(cell as *const CAPACITY_9_SyncCell<i32> as *mut CAPACITY_9_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamHeap {
    pub Slots: [TeamTypeClass; 64],
    pub Pointers: [*mut TeamTypeClass; 64],
    pub ActiveCount: i32,
}
impl TeamHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TeamTypeClass {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return std::ptr::null_mut();
        }
        return ((*this).Pointers[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut index: i32) -> *mut TeamTypeClass {
        return (unsafe { TeamHeap::Ptr(this, index) });
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *const TeamTypeClass) -> i32 {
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
    pub unsafe fn Logical_ID(this: *const Self, mut pointer: *const TeamTypeClass) -> i32 {
        return (unsafe { TeamHeap::ID(this, pointer) });
    }
    pub unsafe fn Fixture_Add(this: *mut Self, mut name: *const c_char) -> i32 {
        if (((*this).ActiveCount) >= (*CAPACITY_9_get_mut())) {
            return (-1_i32);
        }
        let mut slot: i32 = (*this).ActiveCount;
        let mut team: *mut TeamTypeClass =
            (&mut (*this).Slots[(slot) as usize] as *mut TeamTypeClass);
        (unsafe {
            let ___dest: *mut c_char = (*team).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, name, ___n)
        });
        ((*team).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
        (*team).ID = slot;
        (*this).Pointers[((*this).ActiveCount.postfix_inc()) as usize] = team;
        return (slot);
    }
    pub unsafe fn Fixture_Clear(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*CAPACITY_9_get_mut())) {
                'for_body: {
                    (*this).Pointers[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount = 0;
    }
}
impl Default for TeamHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CAPACITY_11_SyncCell<T>(T);
impl<T> std::ops::Deref for CAPACITY_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CAPACITY_11_SyncCell<T> {}
unsafe impl<T> Send for CAPACITY_11_SyncCell<T> {}

unsafe fn __static_init_CAPACITY_11() -> CAPACITY_11_SyncCell<i32> {
    CAPACITY_11_SyncCell(unsafe {  64 
    })
}

/// The static, initialised exactly once.
pub static CAPACITY_11: std::sync::OnceLock<CAPACITY_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_11_get() -> &'static i32 {
    &CAPACITY_11.get_or_init(|| unsafe { __static_init_CAPACITY_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_11_get_mut() -> &'static mut i32 {
    let cell = CAPACITY_11.get_or_init(|| unsafe { __static_init_CAPACITY_11() });
    &mut (*(cell as *const CAPACITY_11_SyncCell<i32> as *mut CAPACITY_11_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
struct TriggerHeap_Slot {
    pub Align: u64,
    pub Storage: [u8; 512],
}
impl Default for TriggerHeap_Slot {
    fn default() -> Self {
        unsafe {
            TriggerHeap_Slot {
                Align: 0_u64,
                Storage: [0_u8; 512],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerHeap {
    Slots: [TriggerHeap_Slot; 64],
    Pointers: [*mut TriggerTypeClass; 64],
    ActiveCount: i32,
}
impl TriggerHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *const TriggerTypeClass) -> i32 {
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
    pub unsafe fn Logical_ID(this: *const Self, mut pointer: *const TriggerTypeClass) -> i32 {
        return (unsafe { TriggerHeap::ID(this, pointer) });
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        if (((*this).ActiveCount) >= (*CAPACITY_11_get_mut()))
        {
            return std::ptr::null_mut();
        }
        let mut slot: i32 = (*this).ActiveCount;
        (*this).Pointers[((*this).ActiveCount.postfix_inc()) as usize] =
            ((&mut (*this).Slots[(slot) as usize].Storage as *mut [u8; 512])
                as *mut TriggerTypeClass);
        return ((&mut (*this).Slots[(slot) as usize].Storage as *mut [u8; 512])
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
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerTypeClass {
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
pub unsafe fn Heap_For_13(mut _a0: *mut TeamTypeClass) -> *mut TeamHeap {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_10));
}
pub unsafe fn Heap_For_14(mut _a0: *mut TriggerTypeClass) -> *mut TriggerHeap {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_12));
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtr_TeamTypeClass_ {
    Stored: i64,
}
impl CCPtr_TeamTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Stored).write((-1_i32 as i64));
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut TeamTypeClass) {
        (&raw mut (*this).Stored).write(if !((ptr).is_null()) {
            ((unsafe {
                let _pointer: *const TeamTypeClass = (ptr).cast_const();
                TeamHeap::ID(&raw const (*(unsafe { Heap_For_13(ptr) })), _pointer)
            }) as i64)
        } else {
            (-1_i32 as i64)
        });
    }
    pub unsafe fn to_pmutTeamTypeClass(this: *const Self) -> *mut TeamTypeClass {
        if (((*this).Stored) < (0_i64)) {
            return std::ptr::null_mut();
        }
        return (unsafe {
            TeamHeap::Ptr(
                &raw const (*(unsafe { Heap_For_13(std::ptr::null_mut()) })),
                ((*this).Stored as i32),
            )
        });
    }
    pub unsafe fn Set_Raw(this: *mut Self, mut value: i64) {
        (*this).Stored = value;
    }
    pub unsafe fn Raw(this: *const Self) -> i64 {
        return ((*this).Stored);
    }
}
impl Default for CCPtr_TeamTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TeamTypeClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtr_TriggerTypeClass_ {
    Stored: i64,
}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Stored).write((-1_i32 as i64));
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut TriggerTypeClass) {
        (&raw mut (*this).Stored).write(if !((ptr).is_null()) {
            ((unsafe {
                let _pointer: *const TriggerTypeClass = (ptr).cast_const();
                TriggerHeap::ID(&raw const (*(unsafe { Heap_For_14(ptr) })), _pointer)
            }) as i64)
        } else {
            (-1_i32 as i64)
        });
    }
    pub unsafe fn to_pmutTriggerTypeClass(this: *const Self) -> *mut TriggerTypeClass {
        if (((*this).Stored) < (0_i64)) {
            return std::ptr::null_mut();
        }
        return (unsafe {
            TriggerHeap::Ptr(
                &raw const (*(unsafe { Heap_For_14(std::ptr::null_mut()) })),
                ((*this).Stored as i32),
            )
        });
    }
    pub unsafe fn Raw(this: *const Self) -> i64 {
        return ((*this).Stored);
    }
    pub unsafe fn Set_Raw(this: *mut Self, mut value: i64) {
        (*this).Stored = value;
    }
}
impl Default for CCPtr_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TriggerTypeClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_15 {
    pub Value: i64,
}
impl Default for anon_15 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TEventClass {
    pub Event: TEventType,
    pub Team: CCPtr_TeamTypeClass_,
    pub Data: anon_15,
}
impl TEventClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Event).write(TEventType_TEVENT_NONE);
        CCPtr_TeamTypeClass_::construct_1(&raw mut (*this).Team, x);
        (&raw mut (*this).Data).write(<anon_15>::default());
        (*this).Data.Value = 0_i64;
    }
    pub unsafe fn Read_INI(this: *mut Self) {
        let mut token: *const c_char = std::ptr::null();
        'switch: {
            match { (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_1)) } {
                __v if __v == 1 => {
                    token =
                        (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) }).cast_const();
                    (*this).Event = TEventType_TEVENT_NONE;
                    if !(token).is_null() {
                        (*this).Event = ((unsafe { cnc_atoi(token) }) as TEventType);
                    }
                    token =
                        (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) }).cast_const();
                    (*this).Team = {
                        let mut __v: CCPtr_TeamTypeClass_ = std::mem::zeroed();
                        CCPtr_TeamTypeClass_::construct_2(&raw mut __v, std::ptr::null_mut());
                        __v
                    };
                    (*this).Data.Value = (-1_i32 as i64);
                    if !(token).is_null() {
                        if (((*this).Event as i32) == (TEventType_TEVENT_LEAVES_MAP as i32)) {
                            (unsafe {
                                CCPtr_TeamTypeClass_::Set_Raw(
                                    &raw mut (*this).Team,
                                    ((unsafe { cnc_atoi(token) }) as i64),
                                )
                            });
                        } else {
                            (*this).Data.Value = ((unsafe { cnc_atoi(token) }) as i64);
                        }
                    }
                    break 'switch;
                }
                __v if __v == 0 => {
                    (*this).Event = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TEventType);
                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) });
                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) });
                    (*this).Team = {
                        let mut __v: CCPtr_TeamTypeClass_ = std::mem::zeroed();
                        CCPtr_TeamTypeClass_::construct_2(
                            &raw mut __v,
                            (unsafe {
                                TeamTypeClass::From_Name(
                                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        );
                        __v
                    };
                    (*this).Data.Value = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) });
                    break 'switch;
                }
                _ => {
                    (*this).Event = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TEventType);
                    (unsafe {
                        CCPtr_TeamTypeClass_::Set_Raw(
                            &raw mut (*this).Team,
                            ((unsafe {
                                cnc_atoi(
                                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }) as i64),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    break 'switch;
                }
            }
        };
    }
    pub unsafe fn Build_INI_Entry(this: *const Self, mut ptr: *mut c_char) {
        (unsafe {
            cnc_sprintf(
                ptr,
                c"%d,%d,%d".as_ptr(),
                Box::new([
                    ((*this).Event as i32).into(),
                    (unsafe {
                        TeamHeap::Logical_ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_10,
                            )),
                            ((unsafe {
                                CCPtr_TeamTypeClass_::to_pmutTeamTypeClass(&raw const (*this).Team)
                            }) as *mut TeamTypeClass)
                                .cast_const(),
                        )
                    })
                    .into(),
                    ((*this).Data.Value).into(),
                ]),
            )
        });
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
pub unsafe fn Attaches_To_19(mut event: TEventType) -> AttachType {
    let mut attach: AttachType = AttachType_ATTACH_NONE;
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_CROSS_HORIZONTAL as i32)
                || __v == (TEventType_TEVENT_CROSS_VERTICAL as i32)
                || __v == (TEventType_TEVENT_ENTERS_ZONE as i32)
                || __v == (TEventType_TEVENT_PLAYER_ENTERED as i32)
                || __v == (TEventType_TEVENT_ANY as i32)
                || __v == (TEventType_TEVENT_DISCOVERED as i32)
                || __v == (TEventType_TEVENT_NONE as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_0(_a, AttachType_ATTACH_CELL)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_SPIED as i32)
                || __v == (TEventType_TEVENT_PLAYER_ENTERED as i32)
                || __v == (TEventType_TEVENT_DISCOVERED as i32)
                || __v == (TEventType_TEVENT_DESTROYED as i32)
                || __v == (TEventType_TEVENT_ATTACKED as i32)
                || __v == (TEventType_TEVENT_ANY as i32)
                || __v == (TEventType_TEVENT_NONE as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_0(_a, AttachType_ATTACH_OBJECT)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_ENTERS_ZONE as i32)
                || __v == (TEventType_TEVENT_ANY as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_0(_a, AttachType_ATTACH_MAP)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_LOW_POWER as i32)
                || __v == (TEventType_TEVENT_EVAC_CIVILIAN as i32)
                || __v == (TEventType_TEVENT_BUILDING_EXISTS as i32)
                || __v == (TEventType_TEVENT_BUILD as i32)
                || __v == (TEventType_TEVENT_BUILD_UNIT as i32)
                || __v == (TEventType_TEVENT_BUILD_INFANTRY as i32)
                || __v == (TEventType_TEVENT_BUILD_AIRCRAFT as i32)
                || __v == (TEventType_TEVENT_NOFACTORIES as i32)
                || __v == (TEventType_TEVENT_BUILDINGS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_NBUILDINGS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_UNITS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_NUNITS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_ALL_DESTROYED as i32)
                || __v == (TEventType_TEVENT_HOUSE_DISCOVERED as i32)
                || __v == (TEventType_TEVENT_CREDITS as i32)
                || __v == (TEventType_TEVENT_THIEVED as i32)
                || __v == (TEventType_TEVENT_ANY as i32)
                || __v == (TEventType_TEVENT_FAKES_DESTROYED as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_0(_a, AttachType_ATTACH_HOUSE)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_TIME as i32)
                || __v == (TEventType_TEVENT_GLOBAL_SET as i32)
                || __v == (TEventType_TEVENT_GLOBAL_CLEAR as i32)
                || __v == (TEventType_TEVENT_MISSION_TIMER_EXPIRED as i32)
                || __v == (TEventType_TEVENT_ANY as i32)
                || __v == (TEventType_TEVENT_ALL_BRIDGES_DESTROYED as i32)
                || __v == (TEventType_TEVENT_LEAVES_MAP as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_0(_a, AttachType_ATTACH_GENERAL)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    return (attach);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_20 {
    pub Value: i64,
}
impl Default for anon_20 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TActionClass {
    pub Action: TActionType,
    pub Team: CCPtr_TeamTypeClass_,
    pub Trigger: CCPtr_TriggerTypeClass_,
    pub Data: anon_20,
}
impl TActionClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Action).write(TActionType_TACTION_NONE);
        CCPtr_TeamTypeClass_::construct_1(&raw mut (*this).Team, x);
        CCPtr_TriggerTypeClass_::construct_1(&raw mut (*this).Trigger, x);
        (&raw mut (*this).Data).write(<anon_20>::default());
        (*this).Data.Value = (-1_i32 as i64);
    }
    pub unsafe fn Detach(this: *mut Self, mut target: i32) {
        if (unsafe { Is_Target_TeamType_6(target) })
            && (((unsafe { CCPtr_TeamTypeClass_::to_pmutTeamTypeClass(&raw const (*this).Team) })
                as *mut TeamTypeClass)
                == (unsafe {
                    TeamHeap::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_10)),
                        (unsafe { Target_ID_5(target) }),
                    )
                }))
        {
            (*this).Team = {
                let mut __v: CCPtr_TeamTypeClass_ = std::mem::zeroed();
                CCPtr_TeamTypeClass_::construct_2(&raw mut __v, std::ptr::null_mut());
                __v
            };
        }
        if (unsafe { Is_Target_TriggerType_7(target) })
            && (((unsafe {
                CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(&raw const (*this).Trigger)
            }) as *mut TriggerTypeClass)
                == (unsafe {
                    TriggerHeap::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TriggerTypes_12,
                        )),
                        (unsafe { Target_ID_5(target) }),
                    )
                }))
        {
            (*this).Trigger = {
                let mut __v: CCPtr_TriggerTypeClass_ = std::mem::zeroed();
                CCPtr_TriggerTypeClass_::construct_2(&raw mut __v, std::ptr::null_mut());
                __v
            };
        }
    }
    pub unsafe fn Read_INI(this: *mut Self) {
        'switch: {
            match { (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_1)) } {
                __v if __v == 1 || __v == 0 => {
                    (*this).Action = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TActionType);
                    let mut ptr: *const c_char =
                        (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) }).cast_const();
                    (*this).Team = {
                        let mut __v: CCPtr_TeamTypeClass_ = std::mem::zeroed();
                        CCPtr_TeamTypeClass_::construct_2(
                            &raw mut __v,
                            (unsafe { TeamTypeClass::From_Name(ptr) }),
                        );
                        __v
                    };
                    (unsafe {
                        CCPtr_TriggerTypeClass_::Set_Raw(
                            &raw mut (*this).Trigger,
                            ((cnc_strdup(
                                (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                    .cast_const(),
                            )) as i64),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    break 'switch;
                }
                _ => {
                    (*this).Action = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TActionType);
                    (unsafe {
                        CCPtr_TeamTypeClass_::Set_Raw(
                            &raw mut (*this).Team,
                            ((unsafe {
                                cnc_atoi(
                                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }) as i64),
                        )
                    });
                    (unsafe {
                        CCPtr_TriggerTypeClass_::Set_Raw(
                            &raw mut (*this).Trigger,
                            ((unsafe {
                                cnc_atoi(
                                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }) as i64),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    break 'switch;
                }
            }
        };
    }
    pub unsafe fn Build_INI_Entry(this: *const Self, mut ptr: *mut c_char) {
        (unsafe {
            cnc_sprintf(
                ptr,
                c"%d,%d,%d,%d".as_ptr(),
                Box::new([
                    ((*this).Action as i32).into(),
                    (unsafe {
                        TeamHeap::Logical_ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_10,
                            )),
                            ((unsafe {
                                CCPtr_TeamTypeClass_::to_pmutTeamTypeClass(&raw const (*this).Team)
                            }) as *mut TeamTypeClass)
                                .cast_const(),
                        )
                    })
                    .into(),
                    (unsafe {
                        TriggerHeap::Logical_ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TriggerTypes_12,
                            )),
                            ((unsafe {
                                CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(
                                    &raw const (*this).Trigger,
                                )
                            }) as *mut TriggerTypeClass)
                                .cast_const(),
                        )
                    })
                    .into(),
                    ((*this).Data.Value).into(),
                ]),
            )
        });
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CAPACITY_21_SyncCell<T>(T);
impl<T> std::ops::Deref for CAPACITY_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CAPACITY_21_SyncCell<T> {}
unsafe impl<T> Send for CAPACITY_21_SyncCell<T> {}

unsafe fn __static_init_CAPACITY_21() -> CAPACITY_21_SyncCell<i32> {
    CAPACITY_21_SyncCell(unsafe {  64 
    })
}

/// The static, initialised exactly once.
pub static CAPACITY_21: std::sync::OnceLock<CAPACITY_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_21_get() -> &'static i32 {
    &CAPACITY_21.get_or_init(|| unsafe { __static_init_CAPACITY_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CAPACITY_21_get_mut() -> &'static mut i32 {
    let cell = CAPACITY_21.get_or_init(|| unsafe { __static_init_CAPACITY_21() });
    &mut (*(cell as *const CAPACITY_21_SyncCell<i32> as *mut CAPACITY_21_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass_Entry {
    pub Section: [c_char; 32],
    pub Name: [c_char; 64],
    pub Value: [c_char; 256],
}
impl Default for CCINIClass_Entry {
    fn default() -> Self {
        unsafe {
            CCINIClass_Entry {
                Section: [(0 as c_char); 32],
                Name: [(0 as c_char); 64],
                Value: [(0 as c_char); 256],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_Entry; 64],
    pub ActiveCount: i32,
}
impl CCINIClass {
    pub unsafe fn Entry_Count(this: *const Self, mut section: *const c_char) -> i32 {
        let mut count: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(i) as usize].Section.as_ptr(), section))
                        == (0))
                    {
                        count.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (count);
    }
    pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut index: i32,
    ) -> *const c_char {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(i) as usize].Section.as_ptr(), section))
                        != (0))
                    {
                        break 'for_body;
                    }
                    if ((index) == (0)) {
                        return ((*this).Entries[(i) as usize].Name).as_ptr();
                    }
                    index.postfix_dec();
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null();
    }
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: *const c_char,
        mut buffer: *mut c_char,
        mut size: i32,
    ) -> *const c_char {
        let mut value: *const c_char = defvalue;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(i) as usize].Section.as_ptr(), section))
                        == (0))
                        && ((cnc_strcmp((*this).Entries[(i) as usize].Name.as_ptr(), entry))
                            == (0))
                    {
                        value = (*this).Entries[(i) as usize].Value.as_ptr();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
        if (!((buffer).is_null())) && ((size) > (0)) {
            (unsafe {
                cnc_strncpy(
                    buffer,
                    if !((value).is_null()) {
                        value
                    } else {
                        c"".as_ptr()
                    },
                    (size as usize).wrapping_sub(1_usize),
                )
            });
            (*buffer.offset(((size) - (1)) as isize)) = ('\0' as c_char);
        }
        return (buffer).cast_const();
    }
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: *const c_char,
    ) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*this).Entries[(i) as usize].Section.as_mut_ptr()).cast_const(),
                        section,
                    )) == (0))
                        && ((cnc_strcmp(
                            ((*this).Entries[(i) as usize].Name.as_mut_ptr()).cast_const(),
                            entry,
                        )) == (0))
                    {
                        (unsafe {
                            let ___dest: *mut c_char =
                                (*this).Entries[(i) as usize].Value.as_mut_ptr();
                            let ___n: usize = (::std::mem::size_of::<[c_char; 256]>()
                                as usize)
                                .wrapping_sub(1_usize);
                            cnc_strncpy(___dest, value, ___n)
                        });
                        (*this).Entries[(i) as usize].Value[((::std::mem::size_of::<
                            [c_char; 256],
                        >()
                            as usize)
                            .wrapping_sub(1_usize))] = ('\0' as c_char);
                        return (true);
                    }
                }
                i.postfix_inc();
            }
        }
        if (((*this).ActiveCount) >= (*CAPACITY_21_get_mut()))
        {
            return (false);
        }
        let slot: *mut CCINIClass_Entry =
            &mut (*this).Entries[((*this).ActiveCount.postfix_inc()) as usize];
        (unsafe {
            let ___dest: *mut c_char = (*slot).Section.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, section, ___n)
        });
        (*slot).Section
            [((::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (unsafe {
            let ___dest: *mut c_char = (*slot).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, entry, ___n)
        });
        (*slot).Name
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (unsafe {
            let ___dest: *mut c_char = (*slot).Value.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, value, ___n)
        });
        (*slot).Value
            [((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        return (true);
    }
    pub unsafe fn Clear(this: *mut Self, mut section: *const c_char) {
        let mut out: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*this).Entries[(i) as usize].Section.as_mut_ptr()).cast_const(),
                        section,
                    )) != (0))
                    {
                        (*this).Entries[(out.postfix_inc()) as usize] =
                            (*this).Entries[(i) as usize];
                    }
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount = out;
    }
    pub unsafe fn Fixture_Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = std::mem::zeroed();
                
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
#[derive(Clone)]
pub struct TriggerTypeClass {
    // `TYPE.H:50-110`, the flattened `AbstractTypeClass` prefix the
    // translator dropped; `As_Target`, `From_Name` and `Write_INI`
    // reach these fields through the derived object.
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub IsActive: u32,
    pub IsPersistant: TriggerTypeClass_PersistantType,
    pub House: HousesType,
    pub Event1: TEventClass,
    pub Event2: TEventClass,
    pub EventControl: MultiStyleType,
    pub Action1: TActionClass,
    pub Action2: TActionClass,
    pub ActionControl: MultiStyleType,
}
impl TriggerTypeClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsPersistant).write(0_u8);
        (&raw mut (*this).House).write(0_i8);
        TEventClass::construct_1(&raw mut (*this).Event1, x);
        TEventClass::construct_1(&raw mut (*this).Event2, x);
        (&raw mut (*this).EventControl).write(0_u8);
        TActionClass::construct_1(&raw mut (*this).Action1, x);
        TActionClass::construct_1(&raw mut (*this).Action2, x);
        (&raw mut (*this).ActionControl).write(0_u8);
    }
pub unsafe fn operator_new_5(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
    /// `TYPE.H:86`: the type's INI name, restored with the flattened
    /// base prefix.
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName.as_ptr());
    }
    /// `TYPE.H:87-90`: `Set_Name`, restored with the flattened base
    /// prefix.
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        cnc_strncpy(
            ((*this).IniName.as_ptr()).cast_mut(),
            buf,
            ::std::mem::size_of::<[c_char; 24]>(),
        );
        ((*this).IniName.as_ptr().cast_mut().add(23)).write((0 as c_char));
    }
    /// The shipped default constructor (`TRIGTYPE.CPP:71-78`): the
    /// normaliser dropped the `DefaultConstructibleUnsafe` impl, so the
    /// body is restored here. `IsActive` is set by the pool's
    /// `operator new` before construction and is not clobbered.
    pub unsafe fn construct_2(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_TRIGGERTYPE);
        (&raw mut (*this).ID).write(unsafe {
            TriggerHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut TriggerTypes_12,
                )),
                this.cast_const(),
            )
        });
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        cnc_strncpy(
            (*this).IniName.as_mut_ptr(),
            c"x".as_ptr(),
            ::std::mem::size_of::<[c_char; 24]>(),
        );
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).IsPersistant).write(TriggerTypeClass_PersistantType_VOLATILE);
        (&raw mut (*this).House).write(HousesType_HOUSE_SPAIN);
        {
            let noinit = NoInitClass {};
            TEventClass::construct_1(&raw mut (*this).Event1, &noinit);
            TEventClass::construct_1(&raw mut (*this).Event2, &noinit);
        }
        (&raw mut (*this).EventControl).write(MultiStyleType_MULTI_ONLY);
        {
            let noinit = NoInitClass {};
            TActionClass::construct_1(&raw mut (*this).Action1, &noinit);
            TActionClass::construct_1(&raw mut (*this).Action2, &noinit);
        }
        (&raw mut (*this).ActionControl).write(MultiStyleType_MULTI_ONLY);
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"Trigs".as_ptr()).cast_mut();
    }
pub unsafe fn operator_new_4(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TriggerHeap::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_12)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TriggerTypeClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TriggerTypeClass)).IsActive = (false as u32);
        }
        (unsafe {
            TriggerHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_12)),
                ((ptr as *mut TriggerTypeClass) as *mut c_void),
            )
        });
    }
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (unsafe { Build_Target_3(RTTIType_RTTI_TRIGGERTYPE, (*this).ID) });
    }
pub unsafe fn Detach(this: *mut Self, mut target: i32, mut _a1: bool) {
        (unsafe { TActionClass::Detach(&raw mut (*this).Action1, target) });
        (unsafe { TActionClass::Detach(&raw mut (*this).Action2, target) });
    }
pub unsafe fn Attaches_To(this: *const Self) -> AttachType {
        let mut attach: AttachType = (unsafe { Attaches_To_19((*this).Event1.Event) });
        if (((*this).EventControl as i32) != (MultiStyleType_MULTI_ONLY as i32)) {
            attach = (unsafe {
                let _a: AttachType = attach;
                operator_bitor_0(_a, (unsafe { Attaches_To_19((*this).Event2.Event) }))
            });
        }
        return (attach);
    }
pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut trigger: *mut TriggerTypeClass = std::ptr::null_mut();
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut len: i32 = (unsafe {
            CCINIClass::Entry_Count(
                &raw const (*ini),
                (unsafe { TriggerTypeClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (len)) {
                'for_body: {
                    let mut entry: *const c_char = (unsafe {
                        CCINIClass::Get_Entry(
                            &raw const (*ini),
                            (unsafe { TriggerTypeClass::INI_Name() }).cast_const(),
                            index,
                        )
                    });
                    trigger = {
                        let __p: *mut TriggerTypeClass =
                            TriggerTypeClass::operator_new_4(
                                ::std::mem::size_of::<TriggerTypeClass>(),
                            ) as *mut TriggerTypeClass;
                        if !__p.is_null() {
                            TriggerTypeClass::construct_2(__p);
                        }
                        __p
                    };
                    (unsafe {
                        let _buffer: *mut c_char = buf.as_mut_ptr();
                        let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                        CCINIClass::Get_String(
                            &raw const (*ini),
                            (unsafe { TriggerTypeClass::INI_Name() }).cast_const(),
                            entry,
                            std::ptr::null(),
                            _buffer,
                            _size,
                        )
                    });
                    (unsafe {
                        TriggerTypeClass::Fill_In(
                            &raw mut (*trigger),
                            (entry as *mut c_char),
                            buf.as_mut_ptr(),
                        )
                    });
                }
                index.postfix_inc();
            }
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_1)) < (2)) {
            {
                let mut trig_index: i32 = 0;
                'loop_: while ((trig_index)
                    < (unsafe {
                        TriggerHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TriggerTypes_12,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut trigger: *mut TriggerTypeClass = (unsafe {
                            TriggerHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TriggerTypes_12,
                                )),
                                trig_index,
                            )
                        });
                        let mut ptr: *mut c_char = ((unsafe {
                            CCPtr_TriggerTypeClass_::Raw(&raw const (*trigger).Action1.Trigger)
                        })
                            as *mut c_char);
                        if !(ptr).is_null() {
                            (*trigger).Action1.Trigger = {
                                let mut __v: CCPtr_TriggerTypeClass_ =
                                    std::mem::zeroed();
                                CCPtr_TriggerTypeClass_::construct_2(
                                    &raw mut __v,
                                    (unsafe { TriggerTypeClass::From_Name((ptr).cast_const()) }),
                                );
                                __v
                            };
                            cnc_free((ptr as *mut c_void));
                        }
                        ptr = ((unsafe {
                            CCPtr_TriggerTypeClass_::Raw(&raw const (*trigger).Action2.Trigger)
                        }) as *mut c_char);
                        if !(ptr).is_null() {
                            (*trigger).Action2.Trigger = {
                                let mut __v: CCPtr_TriggerTypeClass_ =
                                    std::mem::zeroed();
                                CCPtr_TriggerTypeClass_::construct_2(
                                    &raw mut __v,
                                    (unsafe { TriggerTypeClass::From_Name((ptr).cast_const()) }),
                                );
                                __v
                            };
                            cnc_free((ptr as *mut c_void));
                        }
                    }
                    trig_index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut c_char,
        mut entry: *mut c_char,
    ) {
        ();
        (unsafe { TriggerTypeClass::Set_Name(this, (name).cast_const()) });
        (*this).IsPersistant =
            ((unsafe { cnc_atoi((unsafe { strtok_16(entry, c",".as_ptr()) }).cast_const()) })
                as TriggerTypeClass_PersistantType);
        (*this).House = ((unsafe {
            cnc_atoi((unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as HousesType);
        (*this).EventControl = ((unsafe {
            cnc_atoi((unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as MultiStyleType);
        (*this).ActionControl = ((unsafe {
            cnc_atoi((unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as MultiStyleType);
        (unsafe { TEventClass::Read_INI(&raw mut (*this).Event1) });
        (unsafe { TEventClass::Read_INI(&raw mut (*this).Event2) });
        (unsafe { TActionClass::Read_INI(&raw mut (*this).Action1) });
        (unsafe { TActionClass::Read_INI(&raw mut (*this).Action2) });
    }
pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe { CCINIClass::Clear(&raw mut (*ini), c"Triggers".as_ptr()) });
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { TriggerTypeClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TriggerHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TriggerTypes_12,
                        )),
                    )
                }))
            {
                'for_body: {
                    let mut buf: [c_char; 256] = [(0 as c_char); 256];
                    let mut trigger: *mut TriggerTypeClass = (unsafe {
                        TriggerHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TriggerTypes_12,
                            )),
                            index,
                        )
                    });
                    (unsafe {
                        TriggerTypeClass::Build_INI_Entry(
                            &raw const (*(trigger).cast_const()),
                            buf.as_mut_ptr(),
                        )
                    });
                    (unsafe {
                        CCINIClass::Put_String(
                            &raw mut (*ini),
                            (unsafe { TriggerTypeClass::INI_Name() }).cast_const(),
                            ((*trigger).IniName.as_mut_ptr()).cast_const(),
                            (buf.as_mut_ptr()).cast_const(),
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Build_INI_Entry(this: *const Self, mut buffer: *mut c_char) {
        (unsafe {
            cnc_sprintf(
                buffer,
                c"%d,%d,%d,%d,".as_ptr(),
                Box::new([
                    ((*this).IsPersistant as i32).into(),
                    ((*this).House as i32).into(),
                    ((*this).EventControl as i32).into(),
                    ((*this).ActionControl as i32).into(),
                ]),
            )
        });
        buffer = (buffer).wrapping_add(cnc_strlen((buffer).cast_const()) as usize);
        (unsafe { TEventClass::Build_INI_Entry(&raw const (*this).Event1, buffer) });
        (unsafe { cnc_strcat(buffer, c",".as_ptr()) });
        buffer = (buffer).wrapping_add(cnc_strlen((buffer).cast_const()) as usize);
        (unsafe { TEventClass::Build_INI_Entry(&raw const (*this).Event2, buffer) });
        (unsafe { cnc_strcat(buffer, c",".as_ptr()) });
        buffer = (buffer).wrapping_add(cnc_strlen((buffer).cast_const()) as usize);
        (unsafe { TActionClass::Build_INI_Entry(&raw const (*this).Action1, buffer) });
        (unsafe { cnc_strcat(buffer, c",".as_ptr()) });
        buffer = (buffer).wrapping_add(cnc_strlen((buffer).cast_const()) as usize);
        (unsafe { TActionClass::Build_INI_Entry(&raw const (*this).Action2, buffer) });
    }
pub unsafe fn Init() {
        (unsafe {
            TriggerHeap::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_12)),
            )
        });
    }
pub unsafe fn From_Name(mut name: *const c_char) -> *mut TriggerTypeClass {
        if !((name).is_null()) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TriggerHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TriggerTypes_12,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe {
                            stricmp_2(
                                (unsafe {
                                    TriggerTypeClass::Name(
                                        &raw const (*(unsafe {
                                            TriggerHeap::Ptr(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut TriggerTypes_12,
                                                )),
                                                index,
                                            )
                                        })),
                                    )
                                }),
                                name,
                            )
                        }) == (0))
                        {
                            return (unsafe {
                                TriggerHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TriggerTypes_12,
                                    )),
                                    index,
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
}

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TRIGTYPE.CPP` names the INI-format counter and the team/trigger-type
// heaps through `function.h`/`EXTERNS.H`; the event/action parsers reach
// the same heaps. They are defined here so the shipped bodies keep their
// spelling; `lib.rs` drives them through the accessors below, and the
// C++ harness drives its own definitions from
// `cpp/extracted/trigtype/trigtypestub.cpp`.
// ---------------------------------------------------------------------------

/// `EXTERNS.H:92`'s INI-format counter; the shipped default is 0
/// (`GLOBALS.CPP:162`).
pub static mut NewINIFormat_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H`'s `TeamTypes` heap.
pub static mut TeamTypes_10: std::cell::LazyCell<TeamHeap> =
    std::cell::LazyCell::new(|| TeamHeap::default());

/// `EXTERNS.H`'s `TriggerTypes` heap.
pub static mut TriggerTypes_12: std::cell::LazyCell<TriggerHeap> =
    std::cell::LazyCell::new(|| TriggerHeap::default());

/// The shipped `strtok` is the C library's; the fixture is the crate's
/// equivalent (`crate::cnc_strtok`), the same stand-in the `ccini` and
/// `base` modules use.
pub unsafe fn strtok_16(s: *mut c_char, delim: *const c_char) -> *mut c_char {
    crate::cnc_strtok(s, delim)
}

pub unsafe fn __cpp2rust_init_globals() {
    *CAPACITY_9_get();
    *CAPACITY_11_get();
    *CAPACITY_21_get();
}
