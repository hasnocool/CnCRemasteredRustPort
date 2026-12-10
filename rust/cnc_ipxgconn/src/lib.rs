//! `IPXGlobalConnClass` -- `REDALERT/IPXGCONN.CPP`, translated.
//!
//! The multi-system IPX connection: the constructor that sizes the packet for
//! the global header, `Send_Packet`/`Receive_Packet`/`Get_Packet`, the
//! address-embedded `Send`, the resend-detecting `Receive_Packet`, the
//! queue-servicing `Service_Receive_Queue`, and `Set_Bridge`.
//!
//! Measured with `tools/measure_units.py --defines shipped`: the unit is **175
//! own live lines** and its class set is `['IPXAddressClass', 'IPXConnClass',
//! 'IPXGlobalConnClass']` -- the module's own class, the base it chains to
//! (translated here from `REDALERT/IPXCONN.CPP`), and the address value type.
//! `ipxgconnstub.h` carries the rest de-virtualised and inline:
//! `IPXAddressClass` with its shipped bodies, the
//! `CommBufferClass`/`ConnectionClass` chain the base reads, and the two
//! `Winsock` members. Red Alert's `IPXConnClass` derives from
//! `ConnectionClass` directly (no `NonSequencedConnClass`), and its global
//! header has no embedded address: the sender's address travels in the queue
//! entry's extra buffer.
//!
//! Every external call the module makes is the shared stub ABI the C++
//! extraction links as well: the IPX runtime (`IPX_Open_Socket`,
//! `IPX_Get_Local_Target`, `IPX_Send_Packet95`, ...), `Winsock`'s two reached
//! members. The harness scripts their answers and records their arguments, so
//! both languages are driven over one state.
//!
//! Documented trims, each because no live line reads what was dropped:
//!
//! * `CommBufferClass`'s debug printers and response-time accounting are not
//!   carried; the send/receive repository itself is, including the extra-data
//!   buffer Red Alert stores the sender's address in;
//! * the base's unused pure-virtual services and clock are not carried;
//! * `WWDebugString` is a no-op: the only reached call is the
//!   socket-already-open warning.
//!
//! Win32 `long` is pinned to 32 bits, so the header's `PacketID` and the queue
//! totals are `u32` as the original's are.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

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

/// `GLOBAL_MAGICNUM` (`IPXGCONN.H:112`).
pub const GLOBAL_MAGICNUM: u16 = 0x1235;
/// `COMMAND_AND_CONQUER` (`IPXGCONN.H:121`).
pub const COMMAND_AND_CONQUER: u16 = 0xaa01;
/// `COMMAND_AND_CONQUER0` (`IPXGCONN.H:122`).
pub const COMMAND_AND_CONQUER0: u16 = 0xaa00;
/// `sizeof(GlobalHeaderType)`: `CommHeaderType` (8) + product id (2).
pub const GLOBAL_HEADER_LEN: i32 = 12;
/// `sizeof(CommHeaderType)`: Win32 `unsigned long` is 32 bits.
pub const COMM_HEADER_LEN: i32 = 8;
/// `sizeof(IPXAddressClass)`: network number (4) + node address (6).
pub const ADDRESS_LEN: i32 = 10;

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
/// The bridge bytes `IPX_Get_Local_Target` writes.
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
pub extern "C" fn cnc_ipxgconn_winsock_connected() -> i32 {
    WINSOCK_CONNECTED.load(Ordering::Relaxed)
}

/// `TcpipManagerClass::Write`.
///
/// # Safety
/// `buffer` must be readable for `length` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_winsock_write(buffer: *mut c_void, length: i32) {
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
pub extern "C" fn cnc_ipxgconn_open_socket(socket: i32) -> i32 {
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
pub extern "C" fn cnc_ipxgconn_close_socket(socket: i32) {
    CLOSE_SOCKET_CALLS.fetch_add(1, Ordering::Relaxed);
    CLOSE_SOCKET_LAST.store(socket, Ordering::Relaxed);
}

/// `IPX_Get_Local_Target`.
///
/// # Safety
/// `network`, `node`, and `bridge` must be valid for their shipped lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_get_local_target(
    network: *mut u8,
    node: *mut u8,
    socket: u16,
    bridge: *mut u8,
) -> i32 {
    LOCAL_TARGET_CALLS.fetch_add(1, Ordering::Relaxed);
    LOCAL_TARGET_SOCKET.store(socket as i32, Ordering::Relaxed);
    let result = LOCAL_TARGET_RESULT.load(Ordering::Relaxed);
    // The shipped routine writes the bridge address on success only; a failed
    // call leaves the caller's buffer alone.
    if result == 0 && !bridge.is_null() {
        let bytes = unsafe { LOCAL_TARGET_BRIDGE };
        copy_out(&bytes, bridge);
    }
    let _ = (network, node);
    result
}

