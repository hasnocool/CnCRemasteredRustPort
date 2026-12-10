//! `SequencedConnClass` from `REDALERT/SEQCONN.CPP`, translated.
//!
//! The shipped file is compiled out (`#if (0)//PG` wraps it whole; measured
//! 0 own live lines), so the extraction resurrects its bodies verbatim
//! against stub `ConnectionClass` / `CommQueueClass` classes carrying the
//! shipped bodies (`cpp/extracted/seqconn/`). It is the sequenced
//! ACK/retry connection: `Send_Packet` prefixes a `CommHeaderType` and
//! queues; `Receive_Packet` checks the magic number, saves in-sequence
//! DATA packets, and marks ACKs; `Service_Send_Queue` (re)sends with
//! retry/timeout accounting; `Service_Receive_Queue` emits ACKs.
//!
//! **The width trap is `unsigned long`.** On Win32 it is four bytes, so
//! `CommHeaderType` is 8 bytes and `MaxPacketLen = maxlen + 8`; every
//! shipped `unsigned long` is pinned to `u32` in the extraction.
//!
//! The hardware `Send` and the clock `Time` are harness inputs, spelled
//! here as [`seqconn_send`]/[`seqconn_time`] with a recording send buffer,
//! mirroring `seqconnstub.cpp` on the C++ side. The shipped quirks are
//! kept, including `CommQueueClass::Init` zeroing
//! `ReceiveQueue[i].BufLen` inside its `MaxSend` loop.
//!
//! `tools/patch_seqconn_output.py` flattens the dropped base class back
//! into the derived struct and synthesises the dropped destructors (the
//! `cnc_noseqcon` pattern).

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
use std::sync::Mutex;

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

pub mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// The clock value `ConnectionClass::Time` reads, in 60ths of a second.
static SEQCONN_TIME: AtomicU32 = AtomicU32::new(0);

/// Set the value [`seqconn_time`] returns.
pub fn set_seqconn_time(value: u32) {
    SEQCONN_TIME.store(value, Ordering::Relaxed);
}

pub(crate) fn seqconn_time() -> u32 {
    SEQCONN_TIME.load(Ordering::Relaxed)
}

static SEND_COUNT: AtomicI32 = AtomicI32::new(0);
static LAST_SEND: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// The recording hardware send: remembers the packet, returns success.
pub(crate) fn seqconn_send(buf: *mut c_char, buflen: i32) -> i32 {
    let bytes = if buflen > 0 && !buf.is_null() {
        unsafe { std::slice::from_raw_parts(buf as *const u8, buflen as usize) }.to_vec()
    } else {
        Vec::new()
    };
    *LAST_SEND.lock().unwrap() = bytes;
    SEND_COUNT.fetch_add(1, Ordering::Relaxed);
    1
}

/// Number of packets the recording send has taken.
pub fn send_count() -> i32 {
    SEND_COUNT.load(Ordering::Relaxed)
}

/// The last packet the recording send took.
pub fn last_send() -> Vec<u8> {
    LAST_SEND.lock().unwrap().clone()
}

/// Forget the recording send's state.
pub fn reset_send() {
    SEND_COUNT.store(0, Ordering::Relaxed);
    LAST_SEND.lock().unwrap().clear();
}

/// One `SequencedConnClass`.
pub struct SequencedConn {
    raw: *mut generated::SequencedConnClass,
}

