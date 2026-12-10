//! `UDPInterfaceClass` from `REDALERT/WSPUDP.CPP`.
//!
//! The unit is the UDP half of the game's packet transport: it opens the
//! datagram socket on the Planet Westwood port, remembers the host's own
//! addresses so packets that loop back to itself are discarded, broadcasts to
//! every configured address, and services `WM_UDPASYNCEVENT` by reading
//! datagrams into `InBuffers` or draining `OutBuffers`.
//!
//! The module is a class over a base (`WinsockInterfaceClass`) and two
//! `DynamicVectorClass` members, so the migration is a de-virtualized stub
//! closure: `cpp/extracted/wspudp/wspudpstub.h` carries the reached base members
//! and a fixed-storage vector, `wspudp_translate.cpp` is one concrete class
//! with the shipped bodies, and the Winsock calls reach one stub state
//! (`cnc_wspudp_*`) shared with the C++ extraction.
//!
//! Four shipped facts are easy to get wrong and are pinned in `tests/parity.rs`
//! and `cpp/harness/wspudp_diff.cpp`:
//!
//! * `Set_Broadcast_Address` parses a dotted quad, and every byte is stored as
//!   the shipped `%hhu` does -- `"255.1.2.3"` is `[255,1,2,3]`;
//! * `Open_Socket` binds the network-order `PlanetWestwoodPortNumber` (1234)
//!   and adds **every** `gethostbyname` address to `LocalAddresses`;
//! * `Broadcast` sets `IsBroadcast` on the packet and copies the address into
//!   `Address+4`, leaving `Address+0` zero -- the packet's first four bytes are
//!   the family field;
//! * on `FD_WRITE`, a `sendto` failure that is **not** `WSAEWOULDBLOCK` returns
//!   without deleting the packet, while the `WSAEWOULDBLOCK` path falls through
//!   and deletes it. Both are pinned.
//!
//! `cpp2rust` has no template or virtual support, so the shipped class is
//! flattened in `wspudp_translate.h`; `cpp/harness/wspudp_diff.cpp` compiles the
//! shipped extraction and compares it with this translation.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(static_mut_refs)]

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

use std::ffi::{c_char, c_void};
use std::sync::{Mutex, MutexGuard};

/// The stub socket state is process-wide, so unit tests that drive it run one
/// at a time.
static TEST_LOCK: Mutex<()> = Mutex::new(());

pub fn test_lock() -> MutexGuard<'static, ()> {
    TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The shipped `WM_UDPASYNCEVENT`: `WM_USER + 116`.
pub const WM_UDPASYNCEVENT: u32 = 0x0400 + 116;

/// `FD_READ` / `FD_WRITE`, the two events `Message_Handler` services.
pub const FD_READ: i32 = 0x01;
pub const FD_WRITE: i32 = 0x02;

/// One `UDPInterfaceClass`.
///
/// The Rust object is the generated flattened class; this wrapper owns it and
/// offers the shipped operations in safe Rust.
pub struct Udp {
    raw: *mut generated::UDPInterfaceClass,
}

impl Udp {
    /// The shipped constructor: no broadcast addresses, no local addresses,
    /// invalid socket, Winsock not initialised.
    pub fn new() -> Self {
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<generated::UDPInterfaceClass>()
        }));
        unsafe { generated::UDPInterfaceClass::construct(raw) };
        Udp { raw }
    }

    /// `UDPInterfaceClass::Set_Broadcast_Address` -- the dotted quad is split
    /// by the shipped `%hhu.%hhu.%hhu.%hhu`.
    pub fn set_broadcast_address(&mut self, address: &str) {
        let mut bytes = address.as_bytes().to_vec();
        bytes.push(0);
        unsafe {
            generated::UDPInterfaceClass::Set_Broadcast_Address(
                self.raw,
                bytes.as_mut_ptr() as *mut c_void,
            )
        };
    }

    /// `UDPInterfaceClass::Open_Socket` -- bind, learn the local addresses,
    /// turn linger off, enable broadcast.
    pub fn open_socket(&mut self) -> bool {
        unsafe { generated::UDPInterfaceClass::Open_Socket(self.raw, 0) }
    }

    /// `UDPInterfaceClass::Broadcast` -- queue one packet per broadcast
    /// address and post the write event.
    pub fn broadcast(&mut self, data: &[u8]) {
        unsafe {
            generated::UDPInterfaceClass::Broadcast(
                self.raw,
                data.as_ptr() as *mut c_void,
                data.len() as i32,
            )
        };
    }

    /// `UDPInterfaceClass::Message_Handler` -- `lParam` carries
    /// `WSAGETSELECTEVENT` in its low word and `WSAGETSELECTERROR` in its high.
    pub fn message_handler(&mut self, message: u32, wparam: u32, lparam: i32) -> i32 {
        unsafe {
            generated::UDPInterfaceClass::Message_Handler(
                self.raw,
                std::ptr::null_mut(),
                message,
                wparam,
                lparam,
            )
        }
    }

    pub fn broadcast_count(&self) -> i32 {
        unsafe { generated::UDPInterfaceClass::stub_broadcast_count(self.raw) }
    }

    pub fn local_count(&self) -> i32 {
        unsafe { generated::UDPInterfaceClass::stub_local_count(self.raw) }
    }

    pub fn in_count(&self) -> i32 {
        unsafe { generated::UDPInterfaceClass::stub_in_count(self.raw) }
    }

    pub fn out_count(&self) -> i32 {
        unsafe { generated::UDPInterfaceClass::stub_out_count(self.raw) }
    }

    pub fn broadcast_byte(&self, index: i32, offset: i32) -> u8 {
        unsafe { generated::UDPInterfaceClass::stub_broadcast_byte(self.raw, index, offset) }
    }

    pub fn local_byte(&self, index: i32, offset: i32) -> u8 {
        unsafe { generated::UDPInterfaceClass::stub_local_byte(self.raw, index, offset) }
    }

    pub fn packet_len(&self, incoming: bool, index: i32) -> i32 {
        unsafe { generated::UDPInterfaceClass::stub_packet_len(self.raw, incoming, index) }
    }

    pub fn packet_byte(&self, incoming: bool, index: i32, offset: i32) -> u8 {
        unsafe { generated::UDPInterfaceClass::stub_packet_byte(self.raw, incoming, index, offset) }
    }

    pub fn packet_address_byte(&self, incoming: bool, index: i32, offset: i32) -> u8 {
        unsafe {
            generated::UDPInterfaceClass::stub_packet_address_byte(
                self.raw, incoming, index, offset,
            )
        }
    }

    pub fn packet_broadcast(&self, index: i32) -> bool {
        unsafe { generated::UDPInterfaceClass::stub_packet_broadcast(self.raw, index) }
    }

    pub fn socket(&self) -> u32 {
        unsafe { generated::UDPInterfaceClass::stub_socket(self.raw) }
    }

    pub fn initialised(&self) -> bool {
        unsafe { generated::UDPInterfaceClass::stub_initialised(self.raw) }
    }
}

