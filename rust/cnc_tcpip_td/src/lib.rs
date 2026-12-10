//! `TcpipManagerClass` -- `TIBERIANDAWN/TCPIP.CPP` / `TCPIP.H`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **382
//! own live lines**, class `TcpipManagerClass`. The unit is live
//! under the shipped `WIN32` defines (the whole file sits under
//! `#ifdef WIN32`; `categorize_modules.py` calls it COMPILED OUT
//! from the protocol defines alone), so it is translated, not
//! documented away.
//!
//! Shipped shape pinned here and in `cpp/harness/tcpip_td_diff.cpp`:
//!
//! * The constructor (`TCPIP.CPP:86-93`) clears `WinsockInitialised`
//!   and `Connected`, sets `UseUDP`, and sets both socket buffer
//!   sizes to 4096; the destructor (`TCPIP.CPP:111-114`) is `Close()`.
//! * `Close` (`TCPIP.CPP:132-171`) is a no-op until initialised, then
//!   cancels the async request, closes the connect/listen/UDP
//!   sockets (the UDP branch closes `ListenSocket` -- already
//!   `INVALID_SOCKET` by then -- instead of `UDPSocket`; shipped
//!   bug, kept), runs `WSACleanup`, and clears the flags.
//! * `Init` (`TCPIP.CPP:190-230`) short-circuits when initialised,
//!   seeds the three sockets to `INVALID_SOCKET`, calls
//!   `WSAStartup` with version `0x0101`, and requires the returned
//!   `wVersion` to match in both bytes.
//! * `Start_Server` (`TCPIP.CPP:250-280`) is `Start_Client` plus the
//!   buffer-ring reset, `IsServer = TRUE`, `UseUDP = TRUE` and
//!   `CONNECTING`. `Start_Client` (`TCPIP.CPP:764-856`) resets the
//!   rings, clears `Connected`, opens and binds the UDP socket,
//!   sets its options and async events, then resolves
//!   `PlanetWestwoodIPAddress` (`inet_addr` hit connects at once,
//!   miss starts `WSAAsyncGetHostByName` in `RESOLVING_HOST_ADDRESS`).
//! * `Read`/`Write` (`TCPIP.CPP:301-375`) move one ring slot through
//!   the `MIN` macro (double-evaluated, as shipped), `Write` posts
//!   `WM_UDPASYNCEVENT`/`WM_ASYNCEVENT` with `FD_WRITE` to
//!   `MainWindow`, and both pump `Keyboard::Check()`.
//! * `Add_Client` (`TCPIP.CPP:397-485`) accepts, sets TCP/buffer
//!   options, records both peer addresses, starts the by-address
//!   lookup and async events, then creates and binds the UDP socket.
//! * `Message_Handler` (`TCPIP.CPP:505-698`) dispatches
//!   `WM_HOSTBYADDRESS`, `WM_HOSTBYNAME`, `WM_ACCEPT`,
//!   `WM_UDPASYNCEVENT` (`FD_READ` recvfrom + copy-in, `FD_WRITE`
//!   sendto drain) and `WM_ASYNCEVENT` (`FD_CLOSE`, `FD_CONNECT`).
//! * `Copy_To_In_Buffer`, `Set_Host_Address`, `Close_Socket`
//!   (linger-off setsockopt + closesocket), `Set_Protocol_UDP` and
//!   `Clear_Socket_Error` keep their shipped bodies.
//!
//! **The closure** (`cpp/extracted/tcpip_td/tcpipstub.h`) is the
//! Winsock/Win32 recorder surface, translated with the unit so the
//! Rust side owns the same recorder state the C++ harness reads.
//! The shipped Winsock names map onto `cnc_tcpip_td_*` recorder entry
//! points so cpp2rust's libc rules never see the colliding libc
//! names. The generated global `Winsock` starts zeroed, so
//! [`global_init`] runs the constructor on it explicitly -- the
//! shipped static runs it at startup.
//!
//! `tools/patch_tcpip_td.py` publishes the fields, pins the Winsock
//! constants to their shipped values, and restores the
//! constructor/destructor the normaliser drops.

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

