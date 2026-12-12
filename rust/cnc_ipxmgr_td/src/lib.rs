//! `IPXManagerClass` -- `TIBERIANDAWN/IPXMGR.CPP`, translated.
//!
//! The IPX connection manager: constructor/destructor, `Init`/`Is_IPX`,
//! timing, private-connection create/delete and lookup, global/private
//! message send/get, the WIN32 `Service` poll (Winsock read loop plus
//! per-connection service), queue counters, response-time accounting,
//! `Oldest_Send`, bridge setup, and the mono debug surface.
//!
//! Measured with `tools/measure_units.py --defines shipped`: the unit is
//! its class set is `['ConnectionClass',
//! 'IPXAddressClass', 'IPXConnClass', 'IPXGlobalConnClass',
//! 'IPXManagerClass']`. `IPXManagerClass` is the module's own class;
//! `ipxmgrstub.h` carries the rest de-virtualised and flattened:
//! `ConnManClass`'s enumerator, `IPXAddressClass` with shipped bodies,
//! the queue/connection vocabulary with methods routed to the stub ABI
//! by construction slot, `TcpipManagerClass`'s two reached members, the
//! `GameToPlay`/`Special` globals as ABI-backed accessors, and mono output.
//!
//! Every external call is the shared stub ABI (`cnc_ipxmgr_td_*`): the C++
//! extraction links the same symbols, so the differential harness
//! scripts one state and compares the recorded call log byte for byte
//! between the halves. Documented trims, each compiled out or unread
//! under the shipped defines: the DOS/DPMI bodies and the `#if (0)` IPX95
//! poll in `Service` stay verbatim in the extraction and are never
//! translated; `Get_RM_IPX_Address/Size` are declared and unreferenced
//! live; Win32 `long` is pinned to 32 bits (`Handler`).
//!
//! The destructor is restored by `tools/patch_ipxmgr_output.py`
//! (cpp2rust drops inline dtors), as are the broadcast default
//! constructor of `IPXAddressClass`, the `Winsock` static, and the
//! variadic `Mono_Printf`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::collections::{HashMap, VecDeque};
use std::ffi::{c_char, c_void, CStr};
use std::sync::{Mutex, OnceLock};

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

/// `CONNECTION_NONE` (`CONNMGR.H`).
pub const CONNECTION_NONE: i32 = -1;
/// `CONNECT_MAX` (`IPXMGR.H`).
pub const CONNECT_MAX: usize = 6;
/// `GAME_INTERNET` (`SESSION.H`): pretends IPX is available in `Init`.
pub const GAME_INTERNET: i32 = 4;
/// `GAME_NORMAL`.
pub const GAME_NORMAL: i32 = 0;

// ---------------------------------------------------------------------------
// The shared stub ABI: scripted state plus a textual call log.
// ---------------------------------------------------------------------------

#[derive(Clone, Default)]
struct GetSendScript {
    present: bool,
    code: u8,
    is_ack: u32,
    first_time: u64,
    buffer: Vec<u8>,
}

#[derive(Clone, Default)]
struct SlotScript {
    num_send: i32,
    max_send: i32,
    num_receive: i32,
    avg_resp: u64,
    send_rc: i32,
    get_rc: i32,
    get_data: Vec<u8>,
    receive_rc: i32,
    service_rc: i32,
    global_send_rc: i32,
    global_receive_rc: i32,
    global_get_rc: i32,
    global_get_data: Vec<u8>,
    global_get_addr: [u8; 10],
    global_get_product: u16,
    get_sends: HashMap<i32, GetSendScript>,
}

impl SlotScript {
    fn new() -> Self {
        SlotScript {
            send_rc: 1,
            receive_rc: 1,
            service_rc: 1,
            global_send_rc: 1,
            global_receive_rc: 1,
            ..Default::default()
        }
    }
}

struct State {
    slots: Vec<SlotScript>,
    next_slot: i32,
    log: String,
    ipx_installed: i32,
    conn_number: i32,
    game_to_play: i32,
    winsock_connected: i32,
    special_from_wchat: i32,
    start_listening_rc: i32,
    stop_listening_rc: i32,
    winsock_packets: VecDeque<Vec<u8>>,
    outstanding_packets: VecDeque<Vec<u8>>,
    send_entries: HashMap<(i32, i32), usize>,
}

