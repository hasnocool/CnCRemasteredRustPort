//! `EventClass` constructors and static tables from `REDALERT/EVENT.CPP`,
//! translated.
//!
//! `EventClass::Execute` -- the unit's only object-model reach, a dispatch
//! into houses, technos, the map, session, theme and dialogs -- is carved
//! out by the pre-pass and stays in the C++ core (the `cnc_profile`
//! precedent). What remains is the event record itself: twelve
//! constructors that stamp `ID` from `PlayerPtr`, `Type`, `Frame` from
//! `::Frame` and the type-specific `Data` union arm, plus the
//! `EventLength`/`EventNames` tables.
//!
//! Shipped facts pinned in `tests/parity.rs` and
//! `cpp/harness/event_diff.cpp`:
//!
//! * `ID` is a 5-bit field and `Frame` a 26-bit field -- both truncate
//!   (`EVENT.H:110-120`);
//! * `EventLength` is `size_of` the used union arm per type, with the
//!   variable-sized `ADDPLAYER` arm costing one `unsigned long`
//!   (`EVENT.CPP:60-96`);
//! * the default constructor sets only `Type = EMPTY` (`EVENT.H:229`).
//!
//! `tools/patch_event_output.py` restores the shipped packed shapes
//! (`TARGET_COMPOSITE`, `SpecialClass`) that bit-field expansion broke,
//! re-applies the 5/26-bit truncations, and reroutes the two globals to
//! the accessors below. `Frame`'s shipped `long` is pinned to `i32`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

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
pub mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// `::Frame` (`EXTERNS.H:177`): the frame events are stamped with.
static FRAME: AtomicI32 = AtomicI32::new(0);

/// `PlayerPtr->ID` (`EXTERNS.H:316`): the originating house index.
static PLAYER_ID: AtomicU32 = AtomicU32::new(0);

/// Set the value [`event_frame`] returns.
pub fn set_frame(value: i32) {
    FRAME.store(value, Ordering::Relaxed);
}

/// Set the value [`event_player_id`] returns.
pub fn set_player_id(value: u32) {
    PLAYER_ID.store(value, Ordering::Relaxed);
}

pub(crate) fn event_frame() -> i32 {
    FRAME.load(Ordering::Relaxed)
}

pub(crate) fn event_player_id() -> u32 {
    PLAYER_ID.load(Ordering::Relaxed)
}

/// Build a target from its packed `TARGET` composite.
fn target_from_target(target: i32) -> generated::xTargetClass {
    let mut t: generated::xTargetClass = unsafe { std::mem::zeroed() };
    unsafe { generated::xTargetClass::construct_3(&mut t, target) };
    t
}

/// Build a target from RTTI kind and value id.
fn target_from_rtti(rtti: u8, id: i32) -> generated::xTargetClass {
    let mut t: generated::xTargetClass = unsafe { std::mem::zeroed() };
    unsafe { generated::xTargetClass::construct_4(&mut t, rtti, id) };
    t
}

/// Build a cell target (`RTTI_CELL`).
fn target_from_cell(cell: i16) -> generated::xTargetClass {
    let mut t: generated::xTargetClass = unsafe { std::mem::zeroed() };
    unsafe { generated::xTargetClass::construct_2(&mut t, cell) };
    t
}

/// The invalidated default target (`TargetClass()`).
fn target_invalid() -> generated::xTargetClass {
    let mut t: generated::xTargetClass = unsafe { std::mem::zeroed() };
    unsafe { generated::xTargetClass::Invalidate(&mut t) };
    t
}

fn whom(target: &generated::xTargetClass) -> i32 {
    unsafe { generated::xTargetClass::As_TARGET(target) }
}

/// One `EventClass`.
pub struct Event {
    raw: *mut generated::EventClass,
}

impl Event {
    fn alloc() -> Self {
        Self {
            raw: Box::into_raw(Box::new(unsafe {
                std::mem::zeroed::<generated::EventClass>()
            })),
        }
    }

    /// `EventClass()` (`EVENT.H:229`): `Type = EMPTY`, nothing else.
    pub fn new_empty() -> Self {
        let e = Self::alloc();
        unsafe { (*e.raw).Type = generated::EventClass_EventType_EMPTY };
        e
    }

    /// `EventClass(SpecialClass)` (`EVENT.CPP:151`).
    pub fn new_special(bits: u32, padding: [u8; 128]) -> Self {
        let e = Self::alloc();
        let data = generated::SpecialClass {
            Bits: bits,
            SaveLoadPadding: padding,
        };
        unsafe { generated::EventClass::construct_1(e.raw, data) };
        e
    }

