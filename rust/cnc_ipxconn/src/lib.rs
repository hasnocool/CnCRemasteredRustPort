//! `IPXConnClass` -- `REDALERT/IPXCONN.CPP`, translated.
//!
//! The IPX packet connection: the constructor that pre-computes the bridge
//! ("immediate") address, the static `Configure`, the two listening toggles,
//! `Send`/`Send_To`/`Broadcast`, and the socket open/close pair.
//!
//! Measured with `tools/measure_units.py --defines shipped`: the unit is **175
//! own live lines** and its class set is `['ConnectionClass',
//! 'IPXAddressClass', 'IPXConnClass']` -- the module's own class plus the base
//! and the address value type. `ipxconnstub.h` carries all three
//! de-virtualised and inline: `IPXAddressClass` with its shipped bodies, the
//! base reduced to the constructor and `Init` the module reaches, and the four
//! `Winsock` members.
//!
//! Every external call the module makes is the shared stub ABI the C++
//! extraction links as well: the IPX runtime (`IPX_Open_Socket`,
//! `IPX_Get_Local_Target`, `IPX_Start_Listening95`, ...), `Winsock`'s two
//! reached members, and `WWDebugString`. The harness scripts their answers and
//! records their arguments, so both languages are driven over one state.
//!
//! Documented trims, each because no live line reads what was dropped:
//!
//! * the base's `new char[MaxPacketLen]` staging buffer is not allocated --
//!   `IPXConnClass` only forwards its constructor's arguments to the base;
//! * `IPXAddressClass`'s header-only forms (`Set_Address(header)`, the
//!   comparison operators) are not reached.
//!
//! Win32 `long` is pinned to 32 bits, so `Handler` and `handler_rm_ptr` are
//! `int32_t` as the original's are.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU8, Ordering};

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

/// `CONN_NAME_MAX` (`IPXCONN.H:63`).
pub const CONN_NAME_MAX: usize = 40;
/// `CONNECTION_NONE` is the Red Alert unit's absent; the value `-1` is spelled
/// at the one call site.
pub const CONNECTION_NONE: i32 = -1;
/// `IPX.H:145`'s "socket already open" error, which `Open_Socket` retries.
pub const IPXERR_SOCKET_ERROR: i32 = 0x00ff;

// ---------------------------------------------------------------------------
// The shared stub ABI: the external world the unit reaches.
// ---------------------------------------------------------------------------

/// `Connected` as `TcpipManagerClass::Get_Connected` reports it.
static WINSOCK_CONNECTED: AtomicI32 = AtomicI32::new(0);
/// How many `Write` calls were made.
static WINSOCK_WRITES: AtomicU32 = AtomicU32::new(0);
/// The last `Write` length.
static WINSOCK_WRITE_LEN: AtomicI32 = AtomicI32::new(0);
/// The last `Write` bytes (the shipped packets are bounded by `PacketLen`).
static mut WINSOCK_WRITE_BUF: [u8; 1024] = [0; 1024];

/// The answer `IPX_Open_Socket` gives on its first call.
static OPEN_SOCKET_FIRST: AtomicI32 = AtomicI32::new(0);
/// The answer every later `IPX_Open_Socket` call gives.
static OPEN_SOCKET_AFTER: AtomicI32 = AtomicI32::new(0);
/// `IPX_Open_Socket` call count.
static OPEN_SOCKET_CALLS: AtomicU32 = AtomicU32::new(0);
/// The last socket passed to `IPX_Open_Socket`.
static OPEN_SOCKET_LAST: AtomicI32 = AtomicI32::new(0);
/// `IPX_Close_Socket` call count.
static CLOSE_SOCKET_CALLS: AtomicU32 = AtomicU32::new(0);
/// The last socket passed to `IPX_Close_Socket`.
static CLOSE_SOCKET_LAST: AtomicI32 = AtomicI32::new(0);

/// The answer `IPX_Get_Local_Target` gives.
static LOCAL_TARGET_RESULT: AtomicI32 = AtomicI32::new(0);
/// `IPX_Get_Local_Target` call count.
static LOCAL_TARGET_CALLS: AtomicU32 = AtomicU32::new(0);
/// The last socket passed to `IPX_Get_Local_Target`.
static LOCAL_TARGET_SOCKET: AtomicI32 = AtomicI32::new(0);
/// The bridge bytes `IPX_Get_Local_Target` writes on success.
static mut LOCAL_TARGET_BRIDGE: [u8; 6] = [0; 6];

