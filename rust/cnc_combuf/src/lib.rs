//! `CommBufferClass` from `REDALERT/COMBUF.CPP`, translated.
//!
//! The send/receive queues, response-time statistics and mono debug
//! printers, over the `combufstub.h` closure (mono recorders and
//! `ConnectionClass::Command_Name`). The shipped virtual destructor is
//! de-virtualised in the extraction; `tools/patch_combuf_output.py`
//! restores the destructor, the variadic `Mono_Printf` formatter and
//! the field visibility the ABI snapshot needs.
//!
//! Shipped facts pinned in `tests/parity.rs` and
//! `cpp/harness/combuf_diff.cpp`: queue slot reuse scans from entry 0,
//! `UnQueue_*` shifts the index array down, the response-time mean
//! switches to the 256-sample running form at `NumDelay == 256`, and
//! `Mono_Debug_Print` delegates to `Mono_Debug_Print2` when
//! `MaxSend <= 16`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void, CStr};
use std::sync::Mutex;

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
pub mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{CommBufferClass, ReceiveQueueType, SendQueueType};

// ---------------------------------------------------------------- mono log

static MONO_LOG: Mutex<String> = Mutex::new(String::new());

fn mono_push(text: &str) {
    MONO_LOG.lock().unwrap().push_str(text);
}

/// Clear the mono recorder (both the C++ stub TU and the generated
/// printers append here).
pub fn mono_log_reset() {
    MONO_LOG.lock().unwrap().clear();
}

/// The recorded mono output (`<CLR>`, `<CUR x y>` and formatted text).
pub fn mono_log() -> String {
    MONO_LOG.lock().unwrap().clone()
}

#[no_mangle]
pub extern "C" fn cnc_combuf_mono_clear() {
    mono_push("<CLR>\n");
}

#[no_mangle]
pub extern "C" fn cnc_combuf_mono_set_cursor(x: i32, y: i32) {
    mono_push(&format!("<CUR {} {}>\n", x, y));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_mono_printf_text(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    let s = CStr::from_ptr(text).to_string_lossy();
    mono_push(&s);
    s.len() as i32
}

#[no_mangle]
pub extern "C" fn cnc_combuf_mono_log_reset() {
    mono_log_reset();
}

/// Copy the mono log into `out` (NUL-terminated when there is room);
/// returns the log length in bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_mono_log_copy(out: *mut c_char, cap: i32) -> i32 {
    let log = mono_log();
    let bytes = log.as_bytes();
    if !out.is_null() && cap > 0 {
        let n = std::cmp::min(bytes.len(), (cap - 1) as usize);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out as *mut u8, n);
        *out.add(n) = 0;
    }
    bytes.len() as i32
}

/// `ConnectionClass::Command_Name` buffer (`combufstub.cpp` spelling).
pub(crate) fn combuf_command_name(command: i32) -> *mut c_char {
    static NAME: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let mut buf = NAME.lock().unwrap();
    *buf = format!("C{}\0", command).into_bytes();
    buf.as_mut_ptr() as *mut c_char
}

// ---------------------------------------------------------------- safe API

/// One `CommBufferClass`.
pub struct CommBuffer {
    raw: *mut CommBufferClass,
}

