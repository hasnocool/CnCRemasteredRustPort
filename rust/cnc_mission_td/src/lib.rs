//! `MissionClass` -- `TIBERIANDAWN/MISSION.CPP`, translated.
//!
//! The Tiberian Dawn mission state machine: 179 own live lines. The class
//! tracks the current mission, a queued mission, a suspended mission (the
//! override pair) and a countdown timer that paces the mission handler. The
//! bodies are:
//!
//! * the default constructor (`MISSION.CPP:65-71`) -- status and timer zero,
//!   the three mission slots at `MISSION_NONE`;
//! * nineteen mission-delay stubs, each `TICKS_PER_SECOND * 30` = 450 frames;
//! * `Set_Mission`/`Get_Mission` -- `Get_Mission` answers the queue when the
//!   current mission is `MISSION_NONE`;
//! * `AI` -- the base `ObjectClass::AI` first, then the
//!   `Timer.Expired() && Strength > 0` gate and the mission switch;
//! * `Commence`/`Assign_Mission` -- the queue is only taken when a mission is
//!   queued, and `Assign_Mission` only queues a different, non-`NONE` mission;
//! * `Mission_From_Name`/`Mission_Name` over the shipped 22-slot table;
//! * `Override_Mission`/`Restore_Mission` over the suspended slot.
//!
//! `MISSION.CPP` includes `function.h`, the 12,694-line umbrella; measured,
//! the live lines reach only its base `ObjectClass` (`AI` and `Strength`), the
//! mission enum, the countdown timer, `Frame` and `stricmp`. Those are
//! de-virtualised in `cpp/extracted/mission_td/missionstub.h`: the base `AI`
//! is recorded in `AICalls` rather than the object-model runtime, and the
//! timer is the shipped `FTIMER.H:41-87` body with four-byte counters.
//!
//! The shipped values the parity test pins: `MISSION_NONE` -1,
//! `MISSION_SLEEP` 0, `MISSION_ATTACK` 1, `MISSION_MOVE` 2, `MISSION_RETREAT`
//! 3, `MISSION_GUARD` 4, `MISSION_STICKY` 5, `MISSION_ENTER` 6,
//! `MISSION_CAPTURE` 7, `MISSION_HARVEST` 8, `MISSION_GUARD_AREA` 9,
//! `MISSION_RETURN` 10, `MISSION_STOP` 11, `MISSION_AMBUSH` 12,
//! `MISSION_HUNT` 13, `MISSION_TIMED_HUNT` 14, `MISSION_UNLOAD` 15,
//! `MISSION_SABOTAGE` 16, `MISSION_CONSTRUCTION` 17, `MISSION_DECONSTRUCTION`
//! 18, `MISSION_REPAIR` 19, `MISSION_RESCUE` 20, `MISSION_MISSILE` 21,
//! `MISSION_COUNT` 22.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{MissionClass, MissionType, ObjectClass, TCountDownTimerClass};

/// `DEFINES.H:2146-2147`'s clock.
pub const TICKS_PER_SECOND: i32 = 15;
pub const TICKS_PER_MINUTE: i32 = TICKS_PER_SECOND * 60;

/// The shipped mission values, read off `DEFINES.H:485-513`.
pub const MISSION_NONE: MissionType = generated::MissionType_MISSION_NONE;
pub const MISSION_SLEEP: MissionType = generated::MissionType_MISSION_SLEEP;
pub const MISSION_ATTACK: MissionType = generated::MissionType_MISSION_ATTACK;
pub const MISSION_MOVE: MissionType = generated::MissionType_MISSION_MOVE;
pub const MISSION_RETREAT: MissionType = generated::MissionType_MISSION_RETREAT;
pub const MISSION_GUARD: MissionType = generated::MissionType_MISSION_GUARD;
pub const MISSION_STICKY: MissionType = generated::MissionType_MISSION_STICKY;
pub const MISSION_ENTER: MissionType = generated::MissionType_MISSION_ENTER;
pub const MISSION_CAPTURE: MissionType = generated::MissionType_MISSION_CAPTURE;
pub const MISSION_HARVEST: MissionType = generated::MissionType_MISSION_HARVEST;
pub const MISSION_GUARD_AREA: MissionType = generated::MissionType_MISSION_GUARD_AREA;
pub const MISSION_RETURN: MissionType = generated::MissionType_MISSION_RETURN;
pub const MISSION_STOP: MissionType = generated::MissionType_MISSION_STOP;
pub const MISSION_AMBUSH: MissionType = generated::MissionType_MISSION_AMBUSH;
pub const MISSION_HUNT: MissionType = generated::MissionType_MISSION_HUNT;
pub const MISSION_TIMED_HUNT: MissionType = generated::MissionType_MISSION_TIMED_HUNT;
pub const MISSION_UNLOAD: MissionType = generated::MissionType_MISSION_UNLOAD;
pub const MISSION_SABOTAGE: MissionType = generated::MissionType_MISSION_SABOTAGE;
pub const MISSION_CONSTRUCTION: MissionType = generated::MissionType_MISSION_CONSTRUCTION;
pub const MISSION_DECONSTRUCTION: MissionType = generated::MissionType_MISSION_DECONSTRUCTION;
pub const MISSION_REPAIR: MissionType = generated::MissionType_MISSION_REPAIR;
pub const MISSION_RESCUE: MissionType = generated::MissionType_MISSION_RESCUE;
pub const MISSION_MISSILE: MissionType = generated::MissionType_MISSION_MISSILE;
pub const MISSION_COUNT: MissionType = generated::MissionType_MISSION_COUNT;
pub const MISSION_FIRST: MissionType = generated::MissionType_MISSION_FIRST;

