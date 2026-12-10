//! `TenConnManClass` from `REDALERT/TENMGR.CPP`, translated.
//!
//! The TEN (Total Entertainment Network) connection manager: arena
//! init/service, reliable and unreliable private/global sends over
//! the TEN SDK, receive queues, the connection table
//! (create/delete/name/address), queue counters, `Flush_All` with
//! its ignore-incoming drain loop, and the TEN callbacks
//! (`terminateApp`, `debugMessage`, `doAlert`, `doPregameHook`,
//! `doIncomingPacket`, `doPlayerEntered`).
//!
//! The shipped body sits under `#if(TEN)` with `TEN 0` in the
//! shipped `DEFINES.H`, so it is compiled out of the shipped build
//! (measured 0 own live lines with `--defines shipped`); per the
//! assignment this unit is translated with the guard defined in
//! the stub header (the `cnc_mcimovie` precedent), so the shipped
//! body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/tenmgr/tenmgrstub.h`, plus the
//! `ten.h` shim header) carries the reached TEN SDK surface over a
//! scripted recorder: `tenAr*` results and callback registration,
//! `CommBufferClass` queues over scripted contents/counts, and
//! the `Session`/`Ten` globals. The stub TU is translated with
//! the unit; this crate mirrors the record accessors.
//! `tools/patch_tenmgr_output.py` restores the dropped
//! constructor/destructor bodies, publishes the virtual methods,
//! stabilises the recorder names, and reroutes the stdio calls.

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
    use crate::{cnc_fprintf, cnc_sscanf};
    include!("generated.rs");
}

pub use generated::{
    CommBufferClass, ConnManClass, GlobalPacketType, SessionClass, TenConnManClass,
    TenmgrStubRecord, WWMessageBoxClass,
};

use libcshim::CrtArg;
use std::ffi::{c_char, c_void, CStr};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- crate-local libc spellings ----------------------------------------------

/// `sscanf` subset the unit uses (`%s` only): copies the first
/// whitespace-delimited token; `cnc_support` carries no sscanf.
pub unsafe fn cnc_sscanf(src: *const c_char, _fmt: *const c_char, args: Box<[CrtArg]>) -> i32 {
    if src.is_null() || args.is_empty() {
        return -1;
    }
    let CrtArg::Str(dst) = args[0] else {
        return 0;
    };
    let dst = dst as *mut c_char;
    if dst.is_null() {
        return 0;
    }
    let text = unsafe { CStr::from_ptr(src) }.to_bytes();
    let mut i = 0;
    while i < text.len() && (text[i] == b' ' || text[i] == b'\t' || text[i] == b'\n') {
        i += 1;
    }
    let start = i;
    while i < text.len() && !(text[i] == b' ' || text[i] == b'\t' || text[i] == b'\n') {
        i += 1;
    }
    if i == start {
        return 0;
    }
    let mut j = 0;
    while start + j < i {
        unsafe { *dst.add(j) = text[start + j] as c_char };
        j += 1;
    }
    unsafe { *dst.add(j) = 0 };
    1
}

/// `fprintf(stream, "%s\n", arg)` form the debug callbacks use;
/// `cnc_support` carries no fprintf.
pub unsafe fn cnc_fprintf(stream: *mut c_void, fmt: *const c_char, arg: *const c_char) -> i32 {
    unsafe extern "C" {
        #[link_name = "fprintf"]
        fn libc_fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> i32;
    }
    unsafe { libc_fprintf(stream, fmt, arg) }
}

// --- safe wrapper ------------------------------------------------------------

/// One `TenConnManClass` (queues allocated in the ctor body).
pub struct TenConn {
    raw: *mut TenConnManClass,
}

