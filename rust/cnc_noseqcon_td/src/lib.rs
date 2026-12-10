//! `NonSequencedConnClass` from `TIBERIANDAWN/NOSEQCON.CPP` / `NOSEQCON.H`.
//!
//! The shipped non-sequenced packet connection: the constructor that allocates
//! the `CommBufferClass` queue, the destructor, the queue-reset `Init`, the
//! packet send/receive/get paths, and the two queue services that resend and
//! ACK packets. Measured with `tools/measure_units.py --defines shipped`: the
//! unit is **245 own live lines**, and the three `*Class` names it reaches are
//! `NonSequencedConnClass` (its own class), `ConnectionClass` (its base) and
//! `CommBufferClass` (the queue) -- all declared by the module's own headers,
//! not by the game object model.
//!
//! **The width trap is `unsigned long`.** On Win32 it is four bytes, so
//! `CommHeaderType` is `2 + 1 + pad + 4 = 8` bytes and `MaxPacketLen` is
//! `maxlen + 8`. On this 64-bit host it is eight bytes and the header is 16,
//! which silently changes every queue entry and packet length. The extraction
//! pins every shipped `unsigned long` to `uint32_t`, and
//! `tools/prepare_noseqcon_td.py` asserts `sizeof(CommHeaderType) == 8`.
//!
//! Two inherited operations are recorders, not this unit's storage:
//! `ConnectionClass::Time()` reads the harness's tick knob, and the pure
//! virtual `ConnectionClass::Send` records the buffer length the unit hands to
//! the hardware. Both are driven on the C++ side by `noseqconstub.cpp`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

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

pub use generated::{
    CommHeaderType, ConnectionClass_ConnectionEnum_PACKET_ACK,
    ConnectionClass_ConnectionEnum_PACKET_COUNT, ConnectionClass_ConnectionEnum_PACKET_DATA_ACK,
    ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK, ReceiveQueueType, SendQueueType,
};

// ---------------------------------------------------------------------------
// The two inherited recorders.
// ---------------------------------------------------------------------------

static TICK_COUNT: AtomicU32 = AtomicU32::new(0);
static SEND_CALLS: AtomicU32 = AtomicU32::new(0);
static SEND_LAST_LEN: AtomicI32 = AtomicI32::new(0);

/// Set the value `ConnectionClass::Time()` returns, in 60ths of a second.
pub fn set_tick_count(value: u32) {
    TICK_COUNT.store(value, Ordering::Relaxed);
}

pub(crate) fn tick_count_time() -> u32 {
    TICK_COUNT.load(Ordering::Relaxed)
}

/// The shipped `Send` is pure virtual; the differential drives this recorder.
pub(crate) unsafe fn rec_send(_buf: *mut c_char, buflen: i32) -> i32 {
    SEND_CALLS.fetch_add(1, Ordering::Relaxed);
    SEND_LAST_LEN.store(buflen, Ordering::Relaxed);
    1
}

pub fn send_calls() -> u32 {
    SEND_CALLS.load(Ordering::Relaxed)
}

pub fn last_send_len() -> i32 {
    SEND_LAST_LEN.load(Ordering::Relaxed)
}

pub fn reset_send_record() {
    SEND_CALLS.store(0, Ordering::Relaxed);
    SEND_LAST_LEN.store(0, Ordering::Relaxed);
}

/// A read-only view of one send-queue entry, for tests and the differential.
pub struct SendEntry {
    pub is_active: u32,
    pub is_ack: u32,
    pub first_time: u32,
    pub last_time: u32,
    pub send_count: u32,
    pub buf_len: i32,
    pub bytes: Vec<u8>,
}

// ---------------------------------------------------------------------------
// The typed API.
// ---------------------------------------------------------------------------

/// An owned `NonSequencedConnClass`: the flattened `ConnectionClass` state, the
/// queue pointer and the shipped counters.
pub struct NoseqConnection {
    raw: Box<generated::NonSequencedConnClass>,
}