/// `IPX_Send_Packet95`.
///
/// # Safety
/// Each pointer must be valid for the length the shipped call implies.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_packet(
    dest: *mut u8,
    packet: *mut u8,
    length: i32,
    net: *mut u8,
    node: *mut u8,
) -> i32 {
    SEND_CALLS.fetch_add(1, Ordering::Relaxed);
    SEND_LEN.store(length, Ordering::Relaxed);
    unsafe {
        copy_into(&mut *std::ptr::addr_of_mut!(SEND_DEST), dest);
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
pub unsafe extern "C" fn cnc_ipxgconn_broadcast_packet(buf: *mut u8, length: i32) -> i32 {
    BROADCAST_CALLS.fetch_add(1, Ordering::Relaxed);
    BROADCAST_LEN.store(length, Ordering::Relaxed);
    unsafe { copy_packet(&mut *std::ptr::addr_of_mut!(BROADCAST_BUF), buf, length) };
    BROADCAST_RESULT.load(Ordering::Relaxed)
}

/// `IPX_Start_Listening95`.
#[no_mangle]
pub extern "C" fn cnc_ipxgconn_start_listening() -> i32 {
    START_LISTENING_RESULT.load(Ordering::Relaxed)
}

/// `IPX_Shut_Down95`.
#[no_mangle]
pub extern "C" fn cnc_ipxgconn_shut_down() {
    SHUT_DOWN_CALLS.fetch_add(1, Ordering::Relaxed);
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

/// One `IPXGlobalConnClass` object.
pub struct GlobalConn {
    raw: IPXGlobalConnClass,
}

/// A 10-byte IPX address: the 4-byte network number followed by the 6-byte
/// node address, the order `IPXAddressClass` stores them in.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Address {
    /// `NetworkNumber`.
    pub network: [u8; 4],
    /// `NodeAddress`.
    pub node: [u8; 6],
}

impl Address {
    /// The shipped default: all `0xff`, i.e. the broadcast address.
    pub fn broadcast() -> Self {
        Address {
            network: [0xff; 4],
            node: [0xff; 6],
        }
    }
}

fn address_to_raw(address: &Address) -> IPXAddressClass {
    let mut raw: IPXAddressClass = unsafe { std::mem::zeroed() };
    unsafe {
        IPXAddressClass::construct_0(&raw mut raw);
        IPXAddressClass::Set_Address(
            &raw mut raw,
            address.network.as_ptr() as *mut u8,
            address.node.as_ptr() as *mut u8,
        );
    }
    raw
}

fn raw_to_address(raw: &IPXAddressClass) -> Address {
    let mut out = Address::default();
    let mut addr = *raw;
    unsafe {
        IPXAddressClass::Get_Address(
            &raw mut addr,
            out.network.as_mut_ptr(),
            out.node.as_mut_ptr(),
        )
    };
    out
}

impl GlobalConn {
    /// `IPXGlobalConnClass::IPXGlobalConnClass(numsend, numreceive, maxlen,
    /// product_id)` (`IPXGCONN.CPP:68-100`).
    pub fn new(numsend: i32, numreceive: i32, maxlen: i32, product_id: u16) -> Self {
        let mut raw: IPXGlobalConnClass = unsafe { std::mem::zeroed() };
        unsafe {
            IPXGlobalConnClass::construct(&raw mut raw, numsend, numreceive, maxlen, product_id)
        };
        GlobalConn { raw }
    }

    /// The live object.
    pub fn raw(&self) -> &IPXGlobalConnClass {
        &self.raw
    }

    /// The live object, mutably.
    pub fn raw_mut(&mut self) -> &mut IPXGlobalConnClass {
        &mut self.raw
    }

    /// `ProductID`.
    pub fn product_id(&self) -> u16 {
        self.raw.ProductID
    }

    /// `IsBridge`.
    pub fn is_bridge(&self) -> i32 {
        self.raw.IsBridge
    }

    /// `BridgeNet`.
    pub fn bridge_net(&self) -> [u8; 4] {
        self.raw.BridgeNet
    }

    /// `BridgeNode`.
    pub fn bridge_node(&self) -> [u8; 6] {
        self.raw.BridgeNode
    }

    /// `MagicNum` (inherited).
    pub fn magic_num(&self) -> u16 {
        self.raw.MagicNum
    }

    /// `MaxPacketLen` (inherited).
    pub fn max_packet_len(&self) -> i32 {
        self.raw.MaxPacketLen
    }

    /// `Queue->Send_Total()`.
    pub fn send_total(&self) -> u32 {
        unsafe { CommBufferClass::Send_Total(&raw mut (*self.raw.Queue)) }
    }

    /// `Queue->Num_Send()`.
    pub fn num_send(&self) -> i32 {
        unsafe { CommBufferClass::Num_Send(&raw mut (*self.raw.Queue)) }
    }

    /// `Queue->Num_Receive()`.
    pub fn num_receive(&self) -> i32 {
        unsafe { CommBufferClass::Num_Receive(&raw mut (*self.raw.Queue)) }
    }

    /// One byte of the queued send entry's buffer.
    pub fn send_entry_byte(&self, index: i32, offset: i32) -> u8 {
        unsafe {
            let entry = CommBufferClass::Get_Send(&raw mut (*self.raw.Queue), index);
            if entry.is_null() {
                return 0;
            }
            let buffer = (*entry).Buffer;
            let len = (*entry).BufLen;
            if offset < 0 || offset >= len {
                return 0;
            }
            *(buffer.add(offset as usize)) as u8
        }
    }

    /// One byte of the queued receive entry's buffer.
    pub fn receive_entry_byte(&self, index: i32, offset: i32) -> u8 {
        unsafe {
            let entry = CommBufferClass::Get_Receive(&raw mut (*self.raw.Queue), index);
            if entry.is_null() {
                return 0;
            }
            let buffer = (*entry).Buffer;
            let len = (*entry).BufLen;
            if offset < 0 || offset >= len {
                return 0;
            }
            *(buffer.add(offset as usize)) as u8
        }
    }

    /// One byte of the queued send entry's extra buffer (the destination
    /// address Red Alert stores beside the packet).
    pub fn send_entry_extra_byte(&self, index: i32, offset: i32) -> u8 {
        unsafe {
            let entry = CommBufferClass::Get_Send(&raw mut (*self.raw.Queue), index);
            if entry.is_null() {
                return 0;
            }
            let buffer = (*entry).ExtraBuffer;
            let len = (*entry).ExtraLen;
            if buffer.is_null() || offset < 0 || offset >= len {
                return 0;
            }
            *(buffer.add(offset as usize)) as u8
        }
    }

    /// One byte of the queued receive entry's extra buffer (the sender's
    /// address).
    pub fn receive_entry_extra_byte(&self, index: i32, offset: i32) -> u8 {
        unsafe {
            let entry = CommBufferClass::Get_Receive(&raw mut (*self.raw.Queue), index);
            if entry.is_null() {
                return 0;
            }
            let buffer = (*entry).ExtraBuffer;
            let len = (*entry).ExtraLen;
            if buffer.is_null() || offset < 0 || offset >= len {
                return 0;
            }
            *(buffer.add(offset as usize)) as u8
        }
    }

    /// `IsACK` of the queued send entry.
    pub fn send_entry_is_ack(&self, index: i32) -> i32 {
        unsafe {
            let entry = CommBufferClass::Get_Send(&raw mut (*self.raw.Queue), index);
            if entry.is_null() {
                0
            } else {
                (*entry).IsACK
            }
        }
    }

    /// `IsRead` of the queued receive entry.
    pub fn receive_entry_is_read(&self, index: i32) -> i32 {
        unsafe {
            let entry = CommBufferClass::Get_Receive(&raw mut (*self.raw.Queue), index);
            if entry.is_null() {
                0
            } else {
                (*entry).IsRead
            }
        }
    }

    /// `IsACK` of the queued receive entry.
    pub fn receive_entry_is_ack(&self, index: i32) -> i32 {
        unsafe {
            let entry = CommBufferClass::Get_Receive(&raw mut (*self.raw.Queue), index);
            if entry.is_null() {
                0
            } else {
                (*entry).IsACK
            }
        }
    }

    /// `Send_Packet` (`IPXGCONN.CPP:118-167`).
    pub fn send_packet(&mut self, buf: &mut [u8], address: Option<&Address>, ack_req: bool) -> i32 {
        let mut raw_address = match address {
            Some(a) => address_to_raw(a),
            None => unsafe { std::mem::zeroed() },
        };
        let address_ptr = match address {
            Some(_) => &raw mut raw_address,
            None => std::ptr::null_mut(),
        };
        unsafe {
            IPXGlobalConnClass::Send_Packet(
                &raw mut self.raw,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as i32,
                address_ptr,
                i32::from(ack_req),
            )
        }
    }

    /// `Receive_Packet` (`IPXGCONN.CPP:193-315`).
    pub fn receive_packet(&mut self, buf: &mut [u8], address: &Address) -> i32 {
        let mut raw_address = address_to_raw(address);
        unsafe {
            IPXGlobalConnClass::Receive_Packet(
                &raw mut self.raw,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as i32,
                &raw mut raw_address,
            )
        }
    }

    /// `Get_Packet` (`IPXGCONN.CPP:340-387`).
    pub fn get_packet(&mut self, buf: &mut [u8]) -> Option<(usize, Address, u16)> {
        let mut length: i32 = 0;
        let mut address: IPXAddressClass = unsafe { std::mem::zeroed() };
        unsafe { IPXAddressClass::construct_0(&raw mut address) };
        let mut product_id: u16 = 0;
        let result = unsafe {
            IPXGlobalConnClass::Get_Packet(
                &raw mut self.raw,
                buf.as_mut_ptr() as *mut c_void,
                &raw mut length,
                &raw mut address,
                &raw mut product_id,
            )
        };
        if result == 0 {
            return None;
        }
        Some((length.max(0) as usize, raw_to_address(&address), product_id))
    }

    /// The shipped protected `Send` (`IPXGCONN.CPP:402-448`), exposed for the
    /// harness. `address` is the extra-buffer destination.
    pub fn send(&mut self, buf: &mut [u8], address: &Address) -> i32 {
        let mut raw_address = address_to_raw(address);
        unsafe {
            IPXGlobalConnClass::Send(
                &raw mut self.raw,
                buf.as_mut_ptr() as *mut c_char,
                buf.len() as i32,
                &raw mut raw_address as *mut c_void,
                ADDRESS_LEN,
            )
        }
    }

    /// `Service_Receive_Queue` (`IPXGCONN.CPP:461-483`).
    pub fn service_receive_queue(&mut self) -> i32 {
        unsafe { IPXGlobalConnClass::Service_Receive_Queue(&raw mut self.raw) }
    }

    /// `Set_Bridge` (`IPXGCONN.CPP:506-530`).
    pub fn set_bridge(&mut self, bridge: [u8; 4]) {
        let mut bytes = bridge;
        unsafe { IPXGlobalConnClass::Set_Bridge(&raw mut self.raw, bytes.as_mut_ptr()) }
    }
}

/// `IPXConnClass::Configure` (`IPXCONN.CPP:229-283`), with the IPX buffers
/// absent. Only the statics `Set_Bridge` and the base constructor read are
/// scripted.
pub fn configure(socket: u16, conn_num: i32, handler_rm_ptr: i32, maxpacketlen: i32) {
    unsafe {
        IPXConnClass::Configure(
            socket,
            conn_num,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            handler_rm_ptr,
            maxpacketlen,
        )
    };
}

/// The static `Configured`.
pub fn configured() -> i32 {
    unsafe { *Configured_29_get_mut() }
}

/// The static `Socket`.
pub fn socket() -> u16 {
    unsafe { *Socket_19_get_mut() }
}

/// The static `ConnectionNum`.
pub fn connection_num() -> i32 {
    unsafe { *ConnectionNum_20_get_mut() }
}

/// The static `Handler`.
pub fn handler() -> i32 {
    unsafe { *Handler_28_get_mut() }
}

/// The static `PacketLen`.
pub fn packet_len() -> i32 {
    unsafe { *PacketLen_21_get_mut() }
}

/// Reset the class's own statics, so a case observes no previous state. The
/// shipped code has no such member; this is the harness's setup only.
pub fn reset_class_state() {
    unsafe {
        *Socket_19_get_mut() = 0;
        *ConnectionNum_20_get_mut() = 0;
        *PacketLen_21_get_mut() = 0;
        *ListenECB_22_get_mut() = std::ptr::null_mut();
        *ListenHeader_23_get_mut() = std::ptr::null_mut();
        *ListenBuf_24_get_mut() = std::ptr::null_mut();
        *SendECB_25_get_mut() = std::ptr::null_mut();
        *SendHeader_26_get_mut() = std::ptr::null_mut();
        *SendBuf_27_get_mut() = std::ptr::null_mut();
        *Handler_28_get_mut() = 0;
        *Configured_29_get_mut() = 0;
        *SocketOpen_30_get_mut() = 0;
        *Listening_31_get_mut() = 0;
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `IPXGlobalConnClass(...)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_create(
    numsend: i32,
    numreceive: i32,
    maxlen: i32,
    product_id: u16,
) -> *mut GlobalConn {
    Box::into_raw(Box::new(GlobalConn::new(
        numsend, numreceive, maxlen, product_id,
    )))
}

/// # Safety
/// `handle` must come from `cnc_ipxgconn_create`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_destroy(handle: *mut GlobalConn) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// `ProductID`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_product_id(handle: *const GlobalConn) -> u16 {
    handle.as_ref().map_or(0, |c| c.product_id())
}

/// `IsBridge`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_is_bridge(handle: *const GlobalConn) -> i32 {
    handle.as_ref().map_or(0, |c| c.is_bridge())
}

/// One byte of `BridgeNet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_bridge_net_byte(handle: *const GlobalConn, index: i32) -> u8 {
    let Some(conn) = handle.as_ref() else {
        return 0;
    };
    let bytes = conn.bridge_net();
    let i = index.max(0) as usize;
    if i < bytes.len() {
        bytes[i]
    } else {
        0
    }
}

/// One byte of `BridgeNode`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_bridge_node_byte(
    handle: *const GlobalConn,
    index: i32,
) -> u8 {
    let Some(conn) = handle.as_ref() else {
        return 0;
    };
    let bytes = conn.bridge_node();
    let i = index.max(0) as usize;
    if i < bytes.len() {
        bytes[i]
    } else {
        0
    }
}

/// `MagicNum`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_magic_num(handle: *const GlobalConn) -> u16 {
    handle.as_ref().map_or(0, |c| c.magic_num())
}

/// `MaxPacketLen`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_max_packet_len(handle: *const GlobalConn) -> i32 {
    handle.as_ref().map_or(0, |c| c.max_packet_len())
}

/// `Queue->Send_Total()`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_total(handle: *const GlobalConn) -> u32 {
    handle.as_ref().map_or(0, |c| c.send_total())
}

