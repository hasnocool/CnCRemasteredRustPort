//! `NullModemConnClass` from `REDALERT/NULLCONN.CPP` / `NULLCONN.H`.
//!
//! The null-modem connection: the constructor that sizes the staging buffer
//! from `Actual_Max_Packet`, the destructor, `Init`, the `Send` that always
//! answers `0`, the CRC arithmetic, and the packet overhead. It derives from
//! the Red Alert `ConnectionClass`, whose reached members are flattened into
//! `nullconnstub.h`; the base class itself is the subject of the separate
//! `cpp/extracted/connect` unit, not of this one.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **43 own live
//! lines**, classes `ConnectionClass` and `NullModemConnClass`. Both are the
//! connection-system classes declared by the module's own headers, not the game
//! object model.
//!
//! **The width trap is `unsigned long` inside `CommHeaderType`.** On Win32 it is
//! four bytes, so the header is `2 + 1 + pad + 4 = 8` and `Actual_Max_Packet`
//! is `maxlen + 8 + 6 + 4 + 1 = maxlen + 19`; `Packet_Overhead_Size` is
//! `(6 + 4) + 8 = 18`. The stub pins the shipped `unsigned long` to `uint32_t`
//! and `tools/prepare_nullconn.py` compiles a probe asserting the sizes.
//!
//! The shipped `Send` has `return 0;` before a dead `#if (0)//PG` body, so every
//! call answers `0`; the harness pins that against the shipped source.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::postfix;

#[allow(unused_imports)]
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

/// The shipped constructor arguments (`NULLCONN.CPP:56-58`): the base class is
/// chained with `60` retry delta, `-1` max retries (ignore the parameter) and a
/// `1200` timeout (20 seconds).
pub const RETRY_DELTA: u32 = 60;
pub const MAX_RETRIES: u32 = 0xFFFF_FFFF;
pub const TIMEOUT: u32 = 1200;

/// An owned `NullModemConnClass`: the flattened base state plus this unit's
/// `PortHandle` and `SendBuf`.
pub struct NullConnection {
    raw: Box<generated::NullModemConnClass>,
}

impl NullConnection {
    /// `NullModemConnClass(int numsend, int numreceive, int maxlen, unsigned
    /// short magicnum)` (`NULLCONN.CPP:55-75`).
    pub fn new(numsend: i32, numreceive: i32, maxlen: i32, magicnum: u16) -> Self {
        let mut raw: Box<generated::NullModemConnClass> = Box::new(unsafe { std::mem::zeroed() });
        let this: *mut generated::NullModemConnClass = &mut *raw;
        unsafe {
            generated::NullModemConnClass::construct(
                this,
                numsend,
                numreceive,
                maxlen,
                magicnum,
                RETRY_DELTA,
                MAX_RETRIES,
                TIMEOUT,
                0,
            );
        }
        Self { raw }
    }

    /// The base constructor's `maxlen + sizeof(CommHeaderType)`.
    pub fn max_packet_len(&self) -> i32 {
        self.raw.MaxPacketLen
    }

    pub fn magic_num(&self) -> u16 {
        self.raw.MagicNum
    }

    /// `Retry_Delta()`; the shipped chain passes `60`.
    pub fn retry_delta(&self) -> u32 {
        self.raw.RetryDelta
    }

    /// `Max_Retries()`; the shipped chain passes `-1`.
    pub fn max_retries(&self) -> u32 {
        self.raw.MaxRetries
    }

    /// `Time_Out()`; the shipped chain passes `1200`.
    pub fn time_out(&self) -> u32 {
        self.raw.Timeout
    }

    /// `Actual_Max_Packet()` (`NULLCONN.H:98-99`).
    pub fn actual_max_packet(&self) -> u32 {
        unsafe {
            generated::NullModemConnClass::Actual_Max_Packet(&*self.raw as *const _ as *mut _)
        }
    }

    pub fn packet_buf_is_allocated(&self) -> bool {
        !self.raw.PacketBuf.is_null()
    }

    pub fn send_buf_is_allocated(&self) -> bool {
        !self.raw.SendBuf.is_null()
    }