impl State {
    fn new() -> Self {
        State {
            slots: Vec::new(),
            next_slot: 0,
            log: String::new(),
            ipx_installed: 1,
            conn_number: 7,
            game_to_play: 0,
            winsock_connected: 0,
            special_from_wchat: 0,
            start_listening_rc: 1,
            stop_listening_rc: 1,
            winsock_packets: VecDeque::new(),
            outstanding_packets: VecDeque::new(),
            send_entries: HashMap::new(),
        }
    }
    fn slot(&mut self, idx: i32) -> &mut SlotScript {
        let idx = idx.max(0) as usize;
        if self.slots.len() <= idx {
            self.slots.resize_with(idx + 1, SlotScript::new);
        }
        &mut self.slots[idx]
    }
    fn log(&mut self, line: String) {
        self.log.push_str(&line);
        self.log.push('\n');
    }
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State::new()))
}

fn lock() -> std::sync::MutexGuard<'static, State> {
    state().lock().unwrap()
}

/// Reset every scripted answer, the slot counter, and the call log.
pub fn reset_state() {
    let mut st = lock();
    let entries: Vec<*mut SendQueueType> = st
        .send_entries
        .values()
        .map(|v| *v as *mut SendQueueType)
        .collect();
    for e in entries {
        unsafe {
            let boxed = Box::from_raw(e);
            if !boxed.Buffer.is_null() {
                let _ = Box::from_raw(boxed.Buffer as *mut u8);
            }
            drop(boxed);
        }
    }
    *st = State::new();
}

/// The recorded stub-ABI call log (one line per call, no addresses).
pub fn take_log() -> String {
    std::mem::take(&mut lock().log)
}

pub fn set_ipx_installed(v: i32) {
    lock().ipx_installed = v;
}
pub fn set_connection_number(v: i32) {
    lock().conn_number = v;
}
pub fn set_game_to_play(v: i32) {
    lock().game_to_play = v;
}
pub fn set_session_type(v: i32) {
    set_game_to_play(v);
}
pub fn set_winsock_connected(v: i32) {
    lock().winsock_connected = v;
}
pub fn set_special_from_wchat(v: i32) {
    lock().special_from_wchat = v;
}
pub fn set_start_listening_result(v: i32) {
    lock().start_listening_rc = v;
}
pub fn set_stop_listening_result(v: i32) {
    lock().stop_listening_rc = v;
}

pub fn script_queue(slot: i32, num_send: i32, max_send: i32, num_receive: i32, avg_resp: u64) {
    let mut st = lock();
    let s = st.slot(slot);
    s.num_send = num_send;
    s.max_send = max_send;
    s.num_receive = num_receive;
    s.avg_resp = avg_resp;
}

pub fn script_conn(slot: i32, send_rc: i32, get_rc: i32, receive_rc: i32, service_rc: i32) {
    let mut st = lock();
    let s = st.slot(slot);
    s.send_rc = send_rc;
    s.get_rc = get_rc;
    s.receive_rc = receive_rc;
    s.service_rc = service_rc;
}

pub fn script_conn_get_data(slot: i32, data: &[u8]) {
    let mut st = lock();
    let s = st.slot(slot);
    s.get_data = data.to_vec();
    s.get_rc = 1;
}

pub fn script_global(slot: i32, send_rc: i32, receive_rc: i32, get_rc: i32) {
    let mut st = lock();
    let s = st.slot(slot);
    s.global_send_rc = send_rc;
    s.global_receive_rc = receive_rc;
    s.global_get_rc = get_rc;
}

pub fn script_global_get(slot: i32, data: &[u8], addr10: [u8; 10], product: u16) {
    let mut st = lock();
    let s = st.slot(slot);
    s.global_get_data = data.to_vec();
    s.global_get_addr = addr10;
    s.global_get_product = product;
    s.global_get_rc = 1;
}

pub fn script_get_send(
    slot: i32,
    index: i32,
    present: bool,
    code: u8,
    is_ack: u32,
    first_time: u64,
    buffer: &[u8],
) {
    let mut st = lock();
    let s = st.slot(slot);
    s.get_sends.insert(
        index,
        GetSendScript {
            present,
            code,
            is_ack,
            first_time,
            buffer: buffer.to_vec(),
        },
    );
}

pub fn winsock_push_packet(data: &[u8]) {
    lock().winsock_packets.push_back(data.to_vec());
}

pub fn push_outstanding_packet(data: &[u8]) {
    lock().outstanding_packets.push_back(data.to_vec());
}

fn hex_bytes(data: &[u8]) -> String {
    data.iter().take(16).map(|b| format!("{:02x}", b)).collect()
}

fn buf_preview(buf: *const c_void, len: i32) -> String {
    if buf.is_null() || len <= 0 {
        return format!("len={} data=", len);
    }
    let n = (len as usize).min(16);
    let bytes = unsafe { std::slice::from_raw_parts(buf as *const u8, n) };
    format!("len={} data={}", len, hex_bytes(bytes))
}

