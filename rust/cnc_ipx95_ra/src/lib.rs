//! The IPX-unavailable stub path, from `REDALERT/IPX95.CPP`.
//!
//! The Red Alert twin of the unit already migrated as `cnc_ipx95` (whose
//! extraction is `TIBERIANDAWN/IPX95.CPP`). The two files share the
//! seventeen-function stub path but not their shape: the Red Alert copy opens
//! with `#ifdef WIN32` and its whole body sits inside that guard, which the
//! shipped build defines on the command line (`RedAlert.vcxproj:71`, plan todo
//! 1), so measured under those flags the unit is 42 own live lines (0 umbrella
//! stripped). Its only external names are `BOOL` and `__stdcall` -- both
//! spellings, not behaviour -- so the closure is two words, and the module is
//! seventeen constant-returning functions plus one global.
//!
//! And it is a *complete* unit, not a slice. The shipped source defines exactly
//! the ten `extern "C"` stubs that stand in for the Win95 IPX API,
//! `Load_IPX_Dll`/`Unload_IPX_Dll`, the five `IPX_*` wrappers, and
//! `bool WindowsNT = false;`; the file's own comment says what it is: "Stub in
//! old IPX here ST - 12/20/2018" -- the path the game takes when the IPX
//! protocol is unavailable, compiled in. The dead `#if (0)` blocks name
//! `HINSTANCE`, the `IPX*Type` typedefs and `LoadLibrary`; they stay dead, which
//! is what keeps the closure two words.
//!
//! That makes this the unit whose *whole behaviour is its constants*, and the
//! two halves disagree in a way a caller branches on: the ten `*95` API stubs
//! answer `0` or `false`, while the five wrappers answer `-1` on open and
//! connection, `0` on close, broadcast and local target. `Load_IPX_Dll` answers
//! `false` -- there is no THIPX32.DLL to load -- and `WindowsNT` starts false.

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

/// `IPX_Initialise`: is the IPX protocol there? No -- the stub says `0`.
pub fn ipx_initialise() -> bool {
    unsafe { generated::IPX_Initialise_1() != 0 }
}

/// `IPX_Get_Outstanding_Buffer95`: answers `0` and never writes the buffer.
pub fn ipx_get_outstanding_buffer95(buffer: &mut [u8]) -> bool {
    unsafe { generated::IPX_Get_Outstanding_Buffer95_2(buffer.as_mut_ptr()) != 0 }
}

/// `IPX_Shut_Down95`.
pub fn ipx_shut_down95() {
    unsafe { generated::IPX_Shut_Down95_3() }
}

/// `IPX_Send_Packet95`: the shipped signature takes five arguments and returns
/// `0` without touching any of them.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ipx_send_packet95(a: *mut u8, b: *mut u8, c: i32, d: *mut u8, e: *mut u8) -> i32 {
    unsafe { generated::IPX_Send_Packet95_4(a, b, c, d, e) }
}

/// `IPX_Broadcast_Packet95`.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ipx_broadcast_packet95(a: *mut u8, b: i32) -> i32 {
    unsafe { generated::IPX_Broadcast_Packet95_5(a, b) }
}

/// `IPX_Start_Listening95`: `0`, there is no socket to listen on.
pub fn ipx_start_listening95() -> bool {
    unsafe { generated::IPX_Start_Listening95_6() != 0 }
}

/// `IPX_Open_Socket95`: the API stub answers `0`, unlike the wrapper below.
pub fn ipx_open_socket95(socket: i32) -> i32 {
    unsafe { generated::IPX_Open_Socket95_7(socket) }
}

/// `IPX_Close_Socket95`.
pub fn ipx_close_socket95(socket: i32) {
    unsafe { generated::IPX_Close_Socket95_8(socket) }
}

/// `IPX_Get_Connection_Number95`: `0`, unlike the wrapper below.
pub fn ipx_get_connection_number95() -> i32 {
    unsafe { generated::IPX_Get_Connection_Number95_9() }
}

/// `IPX_Get_Local_Target95`.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ipx_get_local_target95(a: *mut u8, b: *mut u8, c: u16, d: *mut u8) -> i32 {
    unsafe { generated::IPX_Get_Local_Target95_10(a, b, c, d) }
}

/// `Load_IPX_Dll`: false -- the shipped body is `return false;`, the
/// THIPX32.DLL loading path is dead.
pub fn load_ipx_dll() -> bool {
    unsafe { generated::Load_IPX_Dll_11() }
}