pub use generated::{CNC_TCPIP_Record, TcpipManagerClass, WSAData};

use std::ffi::{c_char, c_void};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- TcpipManagerClass lifecycle -------------------------------------------

/// Construct a heap `TcpipManagerClass` (shipped constructor,
/// `TCPIP.CPP:86-93`, over zeroed storage).
pub fn create() -> *mut TcpipManagerClass {
    init();
    unsafe {
        let mut value: Box<TcpipManagerClass> = Box::new(std::mem::zeroed());
        TcpipManagerClass::construct(&raw mut *value);
        Box::into_raw(value)
    }
}

/// Destroy a heap `TcpipManagerClass` (shipped destructor:
/// `Close()`, `TCPIP.CPP:111-114`).
pub fn destroy(value: *mut TcpipManagerClass) {
    if value.is_null() {
        return;
    }
    unsafe {
        TcpipManagerClass::destroy(value);
        drop(Box::from_raw(value));
    }
}

/// Run the shipped constructor on the global `Winsock` storage and
/// return it.
pub fn global_init() -> *mut TcpipManagerClass {
    init();
    unsafe {
        let value = generated::Winsock_45_get_mut() as *mut TcpipManagerClass;
        TcpipManagerClass::construct(value);
        value
    }
}

/// The global `Winsock` storage (zeroed until [`global_init`]).
pub fn global() -> *mut TcpipManagerClass {
    init();
    unsafe { generated::Winsock_45_get_mut() as *mut TcpipManagerClass }
}

// --- TcpipManagerClass methods ----------------------------------------------

/// `TcpipManagerClass::Init` (`TCPIP.CPP:190-230`).
pub fn init_method(value: *mut TcpipManagerClass) -> i32 {
    unsafe { TcpipManagerClass::Init(value) }
}

/// `TcpipManagerClass::Close` (`TCPIP.CPP:132-171`).
pub fn close_method(value: *mut TcpipManagerClass) {
    unsafe { TcpipManagerClass::Close(value) }
}

/// `TcpipManagerClass::Start_Server` (`TCPIP.CPP:250-280`).
pub fn start_server(value: *mut TcpipManagerClass) {
    unsafe { TcpipManagerClass::Start_Server(value) }
}

/// `TcpipManagerClass::Start_Client` (`TCPIP.CPP:764-856`).
pub fn start_client(value: *mut TcpipManagerClass) {
    unsafe { TcpipManagerClass::Start_Client(value) }
}

/// `TcpipManagerClass::Read` (`TCPIP.CPP:301-326`).
pub fn read_method(value: *mut TcpipManagerClass, buffer: *mut c_void, len: i32) -> i32 {
    unsafe { TcpipManagerClass::Read(value, buffer, len) }
}

/// `TcpipManagerClass::Write` (`TCPIP.CPP:346-375`).
pub fn write_method(value: *mut TcpipManagerClass, buffer: *mut c_void, len: i32) {
    unsafe { TcpipManagerClass::Write(value, buffer, len) }
}

/// `TcpipManagerClass::Add_Client` (`TCPIP.CPP:397-485`).
pub fn add_client(value: *mut TcpipManagerClass) -> i32 {
    unsafe { TcpipManagerClass::Add_Client(value) }
}

/// `TcpipManagerClass::Message_Handler` (`TCPIP.CPP:505-698`).
pub fn message_handler(value: *mut TcpipManagerClass, message: u32, lparam: i32) {
    unsafe { TcpipManagerClass::Message_Handler(value, std::ptr::null_mut(), message, 0, lparam) }
}

/// `TcpipManagerClass::Copy_To_In_Buffer` (`TCPIP.CPP:716-724`).
pub fn copy_to_in_buffer(value: *mut TcpipManagerClass, bytes: i32) {
    unsafe { TcpipManagerClass::Copy_To_In_Buffer(value, bytes) }
}