/// The answer `IPX_Send_Packet95` gives.
static SEND_RESULT: AtomicI32 = AtomicI32::new(0);
/// `IPX_Send_Packet95` call count.
static SEND_CALLS: AtomicU32 = AtomicU32::new(0);
/// The last `IPX_Send_Packet95` length.
static SEND_LEN: AtomicI32 = AtomicI32::new(0);
/// The last packet's body.
static mut SEND_BUF: [u8; 1024] = [0; 1024];
/// The last packet's bridge address (`dest`).
static mut SEND_DEST: [u8; 6] = [0; 6];
/// The last packet's network number.
static mut SEND_NET: [u8; 4] = [0; 4];
/// The last packet's node address.
static mut SEND_NODE: [u8; 6] = [0; 6];

/// The answer `IPX_Broadcast_Packet95` gives.
static BROADCAST_RESULT: AtomicI32 = AtomicI32::new(0);
/// `IPX_Broadcast_Packet95` call count.
static BROADCAST_CALLS: AtomicU32 = AtomicU32::new(0);
/// The last broadcast length.
static BROADCAST_LEN: AtomicI32 = AtomicI32::new(0);
/// The last broadcast body.
static mut BROADCAST_BUF: [u8; 1024] = [0; 1024];

/// The answer `IPX_Start_Listening95` gives.
static START_LISTENING_RESULT: AtomicI32 = AtomicI32::new(0);
/// `IPX_Shut_Down95` call count.
static SHUT_DOWN_CALLS: AtomicU32 = AtomicU32::new(0);
/// `WWDebugString` call count.
static DEBUG_STRINGS: AtomicU32 = AtomicU32::new(0);
/// Whether the last diagnostic was the socket-already-open text.
static DEBUG_LAST_SOCKET_ERROR: AtomicU8 = AtomicU8::new(0);

fn copy_into(dest: &mut [u8], src: *const u8) {
    if src.is_null() {
        dest.fill(0);
        return;
    }
    for (i, slot) in dest.iter_mut().enumerate() {
        *slot = unsafe { *src.add(i) };
    }
}

fn copy_out(src: &[u8], dest: *mut u8) {
    if dest.is_null() {
        return;
    }
    for (i, byte) in src.iter().enumerate() {
        unsafe { *dest.add(i) = *byte };
    }
}

fn copy_packet(dest: &mut [u8], src: *const u8, len: i32) -> i32 {
    let len = len.max(0) as usize;
    let take = std::cmp::min(len, dest.len());
    dest.fill(0);
    if !src.is_null() {
        unsafe { std::ptr::copy_nonoverlapping(src, dest.as_mut_ptr(), take) };
    }
    take as i32
}

/// `TcpipManagerClass::Get_Connected`.
#[no_mangle]
pub extern "C" fn cnc_ipxconn_winsock_connected() -> i32 {
    WINSOCK_CONNECTED.load(Ordering::Relaxed)
}

/// `TcpipManagerClass::Write`.
///
/// # Safety
/// `buffer` must be readable for `length` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_winsock_write(buffer: *mut c_void, length: i32) {
    WINSOCK_WRITES.fetch_add(1, Ordering::Relaxed);
    WINSOCK_WRITE_LEN.store(length, Ordering::Relaxed);
    unsafe {
        copy_packet(
            &mut *std::ptr::addr_of_mut!(WINSOCK_WRITE_BUF),
            buffer.cast(),
            length,
        )
    };
}

/// `IPX_Open_Socket`.
#[no_mangle]
pub extern "C" fn cnc_ipxconn_open_socket(socket: i32) -> i32 {
    let call = OPEN_SOCKET_CALLS.fetch_add(1, Ordering::Relaxed);
    OPEN_SOCKET_LAST.store(socket, Ordering::Relaxed);
    if call == 0 {
        OPEN_SOCKET_FIRST.load(Ordering::Relaxed)
    } else {
        OPEN_SOCKET_AFTER.load(Ordering::Relaxed)
    }
}

/// `IPX_Close_Socket`.
#[no_mangle]
pub extern "C" fn cnc_ipxconn_close_socket(socket: i32) {
    CLOSE_SOCKET_CALLS.fetch_add(1, Ordering::Relaxed);
    CLOSE_SOCKET_LAST.store(socket, Ordering::Relaxed);
}