    /// `Init(HANDLE)` (`NULLCONN.CPP:117-133`): base `Init`, then store the
    /// port handle.
    pub fn init(&mut self, port_handle: *mut std::ffi::c_void) {
        unsafe { generated::NullModemConnClass::Init(&mut *self.raw as *mut _, port_handle) }
    }

    /// The stored `PortHandle`.
    pub fn port_handle(&self) -> *mut std::ffi::c_void {
        self.raw.PortHandle
    }

    /// `Send(char *, int, void *, int)` (`NULLCONN.CPP:147-152`): the live body
    /// is `return 0;`; the serial write below it is `#if (0)//PG`.
    pub fn send(
        &mut self,
        buf: *mut std::ffi::c_char,
        buflen: i32,
        extrabuf: *mut std::ffi::c_void,
        extralen: i32,
    ) -> i32 {
        unsafe {
            generated::NullModemConnClass::Send(
                &mut *self.raw as *mut _,
                buf,
                buflen,
                extrabuf,
                extralen,
            )
        }
    }

    /// `Compute_CRC(char *, int)` (`NULLCONN.CPP:191-219`): the shipped
    /// rotate-in-the-high-bit accumulation.
    pub fn compute_crc(buf: &[u8]) -> i32 {
        unsafe {
            generated::NullModemConnClass::Compute_CRC(
                buf.as_ptr() as *mut std::ffi::c_char,
                buf.len() as i32,
            )
        }
    }

    /// `Packet_Overhead_Size()` (`NULLCONN.CPP:261-282`): the 6-byte serial
    /// header, 4-byte serial CRC and 8-byte `CommHeaderType`.
    pub fn packet_overhead_size() -> i32 {
        unsafe { generated::NullModemConnClass::Packet_Overhead_Size() }
    }
}

impl Drop for NullConnection {
    fn drop(&mut self) {
        unsafe {
            generated::NullModemConnClass::destructor(&mut *self.raw as *mut _);
        }
    }
}

// --- the C ABI the differential harness uses ------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_new(
    numsend: i32,
    numreceive: i32,
    maxlen: i32,
    magicnum: u16,
) -> *mut NullConnection {
    Box::into_raw(Box::new(NullConnection::new(
        numsend, numreceive, maxlen, magicnum,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_free(conn: *mut NullConnection) {
    if !conn.is_null() {
        drop(Box::from_raw(conn));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_max_packet_len(conn: *mut NullConnection) -> i32 {
    (*conn).max_packet_len()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_magic_num(conn: *mut NullConnection) -> u16 {
    (*conn).magic_num()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_retry_delta(conn: *mut NullConnection) -> u32 {
    (*conn).retry_delta()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_max_retries(conn: *mut NullConnection) -> u32 {
    (*conn).max_retries()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_time_out(conn: *mut NullConnection) -> u32 {
    (*conn).time_out()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_actual_max_packet(conn: *mut NullConnection) -> u32 {
    (*conn).actual_max_packet()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_packet_buf_is_allocated(conn: *mut NullConnection) -> bool {
    (*conn).packet_buf_is_allocated()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_send_buf_is_allocated(conn: *mut NullConnection) -> bool {
    (*conn).send_buf_is_allocated()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_init(
    conn: *mut NullConnection,
    port_handle: *mut std::ffi::c_void,
) {
    (*conn).init(port_handle)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_port(conn: *mut NullConnection) -> usize {
    (*conn).port_handle() as usize
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_send(
    conn: *mut NullConnection,
    buf: *mut std::ffi::c_char,
    buflen: i32,
    extrabuf: *mut std::ffi::c_void,
    extralen: i32,
) -> i32 {
    (*conn).send(buf, buflen, extrabuf, extralen)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_compute_crc(buf: *mut u8, buflen: i32) -> i32 {
    generated::NullModemConnClass::Compute_CRC(buf as *mut std::ffi::c_char, buflen)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_nullconn_packet_overhead_size() -> i32 {
    NullConnection::packet_overhead_size()
}