/// `TcpipManagerClass::Set_Host_Address` (`TCPIP.CPP:742-745`).
pub fn set_host_address(value: *mut TcpipManagerClass, address: *mut c_char) {
    unsafe { TcpipManagerClass::Set_Host_Address(value, address) }
}

/// `TcpipManagerClass::Close_Socket` (`TCPIP.CPP:875-883`).
pub fn close_socket(value: *mut TcpipManagerClass, sock: u32) {
    unsafe { TcpipManagerClass::Close_Socket(value, sock) }
}

/// `TcpipManagerClass::Set_Protocol_UDP` (`TCPIP.CPP:886-889`).
pub fn set_protocol_udp(value: *mut TcpipManagerClass, state: i32) {
    unsafe { TcpipManagerClass::Set_Protocol_UDP(value, state) }
}

/// `TcpipManagerClass::Clear_Socket_Error` (`TCPIP.CPP:893-901`).
pub fn clear_socket_error(value: *mut TcpipManagerClass, sock: u32) {
    unsafe { TcpipManagerClass::Clear_Socket_Error(value, sock) }
}

/// `TcpipManagerClass::Get_Connected` (`TCPIP.H:107`).
pub fn get_connected(value: *mut TcpipManagerClass) -> i32 {
    unsafe { TcpipManagerClass::Get_Connected(value) }
}

/// `TcpipManagerClass::Get_Connection_Status` (`TCPIP.H:122`).
pub fn get_connection_status(value: *mut TcpipManagerClass) -> u32 {
    unsafe { TcpipManagerClass::Get_Connection_Status(value) }
}

// --- recorder plumbing (the stub TU's C ABI) --------------------------------

/// The shared recorder (layout identical to `CNC_TCPIP_Record` in
/// `tcpipstub.h`).
pub fn record_get() -> *mut CNC_TCPIP_Record {
    init();
    unsafe { generated::CNC_TCPIP_Record_Get_26() }
}

/// Reset the recorder to its harness defaults.
pub fn record_reset() {
    unsafe { generated::CNC_TCPIP_Record_Reset_27() }
}

/// `CNC_TCPIP_WsaStartup_Set`.
pub fn wsa_startup_set(result: i32, version: u16) {
    unsafe { generated::CNC_TCPIP_WsaStartup_Set_28(result, version) }
}

/// `CNC_TCPIP_Socket_Result_Set`.
pub fn socket_result_set(result: u32) {
    unsafe { generated::CNC_TCPIP_Socket_Result_Set_29(result) }
}

/// `CNC_TCPIP_Bind_Result_Set`.
pub fn bind_result_set(result: i32) {
    unsafe { generated::CNC_TCPIP_Bind_Result_Set_30(result) }
}

/// `CNC_TCPIP_Setsockopt_Result_Set`.
pub fn setsockopt_result_set(result: i32) {
    unsafe { generated::CNC_TCPIP_Setsockopt_Result_Set_31(result) }
}

/// `CNC_TCPIP_Getsockopt_Value_Set`.
pub fn getsockopt_value_set(value: u32) {
    unsafe { generated::CNC_TCPIP_Getsockopt_Value_Set_32(value) }
}

/// `CNC_TCPIP_Accept_Result_Set`.
pub fn accept_result_set(result: u32, addr: u32) {
    unsafe { generated::CNC_TCPIP_Accept_Result_Set_33(result, addr) }
}

/// `CNC_TCPIP_AsyncSelect_Result_Set`.
pub fn async_select_result_set(result: i32) {
    unsafe { generated::CNC_TCPIP_AsyncSelect_Result_Set_34(result) }
}

/// `CNC_TCPIP_Async_Result_Set`.
pub fn async_result_set(result: *mut c_void) {
    unsafe { generated::CNC_TCPIP_Async_Result_Set_35(result) }
}

