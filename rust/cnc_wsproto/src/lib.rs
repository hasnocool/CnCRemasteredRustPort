//! `WinsockInterfaceClass` from `REDALERT/WSPROTO.CPP`.
//!
//! The unit is the connectionless-packet half of the game's transport: it
//! starts Winsock (`Init`), arms the async event on its socket
//! (`Start_Listening`), queues incoming and outgoing packet records
//! (`Read`, `WriteTo`, `Broadcast`), and tears everything down (`Close`,
//! `Close_Socket`, `Stop_Listening`). Measured: **156 own live lines**, class
//! set `['IPXAddressClass', 'WinsockInterfaceClass']`.
//!
//! The class is de-virtualized in `cpp/extracted/wsproto/wsproto.h`, its
//! `DynamicVectorClass<WinsockBufferType *>` members are the concrete
//! `PacketList`, and every Winsock call is routed onto the `cnc_wsproto_*`
//! stub ABI -- one socket state shared with the C++ extraction. The only
//! `IPXAddressClass` use is `sizeof` in `WriteTo`'s address copy; the mirror in
//! `wsprotostub.h` has `cnc_ipxaddr`'s two array fields (`NetworkNumber[4]`,
//! `NodeAddress[6]`, ten bytes).
//!
//! The shipped facts pinned in `tests/parity.rs` and
//! `cpp/harness/wsproto_diff.cpp`:
//!
//! * the constructor leaves `WinsockInitialised=false`, `Socket` invalid and
//!   `ASync` invalid (`:75-80`);
//! * `Close` returns immediately when never initialised, otherwise it stops
//!   listening, closes the socket and calls `WSACleanup` (`:117-140`);
//! * `Start_Listening` passes `Protocol_Event_Message()` -- the base's `0` --
//!   and `FD_READ | FD_WRITE` to `WSAAsyncSelect`, and a failure cancels the
//!   async request and invalidates `ASync` (`:182-201`);
//! * `Read` copies the packet's `BufferLen` bytes and all **64** address bytes,
//!   then deletes the packet (`:368-404`);
//! * `WriteTo` copies exactly `sizeof (IPXAddressClass)` = **10** address bytes
//!   and clears `IsBroadcast`; `Broadcast` copies no address and sets it
//!   (`:440-506`);
//! * `Set_Socket_Options` sets `SO_RCVBUF` then `SO_SNDBUF` to 128 KiB and
//!   returns true even after a failed `setsockopt` (`:561-591`).
//!
//! The C ABI below is what `cpp/harness/wsproto_diff.cpp` drives on both sides;
//! `tests/parity.rs` pins the same values read off the shipped source.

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

pub use generated::*;

use std::ffi::c_void;
use std::sync::{Mutex, MutexGuard};

/// The stub socket state is process-wide, so unit tests that drive it run one
/// at a time.
static TEST_LOCK: Mutex<()> = Mutex::new(());

pub fn test_lock() -> MutexGuard<'static, ()> {
    TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// `FD_READ` / `FD_WRITE`, the two events `Start_Listening` arms.
pub const FD_READ: i32 = 0x01;
pub const FD_WRITE: i32 = 0x02;

/// One `WinsockInterfaceClass`.
///
/// The Rust object is the generated de-virtualized class; this wrapper owns it
/// and offers the shipped operations in safe Rust.
pub struct WinsockInterface {
    raw: *mut WinsockInterfaceClass,
}

