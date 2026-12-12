//! `MissionClass` and `MissionControlClass` -- `REDALERT/MISSION.CPP`,
//! translated.
//!
//! The Red Alert mission state machine: 217 own live lines. The bodies are:
//!
//! * `MissionClass(RTTIType, int)` -- the base rtti/id constructor, the three
//!   mission slots at `MISSION_NONE`, status and timer zero;
//! * eighteen mission-delay stubs, each `TICKS_PER_SECOND * 30` = 450 frames
//!   (there is no `Mission_Timed_Hunt` in the Red Alert tree);
//! * `Set_Mission`/`Get_Mission` -- `Get_Mission` answers the queue when the
//!   current mission is `MISSION_NONE`;
//! * `AI` -- the base `ObjectClass::AI`, the
//!   infantry/unit/vessel + `Height > 0` paralysis return, then the
//!   `Timer == 0 && Strength > 0` gate and the mission switch;
//! * `Commence`/`Assign_Mission` -- `MISSION_QMOVE` is translated to
//!   `MISSION_MOVE` before the difference test;
//! * `Mission_From_Name`/`Mission_Name` over the shipped 23-slot table;
//! * `Override_Mission`/`Restore_Mission` over the suspended slot;
//! * `Is_Recruitable_Mission` over the `MissionControl` table;
//! * `MissionControlClass`'s constructor, `Name`, and `Read_INI`.
//!
//! `MISSION.CPP` includes `function.h`, the 17,597-line umbrella; measured,
//! the live lines reach only `ObjectClass` (`RTTI`/`What_Am_I`, `Height`,
//! `Strength`, the base `AI`), `CCINIClass`'s three readers, the enums,
//! `fixed`, the `Missions`/`MissionControl` tables, `Frame` and `stricmp`.
//! Those are de-virtualised in `cpp/extracted/mission/missionstub.h`: the base
//! `AI` is recorded in `AICalls`, the timer is the shipped `CDTimerClass`
//! arithmetic with four-byte counters, and the INI table is the fixture.
//!
//! The shipped values the parity test pins: `MISSION_NONE` -1,
//! `MISSION_SLEEP` 0, `MISSION_ATTACK` 1, `MISSION_MOVE` 2, `MISSION_QMOVE` 3,
//! `MISSION_RETREAT` 4, `MISSION_GUARD` 5, `MISSION_STICKY` 6,
//! `MISSION_ENTER` 7, `MISSION_CAPTURE` 8, `MISSION_HARVEST` 9,
//! `MISSION_GUARD_AREA` 10, `MISSION_RETURN` 11, `MISSION_STOP` 12,
//! `MISSION_AMBUSH` 13, `MISSION_HUNT` 14, `MISSION_UNLOAD` 15,
//! `MISSION_SABOTAGE` 16, `MISSION_CONSTRUCTION` 17, `MISSION_DECONSTRUCTION`
//! 18, `MISSION_REPAIR` 19, `MISSION_RESCUE` 20, `MISSION_MISSILE` 21,
//! `MISSION_HARMLESS` 22, `MISSION_COUNT` 23.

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

pub use generated::{
    fixed, CCINIClass, CDTimerClass_FrameTimerClass_, MissionClass, MissionControlClass,
    MissionType, ObjectClass, RTTIType,
};

/// `DEFINES.H:2146-2147`'s clock.
pub const TICKS_PER_SECOND: i32 = 15;
pub const TICKS_PER_MINUTE: i32 = TICKS_PER_SECOND * 60;

