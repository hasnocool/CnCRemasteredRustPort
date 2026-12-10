//! The IPX-unavailable stub path, from `TIBERIANDAWN/IPX95.CPP` (the `_td` crate; `cnc_ipx95` carries the same shipped TD source under its older name).
//!
//! The sixth `function.h`-blocked unit this repository migrates, and the first
//! whose closure is *only* spellings.
//!
//! `IPX95.CPP` includes `function.h`, the umbrella that pulls in the whole object
//! model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file,
//! the unit is 33 live lines whose only external names are `BOOL` and
//! `__stdcall` -- both words, not behaviour. So the closure is two words and the
//! module is fifteen constant-returning functions.
//!
//! And it is a *complete* unit, not a slice. The shipped source defines exactly
//! the five `IPX_*` wrappers plus the ten `extern "C"` stubs that stand in for
//! the Win95 IPX API, and every one of them survives the preprocessor. The file's
//! own comment says what it is: "Stub in old IPX here ST - 12/20/2018" -- the
//! path the game takes when the IPX protocol is unavailable, compiled in.
//!
//! That makes this the unit whose *whole behaviour is its constants*, which is
//! what the tests pin: `IPX_Open_Socket` returns `-1` and
//! `IPX_Get_Connection_Number` returns `-1`, because there is no IPX to open a
//! socket on and no connection number to report; the `*95` API stubs all return
//! `0` or `false` for the same reason. A translation that returned anything else
//! would make the game believe IPX was available.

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
    use crate::postfix::*;
    include!("generated.rs");
}

/// `BOOL`, the Win32 spelling.
pub type BOOL = i32;

/// `IPX_Initialise`: is the IPX protocol there? No — the stub says `0`.
pub fn ipx_initialise() -> bool {
    unsafe { generated::IPX_Initialise_0() != 0 }
}

/// `IPX_Get_Outstanding_Buffer95`.
pub fn ipx_get_outstanding_buffer95(_buffer: &mut [u8]) -> bool {
    unsafe { generated::IPX_Get_Outstanding_Buffer95_1(_buffer.as_mut_ptr()) != 0 }
}

/// `IPX_Shut_Down95`.
pub fn ipx_shut_down95() {
    unsafe { generated::IPX_Shut_Down95_2() }
}

/// `IPX_Send_Packet95`.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ipx_send_packet95(
    _a: *mut u8,
    _b: *mut u8,
    _c: i32,
    _d: *mut u8,
    _e: *mut u8,
) -> i32 {
    unsafe { generated::IPX_Send_Packet95_3(_a, _b, _c, _d, _e) }
}

/// `IPX_Broadcast_Packet95`.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ipx_broadcast_packet95(_a: *mut u8, _b: i32) -> i32 {
    unsafe { generated::IPX_Broadcast_Packet95_4(_a, _b) }
}

/// `IPX_Start_Listening95`.
pub fn ipx_start_listening95() -> bool {
    unsafe { generated::IPX_Start_Listening95_5() != 0 }
}

/// `IPX_Open_Socket95`.
pub fn ipx_open_socket95(socket: i32) -> i32 {
    unsafe { generated::IPX_Open_Socket95_6(socket) }
}

/// `IPX_Close_Socket95`.
pub fn ipx_close_socket95(socket: i32) {
    unsafe { generated::IPX_Close_Socket95_7(socket) }
}

/// `IPX_Get_Connection_Number95`.
pub fn ipx_get_connection_number95() -> i32 {
    unsafe { generated::IPX_Get_Connection_Number95_8() }
}

/// `IPX_Get_Local_Target95`.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ipx_get_local_target95(_a: *mut u8, _b: *mut u8, _c: u16, _d: *mut u8) -> i32 {
    unsafe { generated::IPX_Get_Local_Target95_9(_a, _b, _c, _d) }
}