    /// `EventClass(EventType, TargetClass)` (`EVENT.CPP:177`).
    pub fn new_target(type_: u8, target: i32) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_3(e.raw, type_, target_from_target(target)) };
        e
    }

    /// `EventClass(EventType)` (`EVENT.CPP:210`).
    pub fn new_type(type_: u8) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_2(e.raw, type_) };
        e
    }

    /// `EventClass(EventType, int)` (`EVENT.CPP:231`).
    pub fn new_general(type_: u8, val: i32) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_4(e.raw, type_, val) };
        e
    }

    /// `EventClass(EventType, CELL)` (`EVENT.CPP:186`).
    pub fn new_sellcell(type_: u8, cell: i16) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_5(e.raw, type_, cell) };
        e
    }

    /// `EventClass(EventType, TargetClass, TargetClass)` (`EVENT.CPP:259`).
    pub fn new_navcom(type_: u8, src: i32, dest: i32) -> Self {
        let e = Self::alloc();
        unsafe {
            generated::EventClass::construct_6(
                e.raw,
                type_,
                target_from_target(src),
                target_from_target(dest),
            )
        };
        e
    }

    /// `EventClass(TargetClass, MissionType, TargetClass, TargetClass)`
    /// (`EVENT.CPP:318`): `MEGAMISSION`.
    pub fn new_megamission(src: i32, mission: i8, target: i32, destination: i32) -> Self {
        let e = Self::alloc();
        unsafe {
            generated::EventClass::construct_7(
                e.raw,
                target_from_target(src),
                mission,
                target_from_target(target),
                target_from_target(destination),
            )
        };
        e
    }

    /// `EventClass(TargetClass, MissionType, TargetClass, TargetClass,
    /// SpeedType, MPHType)` (`EVENT.CPP:355`): `MEGAMISSION_F`.
    pub fn new_megamission_f(
        src: i32,
        mission: i8,
        target: i32,
        destination: i32,
        speed: i8,
        maxspeed: u8,
    ) -> Self {
        let e = Self::alloc();
        unsafe {
            generated::EventClass::construct_8(
                e.raw,
                target_from_target(src),
                mission,
                target_from_target(target),
                target_from_target(destination),
                speed,
                maxspeed,
            )
        };
        e
    }

    /// `EventClass(EventType, RTTIType, int)` (`EVENT.CPP:388`).
    pub fn new_specific(type_: u8, object: u8, id: i32) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_9(e.raw, type_, object, id) };
        e
    }

    /// `EventClass(EventType, RTTIType, CELL)` (`EVENT.CPP:418`).
    pub fn new_place(type_: u8, object: u8, cell: i16) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_10(e.raw, type_, object, cell) };
        e
    }

    /// `EventClass(EventType, int, CELL)` (`EVENT.CPP:446`).
    pub fn new_special_place(type_: u8, id: i32, cell: i16) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_11(e.raw, type_, id, cell) };
        e
    }

    /// `EventClass(AnimType, HousesType, COORDINATE, int)` (`EVENT.CPP:285`).
    pub fn new_anim(anim: i8, owner: i8, coord: u32, visible: i32) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_12(e.raw, anim, owner, coord, visible) };
        e
    }

    /// `EventClass(EventType, void *, unsigned long)` (`EVENT.CPP:471`).
    pub fn new_variable(type_: u8, ptr: *mut c_void, size: u64) -> Self {
        let e = Self::alloc();
        unsafe { generated::EventClass::construct_13(e.raw, type_, ptr, size as u32) };
        e
    }

    pub fn event_type(&self) -> u8 {
        unsafe { (*self.raw).Type }
    }

    pub fn frame(&self) -> u32 {
        unsafe { (*self.raw).Frame }
    }

    pub fn id(&self) -> u32 {
        unsafe { (*self.raw).ID }
    }

    pub fn is_executed(&self) -> u32 {
        unsafe { (*self.raw).IsExecuted }
    }

    /// `Data.Options.Data` bit word.
    pub fn special_bits(&self) -> u32 {
        unsafe { (*self.raw).Data.Options.Data.Bits }
    }

    /// `Data.Options.Data.SaveLoadPadding`.
    pub fn special_padding(&self) -> [u8; 128] {
        unsafe { (*self.raw).Data.Options.Data.SaveLoadPadding }
    }

    /// `Data.Target.Whom` composite.
    pub fn target_whom(&self) -> i32 {
        unsafe { whom(&(*self.raw).Data.Target.Whom) }
    }

    /// `Data.General.Value`.
    pub fn general_value(&self) -> i32 {
        unsafe { (*self.raw).Data.General.Value }
    }

    /// `Data.SellCell.Cell`.
    pub fn sellcell_cell(&self) -> i16 {
        unsafe { (*self.raw).Data.SellCell.Cell }
    }

    /// `Data.Anim` fields: (What, Owner, Where, Visible).
    pub fn anim(&self) -> (i8, i8, u32, i32) {
        unsafe {
            let a = &(*self.raw).Data.Anim;
            (a.What, a.Owner, a.Where, a.Visible)
        }
    }

    /// `Data.MegaMission` fields: (Whom, Mission, Target, Destination).
    pub fn megamission(&self) -> (i32, i8, i32, i32) {
        unsafe {
            let m = &(*self.raw).Data.MegaMission;
            (
                whom(&m.Whom),
                m.Mission,
                whom(&m.Target),
                whom(&m.Destination),
            )
        }
    }

    /// `Data.MegaMission_F` fields: (Whom, Mission, Target, Destination,
    /// Speed, MaxSpeed).
    pub fn megamission_f(&self) -> (i32, i8, i32, i32, i8, u8) {
        unsafe {
            let m = &(*self.raw).Data.MegaMission_F;
            (
                whom(&m.Whom),
                m.Mission,
                whom(&m.Target),
                whom(&m.Destination),
                m.Speed,
                m.MaxSpeed,
            )
        }
    }

    /// `Data.NavCom` fields: (Whom, Where).
    pub fn navcom(&self) -> (i32, i32) {
        unsafe {
            let n = &(*self.raw).Data.NavCom;
            (whom(&n.Whom), whom(&n.Where))
        }
    }

    /// `Data.Specific` fields: (Type, ID).
    pub fn specific(&self) -> (u8, i32) {
        unsafe { ((*self.raw).Data.Specific.Type, (*self.raw).Data.Specific.ID) }
    }

    /// `Data.Place` fields: (Type, Cell).
    pub fn place(&self) -> (u8, i16) {
        unsafe { ((*self.raw).Data.Place.Type, (*self.raw).Data.Place.Cell) }
    }

    /// `Data.Special` fields: (ID, Cell).
    pub fn special_place(&self) -> (i32, i16) {
        unsafe { ((*self.raw).Data.Special.ID, (*self.raw).Data.Special.Cell) }
    }

    /// `Data.Variable` fields: (Pointer, Size).
    pub fn variable(&self) -> (*mut c_void, u64) {
        unsafe {
            (
                (*self.raw).Data.Variable.Pointer,
                (*self.raw).Data.Variable.Size.into(),
            )
        }
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            let _ = Box::from_raw(self.raw);
        }
    }
}

