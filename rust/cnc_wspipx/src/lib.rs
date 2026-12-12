//! `IPXInterfaceClass` from `REDALERT/WSPIPX.CPP`, translated.
//!
//! The Winsock-IPX interface: network-card address probe
//! (`Get_Network_Card_Address`), socket open/bind with the shipped
//! option ladder (`Open_Socket`), and the async message handler
//! (`Message_Handler`: FD_READ queues `tWinsockBufferType` packets
//! into `InBuffers`, FD_WRITE drains `OutBuffers`).
//!
//! Measured with `tools/measure_units.py --defines shipped`: **172
//! own live lines**; classes `IPXAddressClass`,
//! `IPXInterfaceClass`, `WinsockInterfaceClass`.
//!
//! **The closure** (`cpp/extracted/wspipx/wspipxstub.h`) carries the
//! Winsock surface the unit reaches -- scripted socket/bind/
//! getsockopt/setsockopt/closesocket/recvfrom/sendto recorders, the
//! `SOCKADDR_IPX`/`IPX_ADDRESS_DATA` layouts and the shipped
//! `WSNWLink.h` option constants -- translated with the unit so the
//! Rust side owns the same recorder state the C++ harness reads.
//! The Winsock calls are macro-routed to `cnc_wspipx_*` recorders
//! (the tcpip precedent) because cpp2rust ships POSIX rules for the
//! plain names. `tools/patch_wspipx_output.py` flattens
//! `IPXInterfaceClass` over `WinsockInterfaceClass` and restores the
//! dropped default constructors.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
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
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    tWinsockBufferType, DynamicVectorClass_tWinsockBufferType_ptr_, IPXAddressClass,
    IPXInterfaceClass, WinsockInterfaceClass, WspipxStubRecord, SOCKADDR_IPX,
};

use std::ffi::c_void;

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrappers -----------------------------------------------------------

/// One `IPXInterfaceClass` (shipped default construction).
pub struct IpxInterface {
    raw: *mut IPXInterfaceClass,
}

impl IpxInterface {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<IPXInterfaceClass>() }));
        unsafe { IPXInterfaceClass::construct(raw) };
        Self { raw }
    }

    pub fn raw(&self) -> *mut IPXInterfaceClass {
        self.raw
    }

    pub fn get_network_card_address(&mut self, card: i32, addr: *mut SOCKADDR_IPX) -> bool {
        unsafe { IPXInterfaceClass::Get_Network_Card_Address(self.raw, card, addr) }
    }

    pub fn open_socket(&mut self, socketnum: u32) -> bool {
        unsafe { IPXInterfaceClass::Open_Socket(self.raw, socketnum) }
    }

    pub fn message_handler(&mut self, message: u32, lparam: i64) -> i64 {
        unsafe {
            IPXInterfaceClass::Message_Handler(
                self.raw,
                std::ptr::null_mut(),
                message,
                0,
                lparam as i32,
            ) as i64
        }
    }
}

