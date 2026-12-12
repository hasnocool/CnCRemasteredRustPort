use std::ffi::{c_char};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type MissionType = i8;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
#[repr(C)]
#[derive(Clone)]
pub struct TCountDownTimerClass {
    pub Started: i32,
    pub DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
        (*this).DelayTime = set;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Started = -1_i32;
        (*this).DelayTime = 0;
    }
    pub unsafe fn Get_Start(this: *const Self) -> i32 {
        return ((*this).Started);
    }
    pub unsafe fn Get_Delay(this: *const Self) -> i32 {
        return ((*this).DelayTime);
    }
    pub unsafe fn Active(this: *const Self) -> bool {
        return (((*this).Started) != (-1_i32));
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
    pub unsafe fn operator_assign_11(this: *mut Self, mut set: i32) -> *mut TCountDownTimerClass {
        (unsafe { TCountDownTimerClass::Set(this, set) });
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Strength: i16,
    pub AICalls: i32,
}
impl ObjectClass {
    pub unsafe fn AI(this: *mut Self) {
        (*this).AICalls.postfix_inc();
    }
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
#[derive(Clone)]
pub struct MissionClass {
    pub Strength: i16,
    pub AICalls: i32,

    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
}
impl MissionClass {
pub unsafe fn Mission_Sleep(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Ambush(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Attack(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Capture(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Guard(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Harvest(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Hunt(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Timed_Hunt(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Move(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Retreat(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Return(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Stop(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Unload(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Enter(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Construction(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Repair(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Mission_Missile(&mut self) -> i32 {
        return ((15) * (30));
    }
pub unsafe fn Set_Mission(&mut self, mission: MissionType) {
        self.Mission = mission;
        self.MissionQueue = MissionType_MISSION_NONE;
    }
pub unsafe fn Get_Mission(&self) -> MissionType {
        return (if ((self.Mission as i32) == (MissionType_MISSION_NONE as i32)) {
            self.MissionQueue
        } else {
            self.Mission
        });
    }
pub unsafe fn AI(&mut self) {
        (unsafe { ObjectClass::AI((self as *mut MissionClass) as *mut ObjectClass) });
        if ((unsafe { TCountDownTimerClass::Expired(&raw const self.Timer) }) != 0)
            && ((self.Strength as i32) > (0))
        {
            'switch: {
                match { (self.Mission as i32) } {
                    __v if __v == (MissionType_MISSION_GUARD as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Guard() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ENTER as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Enter() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CONSTRUCTION as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Construction() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_DECONSTRUCTION as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Deconstruction() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CAPTURE as i32)
                        || __v == (MissionType_MISSION_SABOTAGE as i32) =>
                    {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Capture() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_MOVE as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Move() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ATTACK as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Attack() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETREAT as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Retreat() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HARVEST as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Harvest() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_GUARD_AREA as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Guard_Area() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETURN as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Return() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_STOP as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Stop() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_AMBUSH as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Ambush() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HUNT as i32)
                        || __v == (MissionType_MISSION_RESCUE as i32) =>
                    {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Hunt() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_TIMED_HUNT as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Timed_Hunt() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_UNLOAD as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Unload() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_REPAIR as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Repair() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_MISSILE as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Missile() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Sleep() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                }
            };
        }
    }
pub unsafe fn Commence(&mut self) -> bool {
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.Mission = self.MissionQueue;
            self.MissionQueue = MissionType_MISSION_NONE;
            (unsafe { TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, 0) });
            self.Status = (0 as c_char);
            return (true);
        }
        return (false);
    }
pub unsafe fn Assign_Mission(&mut self, mut order: MissionType) {
        if ((order as i32) == (MissionType_MISSION_NONE as i32))
            || ((self.Mission as i32) == (order as i32))
        {
            return;
        }
        self.MissionQueue = order;
    }
pub unsafe fn Mission_From_Name(mut name: *const c_char) -> MissionType {
        let mut order: MissionType = 0_i8;
        if !(name).is_null() {
            order = MissionType_MISSION_FIRST;
            'loop_: while ((order as i32) < (MissionType_MISSION_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_2(
                            (*Missions_1_get_mut())
                                [(order) as usize],
                            name,
                        )
                    }) == (0))
                    {
                        return (order);
                    }
                }
                order = (((order as i32) + (1)) as MissionType);
            }
        }
        return (MissionType_MISSION_NONE);
    }
pub unsafe fn Mission_Name(mut mission: MissionType) -> *const c_char {
        return (if ((mission as i32) == (MissionType_MISSION_NONE as i32)) {
            c"None".as_ptr()
        } else {
            (*Missions_1_get_mut())[(mission) as usize]
        });
    }
pub unsafe fn Override_Mission(&mut self, mission: MissionType, _a1: u16, _a2: u16) {
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.SuspendedMission = self.MissionQueue;
        } else {
            self.SuspendedMission = self.Mission;
        }
        (unsafe { self.Assign_Mission(mission) });
    }
pub unsafe fn Restore_Mission(&mut self) -> bool {
        if ((self.SuspendedMission as i32) != (MissionType_MISSION_NONE as i32)) {
            (unsafe {
                let _order: MissionType = self.SuspendedMission;
                self.Assign_Mission(_order)
            });
            self.SuspendedMission = MissionType_MISSION_NONE;
            return (true);
        }
        return (false);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Missions_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Missions_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Missions_1_SyncCell<T> {}
unsafe impl<T> Send for Missions_1_SyncCell<T> {}

unsafe fn __static_init_Missions_1() -> Missions_1_SyncCell<[*const c_char; 22]> {
    Missions_1_SyncCell(unsafe {
        [
            c"Sleep".as_ptr(),
            c"Attack".as_ptr(),
            c"Move".as_ptr(),
            c"Retreat".as_ptr(),
            c"Guard".as_ptr(),
            c"Sticky".as_ptr(),
            c"Enter".as_ptr(),
            c"Capture".as_ptr(),
            c"Harvest".as_ptr(),
            c"Area Guard".as_ptr(),
            c"Return".as_ptr(),
            c"Stop".as_ptr(),
            c"Ambush".as_ptr(),
            c"Hunt".as_ptr(),
            c"Timed Hunt".as_ptr(),
            c"Unload".as_ptr(),
            c"Sabotage".as_ptr(),
            c"Construction".as_ptr(),
            c"Selling".as_ptr(),
            c"Repair".as_ptr(),
            c"Rescue".as_ptr(),
            c"Missile".as_ptr(),
        ]

    })
}

/// The static, initialised exactly once.
pub static Missions_1: std::sync::OnceLock<Missions_1_SyncCell<[*const c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Missions_1_get() -> &'static [*const c_char; 22] {
    &Missions_1.get_or_init(|| unsafe { __static_init_Missions_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Missions_1_get_mut() -> &'static mut [*const c_char; 22] {
    let cell = Missions_1.get_or_init(|| unsafe { __static_init_Missions_1() });
    &mut (*(cell as *const Missions_1_SyncCell<[*const c_char; 22]> as *mut Missions_1_SyncCell<[*const c_char; 22]>)).0
}

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `MISSION.CPP` names `Frame` and `stricmp`, and `function.h`/`EXTERNS.H`
// supply them in the shipped tree. They are defined here so the shipped bodies
// keep their spelling; `lib.rs` drives the clock through the accessor below,
// and the C++ harness drives its own definition from
// `cpp/extracted/mission_td/missionstub.cpp`.
// ---------------------------------------------------------------------------

/// `EXTERNS.H:112`'s frame clock, the shipped four-byte `long`.
pub static mut Frame_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// The frame clock, as the shipped `cnc_long` global.
pub unsafe fn mission_td_frame_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)
}

/// The MSVC CRT `char` case-insensitive compare `Mission_From_Name` calls.
pub unsafe fn stricmp_2(a: *const c_char, b: *const c_char) -> i32 {
    crate::libcshim::cnc_strcasecmp(a, b)
}

/// The shipped default constructor the normaliser dropped (it arrived as a
/// `DefaultConstructibleUnsafe` impl). `MISSION.CPP:65-71`: the base
/// `ObjectClass` zeroes, then `Status = 0`, `Timer = 0`, and the three mission
/// slots at `MISSION_NONE`.
impl MissionClass {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).AICalls).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).Timer, 0);
        (*this).Status = 0 as c_char;
        TCountDownTimerClass::operator_assign_11(&raw mut (*this).Timer, 0);
        (*this).Mission = MissionType_MISSION_NONE;
        (*this).SuspendedMission = MissionType_MISSION_NONE;
        (*this).MissionQueue = MissionType_MISSION_NONE;
    }
}

impl Default for MissionClass {
    fn default() -> Self {
        unsafe {
            let mut value: MissionClass = std::mem::zeroed();
            MissionClass::construct(&raw mut value);
            value
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *Missions_1_get();
}
