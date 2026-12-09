//! `IPXInterfaceClass` from `REDALERT/WSPIPX.CPP`.
//!
//! The unit is the IPX half of the game's packet transport: it finds the
//! network card's IPX network/node, opens the datagram socket on the requested
//! socket number, and services `WM_IPXASYNCEVENT` by reading datagrams into
//! `InBuffers` or draining `OutBuffers`. Broadcasts go to the adapter's network
//! number with the all-ones node.
//!
//! The module is a class over a base (`WinsockInterfaceClass`), a
//! `DynamicVectorClass` pair and the `IPXAddressClass` utility, so the
//! migration is a de-virtualized stub closure:
//! `cpp/extracted/wspipx/wspipx.h` carries the reached base members flattened
//! into one plain class and a fixed-storage packet list,
//! `wspipx_translate.cpp` carries the shipped bodies, and the Winsock/IPX calls
//! reach one stub state (`cnc_wspipx_*`) shared with the C++ extraction.
//!
//! Shipped facts pinned in `tests/parity.rs` and `cpp/harness/wspipx_diff.cpp`:
//!
//! * the constructor leaves `MyNode` at all-ones and no shipped line ever
//!   assigns it, so the "packet from me" test matches only an all-ones node
//!   on the adapter's network;
//! * `Open_Socket` sets the outgoing socket number with `htons`, but binds the
//!   main socket with the 16-byte length the shipped source passes (the
//!   address record is 14 bytes, so the two trailing bytes are the stack's);
//! * the main bind address is rewritten by `Get_Network_Card_Address`, so it
//!   carries the adapter's netnum **and** nodenum over the -1 node memset;
//! * `BroadcastNode` is all-ones and never reassigned, so a broadcast packet
//!   goes to `<adapter netnum><ff ff ff ff ff ff>`;
//! * on `FD_WRITE`, a `sendto` error that is **not** `WSAEWOULDBLOCK` clears
//!   the error and breaks, leaving the packet queued; `WSAEWOULDBLOCK` (10035)
//!   falls through and the packet **is** deleted. Both are pinned.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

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

/// The shipped `WM_IPXASYNCEVENT`: `WM_USER + 115`.
pub const WM_IPXASYNCEVENT: u32 = 0x0400 + 115;

/// `FD_READ` / `FD_WRITE`, the two events `Message_Handler` services.
pub const FD_READ: i32 = 0x01;
pub const FD_WRITE: i32 = 0x02;

/// One `IPXInterfaceClass`.
pub struct Ipx {
    raw: *mut generated::IPXInterfaceClass,
}

impl Ipx {
    /// The shipped constructor: broadcast defaults, invalid socket, Winsock
    /// not initialised.
    pub fn new() -> Self {
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<generated::IPXInterfaceClass>()
        }));
        unsafe { generated::IPXInterfaceClass::construct(raw) };
        Ipx { raw }
    }

    /// `IPXInterfaceClass::Get_Network_Card_Address` -- the adapter's netnum
    /// and nodenum, and the netnum into `BroadcastNet`.
    pub fn get_network_card_address(&mut self, card_number: i32) -> (bool, [u8; 14]) {
        let mut address = generated::SOCKADDR_IPX::default();
        let ok = unsafe {
            generated::IPXInterfaceClass::Get_Network_Card_Address(
                self.raw,
                card_number,
                &mut address as *mut generated::SOCKADDR_IPX,
            )
        };
        let mut bytes = [0u8; 14];
        unsafe {
            std::ptr::copy_nonoverlapping(
                &address as *const generated::SOCKADDR_IPX as *const u8,
                bytes.as_mut_ptr(),
                14,
            )
        };
        (ok, bytes)
    }

    /// `IPXInterfaceClass::Open_Socket` -- find the card, create and bind the
    /// IPX socket, then set its packet-type options.
    pub fn open_socket(&mut self, socketnum: u32) -> bool {
        unsafe { generated::IPXInterfaceClass::Open_Socket(self.raw, socketnum) }
    }

    /// `IPXInterfaceClass::Message_Handler` -- `lParam` carries
    /// `WSAGETSELECTEVENT` in its low word and `WSAGETSELECTERROR` in its high.
    pub fn message_handler(&mut self, message: u32, wparam: u32, lparam: i32) -> i32 {
        unsafe {
            generated::IPXInterfaceClass::Message_Handler(
                self.raw,
                std::ptr::null_mut(),
                message,
                wparam,
                lparam,
            )
        }
    }

    /// The shipped callers elsewhere (`WSPROTO.CPP`'s `WriteTo`) are what queue
    /// an outgoing packet; this is the harness's same entry point.
    pub fn queue_outgoing(&mut self, data: &[u8], netnum: &[u8; 4], nodenum: &[u8; 6],
                          is_broadcast: bool) {
        unsafe {
            generated::IPXInterfaceClass::stub_queue_outgoing(
                self.raw,
                data.as_ptr(),
                data.len() as i32,
                netnum.as_ptr(),
                nodenum.as_ptr(),
                is_broadcast as i32,
            )
        };
    }

    pub fn in_count(&self) -> i32 {
        unsafe { generated::IPXInterfaceClass::stub_in_count(self.raw) }
    }

    pub fn out_count(&self) -> i32 {
        unsafe { generated::IPXInterfaceClass::stub_out_count(self.raw) }
    }

    pub fn packet_len(&self, incoming: bool, index: i32) -> i32 {
        unsafe { generated::IPXInterfaceClass::stub_packet_len(self.raw, incoming, index) }
    }

    pub fn packet_byte(&self, incoming: bool, index: i32, offset: i32) -> u8 {
        unsafe {
            generated::IPXInterfaceClass::stub_packet_byte(self.raw, incoming, index, offset)
        }
    }

    pub fn packet_address_byte(&self, incoming: bool, index: i32, offset: i32) -> u8 {
        unsafe {
            generated::IPXInterfaceClass::stub_packet_address_byte(
                self.raw, incoming, index, offset,
            )
        }
    }

    pub fn packet_broadcast(&self, index: i32) -> bool {
        unsafe { generated::IPXInterfaceClass::stub_packet_broadcast(self.raw, index) }
    }

    pub fn socket(&self) -> u32 {
        unsafe { generated::IPXInterfaceClass::stub_socket(self.raw) }
    }

    pub fn initialised(&self) -> bool {
        unsafe { generated::IPXInterfaceClass::stub_initialised(self.raw) }
    }

    pub fn ipx_socket_number(&self) -> u32 {
        unsafe { generated::IPXInterfaceClass::stub_ipx_socket_number(self.raw) }
    }

    pub fn broadcast_net_byte(&self, offset: i32) -> u8 {
        unsafe { generated::IPXInterfaceClass::stub_broadcast_net_byte(self.raw, offset) }
    }

    pub fn broadcast_node_byte(&self, offset: i32) -> u8 {
        unsafe { generated::IPXInterfaceClass::stub_broadcast_node_byte(self.raw, offset) }
    }

    pub fn my_node_byte(&self, offset: i32) -> u8 {
        unsafe { generated::IPXInterfaceClass::stub_my_node_byte(self.raw, offset) }
    }
}