impl NoseqConnection {
    /// `NonSequencedConnClass(int numsend, int numreceive, int maxlen, unsigned
    /// short magicnum, unsigned long retry_delta, unsigned long max_retries,
    /// unsigned long timeout)` (`NOSEQCON.CPP:69-80`): base construction sizes
    /// `MaxPacketLen = maxlen + 8` and allocates `PacketBuf`, then the queue is
    /// allocated with `numsend`/`numreceive` entries of that size.
    pub fn new(
        numsend: i32,
        numreceive: i32,
        maxlen: i32,
        magicnum: u16,
        retry_delta: u32,
        max_retries: u32,
        timeout: u32,
    ) -> Self {
        let mut raw: Box<generated::NonSequencedConnClass> =
            Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::NonSequencedConnClass::construct(
                &mut *raw,
                numsend,
                numreceive,
                maxlen,
                magicnum,
                retry_delta,
                max_retries,
                timeout,
            )
        };
        Self { raw }
    }

    fn this(&self) -> *mut generated::NonSequencedConnClass {
        &*self.raw as *const _ as *mut _
    }

    pub fn max_packet_len(&self) -> i32 {
        self.raw.MaxPacketLen
    }

    pub fn magic_num(&self) -> u16 {
        self.raw.MagicNum
    }

    pub fn retry_delta(&self) -> u32 {
        self.raw.RetryDelta
    }

    pub fn max_retries(&self) -> u32 {
        self.raw.MaxRetries
    }

    pub fn time_out(&self) -> u32 {
        self.raw.Timeout
    }

    pub fn num_rec_noack(&self) -> u32 {
        self.raw.NumRecNoAck
    }

    pub fn num_rec_ack(&self) -> u32 {
        self.raw.NumRecAck
    }

    pub fn num_send_noack(&self) -> u32 {
        self.raw.NumSendNoAck
    }

    pub fn num_send_ack(&self) -> u32 {
        self.raw.NumSendAck
    }

    pub fn last_seq_id(&self) -> u32 {
        self.raw.LastSeqID
    }

    pub fn last_read_id(&self) -> u32 {
        self.raw.LastReadID
    }

    pub fn queue_num_send(&self) -> i32 {
        unsafe { generated::CommBufferClass::Num_Send(self.raw.Queue) }
    }

    pub fn queue_num_receive(&self) -> i32 {
        unsafe { generated::CommBufferClass::Num_Receive(self.raw.Queue) }
    }

    pub fn queue_max_send(&self) -> i32 {
        unsafe { generated::CommBufferClass::Max_Send(self.raw.Queue) }
    }

    pub fn queue_max_receive(&self) -> i32 {
        unsafe { generated::CommBufferClass::Max_Receive(self.raw.Queue) }
    }

    /// One send-queue entry, or `None` when the slot is inactive.
    pub fn send_entry(&self, index: i32) -> Option<SendEntry> {
        unsafe {
            let entry = generated::CommBufferClass::Get_Send(self.raw.Queue, index);
            if entry.is_null() {
                return None;
            }
            let entry = &*entry;
            let len = entry.BufLen.max(0) as usize;
            let bytes = if entry.Buffer.is_null() || len == 0 {
                Vec::new()
            } else {
                std::slice::from_raw_parts(entry.Buffer as *const u8, len).to_vec()
            };
            Some(SendEntry {
                is_active: entry.IsActive,
                is_ack: entry.IsACK,
                first_time: entry.FirstTime,
                last_time: entry.LastTime,
                send_count: entry.SendCount,
                buf_len: entry.BufLen,
                bytes,
            })
        }
    }

    /// `Init()` (`NOSEQCON.CPP:119-133`): reset the four counters and both
    /// sequence IDs to `0xFFFFFFFF`, then `Queue->Init()`.
    pub fn init(&mut self) {
        unsafe { generated::NonSequencedConnClass::Init(self.this()) }
    }

    /// `Send_Packet(void *, int, int)` (`NOSEQCON.CPP:149-195`): stamp the
    /// header and queue the packet. Returns the shipped 1/0.
    pub fn send_packet(&mut self, buf: &[u8], ack_req: bool) -> i32 {
        unsafe {
            generated::NonSequencedConnClass::Send_Packet(
                self.this(),
                buf.as_ptr() as *mut c_void,
                buf.len() as i32,
                ack_req as i32,
            )
        }
    }

    /// `Receive_Packet(void *, int)` (`NOSEQCON.CPP:214-409`): process one
    /// wire packet, including resend detection and the ACK reply.
    pub fn receive_packet(&mut self, buf: &[u8]) -> i32 {
        unsafe {
            generated::NonSequencedConnClass::Receive_Packet(
                self.this(),
                buf.as_ptr() as *mut c_void,
                buf.len() as i32,
            )
        }
    }

    /// `Get_Packet(void *, int *)` (`NOSEQCON.CPP:423-484`): read the next
    /// in-order packet into `out`; returns the shipped result and writes the
    /// application length.
    pub fn get_packet(&mut self, out: &mut [u8]) -> (i32, i32) {
        let mut len = out.len() as i32;
        let result = unsafe {
            generated::NonSequencedConnClass::Get_Packet(
                self.this(),
                out.as_mut_ptr() as *mut c_void,
                &mut len,
            )
        };
        (result, len)
    }

    /// `Service_Send_Queue()` (`NOSEQCON.CPP:504-661`): ACK-cleanup pass plus
    /// the timed resend pass.
    pub fn service_send_queue(&mut self) -> i32 {
        unsafe { generated::NonSequencedConnClass::Service_Send_Queue(self.this()) }
    }

    /// `Service_Receive_Queue()` (`NOSEQCON.CPP:676-714`): drop read packets
    /// whose IDs are older than `LastSeqID`.
    pub fn service_receive_queue(&mut self) -> i32 {
        unsafe { generated::NonSequencedConnClass::Service_Receive_Queue(self.this()) }
    }
}