fn addr_text(addr: *const c_void) -> String {
    if addr.is_null() {
        return "null".to_string();
    }
    let mut net = [0u8; 4];
    let mut node = [0u8; 6];
    unsafe {
        generated::IPXAddressClass::Get_Address(
            addr as *mut generated::IPXAddressClass,
            net.as_mut_ptr(),
            node.as_mut_ptr(),
        )
    };
    format!("{}:{}", hex_bytes(&net), hex_bytes(&node))
}

fn cstr_text(p: *const c_char) -> String {
    if p.is_null() {
        return "null".to_string();
    }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// `IPX_SPX_Installed` (shipped WIN32 stub: scripted here).
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_ipx_spx_installed() -> i32 {
    let mut st = lock();
    let v = st.ipx_installed;
    st.log(format!("ipx_spx_installed -> {}", v));
    v
}

/// `IPX_Get_Connection_Number`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_ipx_get_connection_number() -> i32 {
    let mut st = lock();
    let v = st.conn_number;
    st.log(format!("ipx_get_connection_number -> {}", v));
    v
}

/// Queue slot allocation at connection construction.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_slot_create() -> i32 {
    let mut st = lock();
    let v = st.next_slot;
    st.next_slot += 1;
    st.slot(v);
    v
}

/// Connection construction record.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_conn_create_record(
    slot: i32,
    id: i32,
    name: *const c_char,
    has_address: i32,
    is_broadcast: i32,
    magic: u16,
    maxlen: i32,
) {
    let mut st = lock();
    st.log(format!(
        "conn_create slot={} id={} name={} has_addr={} bcast={} magic={:#06x} maxlen={}",
        slot,
        id,
        cstr_text(name),
        has_address,
        is_broadcast,
        magic,
        maxlen
    ));
}

/// Connection `Init` record.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_conn_init_record(slot: i32) {
    lock().log(format!("conn_init slot={}", slot));
}

/// Private `Send_Packet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_conn_send_packet(
    slot: i32,
    buf: *mut c_void,
    buflen: i32,
    ack_req: i32,
) -> i32 {
    let mut st = lock();
    let rc = st.slot(slot).send_rc;
    st.log(format!(
        "conn_send slot={} {} ack={} -> {}",
        slot,
        buf_preview(buf, buflen),
        ack_req,
        rc
    ));
    rc
}

/// Private `Get_Packet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_conn_get_packet(
    slot: i32,
    buf: *mut c_void,
    buflen: *mut i32,
) -> i32 {
    let mut st = lock();
    let (rc, data) = {
        let s = st.slot(slot);
        (s.get_rc, s.get_data.clone())
    };
    let in_len = if buflen.is_null() {
        -1
    } else {
        unsafe { *buflen }
    };
    if rc != 0 && !buf.is_null() {
        let n = data.len().min(1024);
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), buf as *mut u8, n) };
        if !buflen.is_null() {
            unsafe { *buflen = n as i32 };
        }
    }
    st.log(format!(
        "conn_get slot={} buflen_in={} -> {} datalen={}",
        slot,
        in_len,
        rc,
        data.len()
    ));
    rc
}

/// Private `Receive_Packet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_conn_receive_packet(
    slot: i32,
    buf: *mut c_void,
    buflen: i32,
) -> i32 {
    let mut st = lock();
    let rc = st.slot(slot).receive_rc;
    st.log(format!(
        "conn_receive slot={} {} -> {}",
        slot,
        buf_preview(buf, buflen),
        rc
    ));
    rc
}

/// Connection `Service`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_conn_service(slot: i32) -> i32 {
    let mut st = lock();
    let rc = st.slot(slot).service_rc;
    st.log(format!("conn_service slot={} -> {}", slot, rc));
    rc
}

/// Global `Send_Packet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_global_send_packet(
    slot: i32,
    buf: *mut c_void,
    buflen: i32,
    address: *mut c_void,
    ack_req: i32,
) -> i32 {
    let mut st = lock();
    let rc = st.slot(slot).global_send_rc;
    st.log(format!(
        "global_send slot={} {} ack={} addr={} -> {}",
        slot,
        buf_preview(buf, buflen),
        ack_req,
        addr_text(address),
        rc
    ));
    rc
}

/// Global `Receive_Packet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_global_receive_packet(
    slot: i32,
    buf: *mut c_void,
    buflen: i32,
    address: *mut c_void,
) -> i32 {
    let mut st = lock();
    let rc = st.slot(slot).global_receive_rc;
    st.log(format!(
        "global_receive slot={} {} addr={} -> {}",
        slot,
        buf_preview(buf, buflen),
        addr_text(address),
        rc
    ));
    rc
}