impl Default for Udp {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Udp {
    fn drop(&mut self) {
        unsafe {
            generated::UDPInterfaceClass::destructor(self.raw);
            drop(Box::from_raw(self.raw));
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_wspudp_new() -> *mut Udp {
    Box::into_raw(Box::new(Udp::new()))
}

/// # Safety
/// `udp` must come from `cnc_wspudp_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_destroy(udp: *mut Udp) {
    if !udp.is_null() {
        drop(Box::from_raw(udp));
    }
}

/// # Safety
/// `udp` must be live; `address` must be a NUL-terminated dotted quad.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_set_broadcast_address(udp: *mut Udp, address: *const c_char) {
    if udp.is_null() || address.is_null() {
        return;
    }
    let text = std::ffi::CStr::from_ptr(address).to_string_lossy();
    (*udp).set_broadcast_address(&text);
}

/// # Safety
/// `udp` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_open_socket(udp: *mut Udp) -> i32 {
    if udp.is_null() {
        return 0;
    }
    (*udp).open_socket() as i32
}

/// # Safety
/// `udp` must be live and `buffer` readable for `length` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_broadcast(udp: *mut Udp, buffer: *const u8, length: i32) {
    if udp.is_null() || buffer.is_null() || length < 0 {
        return;
    }
    (*udp).broadcast(std::slice::from_raw_parts(buffer, length as usize));
}

/// # Safety
/// `udp` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_message_handler(
    udp: *mut Udp,
    message: u32,
    wparam: u32,
    lparam: i32,
) -> i32 {
    if udp.is_null() {
        return 1;
    }
    (*udp).message_handler(message, wparam, lparam)
}

/// # Safety
/// `udp` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_broadcast_count(udp: *mut Udp) -> i32 {
    (*udp).broadcast_count()
}

/// # Safety
/// `udp` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_local_count(udp: *mut Udp) -> i32 {
    (*udp).local_count()
}

/// # Safety
/// `udp` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_in_count(udp: *mut Udp) -> i32 {
    (*udp).in_count()
}

/// # Safety
/// `udp` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_out_count(udp: *mut Udp) -> i32 {
    (*udp).out_count()
}

/// # Safety
/// `udp` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_broadcast_byte(udp: *mut Udp, index: i32, offset: i32) -> u8 {
    (*udp).broadcast_byte(index, offset)
}

/// # Safety
/// `udp` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_local_byte(udp: *mut Udp, index: i32, offset: i32) -> u8 {
    (*udp).local_byte(index, offset)
}

/// # Safety
/// `udp` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_packet_len(udp: *mut Udp, incoming: i32, index: i32) -> i32 {
    (*udp).packet_len(incoming != 0, index)
}

/// # Safety
/// `udp` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_packet_byte(
    udp: *mut Udp,
    incoming: i32,
    index: i32,
    offset: i32,
) -> u8 {
    (*udp).packet_byte(incoming != 0, index, offset)
}

/// # Safety
/// `udp` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_packet_address_byte(
    udp: *mut Udp,
    incoming: i32,
    index: i32,
    offset: i32,
) -> u8 {
    (*udp).packet_address_byte(incoming != 0, index, offset)
}

/// # Safety
/// `udp` must be live and the index in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_packet_broadcast(udp: *mut Udp, index: i32) -> i32 {
    (*udp).packet_broadcast(index) as i32
}

/// # Safety
/// `udp` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_socket_value(udp: *mut Udp) -> u32 {
    (*udp).socket()
}

/// # Safety
/// `udp` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_initialised(udp: *mut Udp) -> i32 {
    (*udp).initialised() as i32
}
