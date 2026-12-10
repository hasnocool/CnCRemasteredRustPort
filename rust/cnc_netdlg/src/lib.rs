//! The six `//PG` network stubs from `REDALERT/NETDLG.CPP`.
//!
//! Measured with `tools/measure_units.py --defines shipped
//! REDALERT/NETDLG.CPP`: **6 own live lines**. They are the stub definitions
//! at the top of the shipped file (lines 109-114), written when the rest of
//! the file was compiled out:
//!
//! * `Destroy_Connection(int, int)` -- empty body;
//! * `Process_Global_Packet(GlobalPacketType *, IPXAddressClass *)`,
//!   `Client_Remote_Connect()`, `Server_Remote_Connect()`,
//!   `Init_Network()` and `Remote_Connect()` -- each `return false`.
//!
//! Everything from line 116 (`#if (0) //PG`) to EOF -- the 7,700-line
//! peer-to-peer IPX join/new-game/reconnect dialogs the file header
//! describes -- is compiled out of every build. The extraction
//! (`cpp/extracted/netdlg/netdlg.cpp`) keeps that body verbatim and this
//! crate deliberately does not translate it: resurrecting `#if (0)` code
//! would invent network behaviour the shipped game does not have. If the
//! `#if (0)` is ever lifted upstream, this crate stops being six stubs.
//!
//! The closure is correspondingly small. `tools/prepare_netdlg.py` routes
//! the `function.h` umbrella at `netdlg.h` (the six declarations, from
//! `FUNCTION.H`'s NETDLG.CPP block and `EXTERNS.H`) plus `netdlgstub.h`,
//! which forward-declares the only two types the live lines name --
//! `GlobalPacketType` (`SESSION.H:339`) and `IPXAddressClass`
//! (`IPXADDR.H:50`, the unit's only `*Class` name, measured). Both reach
//! the unit only as pointers that are never dereferenced, so the forward
//! declarations are the whole closure and cpp2rust lowers them to the
//! empty structs re-exported below.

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

/// `GlobalPacketType` (`SESSION.H`): the Global Channel packet. Opaque
/// here -- the live stub receives a pointer to one and never reads it.
pub use generated::GlobalPacketType;

/// `IPXAddressClass` (`IPXADDR.H`): an IPX network/node address. Opaque
/// here for the same reason.
pub use generated::IPXAddressClass;

/// `Destroy_Connection(id, error)`: the shipped stub body is empty, so
/// this is a no-op for every `(id, error)` pair.
pub fn destroy_connection(id: i32, error: i32) {
    unsafe { generated::Destroy_Connection_0(id, error) }
}

/// `Process_Global_Packet(packet, address)`: the shipped stub ignores both
/// arguments and returns `false` (no packet handled).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn process_global_packet(
    packet: *mut GlobalPacketType,
    address: *mut IPXAddressClass,
) -> bool {
    unsafe { generated::Process_Global_Packet_1(packet, address) }
}

/// `Client_Remote_Connect()`: the shipped stub returns `false`.
pub fn client_remote_connect() -> bool {
    unsafe { generated::Client_Remote_Connect_2() }
}

/// `Server_Remote_Connect()`: the shipped stub returns `false`.
pub fn server_remote_connect() -> bool {
    unsafe { generated::Server_Remote_Connect_3() }
}

/// `Init_Network()`: the shipped stub returns `false`.
pub fn init_network() -> bool {
    unsafe { generated::Init_Network_4() }
}

/// `Remote_Connect()`: the shipped stub returns `false`.
pub fn remote_connect() -> bool {
    unsafe { generated::Remote_Connect_5() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `Destroy_Connection`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_netdlg_destroy_connection(id: i32, error: i32) {
    destroy_connection(id, error);
}

/// `Process_Global_Packet`, widened to `i32` (0) for the same ABI reason
/// `cnc_face` widens its `u8` returns: a 1-byte `bool` return leaves the
/// upper bits of the return register unguaranteed for an `int` reader.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_netdlg_process_global_packet(
    packet: *mut GlobalPacketType,
    address: *mut IPXAddressClass,
) -> i32 {
    process_global_packet(packet, address) as i32
}

/// `Client_Remote_Connect`, widened to `i32`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_netdlg_client_remote_connect() -> i32 {
    client_remote_connect() as i32
}

/// `Server_Remote_Connect`, widened to `i32`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_netdlg_server_remote_connect() -> i32 {
    server_remote_connect() as i32
}

/// `Init_Network`, widened to `i32`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_netdlg_init_network() -> i32 {
    init_network() as i32
}

/// `Remote_Connect`, widened to `i32`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_netdlg_remote_connect() -> i32 {
    remote_connect() as i32
}