impl WinsockInterface {
    /// The shipped constructor: Winsock not initialised, socket and async
    /// handle invalid.
    pub fn new() -> Self {
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<WinsockInterfaceClass>()
        }));
        unsafe { WinsockInterfaceClass::construct(raw) };
        WinsockInterface { raw }
    }

    /// `WinsockInterfaceClass::Init`.
    pub fn init(&mut self) -> bool {
        unsafe { WinsockInterfaceClass::Init(self.raw) }
    }

    /// `WinsockInterfaceClass::Close`.
    pub fn close(&mut self) {
        unsafe { WinsockInterfaceClass::Close(self.raw) }
    }

    /// `WinsockInterfaceClass::Close_Socket`.
    pub fn close_socket(&mut self) {
        unsafe { WinsockInterfaceClass::Close_Socket(self.raw) }
    }

    /// `WinsockInterfaceClass::Start_Listening`.
    pub fn start_listening(&mut self) -> bool {
        unsafe { WinsockInterfaceClass::Start_Listening(self.raw) }
    }

    /// `WinsockInterfaceClass::Stop_Listening`.
    pub fn stop_listening(&mut self) {
        unsafe { WinsockInterfaceClass::Stop_Listening(self.raw) }
    }

    /// `WinsockInterfaceClass::Discard_In_Buffers`.
    pub fn discard_in_buffers(&mut self) {
        unsafe { WinsockInterfaceClass::Discard_In_Buffers(self.raw) }
    }

    /// `WinsockInterfaceClass::Discard_Out_Buffers`.
    pub fn discard_out_buffers(&mut self) {
        unsafe { WinsockInterfaceClass::Discard_Out_Buffers(self.raw) }
    }

    /// `WinsockInterfaceClass::Read`. `buffer_len` enters as the buffer's
    /// length and leaves as the packet's; `address_len` is echoed.
    pub fn read(&mut self, buffer: &mut [u8], address: &mut [u8]) -> (i32, i32) {
        let mut buffer_len = buffer.len() as i32;
        let mut address_len = address.len() as i32;
        let result = unsafe {
            WinsockInterfaceClass::Read(
                self.raw,
                buffer.as_mut_ptr() as *mut c_void,
                &mut buffer_len,
                address.as_mut_ptr() as *mut c_void,
                &mut address_len,
            )
        };
        (result, address_len)
    }

    /// `WinsockInterfaceClass::WriteTo`.
    pub fn write_to(&mut self, buffer: &[u8], address: &[u8]) {
        unsafe {
            WinsockInterfaceClass::WriteTo(
                self.raw,
                buffer.as_ptr() as *mut c_void,
                buffer.len() as i32,
                address.as_ptr() as *mut c_void,
            )
        };
    }

    /// `WinsockInterfaceClass::Broadcast`.
    pub fn broadcast(&mut self, buffer: &[u8]) {
        unsafe {
            WinsockInterfaceClass::Broadcast(
                self.raw,
                buffer.as_ptr() as *mut c_void,
                buffer.len() as i32,
            )
        };
    }

    /// `WinsockInterfaceClass::Clear_Socket_Error`.
    pub fn clear_socket_error(&mut self, socket: u32) {
        unsafe { WinsockInterfaceClass::Clear_Socket_Error(self.raw, socket) }
    }

    /// `WinsockInterfaceClass::Set_Socket_Options`.
    pub fn set_socket_options(&mut self) -> bool {
        unsafe { WinsockInterfaceClass::Set_Socket_Options(self.raw) }
    }

    pub fn initialised(&self) -> bool {
        unsafe { WinsockInterfaceClass::stub_initialised(self.raw) }
    }

    pub fn socket(&self) -> u32 {
        unsafe { WinsockInterfaceClass::stub_socket(self.raw) }
    }

    pub fn async_handle(&self) -> u64 {
        unsafe { WinsockInterfaceClass::stub_async(self.raw) }
    }

    pub fn set_socket(&mut self, socket: u32) {
        unsafe { WinsockInterfaceClass::stub_set_socket(self.raw, socket) }
    }

    pub fn set_async_handle(&mut self, handle: u64) {
        unsafe { WinsockInterfaceClass::stub_set_async(self.raw, handle) }
    }

    pub fn in_count(&self) -> i32 {
        unsafe { WinsockInterfaceClass::stub_in_count(self.raw) }
    }

    pub fn out_count(&self) -> i32 {
        unsafe { WinsockInterfaceClass::stub_out_count(self.raw) }
    }

    pub fn packet_len(&self, incoming: bool, index: i32) -> i32 {
        unsafe { WinsockInterfaceClass::stub_packet_len(self.raw, incoming, index) }
    }

    pub fn packet_byte(&self, incoming: bool, index: i32, offset: i32) -> u8 {
        unsafe { WinsockInterfaceClass::stub_packet_byte(self.raw, incoming, index, offset) }
    }

    pub fn packet_address_byte(&self, incoming: bool, index: i32, offset: i32) -> u8 {
        unsafe {
            WinsockInterfaceClass::stub_packet_address_byte(self.raw, incoming, index, offset)
        }
    }

    pub fn packet_broadcast(&self, index: i32) -> bool {
        unsafe { WinsockInterfaceClass::stub_packet_broadcast(self.raw, index) }
    }
}