/// `Unload_IPX_Dll`: nothing to unload.
pub fn unload_ipx_dll() {
    unsafe { generated::Unload_IPX_Dll_12() }
}

/// `IPX_Open_Socket`: `-1`, because there is no IPX to open a socket on.
pub fn ipx_open_socket(socket: u16) -> i32 {
    unsafe { generated::IPX_Open_Socket_13(socket) }
}

/// `IPX_Close_Socket`: `0`, because there is nothing to close.
pub fn ipx_close_socket(socket: u16) -> i32 {
    unsafe { generated::IPX_Close_Socket_14(socket) }
}

/// `IPX_Get_Connection_Number`: `-1`, because there is no connection.
pub fn ipx_get_connection_number() -> i32 {
    unsafe { generated::IPX_Get_Connection_Number_15() }
}

/// `IPX_Broadcast_Packet`: `0`. The shipped signature takes a non-const
/// `unsigned char *`, and the stub never writes through it.
pub fn ipx_broadcast_packet(buf: &mut [u8]) -> i32 {
    unsafe { generated::IPX_Broadcast_Packet_16(buf.as_mut_ptr(), buf.len() as i32) }
}

/// `IPX_Get_Local_Target`: `0`, and none of the three buffers is written.
pub fn ipx_get_local_target(
    dest_network: &mut [u8],
    dest_node: &mut [u8],
    dest_socket: u16,
    bridge_address: &mut [u8],
) -> i32 {
    unsafe {
        generated::IPX_Get_Local_Target_17(
            dest_network.as_mut_ptr(),
            dest_node.as_mut_ptr(),
            dest_socket,
            bridge_address.as_mut_ptr(),
        )
    }
}

/// `WindowsNT`, the global the Red Alert copy defines and the TD twin does not.
/// The shipped source starts it at `false`.
pub fn windows_nt() -> bool {
    unsafe { *generated::WindowsNT_0_get() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// The ten `extern "C"` API stubs, with the C linkage the shipped `ipx95.h`
/// declares them with. The harness calls these directly, and the seven other
/// functions through their own C ABI below.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_initialise() -> i32 {
    generated::IPX_Initialise_1()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_ra_get_outstanding_buffer95(buffer: *mut u8) -> i32 {
    generated::IPX_Get_Outstanding_Buffer95_2(buffer)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_shut_down95() {
    generated::IPX_Shut_Down95_3()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_ra_send_packet95(
    a: *mut u8,
    b: *mut u8,
    c: i32,
    d: *mut u8,
    e: *mut u8,
) -> i32 {
    generated::IPX_Send_Packet95_4(a, b, c, d, e)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_ra_broadcast_packet95(a: *mut u8, b: i32) -> i32 {
    generated::IPX_Broadcast_Packet95_5(a, b)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_start_listening95() -> i32 {
    generated::IPX_Start_Listening95_6()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_open_socket95(socket: i32) -> i32 {
    generated::IPX_Open_Socket95_7(socket)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_close_socket95(socket: i32) {
    generated::IPX_Close_Socket95_8(socket)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_get_connection_number95() -> i32 {
    generated::IPX_Get_Connection_Number95_9()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_ra_get_local_target95(
    a: *mut u8,
    b: *mut u8,
    c: u16,
    d: *mut u8,
) -> i32 {
    generated::IPX_Get_Local_Target95_10(a, b, c, d)
}

/// The DLL lifetime pair and the five `IPX_*` wrappers.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_load_ipx_dll() -> i32 {
    i32::from(generated::Load_IPX_Dll_11())
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_unload_ipx_dll() {
    generated::Unload_IPX_Dll_12()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_open_socket(socket: u16) -> i32 {
    generated::IPX_Open_Socket_13(socket)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_close_socket(socket: u16) -> i32 {
    generated::IPX_Close_Socket_14(socket)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_get_connection_number() -> i32 {
    generated::IPX_Get_Connection_Number_15()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_ra_broadcast_packet(buf: *mut u8, buflen: i32) -> i32 {
    generated::IPX_Broadcast_Packet_16(buf, buflen)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ipx95_ra_get_local_target(
    dest_network: *mut u8,
    dest_node: *mut u8,
    dest_socket: u16,
    bridge_address: *mut u8,
) -> i32 {
    generated::IPX_Get_Local_Target_17(dest_network, dest_node, dest_socket, bridge_address)
}

/// The global, so the harness can compare both sides' `WindowsNT`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_ipx95_ra_windowsnt() -> i32 {
    i32::from(*generated::WindowsNT_0_get())
}