impl SequencedConn {
    /// `SequencedConnClass(numsend, numreceive, maxlen, magicnum,
    /// retry_delta, max_retries, timeout)` (`SEQCONN.CPP:70-87`).
    pub fn new(
        numsend: i32,
        numreceive: i32,
        maxlen: i32,
        magicnum: u16,
        retry_delta: u32,
        max_retries: u32,
        timeout: u32,
    ) -> Self {
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<generated::SequencedConnClass>()
        }));
        unsafe {
            generated::SequencedConnClass::construct(
                raw,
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

    pub fn init(&mut self) {
        unsafe { generated::SequencedConnClass::Init(self.raw) }
    }

    pub fn send_packet(&mut self, buf: &[u8], ack_req: bool) -> bool {
        unsafe {
            generated::SequencedConnClass::Send_Packet(
                self.raw,
                buf.as_ptr() as *mut c_void,
                buf.len() as i32,
                ack_req as i32,
            ) != 0
        }
    }

    pub fn receive_packet(&mut self, buf: &[u8]) -> bool {
        unsafe {
            generated::SequencedConnClass::Receive_Packet(
                self.raw,
                buf.as_ptr() as *mut c_void,
                buf.len() as i32,
            ) != 0
        }
    }

    /// Fill `buf` with the next queued payload; returns its length.
    pub fn get_packet(&mut self, buf: &mut [u8]) -> Option<usize> {
        let mut buflen: i32 = 0;
        let ok = unsafe {
            generated::SequencedConnClass::Get_Packet(
                self.raw,
                buf.as_mut_ptr() as *mut c_void,
                &mut buflen,
            ) != 0
        };
        if ok {
            Some(buflen.max(0) as usize)
        } else {
            None
        }
    }

    pub fn service_send_queue(&mut self) -> bool {
        unsafe { generated::SequencedConnClass::Service_Send_Queue(self.raw) != 0 }
    }

    pub fn service_receive_queue(&mut self) -> bool {
        unsafe { generated::SequencedConnClass::Service_Receive_Queue(self.raw) != 0 }
    }

    pub fn max_packet_len(&self) -> i32 {
        unsafe { (*self.raw).MaxPacketLen }
    }

    pub fn magic_num(&self) -> u16 {
        unsafe { (*self.raw).MagicNum }
    }

    pub fn retry_delta(&self) -> u32 {
        unsafe { (*self.raw).RetryDelta }
    }

    pub fn max_retries(&self) -> u32 {
        unsafe { (*self.raw).MaxRetries }
    }

    pub fn timeout(&self) -> u32 {
        unsafe { (*self.raw).Timeout }
    }

    pub fn num_send_ack(&self) -> u32 {
        unsafe { (*self.raw).NumSendAck }
    }

    pub fn num_send_noack(&self) -> u32 {
        unsafe { (*self.raw).NumSendNoAck }
    }

    pub fn num_rec_ack(&self) -> u32 {
        unsafe { (*self.raw).NumRecAck }
    }

    pub fn num_rec_noack(&self) -> u32 {
        unsafe { (*self.raw).NumRecNoAck }
    }

    pub fn queue_num_send(&self) -> i32 {
        unsafe { (*(*self.raw).Queue).SendCount }
    }

    pub fn queue_num_receive(&self) -> i32 {
        unsafe { (*(*self.raw).Queue).ReceiveCount }
    }

    pub fn queue_send_total(&self) -> u32 {
        unsafe { (*(*self.raw).Queue).SendTotal }
    }

    pub fn queue_receive_total(&self) -> u32 {
        unsafe { (*(*self.raw).Queue).ReceiveTotal }
    }
}

impl Drop for SequencedConn {
    fn drop(&mut self) {
        unsafe {
            generated::SequencedConnClass::destructor(self.raw);
            let _ = Box::from_raw(self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness. The recorder
// accessors carry an `r_` infix so they cannot collide with the C++ stub's
// `cnc_seqconn_stub_*` symbols in the same link.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_seqconn_r_set_time(value: u32) {
    set_seqconn_time(value);
}

#[no_mangle]
pub extern "C" fn cnc_seqconn_r_reset_send() {
    reset_send();
}

#[no_mangle]
pub extern "C" fn cnc_seqconn_r_send_count() -> i32 {
    send_count()
}

#[no_mangle]
pub extern "C" fn cnc_seqconn_r_last_send_len() -> i32 {
    last_send().len() as i32
}

/// Copy the last recorded packet into `out` (at most `cap` bytes); returns
/// the recorded length.
///
/// # Safety
/// `out` must hold `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_r_last_send(out: *mut u8, cap: i32) -> i32 {
    let bytes = last_send();
    let n = (bytes.len() as i32).min(cap.max(0)) as usize;
    if n > 0 {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, n);
    }
    bytes.len() as i32
}

/// # Safety
/// Arguments mirror the shipped constructor.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_new(
    numsend: i32,
    numreceive: i32,
    maxlen: i32,
    magicnum: u16,
    retry_delta: u32,
    max_retries: u32,
    timeout: u32,
) -> *mut SequencedConn {
    Box::into_raw(Box::new(SequencedConn::new(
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
/// `c` must come from `cnc_seqconn_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_destroy(c: *mut SequencedConn) {
    if !c.is_null() {
        let _ = Box::from_raw(c);
    }
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_init(c: *mut SequencedConn) {
    (*c).init()
}

/// # Safety
/// `c` must be live; `buf` must hold `buflen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_send_packet(
    c: *mut SequencedConn,
    buf: *const c_void,
    buflen: i32,
    ack_req: i32,
) -> i32 {
    let data = std::slice::from_raw_parts(buf as *const u8, buflen.max(0) as usize);
    (*c).send_packet(data, ack_req != 0) as i32
}

/// # Safety
/// `c` must be live; `buf` must hold `buflen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_receive_packet(
    c: *mut SequencedConn,
    buf: *const c_void,
    buflen: i32,
) -> i32 {
    let data = std::slice::from_raw_parts(buf as *const u8, buflen.max(0) as usize);
    (*c).receive_packet(data) as i32
}

/// # Safety
/// `c` must be live; `buf` and `buflen` must be valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_get_packet(
    c: *mut SequencedConn,
    buf: *mut c_void,
    buflen: *mut i32,
) -> i32 {
    // The shipped `buflen` is out-only; scratch is fixed-size and the
    // caller guarantees room for the packet, as on the C++ side.
    let mut tmp = vec![0u8; 65536];
    match (*c).get_packet(&mut tmp) {
        Some(n) => {
            std::ptr::copy_nonoverlapping(tmp.as_ptr(), buf as *mut u8, n);
            *buflen = n as i32;
            1
        }
        None => 0,
    }
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_service_send(c: *mut SequencedConn) -> i32 {
    (*c).service_send_queue() as i32
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_service_receive(c: *mut SequencedConn) -> i32 {
    (*c).service_receive_queue() as i32
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_max_packet_len(c: *mut SequencedConn) -> i32 {
    (*c).max_packet_len()
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_magic_num(c: *mut SequencedConn) -> i32 {
    (*c).magic_num() as i32
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_num_send_ack(c: *mut SequencedConn) -> u32 {
    (*c).num_send_ack()
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_num_send_noack(c: *mut SequencedConn) -> u32 {
    (*c).num_send_noack()
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_num_rec_ack(c: *mut SequencedConn) -> u32 {
    (*c).num_rec_ack()
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_num_rec_noack(c: *mut SequencedConn) -> u32 {
    (*c).num_rec_noack()
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_queue_num_send(c: *mut SequencedConn) -> i32 {
    (*c).queue_num_send()
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_queue_num_receive(c: *mut SequencedConn) -> i32 {
    (*c).queue_num_receive()
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_queue_send_total(c: *mut SequencedConn) -> u32 {
    (*c).queue_send_total()
}

/// # Safety
/// `c` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_seqconn_queue_receive_total(c: *mut SequencedConn) -> u32 {
    (*c).queue_receive_total()
}

#[test]
fn the_crate_is_wired() {
    reset_send();
    let mut c = SequencedConn::new(2, 2, 100, 0xBEEF, 60, u32::MAX, u32::MAX);
    assert_eq!(c.max_packet_len(), 100 + 8);
    assert!(c.send_packet(b"hi", true));
    assert_eq!(c.num_send_ack(), 1);
}