/// `EventClass::LAST_EVENT` (`EVENT.H:100`): 31 without `FIXIT_VERSION_3`.
pub const LAST_EVENT: usize = 31;

/// `EventLength[i]` (`EVENT.CPP:60-96`).
pub fn event_length(index: usize) -> u8 {
    unsafe { generated::EventLength_3_get()[index] }
}

/// `EventNames[i]` (`EVENT.CPP:98-134`).
pub fn event_name(index: usize) -> &'static str {
    let ptr = unsafe { generated::EventNames_4_get()[index] };
    unsafe { std::ffi::CStr::from_ptr(ptr) }.to_str().unwrap()
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_event_set_frame(value: i32) {
    set_frame(value);
}

#[no_mangle]
pub extern "C" fn cnc_event_set_player_id(value: u32) {
    set_player_id(value);
}

#[no_mangle]
pub extern "C" fn cnc_event_new_empty() -> *mut Event {
    Box::into_raw(Box::new(Event::new_empty()))
}

/// # Safety
/// `padding` must hold 128 bytes, or be null (zeroed).
#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_special(bits: u32, padding: *const u8) -> *mut Event {
    let mut pad = [0u8; 128];
    if !padding.is_null() {
        std::ptr::copy_nonoverlapping(padding, pad.as_mut_ptr(), 128);
    }
    Box::into_raw(Box::new(Event::new_special(bits, pad)))
}