/// `IPX_Get_Local_Target`.
///
/// # Safety
/// `network`, `node`, and `bridge` must be valid for their shipped lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_get_local_target(
    network: *mut u8,
    node: *mut u8,
    socket: u16,
    bridge: *mut u8,
) -> i32 {
    LOCAL_TARGET_CALLS.fetch_add(1, Ordering::Relaxed);
    LOCAL_TARGET_SOCKET.store(socket as i32, Ordering::Relaxed);
    // The shipped routine writes the bridge address on success only; a failed
    // call leaves the caller's buffer alone. The stub copies the scripted
    // bridge either way, because the constructor reads it only on success.
    if !bridge.is_null() {
        let bytes = unsafe { LOCAL_TARGET_BRIDGE };
        copy_out(&bytes, bridge);
    }
    if !network.is_null() && !node.is_null() {
        // The destination values are inputs; nothing here writes them.
    }
    LOCAL_TARGET_RESULT.load(Ordering::Relaxed)
}

/// `IPX_Send_Packet95`.
///
/// # Safety
/// Each pointer must be valid for the length the shipped call implies.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_send_packet(
    buf: *mut u8,
    packet: *mut u8,
    length: i32,
    net: *mut u8,
    node: *mut u8,
) -> i32 {
    SEND_CALLS.fetch_add(1, Ordering::Relaxed);
    SEND_LEN.store(length, Ordering::Relaxed);
    unsafe {
        copy_into(&mut *std::ptr::addr_of_mut!(SEND_DEST), buf);
        copy_packet(&mut *std::ptr::addr_of_mut!(SEND_BUF), packet, length);
        copy_into(&mut *std::ptr::addr_of_mut!(SEND_NET), net);
        copy_into(&mut *std::ptr::addr_of_mut!(SEND_NODE), node);
    }
    SEND_RESULT.load(Ordering::Relaxed)
}

/// `IPX_Broadcast_Packet95`.
///
/// # Safety
/// `buf` must be readable for `length` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_broadcast_packet(buf: *mut u8, length: i32) -> i32 {
    BROADCAST_CALLS.fetch_add(1, Ordering::Relaxed);
    BROADCAST_LEN.store(length, Ordering::Relaxed);
    unsafe { copy_packet(&mut *std::ptr::addr_of_mut!(BROADCAST_BUF), buf, length) };
    BROADCAST_RESULT.load(Ordering::Relaxed)
}

/// `IPX_Start_Listening95`.
#[no_mangle]
pub extern "C" fn cnc_ipxconn_start_listening() -> i32 {
    START_LISTENING_RESULT.load(Ordering::Relaxed)
}

/// `IPX_Shut_Down95`.
#[no_mangle]
pub extern "C" fn cnc_ipxconn_shut_down() {
    SHUT_DOWN_CALLS.fetch_add(1, Ordering::Relaxed);
}

/// `WWDebugString`.
///
/// # Safety
/// `message` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_debug_string(message: *const c_char) {
    DEBUG_STRINGS.fetch_add(1, Ordering::Relaxed);
    let already_open = if message.is_null() {
        false
    } else {
        unsafe { CStr::from_ptr(message) }
            .to_bytes()
            .ends_with(b"already open")
    };
    DEBUG_LAST_SOCKET_ERROR.store(u8::from(already_open), Ordering::Relaxed);
}

// ---------------------------------------------------------------------------
// The harness's knobs and records (Rust side).
// ---------------------------------------------------------------------------

/// Arm `Connected`.
pub fn set_winsock_connected(value: bool) {
    WINSOCK_CONNECTED.store(i32::from(value), Ordering::Relaxed);
}

/// The `Write` count.
pub fn winsock_writes() -> u32 {
    WINSOCK_WRITES.load(Ordering::Relaxed)
}

/// The last `Write` length.
pub fn winsock_write_len() -> i32 {
    WINSOCK_WRITE_LEN.load(Ordering::Relaxed)
}

/// One byte of the last `Write`.
pub fn winsock_write_byte(index: i32) -> u8 {
    let buf = unsafe { WINSOCK_WRITE_BUF };
    let i = index.max(0) as usize;
    if i < buf.len() {
        buf[i]
    } else {
        0
    }
}

/// Arm the two `IPX_Open_Socket` answers.
pub fn set_open_socket_results(first: i32, after: i32) {
    OPEN_SOCKET_FIRST.store(first, Ordering::Relaxed);
    OPEN_SOCKET_AFTER.store(after, Ordering::Relaxed);
}