impl CommBuffer {
    /// `CommBufferClass(numsend, numreceive, maxlen, extralen)`.
    pub fn new(numsend: i32, numreceive: i32, maxlen: i32, extralen: i32) -> Self {
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<CommBufferClass>() }));
        unsafe { CommBufferClass::construct(raw, numsend, numreceive, maxlen, extralen) };
        Self { raw }
    }

    pub fn raw(&self) -> *mut CommBufferClass {
        self.raw
    }

    pub fn init(&mut self) {
        unsafe { CommBufferClass::Init(self.raw) };
    }

    pub fn init_send_queue(&mut self) {
        unsafe { CommBufferClass::Init_Send_Queue(self.raw) };
    }

    pub fn queue_send(&mut self, buf: &[u8], extra: Option<&[u8]>) -> i32 {
        let (extra_buf, extra_len) = match extra {
            Some(e) => (e.as_ptr() as *mut c_void, e.len() as i32),
            None => (std::ptr::null_mut(), 0),
        };
        unsafe {
            CommBufferClass::Queue_Send(
                self.raw,
                buf.as_ptr() as *mut c_void,
                buf.len() as i32,
                extra_buf,
                extra_len,
            )
        }
    }

    pub fn unqueue_send(
        &mut self,
        index: i32,
        buf: &mut [u8],
        extra: Option<&mut [u8]>,
    ) -> (i32, i32, i32) {
        let mut buflen: i32 = 0;
        let mut extralen: i32 = 0;
        let (extra_buf, extra_len_ptr) = match extra {
            Some(e) => (e.as_mut_ptr() as *mut c_void, &mut extralen as *mut i32),
            None => (std::ptr::null_mut(), std::ptr::null_mut()),
        };
        let rc = unsafe {
            CommBufferClass::UnQueue_Send(
                self.raw,
                buf.as_mut_ptr() as *mut c_void,
                &mut buflen,
                index,
                extra_buf,
                extra_len_ptr,
            )
        };
        (rc, buflen, extralen)
    }

    pub fn queue_receive(&mut self, buf: &[u8], extra: Option<&[u8]>) -> i32 {
        let (extra_buf, extra_len) = match extra {
            Some(e) => (e.as_ptr() as *mut c_void, e.len() as i32),
            None => (std::ptr::null_mut(), 0),
        };
        unsafe {
            CommBufferClass::Queue_Receive(
                self.raw,
                buf.as_ptr() as *mut c_void,
                buf.len() as i32,
                extra_buf,
                extra_len,
            )
        }
    }

    pub fn unqueue_receive(
        &mut self,
        index: i32,
        buf: &mut [u8],
        extra: Option<&mut [u8]>,
    ) -> (i32, i32, i32) {
        let mut buflen: i32 = 0;
        let mut extralen: i32 = 0;
        let (extra_buf, extra_len_ptr) = match extra {
            Some(e) => (e.as_mut_ptr() as *mut c_void, &mut extralen as *mut i32),
            None => (std::ptr::null_mut(), std::ptr::null_mut()),
        };
        let rc = unsafe {
            CommBufferClass::UnQueue_Receive(
                self.raw,
                buf.as_mut_ptr() as *mut c_void,
                &mut buflen,
                index,
                extra_buf,
                extra_len_ptr,
            )
        };
        (rc, buflen, extralen)
    }

    pub fn num_send(&self) -> i32 {
        unsafe { CommBufferClass::Num_Send(self.raw) }
    }
    pub fn max_send(&self) -> i32 {
        unsafe { CommBufferClass::Max_Send(self.raw) }
    }
    pub fn send_total(&self) -> u64 {
        unsafe { CommBufferClass::Send_Total(self.raw) }
    }
    pub fn num_receive(&self) -> i32 {
        unsafe { CommBufferClass::Num_Receive(self.raw) }
    }
    pub fn max_receive(&self) -> i32 {
        unsafe { CommBufferClass::Max_Receive(self.raw) }
    }
    pub fn receive_total(&self) -> u64 {
        unsafe { CommBufferClass::Receive_Total(self.raw) }
    }

    pub fn add_delay(&mut self, delay: u64) {
        unsafe { CommBufferClass::Add_Delay(self.raw, delay) };
    }
    pub fn avg_response_time(&self) -> u64 {
        unsafe { CommBufferClass::Avg_Response_Time(self.raw) }
    }
    pub fn max_response_time(&self) -> u64 {
        unsafe { CommBufferClass::Max_Response_Time(self.raw) }
    }
    pub fn reset_response_time(&mut self) {
        unsafe { CommBufferClass::Reset_Response_Time(self.raw) };
    }

    pub fn configure_debug(
        &mut self,
        offset: i32,
        size: i32,
        names: *mut *mut c_char,
        start: i32,
        count: i32,
    ) {
        unsafe { CommBufferClass::Configure_Debug(self.raw, offset, size, names, start, count) };
    }

    pub fn mono_debug_print(&mut self, refresh: i32) {
        unsafe { CommBufferClass::Mono_Debug_Print(self.raw, refresh) };
    }
    pub fn mono_debug_print2(&mut self, refresh: i32) {
        unsafe { CommBufferClass::Mono_Debug_Print2(self.raw, refresh) };
    }
}

impl Drop for CommBuffer {
    fn drop(&mut self) {
        unsafe {
            CommBufferClass::destroy(self.raw);
            drop(Box::from_raw(self.raw));
        }
    }
}

// ---------------------------------------------------------------- C ABI

#[no_mangle]
pub extern "C" fn cnc_combuf_new(
    numsend: i32,
    numreceive: i32,
    maxlen: i32,
    extralen: i32,
) -> *mut c_void {
    // Ownership passes to the caller; cnc_combuf_destroy releases it.
    let wrapped =
        std::mem::ManuallyDrop::new(CommBuffer::new(numsend, numreceive, maxlen, extralen));
    wrapped.raw as *mut c_void
}

#[no_mangle]
pub extern "C" fn cnc_combuf_destroy(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let raw = ptr as *mut CommBufferClass;
    unsafe {
        CommBufferClass::destroy(raw);
        drop(Box::from_raw(raw));
    }
}

#[no_mangle]
pub extern "C" fn cnc_combuf_init(ptr: *mut c_void) {
    if !ptr.is_null() {
        unsafe { CommBufferClass::Init(ptr as *mut CommBufferClass) };
    }
}