impl TenConn {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<TenConnManClass>() }));
        unsafe { TenConnManClass::construct(raw) };
        Self { raw }
    }

    pub fn raw(&self) -> *mut TenConnManClass {
        self.raw
    }

    pub fn init(&mut self) -> i32 {
        unsafe { TenConnManClass::Init(self.raw) }
    }

    pub fn service(&mut self) -> i32 {
        unsafe { (*self.raw).Service() }
    }

    pub fn send_private_message(
        &mut self,
        buf: *mut c_void,
        buflen: i32,
        reliable: i32,
        conn_id: i32,
    ) -> i32 {
        unsafe { (*self.raw).Send_Private_Message(buf, buflen, reliable, conn_id) }
    }

    pub fn get_private_message(
        &mut self,
        buf: *mut c_void,
        buflen: *mut i32,
        conn_id: *mut i32,
    ) -> i32 {
        unsafe { (*self.raw).Get_Private_Message(buf, buflen, conn_id) }
    }

    pub fn send_global_message(
        &mut self,
        buf: *mut c_void,
        buflen: i32,
        reliable: i32,
        address: i32,
    ) -> i32 {
        unsafe { TenConnManClass::Send_Global_Message(self.raw, buf, buflen, reliable, address) }
    }

    pub fn get_global_message(
        &mut self,
        buf: *mut c_void,
        buflen: *mut i32,
        address: *mut i32,
    ) -> i32 {
        unsafe { TenConnManClass::Get_Global_Message(self.raw, buf, buflen, address) }
    }

    pub fn num_connections(&mut self) -> i32 {
        unsafe { (*self.raw).Num_Connections() }
    }

    pub fn connection_id(&mut self, index: i32) -> i32 {
        unsafe { (*self.raw).Connection_ID(index) }
    }

    pub fn connection_index(&mut self, id: i32) -> i32 {
        unsafe { (*self.raw).Connection_Index(id) }
    }

    pub fn create_connection(&mut self, id: i32, name: *mut c_char, address: i32) -> i32 {
        unsafe { TenConnManClass::Create_Connection(self.raw, id, name, address) }
    }

    pub fn delete_connection(&mut self, id: i32) -> i32 {
        unsafe { TenConnManClass::Delete_Connection(self.raw, id) }
    }

    pub fn connection_name(&mut self, id: i32) -> *mut c_char {
        unsafe { TenConnManClass::Connection_Name(self.raw, id) }
    }

    pub fn connection_address(&mut self, id: i32) -> i32 {
        unsafe { TenConnManClass::Connection_Address(self.raw, id) }
    }

    pub fn global_num_send(&mut self) -> i32 {
        unsafe { (*self.raw).Global_Num_Send() }
    }

    pub fn global_num_receive(&mut self) -> i32 {
        unsafe { (*self.raw).Global_Num_Receive() }
    }

    pub fn private_num_send(&mut self, id: i32) -> i32 {
        unsafe { (*self.raw).Private_Num_Send(id) }
    }

    pub fn private_num_receive(&mut self, id: i32) -> i32 {
        unsafe { (*self.raw).Private_Num_Receive(id) }
    }

    pub fn flush_all(&mut self) {
        unsafe { TenConnManClass::Flush_All(self.raw) }
    }

    pub fn reset_response_time(&mut self) {
        unsafe { (*self.raw).Reset_Response_Time() }
    }

    pub fn response_time(&mut self) -> u64 {
        unsafe { (*self.raw).Response_Time() }
    }

    pub fn set_timing(&mut self, retrydelta: u64, maxretries: u64, timeout: u64) {
        unsafe { (*self.raw).Set_Timing(retrydelta, maxretries, timeout) }
    }

    pub fn configure_debug(
        &mut self,
        index: i32,
        type_offset: i32,
        type_size: i32,
        names: *mut *mut c_char,
        namestart: i32,
        namecount: i32,
    ) {
        unsafe {
            (*self.raw).Configure_Debug(index, type_offset, type_size, names, namestart, namecount)
        }
    }

    pub fn mono_debug_print(&mut self, index: i32, refresh: i32) {
        unsafe { (*self.raw).Mono_Debug_Print(index, refresh) }
    }
}

impl Drop for TenConn {
    fn drop(&mut self) {
        unsafe {
            // Shipped dtor body: tenArExitArena + delete both queues.
            TenConnManClass::destruct(self.raw);
            drop(Box::from_raw(self.raw));
        }
    }
}

// --- callbacks ---------------------------------------------------------------