/// The `IPX_Open_Socket` call count.
pub fn open_socket_calls() -> u32 {
    OPEN_SOCKET_CALLS.load(Ordering::Relaxed)
}

/// The last socket passed to `IPX_Open_Socket`.
pub fn open_socket_last() -> i32 {
    OPEN_SOCKET_LAST.load(Ordering::Relaxed)
}

/// The `IPX_Close_Socket` call count.
pub fn close_socket_calls() -> u32 {
    CLOSE_SOCKET_CALLS.load(Ordering::Relaxed)
}

/// The last socket passed to `IPX_Close_Socket`.
pub fn close_socket_last() -> i32 {
    CLOSE_SOCKET_LAST.load(Ordering::Relaxed)
}

/// Arm `IPX_Get_Local_Target`'s answer and bridge bytes.
pub fn set_local_target(result: i32, bridge: [u8; 6]) {
    LOCAL_TARGET_RESULT.store(result, Ordering::Relaxed);
    unsafe { LOCAL_TARGET_BRIDGE = bridge };
}

/// The `IPX_Get_Local_Target` call count.
pub fn local_target_calls() -> u32 {
    LOCAL_TARGET_CALLS.load(Ordering::Relaxed)
}

/// The last socket passed to `IPX_Get_Local_Target`.
pub fn local_target_socket() -> i32 {
    LOCAL_TARGET_SOCKET.load(Ordering::Relaxed)
}

/// Arm `IPX_Send_Packet95`'s answer.
pub fn set_send_result(value: i32) {
    SEND_RESULT.store(value, Ordering::Relaxed);
}

/// The `IPX_Send_Packet95` call count.
pub fn send_calls() -> u32 {
    SEND_CALLS.load(Ordering::Relaxed)
}

/// The last sent length.
pub fn send_len() -> i32 {
    SEND_LEN.load(Ordering::Relaxed)
}

/// One byte of the last sent packet.
pub fn send_byte(index: i32) -> u8 {
    let buf = unsafe { SEND_BUF };
    let i = index.max(0) as usize;
    if i < buf.len() {
        buf[i]
    } else {
        0
    }
}

/// One byte of the last bridge address.
pub fn send_dest_byte(index: i32) -> u8 {
    let buf = unsafe { SEND_DEST };
    let i = index.max(0) as usize;
    if i < buf.len() {
        buf[i]
    } else {
        0
    }
}

/// One byte of the last sent network number.
pub fn send_net_byte(index: i32) -> u8 {
    let buf = unsafe { SEND_NET };
    let i = index.max(0) as usize;
    if i < buf.len() {
        buf[i]
    } else {
        0
    }
}

/// One byte of the last sent node address.
pub fn send_node_byte(index: i32) -> u8 {
    let buf = unsafe { SEND_NODE };
    let i = index.max(0) as usize;
    if i < buf.len() {
        buf[i]
    } else {
        0
    }
}

/// Arm `IPX_Broadcast_Packet95`'s answer.
pub fn set_broadcast_result(value: i32) {
    BROADCAST_RESULT.store(value, Ordering::Relaxed);
}

/// The `IPX_Broadcast_Packet95` call count.
pub fn broadcast_calls() -> u32 {
    BROADCAST_CALLS.load(Ordering::Relaxed)
}

/// The last broadcast length.
pub fn broadcast_len() -> i32 {
    BROADCAST_LEN.load(Ordering::Relaxed)
}

/// One byte of the last broadcast.
pub fn broadcast_byte(index: i32) -> u8 {
    let buf = unsafe { BROADCAST_BUF };
    let i = index.max(0) as usize;
    if i < buf.len() {
        buf[i]
    } else {
        0
    }
}

/// Arm `IPX_Start_Listening95`'s answer.
pub fn set_start_listening_result(value: i32) {
    START_LISTENING_RESULT.store(value, Ordering::Relaxed);
}

/// The `IPX_Shut_Down95` call count.
pub fn shut_down_calls() -> u32 {
    SHUT_DOWN_CALLS.load(Ordering::Relaxed)
}

/// The `WWDebugString` call count.
pub fn debug_strings() -> u32 {
    DEBUG_STRINGS.load(Ordering::Relaxed)
}

/// Whether the last diagnostic was the socket-already-open text.
pub fn debug_last_socket_error() -> bool {
    DEBUG_LAST_SOCKET_ERROR.load(Ordering::Relaxed) != 0
}

