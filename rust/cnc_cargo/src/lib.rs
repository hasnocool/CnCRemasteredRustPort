//! `CargoClass` -- `REDALERT/CARGO.CPP`, translated.
//!
//! A transport's hold is an intrusive singly-linked list of `FootClass`
//! objects. `Attach` puts an object (or a chain of objects) at the head of the
//! list, `Attached_Object` reads the head, and `Detach_Object` unlinks and
//! returns it. The unit is 39 own live lines -- three members -- and includes
//! `function.h`, the umbrella that pulls in the whole object model.
//!
//! The shipped chain `ObjectClass -> TechnoClass -> FootClass` reaches this
//! unit only through two members: the inherited `Next` pointer (`OBJECT.H:127`)
//! and the virtual `Limbo()` it calls before splicing (`OBJECT.CPP:1456`). The
//! extraction's `cargostub.h` flattens those into one class, with
//! `ObjectClass` and `TechnoClass` as aliases, so the translation has no base
//! to drop and the intrusive list layout -- a pointer at offset zero -- is the
//! shipped one.
//!
//! Two shipped decisions are worth pinning:
//!
//! * `Attach` does **not** insert the passed chain one object at a time. It
//!   walks to the chain's tail, points that tail at the old hold, makes the
//!   passed head the new hold, then recounts the whole list into `Quantity`.
//!   The recount starts at zero, so `Quantity` is always the list length, and
//!   because it is the shipped `unsigned char` it wraps at 256.
//! * `Detach_Object` removes the **head** -- the last thing attached, LIFO at
//!   group granularity -- clears that object's `Next`, and decrements the
//!   count. An empty hold answers null and does not decrement.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// A cargo hold: the shipped two fields over the flattened object model.
pub struct Cargo {
    raw: CargoClass,
}

impl Default for Cargo {
    /// The shipped default constructor: an empty hold.
    fn default() -> Self {
        let mut raw: CargoClass = unsafe { std::mem::zeroed() };
        unsafe { CargoClass::construct_1(&mut raw, std::ptr::null()) };
        Cargo { raw }
    }
}

impl Cargo {
    pub fn new() -> Self {
        Self::default()
    }

    /// `CargoClass::Attach`: put `object` -- and any chain hanging off it -- at
    /// the head of the hold. A null object is ignored.
    pub fn attach(&mut self, object: *mut FootClass) {
        unsafe { CargoClass::Attach(&mut self.raw, object) }
    }

    /// `CargoClass::Attached_Object`: the head of the hold, or null.
    pub fn attached_object(&self) -> *mut FootClass {
        unsafe { CargoClass::Attached_Object(&self.raw) }
    }

    /// `CargoClass::Detach_Object`: unlink and return the head, or null.
    pub fn detach_object(&mut self) -> *mut FootClass {
        unsafe { CargoClass::Detach_Object(&mut self.raw) }
    }

    /// `CargoClass::How_Many`: the recounted list length as `int`.
    pub fn how_many(&self) -> i32 {
        unsafe { CargoClass::How_Many(&self.raw) }
    }

    /// `CargoClass::Is_Something_Attached`.
    pub fn is_something_attached(&self) -> bool {
        unsafe { CargoClass::Is_Something_Attached(&self.raw) }
    }

    /// The shipped one-byte count, before the `int` widening.
    pub fn quantity(&self) -> u8 {
        self.raw.Quantity
    }

    /// The shipped list pointer, before the accessors.
    pub fn hold(&self) -> *mut FootClass {
        self.raw.CargoHold
    }
}

/// Allocate one closure `FootClass` whose `Next` is `next`.
pub fn unit_new(next: *mut FootClass) -> *mut FootClass {
    Box::into_raw(Box::new(FootClass {
        Next: next,
        LimboCalls: 0,
        IsInLimbo: 0,
    }))
}

/// # Safety
/// `unit` must come from `unit_new` and must not be used after.
pub unsafe fn unit_free(unit: *mut FootClass) {
    if !unit.is_null() {
        drop(Box::from_raw(unit));
    }
}

/// # Safety
/// `unit` must be a live closure `FootClass`.
pub unsafe fn unit_next(unit: *const FootClass) -> *mut FootClass {
    (*unit).Next
}

/// # Safety
/// `unit` must be a live closure `FootClass`.
pub unsafe fn unit_set_next(unit: *mut FootClass, next: *mut FootClass) {
    (*unit).Next = next;
}

/// # Safety
/// `unit` must be a live closure `FootClass`.
pub unsafe fn unit_limbo_calls(unit: *const FootClass) -> i32 {
    (*unit).LimboCalls
}

/// # Safety
/// `unit` must be a live closure `FootClass`.
pub unsafe fn unit_is_in_limbo(unit: *const FootClass) -> bool {
    (*unit).IsInLimbo != 0
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_cargo_new() -> *mut Cargo {
    Box::into_raw(Box::new(Cargo::default()))
}

/// # Safety
/// `cargo` must come from `cnc_cargo_new` and must not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_free(cargo: *mut Cargo) {
    if !cargo.is_null() {
        drop(Box::from_raw(cargo));
    }
}

/// # Safety
/// `cargo` must be live; `object` a live closure `FootClass` or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_attach(cargo: *mut Cargo, object: *mut FootClass) {
    (*cargo).attach(object);
}

/// # Safety
/// `cargo` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_attached(cargo: *const Cargo) -> *mut FootClass {
    (*cargo).attached_object()
}

/// # Safety
/// `cargo` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_detach(cargo: *mut Cargo) -> *mut FootClass {
    (*cargo).detach_object()
}

/// # Safety
/// `cargo` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_how_many(cargo: *const Cargo) -> i32 {
    (*cargo).how_many()
}

/// # Safety
/// `cargo` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_is_attached(cargo: *const Cargo) -> i32 {
    (*cargo).is_something_attached() as i32
}

/// # Safety
/// `cargo` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_quantity(cargo: *const Cargo) -> u32 {
    (*cargo).quantity() as u32
}

/// # Safety
/// `cargo` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_hold(cargo: *const Cargo) -> *mut FootClass {
    (*cargo).hold()
}

#[no_mangle]
pub extern "C" fn cnc_unit_new(next: *mut FootClass) -> *mut FootClass {
    unit_new(next)
}

/// # Safety
/// `unit` must come from `cnc_unit_new` and must not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_unit_free(unit: *mut FootClass) {
    unit_free(unit);
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_unit_next(unit: *const FootClass) -> *mut FootClass {
    unit_next(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_unit_set_next(unit: *mut FootClass, next: *mut FootClass) {
    unit_set_next(unit, next);
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_unit_limbo_calls(unit: *const FootClass) -> i32 {
    unit_limbo_calls(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_unit_is_in_limbo(unit: *const FootClass) -> i32 {
    unit_is_in_limbo(unit) as i32
}

#[test]
fn the_crate_is_wired() {
    let mut cargo = Cargo::new();
    assert_eq!(cargo.how_many(), 0);
    assert!(!cargo.is_something_attached());

    let unit = unit_new(std::ptr::null_mut());
    cargo.attach(unit);
    assert_eq!(cargo.how_many(), 1);
    assert_eq!(cargo.attached_object(), unit);
    assert_eq!(cargo.detach_object(), unit);

    unsafe { unit_free(unit) };
}
