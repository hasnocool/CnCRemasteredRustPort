//! `Detach_This_From_All` from `REDALERT/TRACKER.CPP`.
//!
//! `TRACKER.CPP` includes `function.h`, the umbrella over the whole object
//! model. Measured: the unit is **one** own live function, and its body is a
//! sweep -- it walks ten object collections, the map, the logic layer, the
//! chronal vortex and the two trigger collections, calling `Detach` on each
//! element. The one branch of its own is the trigger removal at
//! `TRACKER.CPP:101-112`: a trigger whose `Class->As_Target()` equals the
//! target is recursively detached, deleted, and the loop index decremented so
//! the slot is re-read.
//!
//! The closure is flattened in `cpp/extracted/tracker/trackerstub.h`:
//!
//!   * the ten object collections are one `TrackerCollection` shape -- the unit
//!     only ever asks `Count()` and `Ptr(index)`, then calls `Detach(target,
//!     all)`;
//!   * `Map` and `Logic` reach the same two-argument `Detach`;
//!   * `ChronalVortex` reaches the **one-argument** `Detach(target)`
//!     (`TRACKER.CPP:94`), and that arity is preserved;
//!   * `Triggers` reaches `Class->As_Target()`, `As_Target()`, `Detach` and the
//!     delete path; `TriggerTypes` reaches `Detach`;
//!   * `As_TriggerType` and `Target_Legal` are the two free functions that gate
//!     the body and the branch.
//!
//! **The two shipped values that matter.** `TriggerClass::As_Target` is
//! `Build_Target(RTTI_TRIGGER, ID)` and `TriggerTypeClass::As_Target` is
//! `Build_Target(RTTI_TRIGGERTYPE, ID)`; the enumerators are 26 and 27
//! (`DEFINES.H:421-451`) and the mantissa shift is 24 (`DEFINES.H:589`). The
//! trigger destructor's `ID = -1` (`TRIGGER.CPP:176`) is what stops the
//! `index--` re-visit from matching the same target forever, so the model's
//! `destroy_trigger` performs exactly that assignment.
//!
//! The `crate::*()` accessors and the two closure functions are the bindings
//! `tools/patch_tracker_output.py` installs; the C ABI at the bottom is the
//! harness boundary.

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::TrackerRecord;

use core::mem::MaybeUninit;

/// `DEFINES.H:421-451`'s `RTTIType` values the reached `As_Target` bodies use.
pub const RTTI_TRIGGER: i32 = 26;
pub const RTTI_TRIGGERTYPE: i32 = 27;

/// `DEFINES.H:589`'s `TARGET_MANTISSA`.
pub const TARGET_MANTISSA: i32 = 24;

const KIND_MAP: i32 = 10;
const KIND_LOGIC: i32 = 11;
const KIND_VORTEX: i32 = 12;
const KIND_TRIGGERTYPES: i32 = 13;
const KIND_TRIGGERS: i32 = 14;

const MAX_TRIGGERS: usize = 4;
const RECORD_CALLS: usize = 64;
const RECORD_DELETES: usize = 8;

// The world the module sweeps. `MaybeUninit` so a `static mut` needs no
// `Default` for the raw-pointer-bearing trigger types; `setup` writes every
// cell before the unit runs.
static mut HOUSES: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut TEAMS: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut TEAM_TYPES: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut UNITS: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut VESSELS: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut AIRCRAFT: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut BUILDINGS: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut BULLETS: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut INFANTRY: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();
static mut ANIMS: MaybeUninit<generated::TrackerCollection> = MaybeUninit::uninit();

static mut MAP: MaybeUninit<generated::TrackerMapClass> = MaybeUninit::uninit();
static mut LOGIC: MaybeUninit<generated::TrackerMapClass> = MaybeUninit::uninit();
static mut CHRONAL_VORTEX: MaybeUninit<generated::TrackerVortexClass> = MaybeUninit::uninit();

static mut TRIGGERS: MaybeUninit<generated::TriggerCollection> = MaybeUninit::uninit();
static mut TRIGGER_TYPES: MaybeUninit<generated::TriggerTypeCollection> = MaybeUninit::uninit();