/// `CNC_TCPIP_Recvfrom_Set`.
pub fn recvfrom_set(result: i32, addr: u32, fill: *const u8, fill_len: i32) {
    unsafe { generated::CNC_TCPIP_Recvfrom_Set_36(result, addr, fill, fill_len) }
}

/// `CNC_TCPIP_Sendto_Result_Set`.
pub fn sendto_result_set(result: i32) {
    unsafe { generated::CNC_TCPIP_Sendto_Result_Set_37(result) }
}

/// `CNC_TCPIP_LastError_Set`.
pub fn last_error_set(result: i32) {
    unsafe { generated::CNC_TCPIP_LastError_Set_38(result) }
}

/// `CNC_TCPIP_InetAddr_Result_Set`.
pub fn inet_addr_result_set(result: u32) {
    unsafe { generated::CNC_TCPIP_InetAddr_Result_Set_39(result) }
}

/// `CNC_TCPIP_Keyboard_Result_Set`.
pub fn keyboard_result_set(result: i32) {
    unsafe { generated::CNC_TCPIP_Keyboard_Result_Set_40(result) }
}

/// `CNC_TCPIP_SendMessage_Result_Set`.
pub fn send_message_result_set(result: i32) {
    unsafe { generated::CNC_TCPIP_SendMessage_Result_Set_41(result) }
}

/// `CNC_TCPIP_MainWindow_Set`.
pub fn main_window_set(value: *mut c_void) {
    unsafe { generated::CNC_TCPIP_MainWindow_Set_42(value) }
}

/// `CNC_TCPIP_MainWindow_Get`.
pub fn main_window_get() -> *mut c_void {
    unsafe { generated::CNC_TCPIP_MainWindow_Get_43() }
}

// --- globals -----------------------------------------------------------------

/// `Server` (`TCPIP.CPP:66`).
pub fn server_get() -> bool {
    init();
    unsafe { *generated::Server_44_get() }
}

/// Set `Server`.
pub fn server_set(value: bool) {
    init();
    unsafe { *generated::Server_44_get_mut() = value };
}

/// `PlanetWestwoodIPAddress` (the stub's storage, shipped initialiser).
pub fn planet_ip_get() -> *const c_char {
    init();
    unsafe { generated::PlanetWestwoodIPAddress_1_get().as_ptr() }
}

/// Set `PlanetWestwoodIPAddress` (bounded copy, NUL-terminated).
pub fn planet_ip_set(value: *const c_char) {
    init();
    unsafe {
        let dst = generated::PlanetWestwoodIPAddress_1_get_mut().as_mut_ptr();
        copy_cstr(dst, value, 40);
    }
}

/// `PlanetWestwoodPortNumber`.
pub fn planet_port_get() -> i64 {
    init();
    unsafe { *generated::PlanetWestwoodPortNumber_2_get() }
}

/// Set `PlanetWestwoodPortNumber`.
pub fn planet_port_set(value: i64) {
    init();
    unsafe { *generated::PlanetWestwoodPortNumber_2_get_mut() = value };
}

/// `PlanetWestwoodIsHost`.
pub fn planet_is_host_get() -> bool {
    init();
    unsafe { *generated::PlanetWestwoodIsHost_3_get() }
}

/// Set `PlanetWestwoodIsHost`.
pub fn planet_is_host_set(value: bool) {
    init();
    unsafe { *generated::PlanetWestwoodIsHost_3_get_mut() = value };
}

fn copy_cstr(dst: *mut c_char, src: *const c_char, cap: usize) {
    unsafe {
        if dst.is_null() || cap == 0 {
            return;
        }
        let mut i = 0usize;
        while i + 1 < cap {
            let ch = if src.is_null() { 0 } else { *src.add(i) };
            *dst.add(i) = ch;
            if ch == 0 {
                return;
            }
            i += 1;
        }
        *dst.add(cap - 1) = 0;
    }
}