impl Default for WinsockInterface {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for WinsockInterface {
    fn drop(&mut self) {
        unsafe {
            WinsockInterfaceClass::destructor(self.raw);
            drop(Box::from_raw(self.raw));
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_wsproto_new() -> *mut WinsockInterface {
    Box::into_raw(Box::new(WinsockInterface::new()))
}

/// # Safety
/// `object` must come from `cnc_wsproto_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_destroy(object: *mut WinsockInterface) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_init(object: *mut WinsockInterface) -> i32 {
    (*object).init() as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_close(object: *mut WinsockInterface) {
    (*object).close();
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_close_socket(object: *mut WinsockInterface) {
    (*object).close_socket();
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_start_listening(object: *mut WinsockInterface) -> i32 {
    (*object).start_listening() as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stop_listening(object: *mut WinsockInterface) {
    (*object).stop_listening();
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_discard_in_buffers(object: *mut WinsockInterface) {
    (*object).discard_in_buffers();
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_discard_out_buffers(object: *mut WinsockInterface) {
    (*object).discard_out_buffers();
}

/// # Safety
/// `object` must be live and the buffers writable for their stated lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_read(
    object: *mut WinsockInterface,
    buffer: *mut u8,
    buffer_len: *mut i32,
    address: *mut u8,
    address_len: *mut i32,
) -> i32 {
    WinsockInterfaceClass::Read(
        (*object).raw,
        buffer as *mut c_void,
        buffer_len,
        address as *mut c_void,
        address_len,
    )
}

/// # Safety
/// `object` must be live and `buffer`/`address` readable for their lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_write_to(
    object: *mut WinsockInterface,
    buffer: *const u8,
    buffer_len: i32,
    address: *const u8,
) {
    WinsockInterfaceClass::WriteTo(
        (*object).raw,
        buffer as *mut c_void,
        buffer_len,
        address as *mut c_void,
    )
}

/// # Safety
/// `object` must be live and `buffer` readable for `buffer_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_broadcast(
    object: *mut WinsockInterface,
    buffer: *const u8,
    buffer_len: i32,
) {
    WinsockInterfaceClass::Broadcast((*object).raw, buffer as *mut c_void, buffer_len)
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_clear_socket_error(
    object: *mut WinsockInterface,
    socket: u32,
) {
    WinsockInterfaceClass::Clear_Socket_Error((*object).raw, socket)
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_set_socket_options(object: *mut WinsockInterface) -> i32 {
    WinsockInterfaceClass::Set_Socket_Options((*object).raw) as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_initialised(object: *mut WinsockInterface) -> i32 {
    (*object).initialised() as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_socket(object: *mut WinsockInterface) -> u32 {
    (*object).socket()
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_async(object: *mut WinsockInterface) -> u64 {
    (*object).async_handle()
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_set_socket(object: *mut WinsockInterface, socket: u32) {
    (*object).set_socket(socket);
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_set_async(object: *mut WinsockInterface, handle: u64) {
    (*object).set_async_handle(handle);
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_in_count(object: *mut WinsockInterface) -> i32 {
    (*object).in_count()
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_out_count(object: *mut WinsockInterface) -> i32 {
    (*object).out_count()
}

/// # Safety
/// `object` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_packet_len(
    object: *mut WinsockInterface,
    incoming: i32,
    index: i32,
) -> i32 {
    (*object).packet_len(incoming != 0, index)
}

/// # Safety
/// `object` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_packet_byte(
    object: *mut WinsockInterface,
    incoming: i32,
    index: i32,
    offset: i32,
) -> u8 {
    (*object).packet_byte(incoming != 0, index, offset)
}

/// # Safety
/// `object` must be live and the indexes in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_packet_address_byte(
    object: *mut WinsockInterface,
    incoming: i32,
    index: i32,
    offset: i32,
) -> u8 {
    (*object).packet_address_byte(incoming != 0, index, offset)
}

/// # Safety
/// `object` must be live and the index in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_packet_broadcast(
    object: *mut WinsockInterface,
    index: i32,
) -> i32 {
    (*object).packet_broadcast(index) as i32
}

/// # Safety
/// `object` must be live; `buffer`/`address` readable for their lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_push_packet(
    object: *mut WinsockInterface,
    incoming: i32,
    buffer: *const u8,
    length: i32,
    address: *const u8,
) {
    WinsockInterfaceClass::stub_push_packet((*object).raw, incoming != 0, buffer, length, address);
}

#[test]
fn the_crate_is_wired() {
    let mut object = WinsockInterface::new();
    assert!(!object.initialised());
    assert_eq!(object.socket(), 0xFFFF_FFFF);
    assert_eq!(object.async_handle(), u64::MAX);
    assert!(object.init());
    assert!(object.initialised());
}