/// The shipped mission values, read off `DEFINES.H:485-513`.
pub const MISSION_NONE: MissionType = generated::MissionType_MISSION_NONE;
pub const MISSION_SLEEP: MissionType = generated::MissionType_MISSION_SLEEP;
pub const MISSION_ATTACK: MissionType = generated::MissionType_MISSION_ATTACK;
pub const MISSION_MOVE: MissionType = generated::MissionType_MISSION_MOVE;
pub const MISSION_QMOVE: MissionType = generated::MissionType_MISSION_QMOVE;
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
pub const MISSION_UNLOAD: MissionType = generated::MissionType_MISSION_UNLOAD;
pub const MISSION_SABOTAGE: MissionType = generated::MissionType_MISSION_SABOTAGE;
pub const MISSION_CONSTRUCTION: MissionType = generated::MissionType_MISSION_CONSTRUCTION;
pub const MISSION_DECONSTRUCTION: MissionType = generated::MissionType_MISSION_DECONSTRUCTION;
pub const MISSION_REPAIR: MissionType = generated::MissionType_MISSION_REPAIR;
pub const MISSION_RESCUE: MissionType = generated::MissionType_MISSION_RESCUE;
pub const MISSION_MISSILE: MissionType = generated::MissionType_MISSION_MISSILE;
pub const MISSION_HARMLESS: MissionType = generated::MissionType_MISSION_HARMLESS;
pub const MISSION_COUNT: MissionType = generated::MissionType_MISSION_COUNT;
pub const MISSION_FIRST: MissionType = generated::MissionType_MISSION_FIRST;

/// The shipped rtti values the paralysis test names (`DEFINES.H:421-456`).
pub const RTTI_NONE: RTTIType = generated::RTTIType_RTTI_NONE;
pub const RTTI_INFANTRY: RTTIType = generated::RTTIType_RTTI_INFANTRY;
pub const RTTI_UNIT: RTTIType = generated::RTTIType_RTTI_UNIT;
pub const RTTI_VESSEL: RTTIType = generated::RTTIType_RTTI_VESSEL;
pub const RTTI_COUNT: RTTIType = generated::RTTIType_RTTI_COUNT;

/// The frame clock the countdown timer reads.
pub fn set_frame(value: i32) {
    unsafe {
        *generated::mission_frame_mut() = value;
    }
}

pub fn frame() -> i32 {
    unsafe { *generated::mission_frame_mut() }
}

/// The `MissionControl` table entry, at the shipped defaults.
pub fn control(index: usize) -> &'static mut MissionControlClass {
    unsafe {
        let table = std::cell::LazyCell::force_mut(&mut *&raw mut generated::MissionControl_7);
        &mut table[index]
    }
}

/// Reset one table slot to the shipped `MissionControlClass` defaults.
pub fn control_reset(index: usize) {
    unsafe {
        MissionControlClass::construct(&raw mut *control(index));
    }
}

/// `MissionClass::Is_Recruitable_Mission`.
pub fn is_recruitable(mission: MissionType) -> bool {
    unsafe { MissionClass::Is_Recruitable_Mission(mission) }
}

// ---------------------------------------------------------------------------
// The `CCINIClass` fixture table the three readers consult. The C++ side is
// `cpp/extracted/mission/missionstub.cpp`; the semantics are identical.
// ---------------------------------------------------------------------------

const INI_SLOTS: usize = 32;

#[derive(Clone, Copy)]
struct IniEntry {
    section: [u8; 32],
    entry: [u8; 32],
    value: [u8; 128],
}

const INI_EMPTY: IniEntry = IniEntry {
    section: [0; 32],
    entry: [0; 32],
    value: [0; 128],
};

static mut INI_ENTRIES: [IniEntry; INI_SLOTS] = [INI_EMPTY; INI_SLOTS];
static mut INI_COUNT: usize = 0;

pub fn ini_reset() {
    unsafe {
        INI_COUNT = 0;
    }
}

pub fn ini_set(section: &str, entry: &str, value: &str) {
    unsafe {
        let count = INI_COUNT;
        if count >= INI_SLOTS {
            return;
        }
        let slot = &mut INI_ENTRIES[count];
        copy_text(&mut slot.section, section);
        copy_text(&mut slot.entry, entry);
        copy_text(&mut slot.value, value);
        INI_COUNT = count + 1;
    }
}