impl Default for Ipx {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Ipx {
    fn drop(&mut self) {
        unsafe { std::mem::drop(Box::from_raw(self.raw)) };
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_wspipx_new() -> *mut Ipx {
    Box::into_raw(Box::new(Ipx::new()))
}

/// # Safety
/// `ipx` must come from `cnc_wspipx_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_destroy(ipx: *mut Ipx) {
    if !ipx.is_null() {
        std::mem::drop(Box::from_raw(ipx));
    }
}

/// # Safety
/// `ipx` must be live and `out` writable for 14 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_get_network_card_address(
    ipx: *mut Ipx,
    card_number: i32,
    out: *mut u8,
) -> i32 {
    let (ok, bytes) = (*ipx).get_network_card_address(card_number);
    if !out.is_null() {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, 14);
    }
    ok as i32
}

/// # Safety
/// `ipx` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_open_socket(ipx: *mut Ipx, socketnum: u32) -> i32 {
    (*ipx).open_socket(socketnum) as i32
}

/// # Safety
/// `ipx` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_message_handler(
    ipx: *mut Ipx,
    message: u32,
    wparam: u32,
    lparam: i32,
) -> i32 {
    (*ipx).message_handler(message, wparam, lparam)
}

/// # Safety
/// `ipx` must be live and the pointers readable for the stated lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_queue_outgoing(
    ipx: *mut Ipx,
    data: *const u8,
    len: i32,
    netnum: *const u8,
    nodenum: *const u8,
    is_broadcast: i32,
) {
    let data = std::slice::from_raw_parts(data, len.clamp(0, 1024) as usize);
    let net = std::slice::from_raw_parts(netnum, 4);
    let node = std::slice::from_raw_parts(nodenum, 6);
    (*ipx).queue_outgoing(
        data,
        &[net[0], net[1], net[2], net[3]],
        &[node[0], node[1], node[2], node[3], node[4], node[5]],
        is_broadcast != 0,
    );
}

/// # Safety
/// `ipx` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_in_count(ipx: *mut Ipx) -> i32 {
    (*ipx).in_count()
}

/// # Safety
/// `ipx` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_out_count(ipx: *mut Ipx) -> i32 {
    (*ipx).out_count()
}

/// # Safety
/// `ipx` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_packet_len(
    ipx: *mut Ipx,
    incoming: i32,
    index: i32,
) -> i32 {
    (*ipx).packet_len(incoming != 0, index)
}

/// # Safety
/// `ipx` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_packet_byte(
    ipx: *mut Ipx,
    incoming: i32,
    index: i32,
    offset: i32,
) -> u8 {
    (*ipx).packet_byte(incoming != 0, index, offset)
}

/// # Safety
/// `ipx` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_packet_address_byte(
    ipx: *mut Ipx,
    incoming: i32,
    index: i32,
    offset: i32,
) -> u8 {
    (*ipx).packet_address_byte(incoming != 0, index, offset)
}

/// # Safety
/// `ipx` must be live and the index in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_packet_broadcast(ipx: *mut Ipx, index: i32) -> i32 {
    (*ipx).packet_broadcast(index) as i32
}

/// # Safety
/// `ipx` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_socket_value(ipx: *mut Ipx) -> u32 {
    (*ipx).socket()
}

/// # Safety
/// `ipx` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_initialised(ipx: *mut Ipx) -> i32 {
    (*ipx).initialised() as i32
}

/// # Safety
/// `ipx` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_ipx_socket_number(ipx: *mut Ipx) -> u32 {
    (*ipx).ipx_socket_number()
}

/// # Safety
/// `ipx` must be live and the offset in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_broadcast_net_byte(ipx: *mut Ipx, offset: i32) -> u8 {
    (*ipx).broadcast_net_byte(offset)
}

/// # Safety
/// `ipx` must be live and the offset in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_broadcast_node_byte(ipx: *mut Ipx, offset: i32) -> u8 {
    (*ipx).broadcast_node_byte(offset)
}

/// # Safety
/// `ipx` must be live and the offset in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_my_node_byte(ipx: *mut Ipx, offset: i32) -> u8 {
    (*ipx).my_node_byte(offset)
}