/// The frame clock the countdown timer reads.
pub fn set_frame(value: i32) {
    unsafe {
        *generated::mission_td_frame_mut() = value;
    }
}

pub fn frame() -> i32 {
    unsafe { *generated::mission_td_frame_mut() }
}

/// A mission object with the flattened `ObjectClass` prefix.
#[derive(Clone)]
pub struct Mission {
    raw: MissionClass,
}

impl Mission {
    /// The shipped default constructor.
    pub fn new() -> Self {
        let mut raw: MissionClass = unsafe { std::mem::zeroed() };
        unsafe {
            MissionClass::construct(&raw mut raw);
        }
        Mission { raw }
    }

    pub fn mission(&self) -> MissionType {
        self.raw.Mission
    }

    pub fn suspended_mission(&self) -> MissionType {
        self.raw.SuspendedMission
    }

    pub fn mission_queue(&self) -> MissionType {
        self.raw.MissionQueue
    }

    pub fn status(&self) -> i8 {
        self.raw.Status
    }

    pub fn strength(&self) -> i16 {
        self.raw.Strength
    }

    pub fn set_strength(&mut self, value: i16) {
        self.raw.Strength = value;
    }

    /// The base `AI` call counter, the differential's observation.
    pub fn ai_calls(&self) -> i32 {
        self.raw.AICalls
    }

    /// The timer's remaining ticks, as `TCountDownTimerClass::Time`.
    pub fn timer_value(&self) -> i32 {
        unsafe { TCountDownTimerClass::Time(&raw const self.raw.Timer) }
    }

    /// The timer's stored delay, as `TCountDownTimerClass::Get_Delay`.
    pub fn timer_delay(&self) -> i32 {
        unsafe { TCountDownTimerClass::Get_Delay(&raw const self.raw.Timer) }
    }

    pub fn timer_started(&self) -> i32 {
        unsafe { TCountDownTimerClass::Get_Start(&raw const self.raw.Timer) }
    }

    pub fn set_timer(&mut self, value: i32) {
        unsafe {
            TCountDownTimerClass::operator_assign_11(&raw mut self.raw.Timer, value);
        }
    }

    pub fn set_mission(&mut self, mission: MissionType) {
        unsafe {
            self.raw.Set_Mission(mission);
        }
    }

    pub fn get_mission(&self) -> MissionType {
        unsafe { self.raw.Get_Mission() }
    }

    pub fn ai(&mut self) {
        unsafe {
            self.raw.AI();
        }
    }

    pub fn commence(&mut self) -> bool {
        unsafe { self.raw.Commence() }
    }

    pub fn assign_mission(&mut self, mission: MissionType) {
        unsafe {
            self.raw.Assign_Mission(mission);
        }
    }

    pub fn override_mission(&mut self, mission: MissionType) {
        unsafe {
            self.raw.Override_Mission(mission, 0, 0);
        }
    }

    pub fn restore_mission(&mut self) -> bool {
        unsafe { self.raw.Restore_Mission() }
    }

    /// `Mission_From_Name`; `None` is the shipped null name.
    pub fn mission_from_name(name: Option<&str>) -> MissionType {
        match name {
            None => unsafe { MissionClass::Mission_From_Name(std::ptr::null()) },
            Some(text) => {
                let mut buffer: Vec<u8> = text.as_bytes().to_vec();
                buffer.push(0);
                unsafe {
                    MissionClass::Mission_From_Name(buffer.as_ptr() as *const std::ffi::c_char)
                }
            }
        }
    }