/// `Queue->Num_Send()`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_num_send(handle: *const GlobalConn) -> i32 {
    handle.as_ref().map_or(0, |c| c.num_send())
}

/// `Queue->Num_Receive()`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_num_receive(handle: *const GlobalConn) -> i32 {
    handle.as_ref().map_or(0, |c| c.num_receive())
}

/// One byte of the queued send entry's buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_entry_byte(
    handle: *const GlobalConn,
    index: i32,
    offset: i32,
) -> u8 {
    handle
        .as_ref()
        .map_or(0, |c| c.send_entry_byte(index, offset))
}

/// One byte of the queued receive entry's buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_receive_entry_byte(
    handle: *const GlobalConn,
    index: i32,
    offset: i32,
) -> u8 {
    handle
        .as_ref()
        .map_or(0, |c| c.receive_entry_byte(index, offset))
}

/// One byte of the queued send entry's extra buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_entry_extra_byte(
    handle: *const GlobalConn,
    index: i32,
    offset: i32,
) -> u8 {
    handle
        .as_ref()
        .map_or(0, |c| c.send_entry_extra_byte(index, offset))
}

/// One byte of the queued receive entry's extra buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_receive_entry_extra_byte(
    handle: *const GlobalConn,
    index: i32,
    offset: i32,
) -> u8 {
    handle
        .as_ref()
        .map_or(0, |c| c.receive_entry_extra_byte(index, offset))
}