/// Global `Get_Packet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_global_get_packet(
    slot: i32,
    buf: *mut c_void,
    buflen: *mut i32,
    address: *mut c_void,
    product_id: *mut u16,
) -> i32 {
    let mut st = lock();
    let (rc, data, mut addr, prod) = {
        let s = st.slot(slot);
        (
            s.global_get_rc,
            s.global_get_data.clone(),
            s.global_get_addr,
            s.global_get_product,
        )
    };
    if rc != 0 {
        if !buf.is_null() {
            let n = data.len().min(1024);
            unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), buf as *mut u8, n) };
            if !buflen.is_null() {
                unsafe { *buflen = n as i32 };
            }
        }
        if !address.is_null() {
            let mut a = generated::IPXAddressClass::default();
            generated::IPXAddressClass::construct_0(&mut a);
            generated::IPXAddressClass::Set_Address_2(
                &mut a,
                addr.as_mut_ptr(),
                addr[4..].as_ptr() as *mut u8,
            );
            unsafe {
                *(address as *mut generated::IPXAddressClass) = a;
            }
        }
        if !product_id.is_null() {
            unsafe { *product_id = prod };
        }
    }
    st.log(format!(
        "global_get slot={} -> {} datalen={} product={:#06x}",
        slot,
        rc,
        data.len(),
        prod
    ));
    rc
}

/// Global `Set_Bridge` record.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_global_set_bridge_record(slot: i32, bridge: *mut u8) {
    let net = if bridge.is_null() {
        [0u8; 4]
    } else {
        unsafe { *(bridge as *const [u8; 4]) }
    };
    lock().log(format!("set_bridge slot={} net={}", slot, hex_bytes(&net)));
}

/// `IPXConnClass::Configure` record.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_conn_configure_record(
    socket: u16,
    conn_num: i32,
    handler: i32,
    packetlen: i32,
    ptrmask: i32,
) {
    lock().log(format!(
        "configure socket={:#06x} conn_num={} handler={} packetlen={} mask={}",
        socket, conn_num, handler, packetlen, ptrmask
    ));
}

/// `IPXConnClass::Start_Listening`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_conn_start_listening() -> i32 {
    let mut st = lock();
    let v = st.start_listening_rc;
    st.log(format!("start_listening -> {}", v));
    v
}

/// `IPXConnClass::Stop_Listening`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_conn_stop_listening() -> i32 {
    let mut st = lock();
    let v = st.stop_listening_rc;
    st.log(format!("stop_listening -> {}", v));
    v
}

/// Queue `Num_Send`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_num_send(slot: i32) -> i32 {
    let mut st = lock();
    let v = st.slot(slot).num_send;
    st.log(format!("queue_num_send slot={} -> {}", slot, v));
    v
}

/// Queue `Max_Send`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_max_send(slot: i32) -> i32 {
    let mut st = lock();
    let v = st.slot(slot).max_send;
    st.log(format!("queue_max_send slot={} -> {}", slot, v));
    v
}

/// Queue `Num_Receive`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_num_receive(slot: i32) -> i32 {
    let mut st = lock();
    let v = st.slot(slot).num_receive;
    st.log(format!("queue_num_receive slot={} -> {}", slot, v));
    v
}

/// Queue `Avg_Response_Time`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_avg_response_time(slot: i32) -> u64 {
    let mut st = lock();
    let v = st.slot(slot).avg_resp;
    st.log(format!("queue_avg_response_time slot={} -> {}", slot, v));
    v
}

/// Queue `Reset_Response_Time`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_reset_response_time(slot: i32) {
    lock().log(format!("queue_reset_response_time slot={}", slot));
}

/// Queue `Configure_Debug`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_queue_configure_debug(
    slot: i32,
    type_offset: i32,
    type_size: i32,
    first_name: *const c_char,
    maxnames: i32,
) {
    lock().log(format!(
        "queue_configure_debug slot={} off={} size={} name0={} maxnames={}",
        slot,
        type_offset,
        type_size,
        cstr_text(first_name),
        maxnames
    ));
}

/// Queue `Mono_Debug_Print`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_mono_debug_print(slot: i32, refresh: i32) {
    lock().log(format!(
        "queue_mono_debug_print slot={} refresh={}",
        slot, refresh
    ));
}

/// Queue `UnQueue_Send`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_unqueue_send(slot: i32) {
    lock().log(format!("queue_unqueue_send slot={}", slot));
}