/// Reset every knob and record.
pub fn reset_stub() {
    WINSOCK_CONNECTED.store(0, Ordering::Relaxed);
    WINSOCK_WRITES.store(0, Ordering::Relaxed);
    WINSOCK_WRITE_LEN.store(0, Ordering::Relaxed);
    OPEN_SOCKET_FIRST.store(0, Ordering::Relaxed);
    OPEN_SOCKET_AFTER.store(0, Ordering::Relaxed);
    OPEN_SOCKET_CALLS.store(0, Ordering::Relaxed);
    OPEN_SOCKET_LAST.store(0, Ordering::Relaxed);
    CLOSE_SOCKET_CALLS.store(0, Ordering::Relaxed);
    CLOSE_SOCKET_LAST.store(0, Ordering::Relaxed);
    LOCAL_TARGET_RESULT.store(0, Ordering::Relaxed);
    LOCAL_TARGET_CALLS.store(0, Ordering::Relaxed);
    LOCAL_TARGET_SOCKET.store(0, Ordering::Relaxed);
    SEND_RESULT.store(0, Ordering::Relaxed);
    SEND_CALLS.store(0, Ordering::Relaxed);
    SEND_LEN.store(0, Ordering::Relaxed);
    BROADCAST_RESULT.store(0, Ordering::Relaxed);
    BROADCAST_CALLS.store(0, Ordering::Relaxed);
    BROADCAST_LEN.store(0, Ordering::Relaxed);
    START_LISTENING_RESULT.store(0, Ordering::Relaxed);
    SHUT_DOWN_CALLS.store(0, Ordering::Relaxed);
    DEBUG_STRINGS.store(0, Ordering::Relaxed);
    DEBUG_LAST_SOCKET_ERROR.store(0, Ordering::Relaxed);
    unsafe {
        (*std::ptr::addr_of_mut!(WINSOCK_WRITE_BUF)).fill(0);
        (*std::ptr::addr_of_mut!(LOCAL_TARGET_BRIDGE)).fill(0);
        (*std::ptr::addr_of_mut!(SEND_BUF)).fill(0);
        (*std::ptr::addr_of_mut!(SEND_DEST)).fill(0);
        (*std::ptr::addr_of_mut!(SEND_NET)).fill(0);
        (*std::ptr::addr_of_mut!(SEND_NODE)).fill(0);
        (*std::ptr::addr_of_mut!(BROADCAST_BUF)).fill(0);
    }
}

// ---------------------------------------------------------------------------
// The object.
// ---------------------------------------------------------------------------

/// One `IPXConnClass` object.
pub struct IpxConn {
    raw: IPXConnClass,
}

/// A 10-byte IPX address: the 4-byte network number followed by the 6-byte
/// node address, the order `IPXAddressClass` stores them in.
#[derive(Clone, Copy, Default)]
pub struct Address {
    /// `NetworkNumber`.
    pub network: [u8; 4],
    /// `NodeAddress`.
    pub node: [u8; 6],
}

impl IpxConn {
    /// `IPXConnClass::IPXConnClass(numsend, numreceive, maxlen, magicnum,
    /// address, id, name, extralen)` (`IPXCONN.CPP:116-176`).
    ///
    /// # Safety
    /// `name` must be NUL-terminated.
    pub unsafe fn new(
        numsend: i32,
        numreceive: i32,
        maxlen: i32,
        magicnum: u16,
        address: Option<Address>,
        id: i32,
        name: *const c_char,
        extralen: i32,
    ) -> Self {
        let mut raw: IPXConnClass = std::mem::zeroed();
        let mut addr: IPXAddressClass = std::mem::zeroed();
        let addr_ptr = match address {
            Some(a) => {
                unsafe {
                    IPXAddressClass::construct_0(&raw mut addr);
                    IPXAddressClass::Set_Address(
                        &raw mut addr,
                        a.network.as_ptr() as *mut u8,
                        a.node.as_ptr() as *mut u8,
                    );
                }
                &raw mut addr
            }
            None => std::ptr::null_mut(),
        };
        unsafe {
            IPXConnClass::construct(
                &raw mut raw,
                numsend,
                numreceive,
                maxlen,
                magicnum,
                addr_ptr,
                id,
                name as *mut c_char,
                extralen,
            )
        };
        IpxConn { raw }
    }

    /// The live object.
    pub fn raw(&self) -> &IPXConnClass {
        &self.raw
    }

    /// The live object, mutably.
    pub fn raw_mut(&mut self) -> &mut IPXConnClass {
        &mut self.raw
    }