static mut RECORD: generated::TrackerRecord = generated::TrackerRecord {
    Calls: 0,
    Kind: [0; RECORD_CALLS],
    Index: [0; RECORD_CALLS],
    Target: [0; RECORD_CALLS],
    All: [0; RECORD_CALLS],
    Deletes: 0,
    DeleteID: [0; RECORD_DELETES],
};

static mut WORLD_READY: bool = false;

// ---------------------------------------------------------------------------
// The accessors the patched generated code calls. Each hands out a raw pointer
// to the one model object; no reference to a `static mut` is formed.
// ---------------------------------------------------------------------------

pub(crate) fn houses() -> *mut generated::TrackerCollection {
    (&raw mut HOUSES).cast()
}
pub(crate) fn teams() -> *mut generated::TrackerCollection {
    (&raw mut TEAMS).cast()
}
pub(crate) fn team_types() -> *mut generated::TrackerCollection {
    (&raw mut TEAM_TYPES).cast()
}
pub(crate) fn units() -> *mut generated::TrackerCollection {
    (&raw mut UNITS).cast()
}
pub(crate) fn vessels() -> *mut generated::TrackerCollection {
    (&raw mut VESSELS).cast()
}
pub(crate) fn aircraft() -> *mut generated::TrackerCollection {
    (&raw mut AIRCRAFT).cast()
}
pub(crate) fn buildings() -> *mut generated::TrackerCollection {
    (&raw mut BUILDINGS).cast()
}
pub(crate) fn bullets() -> *mut generated::TrackerCollection {
    (&raw mut BULLETS).cast()
}
pub(crate) fn infantry() -> *mut generated::TrackerCollection {
    (&raw mut INFANTRY).cast()
}
pub(crate) fn anims() -> *mut generated::TrackerCollection {
    (&raw mut ANIMS).cast()
}
pub(crate) fn map() -> *mut generated::TrackerMapClass {
    (&raw mut MAP).cast()
}
pub(crate) fn logic() -> *mut generated::TrackerMapClass {
    (&raw mut LOGIC).cast()
}
pub(crate) fn chronal_vortex() -> *mut generated::TrackerVortexClass {
    (&raw mut CHRONAL_VORTEX).cast()
}
pub(crate) fn triggers() -> *mut generated::TriggerCollection {
    (&raw mut TRIGGERS).cast()
}
pub(crate) fn trigger_types() -> *mut generated::TriggerTypeCollection {
    (&raw mut TRIGGER_TYPES).cast()
}

fn blank_collection(kind: i32, scenario: i32) -> generated::TrackerCollection {
    let mut collection = generated::TrackerCollection {
        Kind: kind,
        CountValue: ((kind + scenario).rem_euclid(4)) + 1,
        ..Default::default()
    };
    for (i, object) in collection.Objects.iter_mut().enumerate() {
        object.Kind = kind;
        object.Index = i as i32;
    }
    collection
}

unsafe fn reset_record() {
    (&raw mut RECORD).write(generated::TrackerRecord::default());
}

unsafe fn record_call(kind: i32, index: i32, target: i64, all: i32) {
    let record = &raw mut RECORD;
    if (*record).Calls < RECORD_CALLS as i32 {
        let slot = (*record).Calls as usize;
        (*record).Kind[slot] = kind;
        (*record).Index[slot] = index;
        (*record).Target[slot] = target;
        (*record).All[slot] = all;
    }
    (*record).Calls += 1;
}

unsafe fn record_delete(id: i32) {
    let record = &raw mut RECORD;
    if (*record).Deletes < RECORD_DELETES as i32 {
        let slot = (*record).Deletes as usize;
        (*record).DeleteID[slot] = id;
    }
    (*record).Deletes += 1;
}

/// `delete tp`: the shipped destructor's observable effect (`TRIGGER.CPP:176`)
/// without freeing the model's embedded storage.
pub(crate) unsafe fn destroy_trigger(trigger: *mut generated::TriggerClass) {
    record_delete((*trigger).ID);
    (*trigger).ID = -1;
    (*trigger).Alive = 0;
    // `TRIGGER.CPP:399-405`'s operator delete removes the pointer from the
    // heap's active vector; `DYNAVEC.CPP:280-295` shifts the rest down.
    triggers_free(trigger);
}

