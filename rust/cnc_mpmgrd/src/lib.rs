//! `MPlayerManClass` from `REDALERT/MPMGRD.CPP` / `MPMGRD.H`.
//!
//! The Red Alert multiplayer connection manager: private and global packet
//! queues over the MGen VxD, the connection id/address/name tables, and the
//! queue counters. Measured with `tools/measure_units.py --defines shipped`:
//! the unit is **240 own live lines** and reaches `ConnManClass` (the empty
//! abstract base) and `MPlayerManClass` (the module) -- not the game object
//! model.
//!
//! `ConnManClass` is a pure-virtual shell with no data members; de-virtualised
//! it is an empty base. The DOS multiplayer headers are not in the shipped
//! source tree, so `mpmgrdstub.h` carries their reached closure: the VxD node,
//! the game definition and the eight MGen/LPC entry points.
//!
//! The MGen queue engine is not this unit's arithmetic. The C++ harness and
//! this crate implement the same synthetic model (eight nodes over the queue
//! numbers the unit names); every send/receive is compared across the two
//! sides. The unit's own logic -- address selection, the up-counter arithmetic,
//! the scan for a matching connection id, the shift on delete -- is the
//! translation.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void, CStr};
use std::mem::MaybeUninit;
use std::ptr;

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

use generated::{MPlayerManClass, RTQ_NODE, TGAMEDEF};

/// The shipped `CONNECT_MAX` (`MPMGRD.H:28`).
pub const CONNECT_MAX: usize = 7;
/// The shipped `MAX_NAME_LEN` (`MPMGRD.H:29`).
pub const MAX_NAME_LEN: usize = 128;

// ---------------------------------------------------------------------------
// The synthetic MGen queue, identical to `mpmgrdstub.cpp`.
// ---------------------------------------------------------------------------

const NODE_COUNT: usize = 8;
const DATUM_SIZE: usize = 256;

#[repr(C)]
struct StubNode {
    node: RTQ_NODE,
    datum: [u8; DATUM_SIZE],
    queue: i32,
}

static mut NODES: MaybeUninit<[StubNode; NODE_COUNT]> = MaybeUninit::uninit();
static mut NODE_COUNT_LIVE: usize = 0;
static mut MY_ADDR: i32 = 0;
static mut NUM_PLAYERS: i32 = 0;
static mut POST_COUNT: i32 = 0;
static mut YIELD_COUNT: i32 = 0;

unsafe fn nodes_ptr() -> *mut StubNode {
    (&raw mut NODES).cast::<StubNode>()
}

unsafe fn node_count() -> usize {
    NODE_COUNT_LIVE
}

/// Reset the synthetic queue: `count` nodes in `FREEQUEUE`, the rest detached.
pub unsafe fn reset(count: usize) {
    let count = count.min(NODE_COUNT);
    NODE_COUNT_LIVE = count;
    let base = nodes_ptr();
    for i in 0..NODE_COUNT {
        let p = base.add(i);
        ptr::write(
            p,
            StubNode {
                node: RTQ_NODE {
                    rtqDatum: ptr::null_mut(),
                    rtqUpCtr: 0,
                },
                datum: [0; DATUM_SIZE],
                queue: if i < count { 0 } else { -1 },
            },
        );
        (*p).node.rtqDatum = (*p).datum.as_mut_ptr().cast::<c_void>();
    }
    POST_COUNT = 0;
    YIELD_COUNT = 0;
}

pub unsafe fn set_addr(addr: i32) {
    MY_ADDR = addr;
}

pub unsafe fn set_players(players: i32) {
    NUM_PLAYERS = players;
}

pub unsafe fn queue_count(q: i32) -> i32 {
    let mut n = 0;
    for i in 0..node_count() {
        if (*nodes_ptr().add(i)).queue == q {
            n += 1;
        }
    }
    n
}

pub unsafe fn post_count() -> i32 {
    POST_COUNT
}

pub unsafe fn yield_count() -> i32 {
    YIELD_COUNT
}

/// Move the first `FREEQUEUE` node to `q_to` and return its datum.
pub unsafe fn push_datum(q_to: i32) -> *mut c_void {
    for i in 0..node_count() {
        let p = nodes_ptr().add(i);
        if (*p).queue == 0 {
            (*p).queue = q_to;
            return (*p).datum.as_mut_ptr().cast::<c_void>();
        }
    }
    ptr::null_mut()
}