fn copy_text(field: &mut [u8], text: &str) {
    let bytes = text.as_bytes();
    let limit = field.len() - 1;
    let count = if bytes.len() < limit {
        bytes.len()
    } else {
        limit
    };
    field[..count].copy_from_slice(&bytes[..count]);
    field[count] = 0;
}

unsafe fn cstr_eq(field: &[u8], other: *const std::ffi::c_char) -> bool {
    if other.is_null() {
        return false;
    }
    let left = std::ffi::CStr::from_ptr(field.as_ptr() as *const std::ffi::c_char);
    let right = std::ffi::CStr::from_ptr(other);
    left.to_bytes() == right.to_bytes()
}

unsafe fn ini_find(
    section: *const std::ffi::c_char,
    entry: *const std::ffi::c_char,
) -> Option<usize> {
    if section.is_null() {
        return None;
    }
    for index in 0..INI_COUNT {
        let slot = &INI_ENTRIES[index];
        if cstr_eq(&slot.section, section) {
            if entry.is_null() {
                return Some(index);
            }
            if cstr_eq(&slot.entry, entry) {
                return Some(index);
            }
        }
    }
    None
}

pub unsafe fn ini_is_present(
    section: *const std::ffi::c_char,
    entry: *const std::ffi::c_char,
) -> bool {
    ini_find(section, entry).is_some()
}

pub unsafe fn ini_get_bool(
    section: *const std::ffi::c_char,
    entry: *const std::ffi::c_char,
    defvalue: bool,
) -> bool {
    if let Some(index) = ini_find(section, entry) {
        match INI_ENTRIES[index].value[0].to_ascii_uppercase() {
            b'Y' | b'T' | b'1' => return true,
            b'N' | b'F' | b'0' => return false,
            _ => {}
        }
    }
    defvalue
}

pub unsafe fn ini_get_fixed(
    section: *const std::ffi::c_char,
    entry: *const std::ffi::c_char,
    defvalue: *const fixed,
    ret: *mut fixed,
) {
    if let Some(index) = ini_find(section, entry) {
        fixed::construct_3(
            ret,
            INI_ENTRIES[index].value.as_ptr() as *const std::ffi::c_char,
        );
    } else {
        ret.write(defvalue.read());
    }
}

/// A mission object with the flattened `ObjectClass` prefix.
#[derive(Clone)]
pub struct Mission {
    raw: MissionClass,
}

impl Mission {
    /// The shipped `MissionClass(RTTIType rtti, int id)`.
    pub fn new(rtti: RTTIType, id: i32) -> Self {
        let mut raw: MissionClass = unsafe { std::mem::zeroed() };
        unsafe {
            MissionClass::construct_2(&raw mut raw, rtti, id);
        }
        Mission { raw }
    }

    pub fn rtti(&self) -> RTTIType {
        self.raw.RTTI
    }

    pub fn what_am_i(&self) -> RTTIType {
        unsafe { ObjectClass::What_Am_I((&raw const self.raw) as *const ObjectClass) }
    }

    pub fn height(&self) -> i32 {
        self.raw.Height
    }

    pub fn set_height(&mut self, value: i32) {
        self.raw.Height = value;
    }

    pub fn strength(&self) -> i16 {
        self.raw.Strength
    }

    pub fn set_strength(&mut self, value: i16) {
        self.raw.Strength = value;
    }