impl Drop for IpxInterface {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut WspipxStubRecord {
    init();
    unsafe { generated::CNC_WSPIPX_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_WSPIPX_Record_Reset() }
}

pub fn socket_set(result: u32) {
    unsafe { generated::CNC_WSPIPX_Socket_Set(result) }
}

pub fn bind_set(result: i32) {
    unsafe { generated::CNC_WSPIPX_Bind_Set(result) }
}

pub fn getsockopt_set(result: i32, netnum: *const u8, nodenum: *const u8) {
    unsafe { generated::CNC_WSPIPX_GetSockOpt_Set(result, netnum, nodenum) }
}

pub fn setsockopt_set(result: i32) {
    unsafe { generated::CNC_WSPIPX_SetSockOpt_Set(result) }
}

pub fn get_last_error_set(value: i32) {
    unsafe { generated::CNC_WSPIPX_GetLastError_Set(value) }
}

pub fn wsa_get_last_error_set(value: i32) {
    unsafe { generated::CNC_WSPIPX_WSAGetLastError_Set(value) }
}

pub fn recvfrom_set(
    result: i32,
    fill: *const u8,
    fill_len: i32,
    netnum: *const u8,
    nodenum: *const u8,
) {
    unsafe { generated::CNC_WSPIPX_RecvFrom_Set(result, fill, fill_len, netnum, nodenum) }
}

pub fn sendto_set(result: i32) {
    unsafe { generated::CNC_WSPIPX_SendTo_Set(result) }
}

pub fn winsock_init_set(result: i32) {
    unsafe { generated::CNC_WSPIPX_Init_Set(result) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_wspipx_snapshot`).
pub const SNAPSHOT_LEN: usize = 40;

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

/// The numeric snapshot: interface scalars, broadcast/node arrays,
/// buffer counts, then the recorder counters/results.
pub fn snapshot_values(iface: *const IPXInterfaceClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !iface.is_null() {
            let this = &*iface;
            out[0] = this.WinsockInitialised as i64;
            out[1] = this.Socket as i64;
            out[2] = this.IPXSocketNumber as i64;
            for i in 0..4 {
                out[3 + i] = this.BroadcastNet[i] as i64;
            }
            for i in 0..6 {
                out[7 + i] = this.BroadcastNode[i] as i64;
            }
            for i in 0..6 {
                out[13 + i] = this.MyNode[i] as i64;
            }
            out[19] = this.InBuffers.Count_ as i64;
            out[20] = this.OutBuffers.Count_ as i64;
            if this.InBuffers.Count_ > 0 {
                let p = &*this.InBuffers.Items[0];
                out[21] = p.BufferLen as i64;
                out[22] = p.IsBroadcast as i64;
                out[23] = hash_bytes(&p.Buffer[..p.BufferLen.max(0).min(1024) as usize]);
                out[24] = hash_bytes(&p.Address[..10]);
            } else {
                out[21] = -1;
            }
        }
        out[25] = r.SocketCalls as i64;
        out[26] = r.SocketLastAF as i64;
        out[27] = r.SocketLastType as i64;
        out[28] = r.SocketLastProtocol as i64;
        out[29] = r.SocketResult as i64;
        out[30] = r.BindCalls as i64;
        out[31] = r.BindResult as i64;
        out[32] = r.GetSockOptCalls as i64;
        out[33] = r.GetSockOptResult as i64;
        out[34] = r.SetSockOptCalls as i64;
        out[35] = r.CloseSocketCalls as i64;
        out[36] = r.RecvFromCalls as i64;
        out[37] = r.SendToCalls as i64;
        out[38] = r.InitCalls as i64;
        out[39] = r.ClearErrorCalls as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_new() -> *mut c_void {
    let wrapped = std::mem::ManuallyDrop::new(IpxInterface::new());
    wrapped.raw as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_destroy(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    unsafe { drop(Box::from_raw(ptr as *mut IPXInterfaceClass)) };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_get_card_address(
    ptr: *mut c_void,
    card: i32,
    addr: *mut SOCKADDR_IPX,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    IPXInterfaceClass::Get_Network_Card_Address(ptr as *mut IPXInterfaceClass, card, addr) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_open_socket(ptr: *mut c_void, socketnum: u32) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    IPXInterfaceClass::Open_Socket(ptr as *mut IPXInterfaceClass, socketnum) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_message_handler(
    ptr: *mut c_void,
    message: u32,
    lparam: i64,
) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    IPXInterfaceClass::Message_Handler(
        ptr as *mut IPXInterfaceClass,
        std::ptr::null_mut(),
        message,
        0,
        lparam as i32,
    ) as i64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_record_get() -> *mut WspipxStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_socket_set(result: u32) {
    socket_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_bind_set(result: i32) {
    bind_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_getsockopt_set(
    result: i32,
    netnum: *const u8,
    nodenum: *const u8,
) {
    getsockopt_set(result, netnum, nodenum)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_setsockopt_set(result: i32) {
    setsockopt_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_get_last_error_set(value: i32) {
    get_last_error_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_wsa_get_last_error_set(value: i32) {
    wsa_get_last_error_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_recvfrom_set(
    result: i32,
    fill: *const u8,
    fill_len: i32,
    netnum: *const u8,
    nodenum: *const u8,
) {
    recvfrom_set(result, fill, fill_len, netnum, nodenum)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_sendto_set(result: i32) {
    sendto_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_init_set(result: i32) {
    winsock_init_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    let values = snapshot_values(ptr as *const IPXInterfaceClass);
    if !out.is_null() && len > 0 {
        let n = (SNAPSHOT_LEN as i32).min(len) as usize;
        std::ptr::copy_nonoverlapping(values.as_ptr(), out, n);
    }
    SNAPSHOT_LEN as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_in_packet(
    ptr: *mut c_void,
    index: i32,
) -> *mut tWinsockBufferType {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let this = ptr as *mut IPXInterfaceClass;
    if index < 0 || index >= (*this).InBuffers.Count_ {
        return std::ptr::null_mut();
    }
    (*this).InBuffers.Items[index as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_out_packet(
    ptr: *mut c_void,
    index: i32,
) -> *mut tWinsockBufferType {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let this = ptr as *mut IPXInterfaceClass;
    if index < 0 || index >= (*this).OutBuffers.Count_ {
        return std::ptr::null_mut();
    }
    (*this).OutBuffers.Items[index as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_new_packet() -> *mut tWinsockBufferType {
    Box::leak(Box::new(std::mem::zeroed::<tWinsockBufferType>()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_packet_set_buffer(
    packet: *mut tWinsockBufferType,
    data: *const u8,
    len: i32,
) {
    if packet.is_null() {
        return;
    }
    let n = len.max(0).min(1024) as usize;
    if n > 0 && !data.is_null() {
        std::ptr::copy_nonoverlapping(data, (*packet).Buffer.as_mut_ptr(), n);
    }
    (*packet).BufferLen = len;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_packet_set_broadcast(
    packet: *mut tWinsockBufferType,
    value: i32,
) {
    if !packet.is_null() {
        (*packet).IsBroadcast = value != 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_packet_set_address(
    packet: *mut tWinsockBufferType,
    netnum: *const u8,
    nodenum: *const u8,
) {
    if packet.is_null() {
        return;
    }
    let addr = IPXAddressClass {
        NetworkNumber: [0; 4],
        NodeAddress: [0; 6],
    };
    let _ = addr;
    if !netnum.is_null() {
        std::ptr::copy_nonoverlapping(netnum, (*packet).Address.as_mut_ptr(), 4);
    }
    if !nodenum.is_null() {
        std::ptr::copy_nonoverlapping(nodenum, (*packet).Address.as_mut_ptr().add(4), 6);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_out_add(ptr: *mut c_void, packet: *mut tWinsockBufferType) {
    if ptr.is_null() || packet.is_null() {
        return;
    }
    let this = ptr as *mut IPXInterfaceClass;
    DynamicVectorClass_tWinsockBufferType_ptr_::Add(&raw mut (*this).OutBuffers, packet);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_set_socket(ptr: *mut c_void, value: u32) {
    if !ptr.is_null() {
        (*(ptr as *mut IPXInterfaceClass)).Socket = value;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_set_initialised(ptr: *mut c_void, value: i32) {
    if !ptr.is_null() {
        (*(ptr as *mut IPXInterfaceClass)).WinsockInitialised = value != 0;
    }
}