/// Queue `Get_Send`: returns a stable scripted entry, or NULL.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_queue_get_send(slot: i32, index: i32) -> *mut c_void {
    let mut st = lock();
    let script = st.slot(slot).get_sends.get(&index).cloned();
    let entry = match script {
        Some(s) if s.present => {
            if let Some(p) = st
                .send_entries
                .get(&(slot, index))
                .map(|v| *v as *mut SendQueueType)
            {
                p
            } else {
                let mut buf = s.buffer.clone();
                if buf.len() < 3 {
                    buf.resize(3, 0);
                }
                buf[2] = s.code;
                let buf_len = buf.len();
                let buf_box: Box<[u8]> = buf.into_boxed_slice();
                let buf_ptr = Box::leak(buf_box).as_mut_ptr() as *mut c_char;
                let mut e: Box<SendQueueType> = Box::new(SendQueueType {
                    IsActive: 1,
                    IsACK: s.is_ack,
                    FirstTime: s.first_time as u32,
                    LastTime: 0,
                    SendCount: 0,
                    BufLen: buf_len as i32,
                    Buffer: buf_ptr,
                    ExtraLen: 0,
                    ExtraBuffer: std::ptr::null_mut(),
                });
                let p = &mut *e as *mut SendQueueType;
                Box::leak(e);
                st.send_entries.insert((slot, index), p as usize);
                p
            }
        }
        _ => std::ptr::null_mut(),
    };
    st.log(format!(
        "queue_get_send slot={} idx={} -> {}",
        slot,
        index,
        if entry.is_null() { "null" } else { "entry" }
    ));
    entry as *mut c_void
}

/// `TcpipManagerClass::Get_Connected`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_winsock_connected() -> i32 {
    lock().winsock_connected
}

/// `TcpipManagerClass::Read`: pops the next scripted packet, 0 when drained.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_winsock_read(buf: *mut c_void, len: i32) -> i32 {
    let mut st = lock();
    match st.winsock_packets.pop_front() {
        Some(pkt) => {
            let n = pkt.len().min(len.max(0) as usize);
            if !buf.is_null() && n > 0 {
                std::ptr::copy_nonoverlapping(pkt.as_ptr(), buf as *mut u8, n);
            }
            st.log(format!(
                "winsock_read -> {} data={}",
                n,
                hex_bytes(&pkt[..n.min(16)])
            ));
            n as i32
        }
        None => {
            st.log("winsock_read -> 0".to_string());
            0
        }
    }
}

/// `GameToPlay` (macro accessor in the stub header).
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_game_to_play_abi() -> i32 {
    lock().game_to_play
}

/// `IPX_Get_Outstanding_Buffer95` (`IPX95.CPP`): pops one scripted packet.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_ipx_get_outstanding_buffer95(buf: *mut u8) -> i32 {
    let mut st = lock();
    match st.outstanding_packets.pop_front() {
        Some(data) => {
            if !buf.is_null() {
                std::ptr::copy_nonoverlapping(data.as_ptr(), buf, data.len());
            }
            1
        }
        None => 0,
    }
}

/// `Special.IsFromWChat` (macro accessor in the stub header).
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_special_from_wchat_abi() -> i32 {
    lock().special_from_wchat
}

/// `Mono_Set_Cursor`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_mono_set_cursor(x: i32, y: i32) {
    lock().log(format!("mono_set_cursor {} {}", x, y));
}

/// Formatted `Mono_Printf` text (from `ipxmgrstub.cpp` / generated shim).
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_mono_printf_text(text: *const c_char) -> i32 {
    let t = cstr_text(text);
    let n = t.len() as i32;
    lock().log(format!("mono_printf {}", t));
    n
}

// ---------------------------------------------------------------------------
// Manager handle wrappers for the differential harness (C ABI).
// ---------------------------------------------------------------------------

fn new_address(net: &[u8; 4], node: &[u8; 6]) -> *mut generated::IPXAddressClass {
    let boxed: Box<generated::IPXAddressClass> = Box::new(generated::IPXAddressClass::default());
    let p = Box::leak(boxed) as *mut generated::IPXAddressClass;
    unsafe {
        generated::IPXAddressClass::construct_0(p);
        generated::IPXAddressClass::Set_Address_2(
            p,
            net.as_ptr() as *mut u8,
            node.as_ptr() as *mut u8,
        );
    }
    p
}

fn read_address(p: *const generated::IPXAddressClass, net_out: *mut u8, node_out: *mut u8) {
    if p.is_null() {
        return;
    }
    unsafe {
        generated::IPXAddressClass::Get_Address(p as *mut _, net_out, node_out);
    }
}

