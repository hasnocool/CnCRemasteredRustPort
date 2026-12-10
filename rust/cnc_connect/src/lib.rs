//! `ConnectionClass` from `TIBERIANDAWN/CONNECT.CPP` / `CONNECT.H`.
//!
//! This is the shipped packet-connection base: the constructor that sizes the
//! packet staging buffer, the destructor that frees it, the `Service` polling
//! branch, the 60ths-of-a-second clock read, and the command-name table.
//! Measured with `tools/measure_units.py --defines shipped`: the unit is **44
//! own live lines** and reaches `ConnectionClass` (its own class) and
//! `TimerClass` (the clock `Time` reads) -- not the game object model.
//!
//! `CONNECT.CPP` includes `function.h`, the umbrella that pulls in the whole
//! game. The live lines never reach it; `connectstub.h` supplies only the
//! clock, and the module's own `connect.h` declares `ConnectionClass` and
//! `CommHeaderType`.
//!
//! **The width trap is `unsigned long`.** On Win32 it is four bytes, so
//! `CommHeaderType` is `2 + 1 + pad + 4 = 8` bytes, and `MaxPacketLen` is
//! `maxlen + 8`. On this 64-bit host it is eight bytes and the struct is 16,
//! which silently changes every connection's buffer size. `connect.h` and
//! `connect.cpp` pin every shipped `unsigned long` to `uint32_t`, and
//! `tools/prepare_connect.py` compiles a probe that asserts
//! `sizeof(CommHeaderType) == 8`.
//!
//! The two pure virtual queue services are lowered to result slots plus call
//! counters, so `Service` keeps the shipped `&&` short-circuit: a failing send
//! service means `Service_Receive_Queue` is never called.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, CStr};
use std::sync::atomic::{AtomicU32, Ordering};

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
    include!("generated.rs");
}

/// The shipped `PACKET_COUNT` (`CONNECT.H:232-237`).
pub const PACKET_COUNT: i32 = 3;

/// The global `TickCount` the shipped `Time` reads (`WIN32LIB/TIMER.H:143`).
/// The clock is not this unit's storage; this is the harness's input.
static TICK_COUNT: AtomicU32 = AtomicU32::new(0);

/// Set the value `TickCount.Time()` returns, in 60ths of a second.
pub fn set_tick_count(value: u32) {
    TICK_COUNT.store(value, Ordering::Relaxed);
}

pub(crate) fn tick_count_time() -> u32 {
    TICK_COUNT.load(Ordering::Relaxed)
}

/// A packet connection: the shipped `ConnectionClass` state and members.
pub struct Connection {
    raw: generated::ConnectionClass,
}

impl Connection {
    /// `ConnectionClass(int maxlen, unsigned short magicnum, unsigned long
    /// retry_delta, unsigned long max_retries, unsigned long timeout)`
    /// (`CONNECT.CPP:79-125`): `MaxPacketLen` is `maxlen + sizeof(CommHeaderType)`,
    /// the five settings are stored, and the staging buffer is allocated.
    pub fn new(
        maxlen: i32,
        magicnum: u16,
        retry_delta: u32,
        max_retries: u32,
        timeout: u32,
    ) -> Self {
        let mut raw: generated::ConnectionClass = unsafe { std::mem::zeroed() };
        unsafe {
            generated::ConnectionClass::construct(
                &mut raw,
                maxlen,
                magicnum,
                retry_delta,
                max_retries,
                timeout,
            )
        };
        Self { raw }
    }

    /// `Max_Packet_Len`: the sized staging length, header included.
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

    pub fn set_retry_delta(&mut self, delta: u32) {
        self.raw.RetryDelta = delta;
    }

    pub fn set_max_retries(&mut self, retries: u32) {
        self.raw.MaxRetries = retries;
    }

    pub fn set_time_out(&mut self, timeout: u32) {
        self.raw.Timeout = timeout;
    }

    /// Whether the shipped `new char[MaxPacketLen]` succeeded, and its length.
    pub fn packet_buf_len(&self) -> usize {
        if self.raw.PacketBuf.is_null() {
            0
        } else {
            self.raw.MaxPacketLen as usize
        }
    }