    /// `Immed_Set`.
    pub fn immed_set(&self) -> i32 {
        self.raw.Immed_Set
    }

    /// `ID`.
    pub fn id(&self) -> i32 {
        self.raw.ID
    }

    /// `ImmediateAddress`, copied out.
    pub fn immediate_address(&self) -> [u8; 6] {
        let mut out = [0u8; 6];
        out.copy_from_slice(&self.raw.ImmediateAddress);
        out
    }

    /// `Address`, copied out through the shipped `Get_Address`.
    pub fn address(&self) -> Address {
        let mut net = [0u8; 4];
        let mut node = [0u8; 6];
        let mut addr = self.raw.Address;
        unsafe { IPXAddressClass::Get_Address(&raw mut addr, net.as_mut_ptr(), node.as_mut_ptr()) };
        Address { network: net, node }
    }

    /// `Name`, copied out.
    pub fn name(&self) -> String {
        let bytes: Vec<u8> = self
            .raw
            .Name
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// `Init`.
    pub fn init(&mut self) {
        unsafe { IPXConnClass::Init(&raw mut self.raw) };
    }

    /// The protected `Send`, exposed for the harness (`IPXCONN.CPP:399-415`).
    pub fn send(&mut self, buf: &mut [u8]) -> i32 {
        unsafe {
            IPXConnClass::Send(
                &raw mut self.raw,
                buf.as_mut_ptr() as *mut c_char,
                buf.len() as i32,
                std::ptr::null_mut(),
                0,
            )
        }
    }
}

/// `IPXConnClass::Configure` (`IPXCONN.CPP:229-283`).
///
/// The pointers are the caller's IPX buffers; the translation only stores them,
/// so the call has no safety preconditions of its own.
#[allow(clippy::too_many_arguments)]
pub fn configure(
    socket: u16,
    conn_num: i32,
    listen_ecb: *mut ECB,
    send_ecb: *mut ECB,
    listen_header: *mut IPXHEADER,
    send_header: *mut IPXHEADER,
    listen_buf: *mut c_char,
    send_buf: *mut c_char,
    handler_rm_ptr: i32,
    maxpacketlen: i32,
) {
    unsafe {
        IPXConnClass::Configure(
            socket,
            conn_num,
            listen_ecb,
            send_ecb,
            listen_header,
            send_header,
            listen_buf,
            send_buf,
            handler_rm_ptr,
            maxpacketlen,
        )
    };
}

/// `IPXConnClass::Start_Listening`.
pub fn start_listening() -> i32 {
    unsafe { IPXConnClass::Start_Listening() }
}

/// `IPXConnClass::Stop_Listening`.
pub fn stop_listening() -> i32 {
    unsafe { IPXConnClass::Stop_Listening() }
}

/// `IPXConnClass::Broadcast`.
pub fn broadcast(buf: &mut [u8]) -> i32 {
    unsafe { IPXConnClass::Broadcast(buf.as_mut_ptr() as *mut c_char, buf.len() as i32) }
}

/// The static `Configured`.
pub fn configured() -> i32 {
    unsafe { *Configured_30_get() }
}

/// The static `SocketOpen`.
pub fn socket_open() -> i32 {
    unsafe { *SocketOpen_31_get() }
}

/// The static `Listening`.
pub fn listening() -> i32 {
    unsafe { *Listening_32_get() }
}

/// The static `PacketLen`.
pub fn packet_len() -> i32 {
    unsafe { *PacketLen_22_get() }
}

/// The static `Socket`.
pub fn socket() -> u16 {
    unsafe { *Socket_20_get() }
}

/// The static `ConnectionNum`.
pub fn connection_num() -> i32 {
    unsafe { *ConnectionNum_21_get() }
}

/// The static `Handler`.
pub fn handler() -> i32 {
    unsafe { *Handler_29_get() }
}

/// Reset the class's own statics, so a case observes no previous state. The
/// shipped code has no such member; this is the harness's setup only.
pub fn reset_class_state() {
    unsafe {
        *Socket_20_get_mut() = 0;
        *ConnectionNum_21_get_mut() = 0;
        *PacketLen_22_get_mut() = 0;
        *ListenECB_23_get_mut() = std::ptr::null_mut();
        *ListenHeader_24_get_mut() = std::ptr::null_mut();
        *ListenBuf_25_get_mut() = std::ptr::null_mut();
        *SendECB_26_get_mut() = std::ptr::null_mut();
        *SendHeader_27_get_mut() = std::ptr::null_mut();
        *SendBuf_28_get_mut() = std::ptr::null_mut();
        *Handler_29_get_mut() = 0;
        *Configured_30_get_mut() = 0;
        *SocketOpen_31_get_mut() = 0;
        *Listening_32_get_mut() = 0;
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `IPXConnClass(...)`.
///
/// # Safety
/// `name` must be NUL-terminated. `address_net`/`address_node` are 4 and 6
/// bytes, or both null for "no address".
#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_create(
    numsend: i32,
    numreceive: i32,
    maxlen: i32,
    magicnum: u16,
    address_net: *const u8,
    address_node: *const u8,
    id: i32,
    name: *const c_char,
    extralen: i32,
) -> *mut IpxConn {
    let address = if address_net.is_null() || address_node.is_null() {
        None
    } else {
        let mut a = Address::default();
        copy_into(&mut a.network, address_net);
        copy_into(&mut a.node, address_node);
        Some(a)
    };
    Box::into_raw(Box::new(unsafe {
        IpxConn::new(
            numsend, numreceive, maxlen, magicnum, address, id, name, extralen,
        )
    }))
}

/// # Safety
/// `handle` must come from `cnc_ipxconn_create`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_destroy(handle: *mut IpxConn) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// `Immed_Set`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_immed_set(handle: *const IpxConn) -> i32 {
    handle.as_ref().map_or(0, |c| c.immed_set())
}

/// `ID`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_id(handle: *const IpxConn) -> i32 {
    handle.as_ref().map_or(0, |c| c.id())
}