    pub fn ai_calls(&self) -> i32 {
        self.raw.AICalls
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

    pub fn status(&self) -> i32 {
        self.raw.Status
    }

    pub fn timer_value(&self) -> u32 {
        unsafe { CDTimerClass_FrameTimerClass_::Value(&raw const self.raw.Timer) }
    }

    pub fn timer_delay(&self) -> u32 {
        self.raw.Timer.DelayTime
    }

    pub fn timer_started(&self) -> u32 {
        self.raw.Timer.Started
    }

    pub fn set_timer(&mut self, value: u32) {
        unsafe {
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut self.raw.Timer, value);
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

    pub fn mission_name(mission: MissionType) -> &'static str {
        unsafe {
            let ptr = MissionClass::Mission_Name(mission);
            std::ffi::CStr::from_ptr(ptr).to_str().unwrap_or("")
        }
    }

    /// Each of the eighteen mission-delay stubs, by mission index.
    pub fn mission_delay(&mut self, mission: MissionType) -> i32 {
        unsafe {
            match mission {
                MISSION_HARMLESS | MISSION_SLEEP => self.raw.Mission_Sleep(),
                MISSION_STICKY | MISSION_GUARD => self.raw.Mission_Guard(),
                MISSION_ENTER => self.raw.Mission_Enter(),
                MISSION_CONSTRUCTION => self.raw.Mission_Construction(),
                MISSION_DECONSTRUCTION => self.raw.Mission_Deconstruction(),
                MISSION_CAPTURE | MISSION_SABOTAGE => self.raw.Mission_Capture(),
                MISSION_QMOVE | MISSION_MOVE => self.raw.Mission_Move(),
                MISSION_ATTACK => self.raw.Mission_Attack(),
                MISSION_RETREAT => self.raw.Mission_Retreat(),
                MISSION_HARVEST => self.raw.Mission_Harvest(),
                MISSION_GUARD_AREA => self.raw.Mission_Guard_Area(),
                MISSION_RETURN => self.raw.Mission_Return(),
                MISSION_STOP => self.raw.Mission_Stop(),
                MISSION_AMBUSH => self.raw.Mission_Ambush(),
                MISSION_HUNT | MISSION_RESCUE => self.raw.Mission_Hunt(),
                MISSION_UNLOAD => self.raw.Mission_Unload(),
                MISSION_REPAIR => self.raw.Mission_Repair(),
                MISSION_MISSILE => self.raw.Mission_Missile(),
                _ => self.raw.Mission_Sleep(),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_mission_new(rtti: u8, id: i32) -> *mut Mission {
    Box::into_raw(Box::new(Mission::new(rtti, id)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_destroy(mission: *mut Mission) {
    if !mission.is_null() {
        drop(Box::from_raw(mission));
    }
}

#[no_mangle]
pub extern "C" fn cnc_mission_set_frame(value: i32) {
    set_frame(value)
}

#[no_mangle]
pub extern "C" fn cnc_mission_get_frame() -> i32 {
    frame()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_rtti(mission: *const Mission) -> i32 {
    (*mission).rtti() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_what_am_i(mission: *const Mission) -> i32 {
    (*mission).what_am_i() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_height(mission: *const Mission) -> i32 {
    (*mission).height()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_set_height(mission: *mut Mission, value: i32) {
    (*mission).set_height(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_strength(mission: *const Mission) -> i32 {
    (*mission).strength() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_set_strength(mission: *mut Mission, value: i32) {
    (*mission).set_strength(value as i16)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_ai_calls(mission: *const Mission) -> i32 {
    (*mission).ai_calls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_mission(mission: *const Mission) -> i32 {
    (*mission).mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_suspended_mission(mission: *const Mission) -> i32 {
    (*mission).suspended_mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_mission_queue(mission: *const Mission) -> i32 {
    (*mission).mission_queue() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_status(mission: *const Mission) -> i32 {
    (*mission).status()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_timer_value(mission: *const Mission) -> u32 {
    (*mission).timer_value()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_timer_delay(mission: *const Mission) -> u32 {
    (*mission).timer_delay()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_timer_started(mission: *const Mission) -> u32 {
    (*mission).timer_started()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_set_timer(mission: *mut Mission, value: u32) {
    (*mission).set_timer(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_set_mission(mission: *mut Mission, value: i32) {
    (*mission).set_mission(value as MissionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_get_mission(mission: *const Mission) -> i32 {
    (*mission).get_mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_ai(mission: *mut Mission) {
    (*mission).ai()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_commence(mission: *mut Mission) -> i32 {
    (*mission).commence() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_assign_mission(mission: *mut Mission, value: i32) {
    (*mission).assign_mission(value as MissionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_override_mission(mission: *mut Mission, value: i32) {
    (*mission).override_mission(value as MissionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_restore_mission(mission: *mut Mission) -> i32 {
    (*mission).restore_mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_mission_from_name(name: *const std::ffi::c_char) -> i32 {
    MissionClass::Mission_From_Name(name) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_mission_name(value: i32) -> *const std::ffi::c_char {
    MissionClass::Mission_Name(value as MissionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_mission_delay(mission: *mut Mission, value: i32) -> i32 {
    (*mission).mission_delay(value as MissionType)
}

#[no_mangle]
pub extern "C" fn cnc_mission_is_recruitable(value: i32) -> i32 {
    is_recruitable(value as MissionType) as i32
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_reset(index: i32) {
    control_reset(index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_set(
    index: i32,
    mission: i32,
    no_threat: i32,
    zombie: i32,
    recruitable: i32,
    paralyzed: i32,
    retaliate: i32,
    scatter: i32,
    rate_raw: u32,
    aarate_raw: u32,
) {
    let control = control(index as usize);
    control.Mission = mission as MissionType;
    control.set_IsNoThreat(no_threat as u32);
    control.set_IsZombie(zombie as u32);
    control.set_IsRecruitable(recruitable as u32);
    control.set_IsParalyzed(paralyzed as u32);
    control.set_IsRetaliate(retaliate as u32);
    control.set_IsScatter(scatter as u32);
    control.Rate.Raw = rate_raw;
    control.AARate.Raw = aarate_raw;
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_mission(index: i32) -> i32 {
    control(index as usize).Mission as i32
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_flags(index: i32) -> u32 {
    let control = control(index as usize);
    (control.get_IsNoThreat() & 1)
        | ((control.get_IsZombie() & 1) << 1)
        | ((control.get_IsRecruitable() & 1) << 2)
        | ((control.get_IsParalyzed() & 1) << 3)
        | ((control.get_IsRetaliate() & 1) << 4)
        | ((control.get_IsScatter() & 1) << 5)
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_rate(index: i32) -> u32 {
    control(index as usize).Rate.Raw
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_aarate(index: i32) -> u32 {
    control(index as usize).AARate.Raw
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_normal_delay(index: i32) -> i32 {
    unsafe { MissionControlClass::Normal_Delay(&raw const *control(index as usize)) }
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_aa_delay(index: i32) -> i32 {
    unsafe { MissionControlClass::AA_Delay(&raw const *control(index as usize)) }
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_name(index: i32) -> *const std::ffi::c_char {
    unsafe { MissionControlClass::Name(&raw const *control(index as usize)) }
}

#[no_mangle]
pub extern "C" fn cnc_mission_control_read_ini(index: i32) -> i32 {
    let mut ini: CCINIClass = unsafe { std::mem::zeroed() };
    unsafe { MissionControlClass::Read_INI(&raw mut *control(index as usize), &raw mut ini) as i32 }
}

#[no_mangle]
pub extern "C" fn cnc_mission_ini_reset() {
    ini_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mission_ini_set(
    section: *const std::ffi::c_char,
    entry: *const std::ffi::c_char,
    value: *const std::ffi::c_char,
) {
    if section.is_null() || entry.is_null() || value.is_null() {
        return;
    }
    let section = std::ffi::CStr::from_ptr(section).to_str().unwrap_or("");
    let entry = std::ffi::CStr::from_ptr(entry).to_str().unwrap_or("");
    let value = std::ffi::CStr::from_ptr(value).to_str().unwrap_or("");
    ini_set(section, entry, value)
}