    /// `Mission_Name`; the shipped `"None"` for `MISSION_NONE`.
    pub fn mission_name(mission: MissionType) -> &'static str {
        unsafe {
            let ptr = MissionClass::Mission_Name(mission);
            std::ffi::CStr::from_ptr(ptr).to_str().unwrap_or("")
        }
    }

    /// Each of the nineteen mission-delay stubs, by mission index. The
    /// dispatch table mirrors the shipped `AI` switch's method choice.
    pub fn mission_delay(&mut self, mission: MissionType) -> i32 {
        unsafe {
            match mission {
                MISSION_SLEEP | MISSION_STICKY => self.raw.Mission_Sleep(),
                MISSION_GUARD => self.raw.Mission_Guard(),
                MISSION_ENTER => self.raw.Mission_Enter(),
                MISSION_CONSTRUCTION => self.raw.Mission_Construction(),
                MISSION_DECONSTRUCTION => self.raw.Mission_Deconstruction(),
                MISSION_CAPTURE | MISSION_SABOTAGE => self.raw.Mission_Capture(),
                MISSION_MOVE => self.raw.Mission_Move(),
                MISSION_ATTACK => self.raw.Mission_Attack(),
                MISSION_RETREAT => self.raw.Mission_Retreat(),
                MISSION_HARVEST => self.raw.Mission_Harvest(),
                MISSION_GUARD_AREA => self.raw.Mission_Guard_Area(),
                MISSION_RETURN => self.raw.Mission_Return(),
                MISSION_STOP => self.raw.Mission_Stop(),
                MISSION_AMBUSH => self.raw.Mission_Ambush(),
                MISSION_HUNT | MISSION_RESCUE => self.raw.Mission_Hunt(),
                MISSION_TIMED_HUNT => self.raw.Mission_Timed_Hunt(),
                MISSION_UNLOAD => self.raw.Mission_Unload(),
                MISSION_REPAIR => self.raw.Mission_Repair(),
                MISSION_MISSILE => self.raw.Mission_Missile(),
                _ => self.raw.Mission_Sleep(),
            }
        }
    }
}

impl Default for Mission {
    fn default() -> Self {
        Mission::new()
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_mission_td_new() -> *mut Mission {
    Box::into_raw(Box::new(Mission::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_destroy(mission: *mut Mission) {
    if !mission.is_null() {
        drop(Box::from_raw(mission));
    }
}

#[no_mangle]
pub extern "C" fn cnc_mission_td_set_frame(value: i32) {
    set_frame(value)
}

#[no_mangle]
pub extern "C" fn cnc_mission_td_get_frame() -> i32 {
    frame()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_mission(mission: *const Mission) -> i32 {
    (*mission).mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_suspended_mission(mission: *const Mission) -> i32 {
    (*mission).suspended_mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_mission_queue(mission: *const Mission) -> i32 {
    (*mission).mission_queue() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_status(mission: *const Mission) -> i32 {
    (*mission).status() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_strength(mission: *const Mission) -> i32 {
    (*mission).strength() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_set_strength(mission: *mut Mission, value: i32) {
    (*mission).set_strength(value as i16)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_ai_calls(mission: *const Mission) -> i32 {
    (*mission).ai_calls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_timer_value(mission: *const Mission) -> i32 {
    (*mission).timer_value()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_timer_delay(mission: *const Mission) -> i32 {
    (*mission).timer_delay()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_timer_started(mission: *const Mission) -> i32 {
    (*mission).timer_started()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_set_timer(mission: *mut Mission, value: i32) {
    (*mission).set_timer(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_set_mission(mission: *mut Mission, value: i32) {
    (*mission).set_mission(value as MissionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_get_mission(mission: *const Mission) -> i32 {
    (*mission).get_mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_ai(mission: *mut Mission) {
    (*mission).ai()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_commence(mission: *mut Mission) -> i32 {
    (*mission).commence() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_assign_mission(mission: *mut Mission, value: i32) {
    (*mission).assign_mission(value as MissionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_override_mission(mission: *mut Mission, value: i32) {
    (*mission).override_mission(value as MissionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_restore_mission(mission: *mut Mission) -> i32 {
    (*mission).restore_mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_mission_from_name(name: *const std::ffi::c_char) -> i32 {
    MissionClass::Mission_From_Name(name) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_mission_name(value: i32) -> *const std::ffi::c_char {
    MissionClass::Mission_Name(value as MissionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_td_mission_delay(mission: *mut Mission, value: i32) -> i32 {
    (*mission).mission_delay(value as MissionType)
}