pub fn set_ten(raw: *mut TenConnManClass) {
    init();
    unsafe { *generated::Ten_3_get_mut() = raw };
}

pub fn do_incoming_packet(addr: i32, buf: *mut c_void, size: usize) {
    init();
    unsafe { generated::doIncomingPacket(addr, buf, size) }
}

pub fn do_player_entered(
    pid: i32,
    is_you: i32,
    a: *mut c_char,
    b: *mut c_char,
    c: *mut c_char,
    uid: i64,
    d: *mut c_char,
) {
    init();
    unsafe { generated::doPlayerEntered(pid, is_you, a, b, c, uid, d) }
}

pub fn invoke_pregame(join_type: *mut c_char) {
    init();
    unsafe {
        generated::doPregameHook(
            join_type,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    }
}

pub fn invoke_debug(level: i32, msg: *mut c_char) {
    init();
    unsafe { generated::debugMessage(level, msg) }
}

pub fn invoke_alert(a: i32, b: i32, msg: *mut c_char) {
    init();
    unsafe { generated::doAlert(a, b, msg) }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut TenmgrStubRecord {
    init();
    unsafe { generated::CNC_TENMGR_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_TENMGR_Record_Reset() }
}

pub fn init_result_set(result: i32) {
    unsafe { generated::CNC_TENMGR_InitResult_Set(result) }
}

pub fn num_receive_set(global_count: i32, private_count: i32) {
    unsafe { generated::CNC_TENMGR_NumReceive_Set(global_count, private_count) }
}

pub fn drain_set(global_drain: i32, private_drain: i32) {
    unsafe { generated::CNC_TENMGR_Drain_Set(global_drain, private_drain) }
}

pub fn queue_content_set(queue_id: i32, data: *const u8, len: i32, addr: i32) {
    unsafe { generated::CNC_TENMGR_QueueContent_Set(queue_id, data, len, addr) }
}

pub fn addr_len_set(value: i32) {
    unsafe { generated::CNC_TENMGR_AddrLen_Set(value) }
}

pub fn mono_set(enabled: i32) {
    unsafe { generated::CNC_TENMGR_Mono_Set(enabled) }
}

pub fn game_active_set(value: i32) {
    unsafe { generated::CNC_TENMGR_GameActive_Set(value) }
}

pub fn ten_size_set(value: i32) {
    unsafe { generated::CNC_TENMGR_TenSize_Set(value) }
}

pub fn net_response_set(value: i32) {
    unsafe { generated::CNC_TENMGR_NetResponse_Set(value) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_tenmgr_snapshot`).
pub const SNAPSHOT_LEN: usize = 92;

fn hash_cstr(ptr: *const c_char) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    hash_bytes(bytes)
}

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

/// The numeric snapshot: connection table, then recorder counters
/// and last-call arguments (strings hashed).
pub fn snapshot_values(m: *const TenConnManClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !m.is_null() {
            let this = &*m;
            out[90] = this.NumConnections as i64;
            out[91] = this.IsHost as i64;
            for i in 0..8 {
                out[2 + i] = this.ID[i] as i64;
                out[10 + i] = this.Connections[i] as i64;
                out[18 + i] = hash_cstr(this.Names[i].as_ptr());
            }
        }
        out[26] = r.TenInitResult as i64;
        out[27] = r.InitArenaCalls as i64;
        out[28] = hash_cstr(r.LastArenaName.as_ptr());
        out[29] = r.IdleCalls as i64;
        out[30] = r.GlobalNumReceive as i64;
        out[31] = r.PrivateNumReceive as i64;
        out[32] = r.GlobalDrainPerIdle as i64;
        out[33] = r.PrivateDrainPerIdle as i64;
        out[34] = hash_bytes(&r.GlobalContent[..r.GlobalContentLen.max(0) as usize]);
        out[35] = r.GlobalContentLen as i64;
        out[36] = r.GlobalAddr as i64;
        out[37] = hash_bytes(&r.PrivateContent[..r.PrivateContentLen.max(0) as usize]);
        out[38] = r.PrivateContentLen as i64;
        out[39] = r.PrivateAddr as i64;
        out[40] = r.AddrLen as i64;
        out[41] = r.QueueReceiveCalls as i64;
        out[42] = r.LastQueueId as i64;
        out[43] = r.LastQueueAddr as i64;
        out[44] = r.LastQueueSize as i64;
        out[45] = r.UnQueueCalls as i64;
        out[46] = r.LastUnQueueId as i64;
        out[47] = r.InitQueueCalls[0] as i64;
        out[48] = r.InitQueueCalls[1] as i64;
        out[49] = r.CommBufferCtorCalls as i64;
        out[50] = r.LastCtorQueueId as i64;
        out[51] = r.LastCtorA as i64;
        out[52] = r.LastCtorB as i64;
        out[53] = r.LastCtorC as i64;
        out[54] = r.LastCtorD as i64;
        out[55] = r.CommBufferDeleteCalls as i64;
        out[56] = r.SendToOthersCalls as i64;
        out[57] = r.UnreliableSendToOthersCalls as i64;
        out[58] = r.SendToPlayerCalls as i64;
        out[59] = r.LastSendPid as i64;
        out[60] = r.UnreliableSendToPlayerCalls as i64;
        out[61] = r.LastUnreliablePid as i64;
        out[62] = r.SetOptionCalls as i64;
        out[63] = r.LastOption as i64;
        out[64] = r.LastOptionValue as i64;
        out[65] = r.ReturnGameOptionsCalls as i64;
        out[66] = r.ReturnPlayerOptionsCalls as i64;
        out[67] = r.ExitArenaCalls as i64;
        out[68] = r.VerifyCalls as i64;
        out[69] = r.LastVerifyResult as i64;
        out[70] = r.VerifyNoErrCalls as i64;
        out[71] = r.LastVerifyNoErrRc as i64;
        out[72] = r.RoutineExitSet as i64;
        out[73] = r.RoutineDebugSet as i64;
        out[74] = r.RoutineAlertSet as i64;
        out[75] = r.RoutinePregameSet as i64;
        out[76] = r.RoutineIncomingSet as i64;
        out[77] = r.RoutinePlayerEnteredSet as i64;
        out[78] = r.MonoEnabled as i64;
        out[79] = r.MonoPrintCalls as i64;
        out[80] = hash_cstr(r.LastMonoText.as_ptr());
        out[81] = r.MessageBoxCalls as i64;
        out[82] = hash_cstr(r.LastMessage.as_ptr());
        out[83] = r.ProgEndCalls as i64;
        out[84] = r.DprintfCalls as i64;
        out[85] = hash_cstr(r.LastDprintf.as_ptr());
        let session = &*generated::Session_2_get();
        out[86] = session.TenSize as i64;
        out[87] = session.NetResponseTime as i64;
        out[88] = session.TenPlayerID as i64;
        out[89] = *generated::GameActive_4_get() as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_new() -> *mut c_void {
    Box::into_raw(Box::new(TenConn::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut TenConn));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_init(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut TenConn)).init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_service(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut TenConn)).service()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_send_private_message(
    ptr: *mut c_void,
    buf: *mut c_void,
    buflen: i32,
    reliable: i32,
    conn_id: i32,
) -> i32 {
    (*(ptr as *mut TenConn)).send_private_message(buf, buflen, reliable, conn_id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_get_private_message(
    ptr: *mut c_void,
    buf: *mut c_void,
    buflen: *mut i32,
    conn_id: *mut i32,
) -> i32 {
    (*(ptr as *mut TenConn)).get_private_message(buf, buflen, conn_id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_send_global_message(
    ptr: *mut c_void,
    buf: *mut c_void,
    buflen: i32,
    reliable: i32,
    address: i32,
) -> i32 {
    (*(ptr as *mut TenConn)).send_global_message(buf, buflen, reliable, address)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_get_global_message(
    ptr: *mut c_void,
    buf: *mut c_void,
    buflen: *mut i32,
    address: *mut i32,
) -> i32 {
    (*(ptr as *mut TenConn)).get_global_message(buf, buflen, address)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_num_connections(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut TenConn)).num_connections()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_connection_id(ptr: *mut c_void, index: i32) -> i32 {
    (*(ptr as *mut TenConn)).connection_id(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_connection_index(ptr: *mut c_void, id: i32) -> i32 {
    (*(ptr as *mut TenConn)).connection_index(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_create_connection(
    ptr: *mut c_void,
    id: i32,
    name: *mut c_char,
    address: i32,
) -> i32 {
    (*(ptr as *mut TenConn)).create_connection(id, name, address)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_delete_connection(ptr: *mut c_void, id: i32) -> i32 {
    (*(ptr as *mut TenConn)).delete_connection(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_connection_name(ptr: *mut c_void, id: i32) -> *mut c_char {
    (*(ptr as *mut TenConn)).connection_name(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_connection_address(ptr: *mut c_void, id: i32) -> i32 {
    (*(ptr as *mut TenConn)).connection_address(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_global_num_send(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut TenConn)).global_num_send()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_global_num_receive(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut TenConn)).global_num_receive()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_private_num_send(ptr: *mut c_void, id: i32) -> i32 {
    (*(ptr as *mut TenConn)).private_num_send(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_private_num_receive(ptr: *mut c_void, id: i32) -> i32 {
    (*(ptr as *mut TenConn)).private_num_receive(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_flush_all(ptr: *mut c_void) {
    (*(ptr as *mut TenConn)).flush_all()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_reset_response_time(ptr: *mut c_void) {
    (*(ptr as *mut TenConn)).reset_response_time()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_response_time(ptr: *mut c_void) -> u64 {
    (*(ptr as *mut TenConn)).response_time()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_set_timing(
    ptr: *mut c_void,
    retrydelta: u64,
    maxretries: u64,
    timeout: u64,
) {
    (*(ptr as *mut TenConn)).set_timing(retrydelta, maxretries, timeout)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_configure_debug(
    ptr: *mut c_void,
    index: i32,
    type_offset: i32,
    type_size: i32,
    names: *mut *mut c_char,
    namestart: i32,
    namecount: i32,
) {
    (*(ptr as *mut TenConn)).configure_debug(
        index,
        type_offset,
        type_size,
        names,
        namestart,
        namecount,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_mono_debug_print(ptr: *mut c_void, index: i32, refresh: i32) {
    (*(ptr as *mut TenConn)).mono_debug_print(index, refresh)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_set_ten(ptr: *mut c_void) {
    if ptr.is_null() {
        set_ten(std::ptr::null_mut());
    } else {
        set_ten((*(ptr as *mut TenConn)).raw);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_do_incoming_packet(addr: i32, buf: *mut c_void, size: usize) {
    do_incoming_packet(addr, buf, size)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_do_player_entered(
    pid: i32,
    is_you: i32,
    a: *mut c_char,
    b: *mut c_char,
    c: *mut c_char,
    uid: i64,
    d: *mut c_char,
) {
    do_player_entered(pid, is_you, a, b, c, uid, d)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_invoke_pregame(join_type: *mut c_char) {
    invoke_pregame(join_type)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_invoke_debug(level: i32, msg: *mut c_char) {
    invoke_debug(level, msg)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_invoke_alert(a: i32, b: i32, msg: *mut c_char) {
    invoke_alert(a, b, msg)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_record_get() -> *mut TenmgrStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_init_result_set(result: i32) {
    init_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_num_receive_set(global_count: i32, private_count: i32) {
    num_receive_set(global_count, private_count)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_drain_set(global_drain: i32, private_drain: i32) {
    drain_set(global_drain, private_drain)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_queue_content_set(
    queue_id: i32,
    data: *const u8,
    len: i32,
    addr: i32,
) {
    queue_content_set(queue_id, data, len, addr)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_addr_len_set(value: i32) {
    addr_len_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_mono_set(enabled: i32) {
    mono_set(enabled)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_game_active_set(value: i32) {
    game_active_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_ten_size_set(value: i32) {
    ten_size_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_net_response_set(value: i32) {
    net_response_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut TenConn)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_sizeof() -> i32 {
    std::mem::size_of::<TenConnManClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tenmgr_unused(_p: *mut c_void) {}