/// `IPX_Open_Socket`: `-1`, because there is no IPX to open a socket on.
pub fn ipx_open_socket(_socket: u16) -> i32 {
    unsafe { generated::IPX_Open_Socket_10(_socket) }
}

/// `IPX_Close_Socket`: `0`, because there is nothing to close.
pub fn ipx_close_socket(_socket: u16) -> i32 {
    unsafe { generated::IPX_Close_Socket_11(_socket) }
}

/// `IPX_Get_Connection_Number`: `-1`, because there is no connection.
pub fn ipx_get_connection_number() -> i32 {
    unsafe { generated::IPX_Get_Connection_Number_12() }
}

/// `IPX_Broadcast_Packet`: `0`. The shipped signature takes a non-const
/// `unsigned char *`, and the stub never writes through it.
pub fn ipx_broadcast_packet(buf: &mut [u8]) -> i32 {
    unsafe { generated::IPX_Broadcast_Packet_13(buf.as_mut_ptr(), buf.len() as i32) }
}

/// `IPX_Get_Local_Target`: `0`.
pub fn ipx_get_local_target(
    dest_network: &mut [u8],
    dest_node: &mut [u8],
    dest_socket: u16,
    bridge_address: &mut [u8],
) -> i32 {
    unsafe {
        generated::IPX_Get_Local_Target_14(
            dest_network.as_mut_ptr(),
            dest_node.as_mut_ptr(),
            dest_socket,
            bridge_address.as_mut_ptr(),
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// The ten `extern "C"` API stubs, with the C linkage the shipped `ipx95.h`
/// declares them with. The harness calls these directly, and the five
/// `IPX_*` wrappers through their own C ABI below.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_initialise() -> i32 {
    generated::IPX_Initialise_0()
}

/// `IPX_Get_Outstanding_Buffer95`: the shipped spelling takes a caller buffer and
/// answers `0` without touching it.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_td_get_outstanding_buffer95(buffer: *mut u8) -> i32 {
    generated::IPX_Get_Outstanding_Buffer95_1(buffer)
}

/// `IPX_Shut_Down95`: nothing to shut down.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_shut_down95() {
    generated::IPX_Shut_Down95_2()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_td_send_packet95(
    a: *mut u8,
    b: *mut u8,
    c: i32,
    d: *mut u8,
    e: *mut u8,
) -> i32 {
    generated::IPX_Send_Packet95_3(a, b, c, d, e)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_td_broadcast_packet95(a: *mut u8, b: i32) -> i32 {
    generated::IPX_Broadcast_Packet95_4(a, b)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_start_listening95() -> i32 {
    generated::IPX_Start_Listening95_5()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_open_socket95(socket: i32) -> i32 {
    generated::IPX_Open_Socket95_6(socket)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_close_socket95(socket: i32) {
    generated::IPX_Close_Socket95_7(socket)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_get_connection_number95() -> i32 {
    generated::IPX_Get_Connection_Number95_8()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_td_get_local_target95(
    a: *mut u8,
    b: *mut u8,
    c: u16,
    d: *mut u8,
) -> i32 {
    generated::IPX_Get_Local_Target95_9(a, b, c, d)
}

/// The five `IPX_*` wrappers.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_open_socket(socket: u16) -> i32 {
    generated::IPX_Open_Socket_10(socket)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_close_socket(socket: u16) -> i32 {
    generated::IPX_Close_Socket_11(socket)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_td_get_connection_number() -> i32 {
    generated::IPX_Get_Connection_Number_12()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_td_broadcast_packet(buf: *mut u8, buflen: i32) -> i32 {
    generated::IPX_Broadcast_Packet_13(buf, buflen)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_td_get_local_target(
    dest_network: *mut u8,
    dest_node: *mut u8,
    dest_socket: u16,
    bridge_address: *mut u8,
) -> i32 {
    generated::IPX_Get_Local_Target_14(dest_network, dest_node, dest_socket, bridge_address)
}
