//! `TurretClass` -- `REDALERT/TURRET.CPP`, translated.
//!
//! The Red Alert turret unit is vestigial: 10 own live lines, three bodies, no
//! data members of its own and no reference anywhere else in the Red Alert
//! tree (it is not listed in `REDALERT/RedAlert.vcxproj`). It reaches exactly
//! two classes, `TurretClass` and its base `DriveClass`:
//!
//! * `~TurretClass` is empty;
//! * `TurretClass(void)` is empty (and implicitly default-constructs the base);
//! * `TurretClass(UnitType classid, HousesType house)` is only
//!   `DriveClass(classid, house)`.
//!
//! This is a de-virtualised flattening, not a re-implementation: the base
//! constructor the unit calls and the base fields it initialises are
//! transcribed in `cpp/extracted/turret/turretstub.h` from
//! `REDALERT/DRIVE.CPP:462-471`, and the translation keeps the base
//! initialisation. The one observable effect of the unit's own body is the
//! `(UnitType, HousesType)` pair it hands the base; the stub records that pair
//! so the differential harness can compare the C++ and Rust sides without the
//! game's type tables.
//!
//! The unit's header also declares `Code_Pointers`/`Decode_Pointers` with no
//! definition anywhere in the tree; the stub TU defines them empty for vtable
//! linkage, and this unit never calls them.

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

pub use generated::*;

/// The observed forward of the shipped `DriveClass(classid, house)` call.
///
/// The C++ side of the differential records the same three values in
/// `cpp/extracted/turret/turretstub.cpp`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BaseRecord {
    pub Calls: i32,
    pub LastClassId: i32,
    pub LastHouse: i32,
}

static mut BASE_RECORD: BaseRecord = BaseRecord {
    Calls: 0,
    LastClassId: -1,
    LastHouse: -1,
};

/// Called by the translated `DriveClass::construct_1`, exactly where the C++
/// stub calls `TurretBase_Construct`.
pub unsafe fn rec_base_construct(classid: UnitType, house: HousesType) {
    let record = &mut *(&raw mut BASE_RECORD);
    record.Calls += 1;
    record.LastClassId = classid as i32;
    record.LastHouse = house as i32;
}

/// Reset the forward recorder, as the C++ harness does with
/// `CNC_Turret_BaseRecord_Reset`.
pub fn base_reset() {
    unsafe {
        let record = &mut *(&raw mut BASE_RECORD);
        record.Calls = 0;
        record.LastClassId = -1;
        record.LastHouse = -1;
    }
}

/// The forward recorder, matching the C++ `CNC_Turret_BaseRecord`.
pub fn base_record() -> BaseRecord {
    unsafe { *(&raw const BASE_RECORD) }
}

/// A turret with the flattened `DriveClass` prefix.
#[derive(Clone)]
pub struct Turret {
    inner: TurretClass,
}

impl Turret {
    /// The shipped normal constructor: one `DriveClass(classid, house)` call.
    pub fn new(classid: UnitType, house: HousesType) -> Self {
        let mut turret = Turret {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            TurretClass::construct_1(&raw mut turret.inner, classid, house);
        }
        turret
    }

    /// The shipped default constructor: an empty body over the base's zeroing
    /// default construction.
    pub fn new_default() -> Self {
        let mut turret = Turret {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            TurretClass::construct(&raw mut turret.inner);
        }
        turret
    }

    /// `DriveClass::IsHarvesting`; the shipped one-bit flag, full width.
    pub fn is_harvesting(&self) -> u32 {
        self.inner.IsHarvesting
    }

    /// `DriveClass::IsMoebius`; the shipped one-bit flag, full width.
    pub fn is_moebius(&self) -> u32 {
        self.inner.IsMoebius
    }

    /// `DriveClass::MoebiusCountDown`; only the zero initial value is reached.
    pub fn moebius_count_down(&self) -> i32 {
        self.inner.MoebiusCountDown
    }

    /// `DriveClass::MoebiusCell`, the shipped `CELL` (`signed short`).
    pub fn moebius_cell(&self) -> i16 {
        self.inner.MoebiusCell
    }

    /// `DriveClass::IsTurretLockedDown`; the shipped one-bit flag, full width.
    pub fn is_turret_locked_down(&self) -> u32 {
        self.inner.IsTurretLockedDown
    }

    /// `DriveClass::IsOnShortTrack`; the shipped one-bit flag, full width.
    pub fn is_on_short_track(&self) -> u32 {
        self.inner.IsOnShortTrack
    }

    /// `DriveClass::SpeedAccum`.
    pub fn speed_accum(&self) -> i32 {
        self.inner.SpeedAccum
    }

    /// `DriveClass::TrackNumber`; starts at -1 after the normal constructor.
    pub fn track_number(&self) -> i32 {
        self.inner.TrackNumber
    }

    /// `DriveClass::TrackIndex`; starts at 0.
    pub fn track_index(&self) -> i32 {
        self.inner.TrackIndex
    }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// The opaque turret handle the C++ harness holds.
pub type TurretHandle = Turret;

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_create(classid: i8, house: i8) -> *mut TurretHandle {
    Box::into_raw(Box::new(Turret::new(
        classid as UnitType,
        house as HousesType,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_create_default() -> *mut TurretHandle {
    Box::into_raw(Box::new(Turret::new_default()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_destroy(turret: *mut TurretHandle) {
    if !turret.is_null() {
        drop(Box::from_raw(turret));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_is_harvesting(turret: *const TurretHandle) -> u32 {
    (*turret).is_harvesting()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_is_moebius(turret: *const TurretHandle) -> u32 {
    (*turret).is_moebius()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_moebius_count_down(turret: *const TurretHandle) -> i32 {
    (*turret).moebius_count_down()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_moebius_cell(turret: *const TurretHandle) -> i16 {
    (*turret).moebius_cell()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_is_turret_locked_down(turret: *const TurretHandle) -> u32 {
    (*turret).is_turret_locked_down()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_is_on_short_track(turret: *const TurretHandle) -> u32 {
    (*turret).is_on_short_track()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_speed_accum(turret: *const TurretHandle) -> i32 {
    (*turret).speed_accum()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_track_number(turret: *const TurretHandle) -> i32 {
    (*turret).track_number()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_get_track_index(turret: *const TurretHandle) -> i32 {
    (*turret).track_index()
}

#[no_mangle]
pub extern "C" fn cnc_turret_base_reset() {
    base_reset();
}

#[no_mangle]
pub extern "C" fn cnc_turret_struct_size() -> usize {
    std::mem::size_of::<TurretClass>()
}

#[no_mangle]
pub extern "C" fn cnc_turret_base_record() -> *const BaseRecord {
    &raw const BASE_RECORD
}
