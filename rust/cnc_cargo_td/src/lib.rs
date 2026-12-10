//! `CargoClass` -- `TIBERIANDAWN/CARGO.CPP`, translated.
//!
//! A transport holds a LIFO chain of `FootClass` objects. `Attach` unlinks the
//! new object from the map, splices the whole chain it already carries behind
//! itself and in front of the old hold, and recounts the hold by walking the
//! chain. `Detach_Object` removes the head, clears its `Next` and decrements
//! the count. `Attached_Object` answers the head only when one is present.
//!
//! The unit is 39 own live lines. It includes `function.h`, the umbrella, so
//! the extraction routes the umbrella at `cargo.h` and supplies
//! `cargostub.h`. The stub is exactly the closure the live lines reach:
//!
//! * `ObjectClass::Next`, the intrusive singly linked list pointer. It is
//!   flattened into `FootClass` as the first field, and both upcasts the
//!   shipped C++ performs implicitly (`FootClass *` into `ObjectClass *`) are
//!   spelled in the translation.
//! * `FootClass` itself, whose shipped `Limbo` body lives in `FOOT.CPP` and is
//!   outside this unit. The stub records the call instead; the differential
//!   harness compares the record on both sides. `Id` gives a node an identity
//!   that is comparable across the two implementations.
//!
//! Two shipped details are pinned by the tests and the harness:
//!
//! * **`Quantity` is an `unsigned char`.** `Attach` recounts it from zero, so
//!   a stale value never survives an attach; `Detach_Object` decrements it
//!   without a recount, so detaching from a hold whose count is zero wraps it
//!   to 255. The Rust side uses the same wrapping decrement.
//! * **`Attach` splices the passed object's whole chain, but limboes only the
//!   passed head.** A pre-chained object therefore arrives without the rest of
//!   its chain being unlinked from the map.
//!
//! `Quantity`/`CargoHold` live at their shipped declaration order in
//! `CargoClass`; the translation publishes them so the harness can observe
//! them directly, and the C ABI below is the only surface the harness links.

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// The C ABI the differential harness links.
//
// Every pointer is an owning allocation: a `CargoClass` or a `FootClass`
// node. The harness builds identical chains on both sides and compares the
// hold, the count and each node's `Limbo` record.
// ---------------------------------------------------------------------------

/// Allocate a cargo hold in its shipped empty state (`Quantity = 0`,
/// `CargoHold = 0`).
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_new() -> *mut CargoClass {
    Box::into_raw(Box::new(CargoClass::default()))
}

/// Free a hold. The attached nodes are not freed; the harness owns them.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_free(cargo: *mut CargoClass) {
    if !cargo.is_null() {
        drop(Box::from_raw(cargo));
    }
}

/// The raw `unsigned char` count.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_quantity(cargo: *const CargoClass) -> i32 {
    (*cargo).Quantity as i32
}

/// Write the count directly, so the harness can exercise a stale or
/// inconsistent value.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_set_quantity(cargo: *mut CargoClass, value: i32) {
    (*cargo).Quantity = (value & 0xff) as u8;
}

/// The head of the hold, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_hold(cargo: *const CargoClass) -> *mut FootClass {
    (*cargo).CargoHold
}

/// `CargoClass::How_Many`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_how_many(cargo: *const CargoClass) -> i32 {
    CargoClass::How_Many(cargo)
}

/// `CargoClass::Is_Something_Attached`, as 1/0.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_is_something_attached(cargo: *const CargoClass) -> i32 {
    CargoClass::Is_Something_Attached(cargo) as i32
}

/// `CargoClass::Attach`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_attach(cargo: *mut CargoClass, object: *mut FootClass) {
    CargoClass::Attach(cargo, object);
}

/// `CargoClass::Detach_Object`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_detach(cargo: *mut CargoClass) -> *mut FootClass {
    CargoClass::Detach_Object(cargo)
}

/// `CargoClass::Attached_Object`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_attached(cargo: *const CargoClass) -> *mut FootClass {
    CargoClass::Attached_Object(cargo)
}

/// Allocate one `FootClass` node with its `Next` cleared and its `Limbo`
/// record at zero.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_node_new(id: i32) -> *mut FootClass {
    Box::into_raw(Box::new(FootClass {
        Next: std::ptr::null_mut(),
        Id: id,
        LimboCalls: 0,
    }))
}

/// Free one node.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_node_free(node: *mut FootClass) {
    if !node.is_null() {
        drop(Box::from_raw(node));
    }
}

/// A node's harness identity.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_node_id(node: *const FootClass) -> i32 {
    (*node).Id
}

/// A node's `Limbo` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_node_limbo_calls(node: *const FootClass) -> i32 {
    (*node).LimboCalls
}

/// The next node in the chain, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_node_next(node: *const FootClass) -> *mut FootClass {
    (*node).Next as *mut FootClass
}

/// Link one node to the next, the way the harness builds a pre-chained
/// object.
#[no_mangle]
pub unsafe extern "C" fn cnc_cargo_td_node_set_next(node: *mut FootClass, next: *mut FootClass) {
    (*node).Next = next as *mut ObjectClass;
}