unsafe fn triggers_free(pointer: *mut generated::TriggerClass) {
    let trigs = triggers();
    for i in 0..(*trigs).CountValue as usize {
        if (*trigs).Active[i] == pointer {
            for j in i..((*trigs).CountValue as usize - 1) {
                (*trigs).Active[j] = (*trigs).Active[j + 1];
            }
            (*trigs).CountValue -= 1;
            return;
        }
    }
}

fn target_kind(target: i64) -> i32 {
    (((target as u64) >> TARGET_MANTISSA) & 0xFF) as i32
}

fn target_value(target: i64) -> i32 {
    ((target as u64) & ((1u64 << TARGET_MANTISSA) - 1)) as i32
}

/// `Target_Legal` (`TARGET.CPP:469-480`): `TARGET_NONE` is illegal; the model
/// has no dead objects, so every other target is legal.
pub(crate) fn target_legal(target: i64) -> bool {
    target != 0
}

/// The `RTTI` test in `TargetClass::As_TriggerType` (`TARGET.H:123`).
pub(crate) unsafe fn as_trigger_type(target: i64) -> *mut generated::TriggerTypeClass {
    if target_kind(target) != RTTI_TRIGGERTYPE {
        return core::ptr::null_mut();
    }
    let id = target_value(target);
    let types = trigger_types();
    if id < 0 || id >= (*types).CountValue {
        return core::ptr::null_mut();
    }
    &raw mut (*types).Objects[id as usize]
}

// ---------------------------------------------------------------------------
// The flattened closure members. These mirror `cpp/extracted/tracker/trackerstub.cpp`
// member for member; the harness compares both call records.
// ---------------------------------------------------------------------------

impl generated::TrackerCollection {
    #[allow(non_snake_case)]
    pub unsafe fn Count(this: *mut Self) -> i32 {
        (*this).CountValue
    }

    #[allow(non_snake_case)]
    pub unsafe fn Ptr(this: *mut Self, index: i32) -> *mut generated::TrackerObject {
        if index < 0 || index >= (*this).CountValue {
            return core::ptr::null_mut();
        }
        &raw mut (*this).Objects[index as usize]
    }
}

impl generated::TrackerObject {
    #[allow(non_snake_case)]
    pub unsafe fn Detach(this: *mut Self, target: i64, all: bool) {
        record_call((*this).Kind, (*this).Index, target, all as i32);
    }
}

impl generated::TrackerMapClass {
    #[allow(non_snake_case)]
    pub unsafe fn Detach(this: *mut Self, target: i64, all: bool) {
        record_call((*this).Kind, -1, target, all as i32);
    }
}

impl generated::TrackerVortexClass {
    #[allow(non_snake_case)]
    pub unsafe fn Detach(this: *mut Self, target: i64) {
        // The shipped one-argument call; `-1` in `All` keeps its arity visible
        // in the record, exactly as the C++ recorder spells it.
        record_call((*this).Kind, -1, target, -1);
    }
}

impl generated::TriggerCollection {
    #[allow(non_snake_case)]
    pub unsafe fn Count(this: *mut Self) -> i32 {
        (*this).CountValue
    }

    #[allow(non_snake_case)]
    pub unsafe fn Ptr(this: *mut Self, index: i32) -> *mut generated::TriggerClass {
        if index < 0 || index >= (*this).CountValue {
            return core::ptr::null_mut();
        }
        (*this).Active[index as usize]
    }
}

impl generated::TriggerTypeCollection {
    #[allow(non_snake_case)]
    pub unsafe fn Count(this: *mut Self) -> i32 {
        (*this).CountValue
    }

    #[allow(non_snake_case)]
    pub unsafe fn Ptr(this: *mut Self, index: i32) -> *mut generated::TriggerTypeClass {
        if index < 0 || index >= (*this).CountValue {
            return core::ptr::null_mut();
        }
        &raw mut (*this).Objects[index as usize]
    }
}

impl generated::TriggerClass {
    #[allow(non_snake_case)]
    pub unsafe fn As_Target(this: *const Self) -> i64 {
        generated::Build_Target_0(RTTI_TRIGGER, (*this).ID)
    }

    #[allow(non_snake_case)]
    pub unsafe fn Detach(this: *mut Self, target: i64, all: bool) {
        record_call(KIND_TRIGGERS, (*this).ID, target, all as i32);
    }
}