/// One byte of `ImmediateAddress`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_immediate_address_byte(
    handle: *const IpxConn,
    index: i32,
) -> u8 {
    let Some(conn) = handle.as_ref() else {
        return 0;
    };
    let addr = conn.immediate_address();
    let i = index.max(0) as usize;
    if i < addr.len() {
        addr[i]
    } else {
        0
    }
}

/// `Name`, copied into `out`.
///
/// # Safety
/// `handle` must be live; `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_name(
    handle: *const IpxConn,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let Some(conn) = handle.as_ref() else {
        return 0;
    };
    let name = conn.name();
    let bytes = name.as_bytes();
    if out.is_null() || capacity <= 0 {
        return 0;
    }
    let take = std::cmp::min(capacity as usize - 1, bytes.len());
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast(), take) };
    unsafe { *out.add(take) = 0 };
    take as i32
}

/// One byte of `Address`'s network number.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_address_net_byte(handle: *const IpxConn, index: i32) -> u8 {
    let Some(conn) = handle.as_ref() else {
        return 0;
    };
    let addr = conn.address();
    let i = index.max(0) as usize;
    if i < addr.network.len() {
        addr.network[i]
    } else {
        0
    }
}

/// One byte of `Address`'s node address.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_address_node_byte(handle: *const IpxConn, index: i32) -> u8 {
    let Some(conn) = handle.as_ref() else {
        return 0;
    };
    let addr = conn.address();
    let i = index.max(0) as usize;
    if i < addr.node.len() {
        addr.node[i]
    } else {
        0
    }
}

/// `Init`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_init(handle: *mut IpxConn) {
    if let Some(conn) = handle.as_mut() {
        conn.init();
    }
}

/// The protected `Send`.
///
/// # Safety
/// `handle` must be live; `buf` readable for `length` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_send(handle: *mut IpxConn, buf: *mut u8, length: i32) -> i32 {
    match handle.as_mut() {
        Some(conn) => {
            let slice = unsafe { std::slice::from_raw_parts_mut(buf, length.max(0) as usize) };
            conn.send(slice)
        }
        None => 0,
    }
}

/// `Configure`, with the IPX buffers as opaque pointers.
///
/// # Safety
/// The pointers are stored, not dereferenced.
#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_configure(
    socket: u16,
    conn_num: i32,
    listen_ecb: *mut c_void,
    send_ecb: *mut c_void,
    listen_header: *mut c_void,
    send_header: *mut c_void,
    listen_buf: *mut c_char,
    send_buf: *mut c_char,
    handler_rm_ptr: i32,
    maxpacketlen: i32,
) {
    configure(
        socket,
        conn_num,
        listen_ecb.cast(),
        send_ecb.cast(),
        listen_header.cast(),
        send_header.cast(),
        listen_buf,
        send_buf,
        handler_rm_ptr,
        maxpacketlen,
    );
}