    /// `Service()` (`CONNECT.CPP:139-173`): service the send queue, and the
    /// receive queue only if the send queue returned success. The two results
    /// stand in for a derived class's pure virtual overrides.
    pub fn service(&mut self, send_result: i32, recv_result: i32) -> i32 {
        self.raw.Service_Send_Queue_Result = send_result;
        self.raw.Service_Receive_Queue_Result = recv_result;
        self.raw.Service_Send_Queue_Calls = 0;
        self.raw.Service_Receive_Queue_Calls = 0;
        unsafe { generated::ConnectionClass::Service(&mut self.raw) }
    }

    pub fn send_queue_calls(&self) -> u32 {
        self.raw.Service_Send_Queue_Calls
    }

    pub fn receive_queue_calls(&self) -> u32 {
        self.raw.Service_Receive_Queue_Calls
    }

    /// `Time()` (`CONNECT.CPP:193-217`): the shipped clock, in 60ths.
    pub fn time() -> u32 {
        unsafe { generated::ConnectionClass::Time() }
    }

    /// `Command_Name(int command)` (`CONNECT.CPP:232-244`): the shipped table,
    /// or `None` for an out-of-range command.
    pub fn command_name(command: i32) -> Option<&'static CStr> {
        let ptr = unsafe { generated::ConnectionClass::Command_Name(command) };
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { CStr::from_ptr(ptr) })
        }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        unsafe { generated::ConnectionClass::destructor(&mut self.raw) };
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_connect_new(
    maxlen: i32,
    magicnum: u16,
    retry_delta: u32,
    max_retries: u32,
    timeout: u32,
) -> *mut Connection {
    Box::into_raw(Box::new(Connection::new(
        maxlen,
        magicnum,
        retry_delta,
        max_retries,
        timeout,
    )))
}

/// # Safety
/// `conn` must come from `cnc_connect_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_free(conn: *mut Connection) {
    if !conn.is_null() {
        drop(Box::from_raw(conn));
    }
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_max_packet_len(conn: *mut Connection) -> i32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).max_packet_len()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_magic_num(conn: *mut Connection) -> u16 {
    if conn.is_null() {
        return 0;
    }
    (*conn).magic_num()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_retry_delta(conn: *mut Connection) -> u32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).retry_delta()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_max_retries(conn: *mut Connection) -> u32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).max_retries()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_time_out(conn: *mut Connection) -> u32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).time_out()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_set_retry_delta(conn: *mut Connection, delta: u32) {
    if !conn.is_null() {
        (*conn).set_retry_delta(delta);
    }
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_set_max_retries(conn: *mut Connection, retries: u32) {
    if !conn.is_null() {
        (*conn).set_max_retries(retries);
    }
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_set_time_out(conn: *mut Connection, timeout: u32) {
    if !conn.is_null() {
        (*conn).set_time_out(timeout);
    }
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_packet_buf_len(conn: *mut Connection) -> usize {
    if conn.is_null() {
        return 0;
    }
    (*conn).packet_buf_len()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_service(conn: *mut Connection, send: i32, recv: i32) -> i32 {
    if conn.is_null() {
        return -1;
    }
    (*conn).service(send, recv)
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_send_queue_calls(conn: *mut Connection) -> u32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).send_queue_calls()
}

/// # Safety
/// `conn` must be a live pointer from `cnc_connect_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_connect_receive_queue_calls(conn: *mut Connection) -> u32 {
    if conn.is_null() {
        return 0;
    }
    (*conn).receive_queue_calls()
}

#[no_mangle]
pub extern "C" fn cnc_connect_set_tick_count(value: u32) {
    set_tick_count(value);
}

#[no_mangle]
pub extern "C" fn cnc_connect_time() -> u32 {
    Connection::time()
}

#[no_mangle]
pub extern "C" fn cnc_connect_command_name(command: i32) -> *const c_char {
    match Connection::command_name(command) {
        Some(name) => name.as_ptr(),
        None => std::ptr::null(),
    }
}
