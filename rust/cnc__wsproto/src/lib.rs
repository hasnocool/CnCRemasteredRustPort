//! `PacketTransport` from `REDALERT/_WSPROTO.CPP`.
//!
//! The unit is 37 lines with **1 own live line** under shipped defines
//! (`tools/measure_units.py --defines shipped REDALERT/_WSPROTO.CPP`):
//! `WinsockInterfaceClass *PacketTransport = 0;`. The header `_WSProto.h`
//! only forward-declares `WinsockInterfaceClass` and declares the extern
//! global, so this crate carries exactly that one global, initially null.
//! The class itself is translated in `cnc_wsproto` (`REDALERT/WSPROTO.CPP`);
//! here the type stays opaque, as in the shipped header.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(static_mut_refs)]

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
    include!("generated.rs");
}

pub use generated::WinsockInterfaceClass;

/// The shipped global, read back: initially null (`PacketTransport = 0`).
pub fn packet_transport() -> *mut WinsockInterfaceClass {
    unsafe { *generated::PacketTransport_0_get() }
}

/// Assign the shipped global. The pointer is opaque here, exactly as the
/// forward declaration in `_WSProto.h` leaves it.
///
/// # Safety
/// The caller owns the object `ptr` points at (or null); this function
/// only stores the pointer, as the C++ assignment does.
pub unsafe fn set_packet_transport(ptr: *mut WinsockInterfaceClass) {
    *generated::PacketTransport_0_get_mut() = ptr;
}

/// True when the global is still null, its shipped initial state.
pub fn packet_transport_is_null() -> bool {
    packet_transport().is_null()
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Returns the stored pointer; null until set, as shipped.
#[no_mangle]
pub unsafe extern "C" fn cnc__wsproto_packet_transport_get() -> *mut std::ffi::c_void {
    packet_transport() as *mut std::ffi::c_void
}

/// # Safety
/// `ptr` must be null or point at a live `WinsockInterfaceClass` object;
/// only the pointer value is stored, never dereferenced here.
#[no_mangle]
pub unsafe extern "C" fn cnc__wsproto_packet_transport_set(ptr: *mut std::ffi::c_void) {
    set_packet_transport(ptr as *mut WinsockInterfaceClass);
}

/// # Safety
/// No dereference; reports whether the global is null.
#[no_mangle]
pub unsafe extern "C" fn cnc__wsproto_packet_transport_is_null() -> i32 {
    i32::from(packet_transport_is_null())
}