/// Seed a packet the way the unit's send path builds one.
pub unsafe fn push_packet(q_to: i32, address: u32, data: *const c_void, len: i32) -> i32 {
    let datum = push_datum(q_to);
    if datum.is_null() {
        return 0;
    }
    let bytes = datum.cast::<u8>();
    bytes.cast::<u32>().write(address);
    if len > 0 {
        ptr::copy_nonoverlapping(data.cast::<u8>(), bytes.add(4), len as usize);
    }
    for i in 0..node_count() {
        let p = nodes_ptr().add(i);
        if (*p).datum.as_mut_ptr() == bytes {
            (*p).node.rtqUpCtr = (len as u16).wrapping_add(4);
            break;
        }
    }
    1
}

/// Read the first packet in a queue, as the unit's receive path sees it.
pub unsafe fn peek_packet(q: i32, address: *mut u32, data: *mut c_void, len: *mut i32) -> i32 {
    for i in 0..node_count() {
        let p = nodes_ptr().add(i);
        if (*p).queue == q {
            let bytes = (*p).datum.as_mut_ptr();
            if !address.is_null() {
                *address = bytes.cast::<u32>().read();
            }
            let n = (*p).node.rtqUpCtr as i32 - 4;
            let n = n.max(0);
            if n > 0 && !data.is_null() {
                ptr::copy_nonoverlapping(bytes.add(4), data.cast::<u8>(), n as usize);
            }
            if !len.is_null() {
                *len = n;
            }
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// The MGen/LPC ABI the generated code calls.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn Yield() {
    YIELD_COUNT += 1;
}

#[no_mangle]
pub unsafe extern "C" fn PostWindowsMessage() {
    POST_COUNT += 1;
}

#[no_mangle]
pub unsafe extern "C" fn MGenGetQueueCtr(q_no: i32) -> i32 {
    queue_count(q_no)
}

#[no_mangle]
pub unsafe extern "C" fn MGenMoveTo(q_from: i32, q_to: i32) -> *mut RTQ_NODE {
    for i in 0..node_count() {
        let p = nodes_ptr().add(i);
        if (*p).queue == q_from {
            (*p).queue = q_to;
            return &raw mut (*p).node;
        }
    }
    ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn MGenGetMasterNode(size: *mut u32) -> *mut RTQ_NODE {
    if !size.is_null() {
        *size = std::mem::size_of::<RTQ_NODE>() as u32;
    }
    if node_count() > 0 {
        &raw mut (*nodes_ptr()).node
    } else {
        ptr::null_mut()
    }
}

#[no_mangle]
pub unsafe extern "C" fn MGenFlushNodes(q_from: i32, q_to: i32) -> i32 {
    let mut moved = 0;
    for i in 0..node_count() {
        let p = nodes_ptr().add(i);
        if (*p).queue == q_from {
            (*p).queue = q_to;
            moved += 1;
        }
    }
    moved
}

#[no_mangle]
pub unsafe extern "C" fn LPCGetMPAddr() -> i32 {
    MY_ADDR
}

#[no_mangle]
pub unsafe extern "C" fn GetGameDef(game_def: *mut TGAMEDEF, size: *mut i32) {
    if !game_def.is_null() {
        (*game_def).numPlayers = NUM_PLAYERS;
    }
    if !size.is_null() {
        *size = std::mem::size_of::<TGAMEDEF>() as i32;
    }
}

// ---------------------------------------------------------------------------
// The typed API.
// ---------------------------------------------------------------------------

/// A multiplayer connection manager: the shipped `MPlayerManClass`.
pub struct MPlayerMan {
    raw: MPlayerManClass,
}

impl MPlayerMan {
    /// `MPlayerManClass()` (`MPMGRD.CPP:60-76`). The synthetic queue must be
    /// reset first (`reset`); the constructor only checks its reported node
    /// size and reads the LPC address.
    pub fn new() -> Self {
        let mut raw: MPlayerManClass = unsafe { std::mem::zeroed() };
        unsafe { MPlayerManClass::construct(&raw mut raw) };
        Self { raw }
    }

    /// `_myAddr`.
    pub fn my_addr(&self) -> i32 {
        self.raw._myAddr
    }

    /// `Num_Connections` (`MPMGRD.CPP:269-272`).
    pub fn num_connections(&self) -> i32 {
        unsafe { MPlayerManClass::Num_Connections(&raw const self.raw as *mut _) }
    }

    /// `Connection_ID` (`MPMGRD.CPP:274-277`).
    pub fn connection_id(&self, index: i32) -> i32 {
        unsafe { MPlayerManClass::Connection_ID(&raw const self.raw as *mut _, index) }
    }

    /// `Connection_Index` (`MPMGRD.CPP:279-292`): the linear scan, or -1.
    pub fn connection_index(&self, id: i32) -> i32 {
        unsafe { MPlayerManClass::Connection_Index(&raw const self.raw as *mut _, id) }
    }

    /// `Create_Connection` (`MPMGRD.CPP:219-226`).
    pub fn create_connection(&mut self, id: i32, name: &CStr, address: i32) -> i32 {
        unsafe {
            MPlayerManClass::Create_Connection(
                &mut self.raw,
                id,
                name.as_ptr() as *mut c_char,
                address,
            )
        }
    }

    /// `Delete_Connection` (`MPMGRD.CPP:228-247`): the tail shift and the
    /// `_nConnections--`.
    pub fn delete_connection(&mut self, id: i32) -> i32 {
        unsafe { MPlayerManClass::Delete_Connection(&mut self.raw, id) }
    }

    /// `Connection_Name` (`MPMGRD.CPP:249-258`).
    pub fn connection_name(&self, id: i32) -> *mut c_char {
        unsafe { MPlayerManClass::Connection_Name(&raw const self.raw as *mut _, id) }
    }

    /// `Connection_Address` (`MPMGRD.CPP:260-267`).
    pub fn connection_address(&self, id: i32) -> i32 {
        unsafe { MPlayerManClass::Connection_Address(&raw const self.raw as *mut _, id) }
    }

    /// `Send_Private_Message` (`MPMGRD.CPP:80-108`).
    pub fn send_private(
        &mut self,
        buf: *mut c_void,
        buflen: i32,
        ack_req: i32,
        conn_id: i32,
    ) -> i32 {
        unsafe {
            MPlayerManClass::Send_Private_Message(&mut self.raw, buf, buflen, ack_req, conn_id)
        }
    }

    /// `Get_Private_Message` (`MPMGRD.CPP:110-141`).
    pub fn get_private(&mut self, buf: *mut c_void, buflen: *mut i32, conn_id: *mut i32) -> i32 {
        unsafe { MPlayerManClass::Get_Private_Message(&mut self.raw, buf, buflen, conn_id) }
    }

    /// `Send_Global_Message` (`MPMGRD.CPP:143-168`).
    pub fn send_global(
        &mut self,
        buf: *mut c_void,
        buflen: i32,
        ack_req: i32,
        address: i32,
    ) -> i32 {
        unsafe {
            MPlayerManClass::Send_Global_Message(&mut self.raw, buf, buflen, ack_req, address)
        }
    }

    /// `Get_Global_Message` (`MPMGRD.CPP:170-198`).
    pub fn get_global(&mut self, buf: *mut c_void, buflen: *mut i32, address: *mut i32) -> i32 {
        unsafe { MPlayerManClass::Get_Global_Message(&mut self.raw, buf, buflen, address) }
    }

    /// `Service` (`MPMGRD.CPP:200-203`): always `STATUS_OK`.
    pub fn service(&mut self) -> i32 {
        unsafe { MPlayerManClass::Service(&mut self.raw) }
    }

    /// `Init` (`MPMGRD.CPP:341-344`): always `STATUS_OK`.
    pub fn init(&mut self) -> i32 {
        unsafe { MPlayerManClass::Init(&mut self.raw) }
    }

    /// `Find_Num_Connections` (`MPMGRD.CPP:346-355`).
    pub fn find_num_connections(&mut self) -> i32 {
        unsafe { MPlayerManClass::Find_Num_Connections(&mut self.raw) }
    }

    /// `Global_Num_Send` (`MPMGRD.CPP:294-297`): always 0.
    pub fn global_num_send(&mut self) -> i32 {
        unsafe { MPlayerManClass::Global_Num_Send(&mut self.raw) }
    }

    /// `Global_Num_Receive` (`MPMGRD.CPP:299-302`).
    pub fn global_num_receive(&mut self) -> i32 {
        unsafe { MPlayerManClass::Global_Num_Receive(&mut self.raw) }
    }

    /// `Private_Num_Send` (`MPMGRD.CPP:304-307`): always 0.
    pub fn private_num_send(&mut self, id: i32) -> i32 {
        unsafe { MPlayerManClass::Private_Num_Send(&mut self.raw, id) }
    }

    /// `Private_Num_Receive` (`MPMGRD.CPP:309-312`).
    pub fn private_num_receive(&mut self, id: i32) -> i32 {
        unsafe { MPlayerManClass::Private_Num_Receive(&mut self.raw, id) }
    }

    /// `Reset_Response_Time` (`MPMGRD.CPP:314-317`): unsupported.
    pub fn reset_response_time(&mut self) {
        unsafe { MPlayerManClass::Reset_Response_Time(&mut self.raw) }
    }

    /// `Response_Time` (`MPMGRD.CPP:319-323`): `(160 * 60) / 1000`.
    pub fn response_time(&mut self) -> u32 {
        unsafe { MPlayerManClass::Response_Time(&mut self.raw) }
    }

    /// `Set_Timing` (`MPMGRD.CPP:325-332`): unsupported.
    pub fn set_timing(&mut self, retrydelta: u32, maxretries: u32, timeout: u32) {
        unsafe { MPlayerManClass::Set_Timing(&mut self.raw, retrydelta, maxretries, timeout) }
    }

    /// `Flush_All` (`MPMGRD.CPP:357-362`): both pending queues back to free.
    pub fn flush_all(&mut self) {
        unsafe { MPlayerManClass::Flush_All(&mut self.raw) }
    }
}

impl Default for MPlayerMan {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_mpmgrd_new() -> *mut MPlayerMan {
    Box::into_raw(Box::new(MPlayerMan::new()))
}

/// # Safety
/// `conn` must come from `cnc_mpmgrd_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_free(conn: *mut MPlayerMan) {
    if !conn.is_null() {
        drop(Box::from_raw(conn));
    }
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_my_addr(conn: *mut MPlayerMan) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).my_addr()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_num_connections(conn: *mut MPlayerMan) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).num_connections()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_connection_id(conn: *mut MPlayerMan, index: i32) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).connection_id(index)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_connection_index(conn: *mut MPlayerMan, id: i32) -> i32 {
    if conn.is_null() {
        return -1;
    }
    (*conn).connection_index(id)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_create_connection(
    conn: *mut MPlayerMan,
    id: i32,
    name: *const c_char,
    address: i32,
) -> i32 {
    if conn.is_null() || name.is_null() {
        return 0;
    }
    (*conn).create_connection(id, CStr::from_ptr(name), address)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_delete_connection(conn: *mut MPlayerMan, id: i32) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).delete_connection(id)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_connection_name(
    conn: *mut MPlayerMan,
    id: i32,
) -> *const c_char {
    if conn.is_null() {
        return ptr::null();
    }
    (*conn).connection_name(id)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_connection_address(conn: *mut MPlayerMan, id: i32) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).connection_address(id)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_send_private(
    conn: *mut MPlayerMan,
    buf: *mut c_void,
    buflen: i32,
    ack_req: i32,
    conn_id: i32,
) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).send_private(buf, buflen, ack_req, conn_id)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_get_private(
    conn: *mut MPlayerMan,
    buf: *mut c_void,
    buflen: *mut i32,
    conn_id: *mut i32,
) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).get_private(buf, buflen, conn_id)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_send_global(
    conn: *mut MPlayerMan,
    buf: *mut c_void,
    buflen: i32,
    ack_req: i32,
    address: i32,
) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).send_global(buf, buflen, ack_req, address)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_get_global(
    conn: *mut MPlayerMan,
    buf: *mut c_void,
    buflen: *mut i32,
    address: *mut i32,
) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).get_global(buf, buflen, address)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_service(conn: *mut MPlayerMan) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).service()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_init(conn: *mut MPlayerMan) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).init()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_find_num_connections(conn: *mut MPlayerMan) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).find_num_connections()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_global_num_send(conn: *mut MPlayerMan) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).global_num_send()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_global_num_receive(conn: *mut MPlayerMan) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).global_num_receive()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_private_num_send(conn: *mut MPlayerMan, id: i32) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).private_num_send(id)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_private_num_receive(conn: *mut MPlayerMan, id: i32) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).private_num_receive(id)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_response_time(conn: *mut MPlayerMan) -> u32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).response_time()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_reset_response_time(conn: *mut MPlayerMan) {
    if !conn.is_null() {
        (*conn).reset_response_time();
    }
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_set_timing(
    conn: *mut MPlayerMan,
    retrydelta: u32,
    maxretries: u32,
    timeout: u32,
) {
    if !conn.is_null() {
        (*conn).set_timing(retrydelta, maxretries, timeout);
    }
}

/// # Safety
/// `conn` must be a live pointer from `cnc_mpmgrd_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_flush_all(conn: *mut MPlayerMan) {
    if !conn.is_null() {
        (*conn).flush_all();
    }
}

// The synthetic queue's knobs, for the differential harness.

#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_reset(count: i32) {
    reset(count.max(0) as usize);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_set_addr(addr: i32) {
    set_addr(addr);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_set_players(players: i32) {
    set_players(players);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_queue_count(q: i32) -> i32 {
    queue_count(q)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_post_count() -> i32 {
    post_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_yield_count() -> i32 {
    yield_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_push_packet(
    q_to: i32,
    address: u32,
    data: *const c_void,
    len: i32,
) -> i32 {
    push_packet(q_to, address, data, len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpmgrd_peek_packet(
    q: i32,
    address: *mut u32,
    data: *mut c_void,
    len: *mut i32,
) -> i32 {
    peek_packet(q, address, data, len)
}