impl generated::TriggerTypeClass {
    #[allow(non_snake_case)]
    pub unsafe fn As_Target(this: *const Self) -> i64 {
        generated::Build_Target_0(RTTI_TRIGGERTYPE, (*this).ID)
    }

    #[allow(non_snake_case)]
    pub unsafe fn Detach(this: *mut Self, target: i64, all: bool) {
        record_call(KIND_TRIGGERTYPES, (*this).ID, target, all as i32);
    }
}

/// `Build_Target` (`DEFINES.H:605-613`) as the translation spells it, for the
/// tests and the harness's scenario construction.
pub fn build_target(kind: i32, value: i32) -> i64 {
    unsafe { generated::Build_Target_0(kind, value) }
}

/// Write the same scenario the C++ model's `Tracker_Setup` writes.
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn setup(scenario: i32) {
    reset_record();

    let collections: [*mut generated::TrackerCollection; 10] = [
        houses(),
        teams(),
        team_types(),
        units(),
        vessels(),
        aircraft(),
        buildings(),
        bullets(),
        infantry(),
        anims(),
    ];
    for (kind, cell) in collections.into_iter().enumerate() {
        core::ptr::write(cell, blank_collection(kind as i32, scenario));
    }

    (*map()).Kind = KIND_MAP;
    (*logic()).Kind = KIND_LOGIC;
    (*chronal_vortex()).Kind = KIND_VORTEX;

    let types = trigger_types();
    (*types).Kind = KIND_TRIGGERTYPES;
    (*types).CountValue = 2;
    for i in 0..MAX_TRIGGERS {
        (*types).Objects[i].Kind = KIND_TRIGGERTYPES;
        (*types).Objects[i].ID = i as i32;
    }

    let trigs = triggers();
    // The C++ model clears the whole collection first; the active pointer
    // vector needs the same zeroed start.
    core::ptr::write_bytes(trigs, 0, 1);
    (*trigs).Kind = KIND_TRIGGERS;
    (*trigs).CountValue = 3;
    for i in 0..MAX_TRIGGERS {
        (*trigs).Objects[i].Class = &raw mut (*types).Objects[i % 2];
        (*trigs).Objects[i].ID = 10 + scenario * 3 + i as i32;
        (*trigs).Objects[i].Alive = 1;
        (*trigs).Active[i] = &raw mut (*trigs).Objects[i];
    }

    WORLD_READY = true;
}

unsafe fn ensure_world() {
    if !WORLD_READY {
        setup(0);
    }
}

/// The unit's one entry point.
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn detach_this_from_all(target: i64, all: bool) {
    ensure_world();
    generated::Detach_This_From_All_16(target, all);
}

/// A copy of the call record.
pub fn record() -> TrackerRecord {
    unsafe { (&raw const RECORD).read() }
}

pub fn trigger_id(index: i32) -> i32 {
    unsafe {
        let trigs = triggers();
        if index < 0 || index >= MAX_TRIGGERS as i32 {
            return -999;
        }
        (*trigs).Objects[index as usize].ID
    }
}

pub fn trigger_alive(index: i32) -> i32 {
    unsafe {
        let trigs = triggers();
        if index < 0 || index >= MAX_TRIGGERS as i32 {
            return -999;
        }
        (*trigs).Objects[index as usize].Alive
    }
}

pub fn trigger_count() -> i32 {
    unsafe { (*triggers()).CountValue }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ half of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_tracker_setup(scenario: i32) {
    unsafe { setup(scenario) }
}

/// # Safety
/// `target` is the shipped `TARGET` value; `all` is 0/1 for the boolean.
#[no_mangle]
pub unsafe extern "C" fn cnc_tracker_detach(target: i64, all: i32) {
    detach_this_from_all(target, all != 0)
}

#[no_mangle]
pub extern "C" fn cnc_tracker_record() -> *const TrackerRecord {
    &raw const RECORD
}

#[no_mangle]
pub extern "C" fn cnc_tracker_trigger_id(index: i32) -> i32 {
    trigger_id(index)
}

#[no_mangle]
pub extern "C" fn cnc_tracker_trigger_alive(index: i32) -> i32 {
    trigger_alive(index)
}

#[no_mangle]
pub extern "C" fn cnc_tracker_trigger_count() -> i32 {
    trigger_count()
}