/// `IsACK` of the queued send entry.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_entry_is_ack(
    handle: *const GlobalConn,
    index: i32,
) -> i32 {
    handle.as_ref().map_or(0, |c| c.send_entry_is_ack(index))
}

/// `IsRead` of the queued receive entry.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_receive_entry_is_read(
    handle: *const GlobalConn,
    index: i32,
) -> i32 {
    handle
        .as_ref()
        .map_or(0, |c| c.receive_entry_is_read(index))
}

/// `IsACK` of the queued receive entry.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_receive_entry_is_ack(
    handle: *const GlobalConn,
    index: i32,
) -> i32 {
    handle.as_ref().map_or(0, |c| c.receive_entry_is_ack(index))
}

/// `Send_Packet`.
///
/// # Safety
/// `buf` is readable/writable for `length` bytes; `address_net`/`address_node`
/// are 4 and 6 bytes, or both null for "broadcast".
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_packet_public(
    handle: *mut GlobalConn,
    buf: *mut u8,
    length: i32,
    address_net: *const u8,
    address_node: *const u8,
    ack_req: i32,
) -> i32 {
    let Some(conn) = handle.as_mut() else {
        return 0;
    };
    let slice = unsafe { std::slice::from_raw_parts_mut(buf, length.max(0) as usize) };
    let address = if address_net.is_null() || address_node.is_null() {
        None
    } else {
        let mut a = Address::default();
        copy_into(&mut a.network, address_net);
        copy_into(&mut a.node, address_node);
        Some(a)
    };
    conn.send_packet(slice, address.as_ref(), ack_req != 0)
}