/// # Safety
/// All returned handles must be destroyed with `cnc_event_destroy`.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_target(type_: u8, target: i32) -> *mut Event {
    Box::into_raw(Box::new(Event::new_target(type_, target)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_type(type_: u8) -> *mut Event {
    Box::into_raw(Box::new(Event::new_type(type_)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_general(type_: u8, val: i32) -> *mut Event {
    Box::into_raw(Box::new(Event::new_general(type_, val)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_sellcell(type_: u8, cell: i16) -> *mut Event {
    Box::into_raw(Box::new(Event::new_sellcell(type_, cell)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_navcom(type_: u8, src: i32, dest: i32) -> *mut Event {
    Box::into_raw(Box::new(Event::new_navcom(type_, src, dest)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_megamission(
    src: i32,
    mission: i8,
    target: i32,
    destination: i32,
) -> *mut Event {
    Box::into_raw(Box::new(Event::new_megamission(
        src,
        mission,
        target,
        destination,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_megamission_f(
    src: i32,
    mission: i8,
    target: i32,
    destination: i32,
    speed: i8,
    maxspeed: u8,
) -> *mut Event {
    Box::into_raw(Box::new(Event::new_megamission_f(
        src,
        mission,
        target,
        destination,
        speed,
        maxspeed,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_specific(type_: u8, object: u8, id: i32) -> *mut Event {
    Box::into_raw(Box::new(Event::new_specific(type_, object, id)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_place(type_: u8, object: u8, cell: i16) -> *mut Event {
    Box::into_raw(Box::new(Event::new_place(type_, object, cell)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_special_place(type_: u8, id: i32, cell: i16) -> *mut Event {
    Box::into_raw(Box::new(Event::new_special_place(type_, id, cell)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_anim(
    anim: i8,
    owner: i8,
    coord: u32,
    visible: i32,
) -> *mut Event {
    Box::into_raw(Box::new(Event::new_anim(anim, owner, coord, visible)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_event_new_variable(
    type_: u8,
    ptr: *mut c_void,
    size: u64,
) -> *mut Event {
    Box::into_raw(Box::new(Event::new_variable(type_, ptr, size)))
}

/// # Safety
/// `e` must come from a `cnc_event_new_*`.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_destroy(e: *mut Event) {
    if !e.is_null() {
        let _ = Box::from_raw(e);
    }
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_type(e: *mut Event) -> u32 {
    (*e).event_type() as u32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_frame(e: *mut Event) -> u32 {
    (*e).frame()
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_id(e: *mut Event) -> u32 {
    (*e).id()
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_is_executed(e: *mut Event) -> u32 {
    (*e).is_executed()
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_special_bits(e: *mut Event) -> u32 {
    (*e).special_bits()
}

/// # Safety
/// `e` must be live; `out` must hold 128 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_special_padding(e: *mut Event, out: *mut u8) {
    let pad = (*e).special_padding();
    std::ptr::copy_nonoverlapping(pad.as_ptr(), out, 128);
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_target_whom(e: *mut Event) -> i32 {
    (*e).target_whom()
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_general_value(e: *mut Event) -> i32 {
    (*e).general_value()
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_sellcell_cell(e: *mut Event) -> i32 {
    (*e).sellcell_cell() as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_anim_what(e: *mut Event) -> i32 {
    (*e).anim().0 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_anim_owner(e: *mut Event) -> i32 {
    (*e).anim().1 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_anim_where(e: *mut Event) -> u32 {
    (*e).anim().2
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_anim_visible(e: *mut Event) -> i32 {
    (*e).anim().3
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_whom(e: *mut Event) -> i32 {
    (*e).megamission().0
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_mission(e: *mut Event) -> i32 {
    (*e).megamission().1 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_target(e: *mut Event) -> i32 {
    (*e).megamission().2
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_destination(e: *mut Event) -> i32 {
    (*e).megamission().3
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_f_whom(e: *mut Event) -> i32 {
    (*e).megamission_f().0
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_f_mission(e: *mut Event) -> i32 {
    (*e).megamission_f().1 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_f_target(e: *mut Event) -> i32 {
    (*e).megamission_f().2
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_f_destination(e: *mut Event) -> i32 {
    (*e).megamission_f().3
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_f_speed(e: *mut Event) -> i32 {
    (*e).megamission_f().4 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_megamission_f_maxspeed(e: *mut Event) -> i32 {
    (*e).megamission_f().5 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_navcom_whom(e: *mut Event) -> i32 {
    (*e).navcom().0
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_navcom_where(e: *mut Event) -> i32 {
    (*e).navcom().1
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_specific_type(e: *mut Event) -> i32 {
    (*e).specific().0 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_specific_id(e: *mut Event) -> i32 {
    (*e).specific().1
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_place_type(e: *mut Event) -> i32 {
    (*e).place().0 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_place_cell(e: *mut Event) -> i32 {
    (*e).place().1 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_special_id(e: *mut Event) -> i32 {
    (*e).special_place().0
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_special_cell(e: *mut Event) -> i32 {
    (*e).special_place().1 as i32
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_variable_ptr(e: *mut Event) -> *mut c_void {
    (*e).variable().0
}

/// # Safety
/// `e` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_event_variable_size(e: *mut Event) -> u64 {
    (*e).variable().1
}

#[no_mangle]
pub extern "C" fn cnc_event_length(index: u32) -> i32 {
    event_length(index as usize) as i32
}

#[no_mangle]
pub extern "C" fn cnc_event_name(index: u32) -> *const c_char {
    unsafe { generated::EventNames_4_get()[index as usize] }
}

#[test]
fn the_crate_is_wired() {
    set_player_id(3);
    set_frame(42);
    let e = Event::new_type(EventClass_EventType_IDLE);
    assert_eq!(e.event_type(), EventClass_EventType_IDLE);
    assert_eq!((e.id(), e.frame()), (3, 42));
    assert_eq!(event_length(1), 4);
    assert_eq!(event_name(1), "ALLY");
}
