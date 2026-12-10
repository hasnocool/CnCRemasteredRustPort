//! `UnitTrackerClass` from `TIBERIANDAWN/UTRACKER.CPP` / `UTRACKER.H`.
//!
//! The unit tracker exists to hold the per-side statistics an internet game
//! reports: one 32-bit total per unit type, a count of how many types there
//! are, and a flag saying whether the totals are currently in network byte
//! order. Measured with `tools/measure_units.py --defines shipped`: the unit is
//! **57 own live lines**, and the only `*Class` it reaches is `UnitTrackerClass`
//! itself -- nothing in the game object model is read.
//!
//! The closure is the C library and the byte-order convention: `memset` from
//! `<string.h>`, and `htonl`/`ntohl` from the Win32 `<winsock.h>`. The
//! `win32shim` deliberately does not provide `<winsock.h>` (the modules that
//! call the sockets API cannot be translated), so the extraction routes the
//! header at `<arpa/inet.h>`, whose helpers mean the same thing on the wire
//! (the `field` module's precedent). cpp2rust lowers them to `u32::to_be` and
//! `u32::from_be`, which is the shipped conversion on a little-endian host.
//!
//! **The width trap is `long`.** The shipped totals are `long`, four bytes on
//! Win32 and eight on this host; an unpinned translation would double the
//! array, change `sizeof(long)` in `Clear_Unit_Total`, and make every wire
//! conversion eight bytes wide. The extraction pins every `long` to `int32_t`
//! and the translated struct is `i32` throughout; the parity tests read the
//! four-byte stride back through the returned pointer.
//!
//! The shipped destructor frees with `delete UnitTotals` -- the source's own
//! non-array spelling -- and the allocation is restored to the exact layout
//! `new int32_t[n]` uses, so the free is well-formed. The shipped
//! `Get_Unit_Total` (added to the header in 2020 without an implementation)
//! answers `0` for a null array and for any out-of-range type.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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

pub use generated::UnitTrackerClass;

/// A unit-total tracker: the shipped fixed-size array, its type count, and the
/// byte-order flag.
pub struct UnitTracker {
    raw: UnitTrackerClass,
}

impl UnitTracker {
    /// `UnitTrackerClass(int unit_count)` (`UTRACKER.CPP:62-70`): allocate one
    /// 32-bit total per type, record the count, start in host order, and clear
    /// every entry.
    pub fn new(unit_count: i32) -> Self {
        let mut raw: UnitTrackerClass = unsafe { std::mem::zeroed() };
        unsafe { UnitTrackerClass::construct(&raw mut raw, unit_count) };
        Self { raw }
    }

    /// `Increment_Unit_Total`: the indexed counter goes up by one.
    pub fn increment_unit_total(&mut self, unit_type: i32) {
        unsafe { UnitTrackerClass::Increment_Unit_Total(&mut self.raw, unit_type) }
    }

    /// `Decrement_Unit_Total`: the indexed counter goes down by one.
    pub fn decrement_unit_total(&mut self, unit_type: i32) {
        unsafe { UnitTrackerClass::Decrement_Unit_Total(&mut self.raw, unit_type) }
    }

    /// `Clear_Unit_Total`: zero every entry.
    pub fn clear_unit_total(&mut self) {
        unsafe { UnitTrackerClass::Clear_Unit_Total(&mut self.raw) }
    }

    /// `Get_All_Totals`: the base of the totals array.
    pub fn get_all_totals(&self) -> *mut i32 {
        unsafe { UnitTrackerClass::Get_All_Totals(&self.raw as *const _ as *mut UnitTrackerClass) }
    }

    /// `Get_Unit_Total`: the total for `unit_type`, or `0` when the type is out
    /// of range (the shipped 2020 bounds check).
    pub fn get_unit_total(&self, unit_type: i32) -> i32 {
        unsafe {
            UnitTrackerClass::Get_Unit_Total(
                &self.raw as *const _ as *mut UnitTrackerClass,
                unit_type,
            )
        }
    }

    /// `Get_Unit_Count` (the header's inline): how many types were reserved.
    pub fn get_unit_count(&self) -> i32 {
        unsafe { UnitTrackerClass::Get_Unit_Count(&self.raw as *const _ as *mut UnitTrackerClass) }
    }

    /// `To_Network_Format`: convert every total to big-endian, once.
    pub fn to_network_format(&mut self) {
        unsafe { UnitTrackerClass::To_Network_Format(&mut self.raw) }
    }

    /// `To_PC_Format`: convert every total back to host order, once.
    pub fn to_pc_format(&mut self) {
        unsafe { UnitTrackerClass::To_PC_Format(&mut self.raw) }
    }

    /// The private `InNetworkFormat` flag the shipped header does not expose.
    pub fn in_network_format(&self) -> bool {
        unsafe {
            UnitTrackerClass::In_Network_Format(&self.raw as *const _ as *mut UnitTrackerClass) != 0
        }
    }

    /// The totals as a slice, for tests and the differential.
    pub fn totals(&self) -> &[i32] {
        let len = self.get_unit_count().max(0) as usize;
        let ptr = self.get_all_totals();
        if ptr.is_null() || len == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }
}

impl Drop for UnitTracker {
    fn drop(&mut self) {
        unsafe { UnitTrackerClass::destructor(&mut self.raw) }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_utracker_td_create(unit_count: i32) -> *mut UnitTracker {
    Box::into_raw(Box::new(UnitTracker::new(unit_count)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_destroy(tracker: *mut UnitTracker) {
    if !tracker.is_null() {
        drop(Box::from_raw(tracker));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_increment_unit_total(
    tracker: *mut UnitTracker,
    unit_type: i32,
) {
    (*tracker).increment_unit_total(unit_type);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_decrement_unit_total(
    tracker: *mut UnitTracker,
    unit_type: i32,
) {
    (*tracker).decrement_unit_total(unit_type);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_clear_unit_total(tracker: *mut UnitTracker) {
    (*tracker).clear_unit_total();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_get_unit_total(
    tracker: *mut UnitTracker,
    unit_type: i32,
) -> i32 {
    (*tracker).get_unit_total(unit_type)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_get_all_totals(tracker: *mut UnitTracker) -> *mut i32 {
    (*tracker).get_all_totals()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_get_unit_count(tracker: *mut UnitTracker) -> i32 {
    (*tracker).get_unit_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_to_network_format(tracker: *mut UnitTracker) {
    (*tracker).to_network_format();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_to_pc_format(tracker: *mut UnitTracker) {
    (*tracker).to_pc_format();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_utracker_td_in_network_format(tracker: *mut UnitTracker) -> i32 {
    (*tracker).in_network_format() as i32
}