impl Drop for NoseqConnection {
    fn drop(&mut self) {
        unsafe { generated::NonSequencedConnClass::destructor(self.this()) };
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_noseqcon_td_new(
    numsend: i32,
    numreceive: i32,
    maxlen: i32,
    magicnum: u16,
    retry_delta: u32,
    max_retries: u32,
    timeout: u32,
) -> *mut NoseqConnection {
    Box::into_raw(Box::new(NoseqConnection::new(
        numsend,
        numreceive,
        maxlen,
        magicnum,
        retry_delta,
        max_retries,
        timeout,
    )))
}

/// # Safety
/// `conn` must come from `cnc_noseqcon_td_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_free(conn: *mut NoseqConnection) {
    if !conn.is_null() {
        drop(Box::from_raw(conn));
    }
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_max_packet_len(conn: *mut NoseqConnection) -> i32 {
    (*conn).max_packet_len()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_magic_num(conn: *mut NoseqConnection) -> u16 {
    (*conn).magic_num()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_retry_delta(conn: *mut NoseqConnection) -> u32 {
    (*conn).retry_delta()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_max_retries(conn: *mut NoseqConnection) -> u32 {
    (*conn).max_retries()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_time_out(conn: *mut NoseqConnection) -> u32 {
    (*conn).time_out()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_num_rec_noack(conn: *mut NoseqConnection) -> u32 {
    (*conn).num_rec_noack()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_num_rec_ack(conn: *mut NoseqConnection) -> u32 {
    (*conn).num_rec_ack()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_num_send_noack(conn: *mut NoseqConnection) -> u32 {
    (*conn).num_send_noack()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_num_send_ack(conn: *mut NoseqConnection) -> u32 {
    (*conn).num_send_ack()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_last_seq_id(conn: *mut NoseqConnection) -> u32 {
    (*conn).last_seq_id()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_last_read_id(conn: *mut NoseqConnection) -> u32 {
    (*conn).last_read_id()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_queue_num_send(conn: *mut NoseqConnection) -> i32 {
    (*conn).queue_num_send()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_queue_num_receive(conn: *mut NoseqConnection) -> i32 {
    (*conn).queue_num_receive()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_queue_max_send(conn: *mut NoseqConnection) -> i32 {
    (*conn).queue_max_send()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_queue_max_receive(conn: *mut NoseqConnection) -> i32 {
    (*conn).queue_max_receive()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_init(conn: *mut NoseqConnection) {
    (*conn).init();
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`; `buf` must hold
/// `buflen` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_send_packet(
    conn: *mut NoseqConnection,
    buf: *const u8,
    buflen: i32,
    ack_req: i32,
) -> i32 {
    let slice = std::slice::from_raw_parts(buf, buflen.max(0) as usize);
    (*conn).send_packet(slice, ack_req != 0)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`; `buf` must hold
/// `buflen` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_receive_packet(
    conn: *mut NoseqConnection,
    buf: *const u8,
    buflen: i32,
) -> i32 {
    let slice = std::slice::from_raw_parts(buf, buflen.max(0) as usize);
    (*conn).receive_packet(slice)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`; `buf` must hold
/// `buflen` writable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_get_packet(
    conn: *mut NoseqConnection,
    buf: *mut u8,
    buflen: i32,
) -> i32 {
    let slice = std::slice::from_raw_parts_mut(buf, buflen.max(0) as usize);
    (*conn).get_packet(slice).0
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`; `buf` must hold
/// `buflen` writable bytes and `out_len` must be writable.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_get_packet_with_len(
    conn: *mut NoseqConnection,
    buf: *mut u8,
    buflen: i32,
    out_len: *mut i32,
) -> i32 {
    let slice = std::slice::from_raw_parts_mut(buf, buflen.max(0) as usize);
    let (result, len) = (*conn).get_packet(slice);
    if !out_len.is_null() {
        *out_len = len;
    }
    result
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_service_send_queue(conn: *mut NoseqConnection) -> i32 {
    (*conn).service_send_queue()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_service_receive_queue(conn: *mut NoseqConnection) -> i32 {
    (*conn).service_receive_queue()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_noseqcon_td_new`; `out` must hold `cap`
/// writable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_noseqcon_td_send_entry(
    conn: *mut NoseqConnection,
    index: i32,
    out: *mut u8,
    cap: i32,
    out_len: *mut i32,
) -> i32 {
    match (*conn).send_entry(index) {
        None => 0,
        Some(entry) => {
            let n = entry.bytes.len().min(cap.max(0) as usize);
            if n != 0 && !out.is_null() {
                std::ptr::copy_nonoverlapping(entry.bytes.as_ptr(), out, n);
            }
            if !out_len.is_null() {
                *out_len = entry.buf_len;
            }
            1
        }
    }
}

#[no_mangle]
pub extern "C" fn cnc_noseqcon_td_set_tick_count(value: u32) {
    set_tick_count(value);
}

#[no_mangle]
pub extern "C" fn cnc_noseqcon_td_time() -> u32 {
    tick_count_time()
}

#[no_mangle]
pub extern "C" fn cnc_noseqcon_td_send_calls() -> u32 {
    send_calls()
}

#[no_mangle]
pub extern "C" fn cnc_noseqcon_td_last_send_len() -> i32 {
    last_send_len()
}

#[no_mangle]
pub extern "C" fn cnc_noseqcon_td_reset_send_record() {
    reset_send_record();
}