#[no_mangle]
pub extern "C" fn cnc_combuf_init_send_queue(ptr: *mut c_void) {
    if !ptr.is_null() {
        unsafe { CommBufferClass::Init_Send_Queue(ptr as *mut CommBufferClass) };
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_queue_send(
    ptr: *mut c_void,
    buf: *mut c_void,
    buflen: i32,
    extrabuf: *mut c_void,
    extralen: i32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    CommBufferClass::Queue_Send(ptr as *mut CommBufferClass, buf, buflen, extrabuf, extralen)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_unqueue_send(
    ptr: *mut c_void,
    buf: *mut c_void,
    buflen: *mut i32,
    index: i32,
    extrabuf: *mut c_void,
    extralen: *mut i32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    CommBufferClass::UnQueue_Send(
        ptr as *mut CommBufferClass,
        buf,
        buflen,
        index,
        extrabuf,
        extralen,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_queue_receive(
    ptr: *mut c_void,
    buf: *mut c_void,
    buflen: i32,
    extrabuf: *mut c_void,
    extralen: i32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    CommBufferClass::Queue_Receive(ptr as *mut CommBufferClass, buf, buflen, extrabuf, extralen)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_unqueue_receive(
    ptr: *mut c_void,
    buf: *mut c_void,
    buflen: *mut i32,
    index: i32,
    extrabuf: *mut c_void,
    extralen: *mut i32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    CommBufferClass::UnQueue_Receive(
        ptr as *mut CommBufferClass,
        buf,
        buflen,
        index,
        extrabuf,
        extralen,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_get_send(ptr: *mut c_void, index: i32) -> *mut c_void {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    CommBufferClass::Get_Send(ptr as *mut CommBufferClass, index) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_get_receive(ptr: *mut c_void, index: i32) -> *mut c_void {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    CommBufferClass::Get_Receive(ptr as *mut CommBufferClass, index) as *mut c_void
}

#[no_mangle]
pub extern "C" fn cnc_combuf_add_delay(ptr: *mut c_void, delay: u64) {
    if !ptr.is_null() {
        unsafe { CommBufferClass::Add_Delay(ptr as *mut CommBufferClass, delay) };
    }
}

#[no_mangle]
pub extern "C" fn cnc_combuf_avg_response_time(ptr: *mut c_void) -> u64 {
    if ptr.is_null() {
        return 0;
    }
    unsafe { CommBufferClass::Avg_Response_Time(ptr as *mut CommBufferClass) }
}

#[no_mangle]
pub extern "C" fn cnc_combuf_max_response_time(ptr: *mut c_void) -> u64 {
    if ptr.is_null() {
        return 0;
    }
    unsafe { CommBufferClass::Max_Response_Time(ptr as *mut CommBufferClass) }
}

#[no_mangle]
pub extern "C" fn cnc_combuf_reset_response_time(ptr: *mut c_void) {
    if !ptr.is_null() {
        unsafe { CommBufferClass::Reset_Response_Time(ptr as *mut CommBufferClass) };
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_configure_debug(
    ptr: *mut c_void,
    offset: i32,
    size: i32,
    names: *mut *mut c_char,
    start: i32,
    count: i32,
) {
    if !ptr.is_null() {
        CommBufferClass::Configure_Debug(
            ptr as *mut CommBufferClass,
            offset,
            size,
            names,
            start,
            count,
        );
    }
}

#[no_mangle]
pub extern "C" fn cnc_combuf_mono_debug_print(ptr: *mut c_void, refresh: i32) {
    if !ptr.is_null() {
        unsafe { CommBufferClass::Mono_Debug_Print(ptr as *mut CommBufferClass, refresh) };
    }
}

#[no_mangle]
pub extern "C" fn cnc_combuf_mono_debug_print2(ptr: *mut c_void, refresh: i32) {
    if !ptr.is_null() {
        unsafe { CommBufferClass::Mono_Debug_Print2(ptr as *mut CommBufferClass, refresh) };
    }
}

/// Snapshot layout (i64 cells): 16 header cells (MaxSend, MaxReceive,
/// MaxPacketSize, MaxExtraSize, DelaySum, NumDelay, MeanDelay,
/// MaxDelay, SendCount, SendTotal, ReceiveCount, ReceiveTotal,
/// DebugOffset, DebugSize, DebugNameStart, DebugNameCount), then
/// SendIndex[MaxSend], ReceiveIndex[MaxReceive], then per send entry
/// (IsActive, IsACK, FirstTime, LastTime, SendCount, BufLen, ExtraLen),
/// then per receive entry (IsActive, IsRead, IsACK, BufLen, ExtraLen).
/// Returns the needed cell count; writes at most `len` cells.
#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let this = ptr as *const CommBufferClass;
    let header: [i64; 16] = [
        (*this).MaxSend as i64,
        (*this).MaxReceive as i64,
        (*this).MaxPacketSize as i64,
        (*this).MaxExtraSize as i64,
        (*this).DelaySum as i64,
        (*this).NumDelay as i64,
        (*this).MeanDelay as i64,
        (*this).MaxDelay as i64,
        (*this).SendCount as i64,
        (*this).SendTotal as i64,
        (*this).ReceiveCount as i64,
        (*this).ReceiveTotal as i64,
        (*this).DebugOffset as i64,
        (*this).DebugSize as i64,
        (*this).DebugNameStart as i64,
        (*this).DebugNameCount as i64,
    ];
    let mut cells: Vec<i64> = Vec::new();
    cells.extend_from_slice(&header);
    for i in 0..(*this).MaxSend.max(0) {
        cells.push(*(*this).SendIndex.offset(i as isize) as i64);
    }
    for i in 0..(*this).MaxReceive.max(0) {
        cells.push(*(*this).ReceiveIndex.offset(i as isize) as i64);
    }
    for i in 0..(*this).MaxSend.max(0) {
        let q = &*(*this).SendQueue.offset(i as isize);
        cells.extend_from_slice(&[
            q.IsActive as i64,
            q.IsACK as i64,
            q.FirstTime as i64,
            q.LastTime as i64,
            q.SendCount as i64,
            q.BufLen as i64,
            q.ExtraLen as i64,
        ]);
    }
    for i in 0..(*this).MaxReceive.max(0) {
        let q = &*(*this).ReceiveQueue.offset(i as isize);
        cells.extend_from_slice(&[
            q.IsActive as i64,
            q.IsRead as i64,
            q.IsACK as i64,
            q.BufLen as i64,
            q.ExtraLen as i64,
        ]);
    }
    let needed = cells.len() as i32;
    if !out.is_null() && len > 0 {
        let n = std::cmp::min(cells.len(), len as usize);
        std::ptr::copy_nonoverlapping(cells.as_ptr(), out, n);
    }
    needed
}

/// Copy a send entry's buffer bytes; returns BufLen (or -1 for a bad
/// slot / inactive entry mirror: entry index into SendQueue directly).
#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_send_buffer(
    ptr: *mut c_void,
    slot: i32,
    out: *mut c_char,
    cap: i32,
) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let this = ptr as *const CommBufferClass;
    if slot < 0 || slot >= (*this).MaxSend {
        return -1;
    }
    let q = &*(*this).SendQueue.offset(slot as isize);
    if !out.is_null() && cap > 0 && !q.Buffer.is_null() {
        let n = std::cmp::min(q.BufLen.max(0) as usize, cap as usize);
        std::ptr::copy_nonoverlapping(q.Buffer as *const u8, out as *mut u8, n);
    }
    q.BufLen
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_send_extra(
    ptr: *mut c_void,
    slot: i32,
    out: *mut c_char,
    cap: i32,
) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let this = ptr as *const CommBufferClass;
    if slot < 0 || slot >= (*this).MaxSend {
        return -1;
    }
    let q = &*(*this).SendQueue.offset(slot as isize);
    if !out.is_null() && cap > 0 && !q.ExtraBuffer.is_null() {
        let n = std::cmp::min(q.ExtraLen.max(0) as usize, cap as usize);
        std::ptr::copy_nonoverlapping(q.ExtraBuffer as *const u8, out as *mut u8, n);
    }
    q.ExtraLen
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_receive_buffer(
    ptr: *mut c_void,
    slot: i32,
    out: *mut c_char,
    cap: i32,
) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let this = ptr as *const CommBufferClass;
    if slot < 0 || slot >= (*this).MaxReceive {
        return -1;
    }
    let q = &*(*this).ReceiveQueue.offset(slot as isize);
    if !out.is_null() && cap > 0 && !q.Buffer.is_null() {
        let n = std::cmp::min(q.BufLen.max(0) as usize, cap as usize);
        std::ptr::copy_nonoverlapping(q.Buffer as *const u8, out as *mut u8, n);
    }
    q.BufLen
}

#[no_mangle]
pub unsafe extern "C" fn cnc_combuf_receive_extra(
    ptr: *mut c_void,
    slot: i32,
    out: *mut c_char,
    cap: i32,
) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let this = ptr as *const CommBufferClass;
    if slot < 0 || slot >= (*this).MaxReceive {
        return -1;
    }
    let q = &*(*this).ReceiveQueue.offset(slot as isize);
    if !out.is_null() && cap > 0 && !q.ExtraBuffer.is_null() {
        let n = std::cmp::min(q.ExtraLen.max(0) as usize, cap as usize);
        std::ptr::copy_nonoverlapping(q.ExtraBuffer as *const u8, out as *mut u8, n);
    }
    q.ExtraLen
}