/// `Receive_Packet`.
///
/// # Safety
/// `buf` is readable for `length` bytes; the address pointers are 4 and 6
/// bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_receive_packet(
    handle: *mut GlobalConn,
    buf: *mut u8,
    length: i32,
    address_net: *const u8,
    address_node: *const u8,
) -> i32 {
    let Some(conn) = handle.as_mut() else {
        return 0;
    };
    let slice = unsafe { std::slice::from_raw_parts_mut(buf, length.max(0) as usize) };
    let mut address = Address::default();
    copy_into(&mut address.network, address_net);
    copy_into(&mut address.node, address_node);
    conn.receive_packet(slice, &address)
}

/// `Get_Packet`.
///
/// # Safety
/// `buf` is writable for `length` bytes; `out_len`, `out_net`, `out_node`, and
/// `out_product` are valid for their shipped lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_get_packet(
    handle: *mut GlobalConn,
    buf: *mut u8,
    length: i32,
    out_len: *mut i32,
    out_net: *mut u8,
    out_node: *mut u8,
    out_product: *mut u16,
) -> i32 {
    let Some(conn) = handle.as_mut() else {
        return 0;
    };
    let slice = unsafe { std::slice::from_raw_parts_mut(buf, length.max(0) as usize) };
    match conn.get_packet(slice) {
        Some((len, address, product)) => {
            if !out_len.is_null() {
                *out_len = len as i32;
            }
            copy_out(&address.network, out_net);
            copy_out(&address.node, out_node);
            if !out_product.is_null() {
                *out_product = product;
            }
            1
        }
        None => 0,
    }
}