/// Allocate and construct an `IPXManagerClass`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_create(
    glb_maxlen: i32,
    pvt_maxlen: i32,
    glb_num_packets: i32,
    pvt_num_packets: i32,
    socket: u16,
    product_id: u16,
) -> *mut c_void {
    let boxed: Box<generated::IPXManagerClass> = Box::new(std::mem::zeroed());
    let p = Box::leak(boxed) as *mut generated::IPXManagerClass;
    generated::IPXManagerClass::construct(
        p,
        glb_maxlen,
        pvt_maxlen,
        glb_num_packets,
        pvt_num_packets,
        socket,
        product_id,
    );
    p as *mut c_void
}

/// Destroy an `IPXManagerClass` (restored destructor) and free it.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_destroy(handle: *mut c_void) {
    if handle.is_null() {
        return;
    }
    let p = handle as *mut generated::IPXManagerClass;
    generated::IPXManagerClass::destroy(p);
    drop(Box::from_raw(p));
}

/// `IPXManagerClass::Init`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_init(handle: *mut c_void) -> i32 {
    generated::IPXManagerClass::Init(handle as *mut _)
}

/// `IPXManagerClass::Is_IPX`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_is_ipx(handle: *mut c_void) -> i32 {
    generated::IPXManagerClass::Is_IPX(handle as *mut _)
}

/// `IPXManagerClass::Set_Timing`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_set_timing(
    handle: *mut c_void,
    retrydelta: u64,
    maxretries: u64,
    timeout: u64,
) {
    generated::IPXManagerClass::Set_Timing(
        handle as *mut _,
        retrydelta as u32,
        maxretries as u32,
        timeout as u32,
    );
}

/// `IPXManagerClass::Create_Connection` from raw address bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_create_connection(
    handle: *mut c_void,
    id: i32,
    name: *mut c_char,
    net: *const u8,
    node: *const u8,
) -> i32 {
    let mut net_a = [0u8; 4];
    let mut node_a = [0u8; 6];
    if !net.is_null() {
        std::ptr::copy_nonoverlapping(net, net_a.as_mut_ptr(), 4);
    }
    if !node.is_null() {
        std::ptr::copy_nonoverlapping(node, node_a.as_mut_ptr(), 6);
    }
    let addr = new_address(&net_a, &node_a);
    generated::IPXManagerClass::Create_Connection(handle as *mut _, id, name, addr) as i32
}

/// `IPXManagerClass::Delete_Connection`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_delete_connection(handle: *mut c_void, id: i32) -> i32 {
    generated::IPXManagerClass::Delete_Connection(handle as *mut _, id) as i32
}

/// `IPXManagerClass::Num_Connections`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_num_connections(handle: *mut c_void) -> i32 {
    generated::IPXManagerClass::Num_Connections(handle as *mut _)
}

/// `IPXManagerClass::Connection_ID`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_connection_id(handle: *mut c_void, index: i32) -> i32 {
    generated::IPXManagerClass::Connection_ID(handle as *mut _, index)
}

/// `IPXManagerClass::Connection_Name`: copies the name out, returns found.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_connection_name(
    handle: *mut c_void,
    id: i32,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let p = generated::IPXManagerClass::Connection_Name(handle as *mut _, id);
    if p.is_null() {
        return 0;
    }
    if !out.is_null() && capacity > 0 {
        let s = unsafe { CStr::from_ptr(p) };
        let bytes = s.to_bytes();
        let n = bytes.len().min((capacity - 1) as usize);
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), out as *mut u8, n);
            *out.add(n) = 0;
        }
    }
    1
}

/// `IPXManagerClass::Connection_Address`: copies net/node out, returns found.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_connection_address(
    handle: *mut c_void,
    id: i32,
    net_out: *mut u8,
    node_out: *mut u8,
) -> i32 {
    let p = generated::IPXManagerClass::Connection_Address(handle as *mut _, id);
    if p.is_null() {
        return 0;
    }
    read_address(p, net_out, node_out);
    1
}

/// `IPXManagerClass::Connection_Index`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_connection_index(handle: *mut c_void, id: i32) -> i32 {
    generated::IPXManagerClass::Connection_Index(handle as *mut _, id)
}

/// `IPXManagerClass::Send_Global_Message` (net/node NULL = broadcast).
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_send_global_message(
    handle: *mut c_void,
    buf: *mut c_void,
    buflen: i32,
    ack_req: i32,
    net: *const u8,
    node: *const u8,
) -> i32 {
    let addr = if net.is_null() {
        std::ptr::null_mut()
    } else {
        let mut net_a = [0u8; 4];
        let mut node_a = [0u8; 6];
        std::ptr::copy_nonoverlapping(net, net_a.as_mut_ptr(), 4);
        if !node.is_null() {
            std::ptr::copy_nonoverlapping(node, node_a.as_mut_ptr(), 6);
        }
        new_address(&net_a, &node_a)
    };
    generated::IPXManagerClass::Send_Global_Message(handle as *mut _, buf, buflen, ack_req, addr)
}

