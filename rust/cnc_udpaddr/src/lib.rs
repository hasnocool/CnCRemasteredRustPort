//! UDP broadcast addresses — `REDALERT/UDPADDR.CPP`, translated.
//!
//! The shipped unit is smaller than its 234-line source suggests. Measured:
//! **4 own live lines**, class set `[]`. The only compiled function is:
//!
//! ```text
//! bool Get_Broadcast_Addresses (void)
//! {
//!     return false;
//! #if (0)//PG
//!     ... the IP-address-list dialog ...
//! #endif
//! }
//! ```
//!
//! The unconditional `return false;` sits **before** `#if (0)`, so the dialog
//! and its final `return (true)` are never compiled, and every call answers
//! `false`. The measured closure is empty: no class, no global, and no called
//! function. `WSPUDP.h` is not carried because its only use is
//! `PacketTransport->Set_Broadcast_Address` inside that dead dialog.
//!
//! The translation keeps the shipped answer; `tests/parity.rs` pins it and
//! `cpp/harness/udpaddr_diff.cpp` proves it against the shipped C++.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(unused_imports)]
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

/// Safe wrapper for [`Get_Broadcast_Addresses_0`].
///
/// The shipped function takes no input and always answers `false`; there is no
/// state to read and no side effect to perform.
pub fn get_broadcast_addresses() -> bool {
    unsafe { generated::Get_Broadcast_Addresses_0() }
}

/// The C ABI the differential harness and the hybrid build use.
#[no_mangle]
pub unsafe extern "C" fn cnc_udpaddr_get_broadcast_addresses() -> bool {
    generated::Get_Broadcast_Addresses_0()
}