/// The protected `Send`.
///
/// # Safety
/// `buf` is readable for `length` bytes; `address_net`/`address_node` are 4
/// and 6 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send(
    handle: *mut GlobalConn,
    buf: *mut u8,
    length: i32,
    address_net: *const u8,
    address_node: *const u8,
) -> i32 {
    let Some(conn) = handle.as_mut() else {
        return 0;
    };
    let slice = unsafe { std::slice::from_raw_parts_mut(buf, length.max(0) as usize) };
    let mut address = Address::default();
    copy_into(&mut address.network, address_net);
    copy_into(&mut address.node, address_node);
    conn.send(slice, &address)
}

/// `Service_Receive_Queue`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_service_receive_queue(handle: *mut GlobalConn) -> i32 {
    handle.as_mut().map_or(0, |c| c.service_receive_queue())
}

/// `Set_Bridge`.
///
/// # Safety
/// `bridge` is 4 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_set_bridge(handle: *mut GlobalConn, bridge: *const u8) {
    let Some(conn) = handle.as_mut() else { return };
    let mut bytes = [0u8; 4];
    copy_into(&mut bytes, bridge);
    conn.set_bridge(bytes);
}

/// `IPXConnClass::Configure`, buffers absent.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_configure(
    socket: u16,
    conn_num: i32,
    handler_rm_ptr: i32,
    maxpacketlen: i32,
) {
    configure(socket, conn_num, handler_rm_ptr, maxpacketlen);
}