/// `IPXManagerClass::Get_Global_Message`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_get_global_message(
    handle: *mut c_void,
    buf: *mut c_void,
    buflen: *mut i32,
    net_out: *mut u8,
    node_out: *mut u8,
    product_out: *mut u16,
) -> i32 {
    let addr_box: Box<generated::IPXAddressClass> = Box::new(generated::IPXAddressClass::default());
    let addr = Box::leak(addr_box) as *mut generated::IPXAddressClass;
    generated::IPXAddressClass::construct_0(addr);
    let rc = generated::IPXManagerClass::Get_Global_Message(
        handle as *mut _,
        buf,
        buflen,
        addr,
        product_out,
    );
    if rc != 0 {
        read_address(addr, net_out, node_out);
    }
    rc
}

/// `IPXManagerClass::Send_Private_Message`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_send_private_message(
    handle: *mut c_void,
    buf: *mut c_void,
    buflen: i32,
    ack_req: i32,
    conn_id: i32,
) -> i32 {
    generated::IPXManagerClass::Send_Private_Message(
        handle as *mut _,
        buf,
        buflen,
        ack_req,
        conn_id,
    )
}

/// `IPXManagerClass::Get_Private_Message`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_get_private_message(
    handle: *mut c_void,
    buf: *mut c_void,
    buflen: *mut i32,
    conn_id_out: *mut i32,
) -> i32 {
    generated::IPXManagerClass::Get_Private_Message(handle as *mut _, buf, buflen, conn_id_out)
}

/// `IPXManagerClass::Service`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_service(handle: *mut c_void) -> i32 {
    generated::IPXManagerClass::Service(handle as *mut _)
}

/// `IPXManagerClass::Get_Bad_Connection`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_get_bad_connection(handle: *mut c_void) -> i32 {
    generated::IPXManagerClass::Get_Bad_Connection(handle as *mut _)
}

/// `IPXManagerClass::Global_Num_Send`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_global_num_send(handle: *mut c_void) -> i32 {
    generated::IPXManagerClass::Global_Num_Send(handle as *mut _)
}

/// `IPXManagerClass::Global_Num_Receive`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_global_num_receive(handle: *mut c_void) -> i32 {
    generated::IPXManagerClass::Global_Num_Receive(handle as *mut _)
}

/// `IPXManagerClass::Private_Num_Send`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_private_num_send(handle: *mut c_void, id: i32) -> i32 {
    generated::IPXManagerClass::Private_Num_Send(handle as *mut _, id)
}

/// `IPXManagerClass::Private_Num_Receive`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_private_num_receive(handle: *mut c_void, id: i32) -> i32 {
    generated::IPXManagerClass::Private_Num_Receive(handle as *mut _, id)
}

/// `IPXManagerClass::Set_Socket`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_set_socket(handle: *mut c_void, socket: u16) {
    generated::IPXManagerClass::Set_Socket(handle as *mut _, socket);
}

/// `IPXManagerClass::Response_Time`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_response_time(handle: *mut c_void) -> u64 {
    generated::IPXManagerClass::Response_Time(handle as *mut _) as u64
}

/// `IPXManagerClass::Global_Response_Time`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_global_response_time(handle: *mut c_void) -> u64 {
    generated::IPXManagerClass::Global_Response_Time(handle as *mut _) as u64
}

/// `IPXManagerClass::Reset_Response_Time`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_reset_response_time(handle: *mut c_void) {
    generated::IPXManagerClass::Reset_Response_Time(handle as *mut _);
}

/// `IPXManagerClass::Oldest_Send`: copies the returned buffer out, returns length or -1.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_oldest_send(
    handle: *mut c_void,
    out: *mut u8,
    capacity: i32,
) -> i32 {
    let p = generated::IPXManagerClass::Oldest_Send(handle as *mut _);
    if p.is_null() {
        return -1;
    }
    let n = capacity.max(0) as usize;
    if !out.is_null() && n > 0 {
        std::ptr::copy_nonoverlapping(p as *const u8, out, n);
    }
    n as i32
}

/// `IPXManagerClass::Set_Bridge`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_set_bridge(handle: *mut c_void, net: *const u8) {
    generated::IPXManagerClass::Set_Bridge(handle as *mut _, net as *mut u8);
}