/// `Start_Listening`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_start_listening_static() -> i32 {
    start_listening()
}

/// `Stop_Listening`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_stop_listening() -> i32 {
    stop_listening()
}

/// `Broadcast`.
///
/// # Safety
/// `buf` readable for `length` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_broadcast(buf: *mut u8, length: i32) -> i32 {
    let slice = unsafe { std::slice::from_raw_parts_mut(buf, length.max(0) as usize) };
    broadcast(slice)
}

/// The static `Configured`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_configured() -> i32 {
    configured()
}

/// The static `SocketOpen`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_socket_open() -> i32 {
    socket_open()
}

/// The static `Listening`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_listening() -> i32 {
    listening()
}

/// The static `PacketLen`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_packet_len() -> i32 {
    packet_len()
}

/// The static `Socket`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_socket() -> u16 {
    socket()
}

/// The static `ConnectionNum`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_connection_num() -> i32 {
    connection_num()
}

/// The static `Handler`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_handler() -> i32 {
    handler()
}

/// The stub ABI's knobs and records, for the C++ side.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_set_winsock_connected(value: i32) {
    set_winsock_connected(value != 0);
}

/// The `Write` count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_winsock_writes() -> u32 {
    winsock_writes()
}

/// The last `Write` length.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_winsock_write_len() -> i32 {
    winsock_write_len()
}

/// One byte of the last `Write`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_winsock_write_byte(index: i32) -> u8 {
    winsock_write_byte(index)
}

/// Arm the two `IPX_Open_Socket` answers.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_set_open_socket_results(first: i32, after: i32) {
    set_open_socket_results(first, after);
}

/// The `IPX_Open_Socket` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_open_socket_calls() -> u32 {
    open_socket_calls()
}

/// The last socket passed to `IPX_Open_Socket`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_open_socket_last() -> i32 {
    open_socket_last()
}

/// The `IPX_Close_Socket` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_close_socket_calls() -> u32 {
    close_socket_calls()
}

/// The last socket passed to `IPX_Close_Socket`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_close_socket_last() -> i32 {
    close_socket_last()
}

/// Arm `IPX_Get_Local_Target`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_set_local_target(result: i32, bridge: *const u8) {
    let mut bytes = [0u8; 6];
    copy_into(&mut bytes, bridge);
    set_local_target(result, bytes);
}

/// The `IPX_Get_Local_Target` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_local_target_calls() -> u32 {
    local_target_calls()
}

/// The last socket passed to `IPX_Get_Local_Target`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_local_target_socket() -> i32 {
    local_target_socket()
}

/// Arm `IPX_Send_Packet95`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_set_send_result(value: i32) {
    set_send_result(value);
}

/// The `IPX_Send_Packet95` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_send_calls() -> u32 {
    send_calls()
}

/// The last sent length.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_send_len() -> i32 {
    send_len()
}

/// One byte of the last sent packet.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_send_byte(index: i32) -> u8 {
    send_byte(index)
}

/// One byte of the last bridge address.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_send_dest_byte(index: i32) -> u8 {
    send_dest_byte(index)
}

/// One byte of the last sent network number.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_send_net_byte(index: i32) -> u8 {
    send_net_byte(index)
}

/// One byte of the last sent node address.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_send_node_byte(index: i32) -> u8 {
    send_node_byte(index)
}

/// Arm `IPX_Broadcast_Packet95`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_set_broadcast_result(value: i32) {
    set_broadcast_result(value);
}

/// The `IPX_Broadcast_Packet95` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_broadcast_calls() -> u32 {
    broadcast_calls()
}

/// The last broadcast length.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_broadcast_len() -> i32 {
    broadcast_len()
}

/// One byte of the last broadcast.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_broadcast_byte(index: i32) -> u8 {
    broadcast_byte(index)
}

/// Arm `IPX_Start_Listening95`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_set_start_listening_result(value: i32) {
    set_start_listening_result(value);
}

/// The `IPX_Shut_Down95` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_shut_down_calls() -> u32 {
    shut_down_calls()
}

/// The `WWDebugString` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_debug_strings() -> u32 {
    debug_strings()
}

/// Whether the last diagnostic was the socket-already-open text.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_debug_last_socket_error() -> i32 {
    i32::from(debug_last_socket_error())
}

/// Reset every knob and record.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_stub_reset() {
    reset_stub();
}

/// Reset the class's own statics (harness setup).
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxconn_reset_class_state() {
    reset_class_state();
}