/// The static `Configured`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_configured() -> i32 {
    configured()
}

/// The static `Socket`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_socket() -> u16 {
    socket()
}

/// The static `ConnectionNum`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_connection_num() -> i32 {
    connection_num()
}

/// The static `Handler`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_handler() -> i32 {
    handler()
}

/// The static `PacketLen`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_packet_len() -> i32 {
    packet_len()
}

/// Reset the class's own statics (harness setup).
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_reset_class_state() {
    reset_class_state();
}

/// The stub ABI's knobs and records, for the C++ side.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_set_winsock_connected(value: i32) {
    set_winsock_connected(value != 0);
}

/// The `Write` count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_winsock_writes() -> u32 {
    winsock_writes()
}

/// The last `Write` length.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_winsock_write_len() -> i32 {
    winsock_write_len()
}

/// One byte of the last `Write`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_winsock_write_byte(index: i32) -> u8 {
    winsock_write_byte(index)
}

/// Arm the two `IPX_Open_Socket` answers.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_set_open_socket_results(first: i32, after: i32) {
    set_open_socket_results(first, after);
}

/// The `IPX_Open_Socket` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_open_socket_calls() -> u32 {
    open_socket_calls()
}

/// The last socket passed to `IPX_Open_Socket`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_open_socket_last() -> i32 {
    open_socket_last()
}

/// The `IPX_Close_Socket` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_close_socket_calls() -> u32 {
    close_socket_calls()
}

/// The last socket passed to `IPX_Close_Socket`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_close_socket_last() -> i32 {
    close_socket_last()
}

/// Arm `IPX_Get_Local_Target`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_set_local_target(result: i32, bridge: *const u8) {
    let mut bytes = [0u8; 6];
    copy_into(&mut bytes, bridge);
    set_local_target(result, bytes);
}

/// The `IPX_Get_Local_Target` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_local_target_calls() -> u32 {
    local_target_calls()
}

/// The last socket passed to `IPX_Get_Local_Target`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_local_target_socket() -> i32 {
    local_target_socket()
}

/// Arm `IPX_Send_Packet95`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_set_send_result(value: i32) {
    set_send_result(value);
}

/// The `IPX_Send_Packet95` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_calls() -> u32 {
    send_calls()
}

/// The last sent length.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_len() -> i32 {
    send_len()
}

/// One byte of the last sent packet.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_byte(index: i32) -> u8 {
    send_byte(index)
}

/// One byte of the last bridge address.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_dest_byte(index: i32) -> u8 {
    send_dest_byte(index)
}

/// One byte of the last sent network number.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_net_byte(index: i32) -> u8 {
    send_net_byte(index)
}

/// One byte of the last sent node address.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_send_node_byte(index: i32) -> u8 {
    send_node_byte(index)
}

/// Arm `IPX_Broadcast_Packet95`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_set_broadcast_result(value: i32) {
    set_broadcast_result(value);
}

/// The `IPX_Broadcast_Packet95` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_broadcast_calls() -> u32 {
    broadcast_calls()
}

/// The last broadcast length.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_broadcast_len() -> i32 {
    broadcast_len()
}

/// One byte of the last broadcast.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_broadcast_byte(index: i32) -> u8 {
    broadcast_byte(index)
}

/// Arm `IPX_Start_Listening95`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_set_start_listening_result(value: i32) {
    set_start_listening_result(value);
}

/// The `IPX_Shut_Down95` call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_shut_down_calls() -> u32 {
    shut_down_calls()
}

/// Reset every knob and record.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxgconn_stub_reset() {
    reset_stub();
}