/// `IPXManagerClass::Configure_Debug` (first_name is names[0]).
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_configure_debug(
    handle: *mut c_void,
    index: i32,
    type_offset: i32,
    type_size: i32,
    first_name: *mut c_char,
    maxnames: i32,
) {
    let mut names: [*mut c_char; 1] = [first_name];
    generated::IPXManagerClass::Configure_Debug(
        handle as *mut _,
        index,
        type_offset,
        type_size,
        names.as_mut_ptr(),
        maxnames,
    );
}

/// `IPXManagerClass::Mono_Debug_Print`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_mono_debug_print(
    handle: *mut c_void,
    index: i32,
    refresh: i32,
) {
    generated::IPXManagerClass::Mono_Debug_Print(handle as *mut _, index, refresh);
}

// ---------------------------------------------------------------------------
// Scripting entry points for the C++ harness (same state as the safe fns).
// ---------------------------------------------------------------------------

/// `reset_state`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_reset_state() {
    reset_state();
}

/// `take_log` into a caller buffer; returns the log length.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_log_copy(out: *mut c_char, capacity: i32) -> i32 {
    let text = {
        let mut st = lock();
        std::mem::take(&mut st.log)
    };
    let bytes = text.as_bytes();
    if !out.is_null() && capacity > 0 {
        let n = bytes.len().min((capacity - 1) as usize);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out as *mut u8, n);
        *out.add(n) = 0;
    }
    bytes.len() as i32
}

/// `set_ipx_installed`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_set_ipx_installed(v: i32) {
    set_ipx_installed(v);
}
/// `set_connection_number`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_set_connection_number(v: i32) {
    set_connection_number(v);
}
/// `set_game_to_play`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_set_game_to_play(v: i32) {
    set_game_to_play(v);
}
/// `set_session_type` (alias).
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_set_session_type(v: i32) {
    set_game_to_play(v);
}
/// `set_winsock_connected`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_set_winsock_connected(v: i32) {
    set_winsock_connected(v);
}
/// `set_special_from_wchat`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_set_special_from_wchat(v: i32) {
    set_special_from_wchat(v);
}
/// `set_start_listening_result`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_set_start_listening_result(v: i32) {
    set_start_listening_result(v);
}
/// `set_stop_listening_result`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_set_stop_listening_result(v: i32) {
    set_stop_listening_result(v);
}
/// `script_queue`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_script_queue(
    slot: i32,
    num_send: i32,
    max_send: i32,
    num_receive: i32,
    avg_resp: u64,
) {
    script_queue(slot, num_send, max_send, num_receive, avg_resp);
}
/// `script_conn`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_script_conn(
    slot: i32,
    send_rc: i32,
    get_rc: i32,
    receive_rc: i32,
    service_rc: i32,
) {
    script_conn(slot, send_rc, get_rc, receive_rc, service_rc);
}
/// `script_conn_get_data`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_script_conn_get_data(slot: i32, data: *const u8, len: i32) {
    let slice = if data.is_null() || len <= 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(data, len as usize)
    };
    script_conn_get_data(slot, slice);
}
/// `script_global`.
#[no_mangle]
pub extern "C" fn cnc_ipxmgr_td_script_global(
    slot: i32,
    send_rc: i32,
    receive_rc: i32,
    get_rc: i32,
) {
    script_global(slot, send_rc, receive_rc, get_rc);
}
/// `script_global_get`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_script_global_get(
    slot: i32,
    data: *const u8,
    len: i32,
    addr10: *const u8,
    product: u16,
) {
    let slice = if data.is_null() || len <= 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(data, len as usize)
    };
    let mut a = [0u8; 10];
    if !addr10.is_null() {
        std::ptr::copy_nonoverlapping(addr10, a.as_mut_ptr(), 10);
    }
    script_global_get(slot, slice, a, product);
}
/// `script_get_send`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_script_get_send(
    slot: i32,
    index: i32,
    present: i32,
    code: u8,
    is_ack: u32,
    first_time: u64,
    data: *const u8,
    len: i32,
) {
    let slice = if data.is_null() || len <= 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(data, len as usize)
    };
    script_get_send(slot, index, present != 0, code, is_ack, first_time, slice);
}
/// `winsock_push_packet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_winsock_push_packet(data: *const u8, len: i32) {
    let slice = if data.is_null() || len <= 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(data, len as usize)
    };
    winsock_push_packet(slice);
}

/// `push_outstanding_packet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipxmgr_td_push_outstanding_packet(data: *const u8, len: i32) {
    let slice = if data.is_null() || len <= 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(data, len as usize)
    };
    push_outstanding_packet(slice);
}