// --- field accessors for the harness -----------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_tcpip_td_snapshot`).
pub const SNAPSHOT_LEN: usize = 84;

fn write_snapshot(out: *mut i64, len: i32, values: &[i64]) -> i32 {
    if out.is_null() || len < 0 || (len as usize) < values.len() {
        return -1;
    }
    unsafe {
        for (i, v) in values.iter().enumerate() {
            *out.add(i) = *v;
        }
    }
    values.len() as i32
}

/// The numeric snapshot, shipped field order (`TCPIP.H:142-172`):
/// scalars, then the sixteen TX `InUse` flags, TX lengths, RX
/// `InUse` flags and RX lengths.
pub fn snapshot_values(value: *const TcpipManagerClass) -> [i64; SNAPSHOT_LEN] {
    unsafe {
        let v = &*value;
        let mut out = [0i64; SNAPSHOT_LEN];
        out[0] = v.WinsockInitialised as i64;
        out[1] = v.WinsockInfo.wVersion as i64;
        out[2] = v.WinsockInfo.wHighVersion as i64;
        out[3] = v.ListenSocket as i64;
        out[4] = v.ConnectSocket as i64;
        out[5] = v.UDPSocket as i64;
        out[6] = v.ClientIPAddress.s_addr as i64;
        out[7] = v.Async as i64;
        out[8] = v.IsServer as i64;
        out[9] = v.Connected as i64;
        out[10] = v.Server.Addr.s_addr as i64;
        out[11] = v.ConnectStatus as i64;
        out[12] = v.UseUDP as i64;
        out[13] = v.UDPIPAddress.s_addr as i64;
        out[14] = v.SocketReceiveBuffer as i64;
        out[15] = v.SocketSendBuffer as i64;
        out[16] = v.TXBufferHead as i64;
        out[17] = v.TXBufferTail as i64;
        out[18] = v.RXBufferHead as i64;
        out[19] = v.RXBufferTail as i64;
        for i in 0..16 {
            out[20 + i] = v.TransmitBuffers[i].InUse as i64;
            out[36 + i] = v.TransmitBuffers[i].DataLength as i64;
            out[52 + i] = v.ReceiveBuffers[i].InUse as i64;
            out[68 + i] = v.ReceiveBuffers[i].DataLength as i64;
        }
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_create() -> *mut TcpipManagerClass {
    create()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_destroy(value: *mut TcpipManagerClass) {
    destroy(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_global_init() -> *mut TcpipManagerClass {
    global_init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_global() -> *mut TcpipManagerClass {
    global()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_init_method(value: *mut TcpipManagerClass) -> i32 {
    init_method(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_close_method(value: *mut TcpipManagerClass) {
    close_method(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_start_server(value: *mut TcpipManagerClass) {
    start_server(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_start_client(value: *mut TcpipManagerClass) {
    start_client(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_read_method(
    value: *mut TcpipManagerClass,
    buffer: *mut c_void,
    len: i32,
) -> i32 {
    read_method(value, buffer, len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_write_method(
    value: *mut TcpipManagerClass,
    buffer: *mut c_void,
    len: i32,
) {
    write_method(value, buffer, len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_add_client(value: *mut TcpipManagerClass) -> i32 {
    add_client(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_message_handler(
    value: *mut TcpipManagerClass,
    message: u32,
    lparam: i32,
) {
    message_handler(value, message, lparam)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_copy_to_in_buffer(value: *mut TcpipManagerClass, bytes: i32) {
    copy_to_in_buffer(value, bytes)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_host_address(
    value: *mut TcpipManagerClass,
    address: *mut c_char,
) {
    set_host_address(value, address)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_close_socket(value: *mut TcpipManagerClass, sock: u32) {
    close_socket(value, sock)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_protocol_udp(value: *mut TcpipManagerClass, state: i32) {
    set_protocol_udp(value, state)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_clear_socket_error(value: *mut TcpipManagerClass, sock: u32) {
    clear_socket_error(value, sock)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_get_connected(value: *mut TcpipManagerClass) -> i32 {
    get_connected(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_get_connection_status(value: *mut TcpipManagerClass) -> u32 {
    get_connection_status(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_record_get() -> *mut CNC_TCPIP_Record {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_wsa_startup_set(result: i32, version: u16) {
    wsa_startup_set(result, version)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_socket_result_set(result: u32) {
    socket_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_bind_result_set(result: i32) {
    bind_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_setsockopt_result_set(result: i32) {
    setsockopt_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_getsockopt_value_set(value: u32) {
    getsockopt_value_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_accept_result_set(result: u32, addr: u32) {
    accept_result_set(result, addr)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_async_select_result_set(result: i32) {
    async_select_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_async_result_set(result: *mut c_void) {
    async_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_recvfrom_set(
    result: i32,
    addr: u32,
    fill: *const u8,
    fill_len: i32,
) {
    recvfrom_set(result, addr, fill, fill_len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_sendto_result_set(result: i32) {
    sendto_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_last_error_set(result: i32) {
    last_error_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_inet_addr_result_set(result: u32) {
    inet_addr_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_keyboard_result_set(result: i32) {
    keyboard_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_send_message_result_set(result: i32) {
    send_message_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_main_window_set(value: *mut c_void) {
    main_window_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_main_window_get() -> *mut c_void {
    main_window_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_server_get() -> i32 {
    server_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_server_set(value: i32) {
    server_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_planet_ip_get() -> *const c_char {
    planet_ip_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_planet_ip_set(value: *const c_char) {
    planet_ip_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_planet_port_get() -> i64 {
    planet_port_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_planet_port_set(value: i64) {
    planet_port_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_planet_is_host_get() -> i32 {
    planet_is_host_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_planet_is_host_set(value: i32) {
    planet_is_host_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_snapshot(
    value: *const TcpipManagerClass,
    out: *mut i64,
    len: i32,
) -> i32 {
    write_snapshot(out, len, &snapshot_values(value))
}

// --- field setup/getters for the harness -------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_sockets(
    value: *mut TcpipManagerClass,
    listen: u32,
    connect: u32,
    udp: u32,
) {
    unsafe {
        (*value).ListenSocket = listen;
        (*value).ConnectSocket = connect;
        (*value).UDPSocket = udp;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_flags(
    value: *mut TcpipManagerClass,
    winsock_initialised: i32,
    is_server: i32,
    connected: i32,
    use_udp: i32,
    status: u32,
) {
    unsafe {
        (*value).WinsockInitialised = winsock_initialised;
        (*value).IsServer = is_server;
        (*value).Connected = connected;
        (*value).UseUDP = use_udp;
        (*value).ConnectStatus = status;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_async(
    value: *mut TcpipManagerClass,
    async_: *mut c_void,
) {
    unsafe { (*value).Async = async_ }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_heads(
    value: *mut TcpipManagerClass,
    tx_head: i32,
    tx_tail: i32,
    rx_head: i32,
    rx_tail: i32,
) {
    unsafe {
        (*value).TXBufferHead = tx_head;
        (*value).TXBufferTail = tx_tail;
        (*value).RXBufferHead = rx_head;
        (*value).RXBufferTail = rx_tail;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_buffer_sizes(
    value: *mut TcpipManagerClass,
    receive: i32,
    send: i32,
) {
    unsafe {
        (*value).SocketReceiveBuffer = receive;
        (*value).SocketSendBuffer = send;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_addresses(
    value: *mut TcpipManagerClass,
    client_ip: u32,
    udp_ip: u32,
    server_addr: u32,
) {
    unsafe {
        (*value).ClientIPAddress.s_addr = client_ip;
        (*value).UDPIPAddress.s_addr = udp_ip;
        (*value).Server.Addr.s_addr = server_addr;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_rx_slot(
    value: *mut TcpipManagerClass,
    index: i32,
    data: *const c_char,
    len: i32,
    data_length: i32,
    in_use: i32,
) {
    unsafe {
        if index < 0 || index >= 16 {
            return;
        }
        let slot = &mut (*value).ReceiveBuffers[index as usize];
        if !data.is_null() && len > 0 {
            std::ptr::copy_nonoverlapping(data, slot.Buffer.as_mut_ptr(), len.min(1024) as usize);
        }
        slot.DataLength = data_length;
        slot.InUse = in_use != 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_tx_slot(
    value: *mut TcpipManagerClass,
    index: i32,
    data: *const c_char,
    len: i32,
    data_length: i32,
    in_use: i32,
) {
    unsafe {
        if index < 0 || index >= 16 {
            return;
        }
        let slot = &mut (*value).TransmitBuffers[index as usize];
        if !data.is_null() && len > 0 {
            std::ptr::copy_nonoverlapping(data, slot.Buffer.as_mut_ptr(), len.min(1024) as usize);
        }
        slot.DataLength = data_length;
        slot.InUse = in_use != 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_receive_buffer(
    value: *mut TcpipManagerClass,
    data: *const c_char,
    len: i32,
) {
    unsafe {
        if !data.is_null() && len > 0 {
            std::ptr::copy_nonoverlapping(
                data,
                (*value).ReceiveBuffer.as_mut_ptr(),
                len.min(1024) as usize,
            );
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_hostbuff_hostent(
    value: *mut TcpipManagerClass,
    name: *const c_char,
    addr: *const u8,
) {
    unsafe {
        let name_copy = {
            let bytes = if name.is_null() {
                b"".to_vec()
            } else {
                std::ffi::CStr::from_ptr(name).to_bytes().to_vec()
            };
            let mut v = bytes;
            v.push(0);
            Box::leak(v.into_boxed_slice()).as_mut_ptr() as *mut c_char
        };
        let addr_copy = {
            let mut v = vec![0u8; 4];
            if !addr.is_null() {
                std::ptr::copy_nonoverlapping(addr, v.as_mut_ptr(), 4);
            }
            Box::leak(v.into_boxed_slice()).as_mut_ptr()
        };
        let host = (*value).HostBuff.as_mut_ptr() as *mut generated::hostent;
        (*host).h_name = name_copy;
        (*host).h_aliases = std::ptr::null_mut();
        (*host).h_addrtype = 2;
        (*host).h_length = 4;
        (*host).h_addr = addr_copy as *mut c_char;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_set_server_strings(
    value: *mut TcpipManagerClass,
    name: *const c_char,
    dot_addr: *const c_char,
) {
    unsafe {
        copy_cstr((*value).Server.Name.as_mut_ptr(), name, 255);
        copy_cstr((*value).Server.DotAddr.as_mut_ptr(), dot_addr, 16);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_client_name_get(
    value: *const TcpipManagerClass,
) -> *const c_char {
    unsafe { (*value).ClientName.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_server_name_get(
    value: *const TcpipManagerClass,
) -> *const c_char {
    unsafe { (*value).Server.Name.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_server_dot_addr_get(
    value: *const TcpipManagerClass,
) -> *const c_char {
    unsafe { (*value).Server.DotAddr.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_host_address_get(
    value: *const TcpipManagerClass,
) -> *const c_char {
    unsafe { (*value).HostAddress.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_receive_buffer_get(
    value: *const TcpipManagerClass,
) -> *const c_char {
    unsafe { (*value).ReceiveBuffer.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_tx_buffer_get(
    value: *const TcpipManagerClass,
    index: i32,
) -> *const c_char {
    unsafe { (*value).TransmitBuffers[index as usize].Buffer.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tcpip_td_rx_buffer_get(
    value: *const TcpipManagerClass,
    index: i32,
) -> *const c_char {
    unsafe { (*value).ReceiveBuffers[index as usize].Buffer.as_ptr() }
}
