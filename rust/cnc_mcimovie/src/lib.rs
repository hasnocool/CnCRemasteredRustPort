//! `MCIMovie` from `REDALERT/MCIMOVIE.CPP`, translated.
//!
//! The MCI movie player: `Open` (device open + `MCI_WHERE` source
//! rect + break-key setup), `Play` (attach window, size destination,
//! play, close), `Pause`, `Close`, and the private
//! `SizeDestination`/`AttachWindow` helpers.
//!
//! The shipped body sits under `#ifdef MCIMPEG`, which the shipped
//! `DEFINES.H:133` leaves commented out (measured 0 own live lines
//! with `--defines shipped`); per the assignment this unit is
//! translated with the guard defined in the stub header (the
//! `cnc_debug_td` `CHEAT_KEYS` precedent), so the shipped body
//! reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mcimovie/mcimoviestub.h`) carries
//! the reached Win32 MCI surface over a scripted recorder: the
//! `MCI_*_PARMS` structs, `mciSendCommand` results per command
//! (open device id, where-rect), `mciGetErrorString`, and the
//! `GetClientRect`/`ClientToScreen` staging `SizeDestination`
//! reads. The stub TU is translated with the unit; this crate
//! mirrors the record accessors. `tools/patch_mcimovie_output.py`
//! widens the fields, stabilises the recorder names, and reroutes
//! the stub's `snprintf` sites to `cnc_sprintf`.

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
    include!("generated.rs");
}

pub use generated::{
    MCIMovie, McimovieStubRecord, tagMCI_BREAK_PARMS, tagMCI_DGV_PUT_PARMS,
    tagMCI_DGV_RECT_PARMS, tagMCI_DGV_WINDOW_PARMS, tagMCI_OPEN_PARMS,
    tagMCI_PLAY_PARMS, tagRECT,
};

use std::ffi::{c_char, c_void, CStr};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MCIMovie` bound to a main window handle.
pub struct Movie {
    raw: *mut MCIMovie,
}

impl Movie {
    pub fn new(main_window: *mut c_void) -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<MCIMovie>()
        }));
        unsafe { MCIMovie::construct(raw, main_window) };
        Self { raw }
    }

    pub fn raw(&self) -> *mut MCIMovie {
        self.raw
    }

    pub fn open(&mut self, name: *const c_char, device: *const c_char) -> bool {
        unsafe { MCIMovie::Open(self.raw, name, device) }
    }

    pub fn play(&mut self, window: *mut c_void) -> bool {
        unsafe { MCIMovie::Play(self.raw, window) }
    }

    pub fn pause(&mut self) -> bool {
        unsafe { MCIMovie::Pause(self.raw) }
    }

    pub fn close(&mut self) -> bool {
        unsafe { MCIMovie::Close(self.raw) }
    }

    pub fn get_width(&self) -> i64 {
        unsafe { MCIMovie::GetWidth(self.raw) }
    }

    pub fn get_height(&self) -> i64 {
        unsafe { MCIMovie::GetHeight(self.raw) }
    }
}

impl Drop for Movie {
    fn drop(&mut self) {
        unsafe {
            // Shipped dtor body (cpp2rust drops it): Close(), then
            // free the duplicated name.
            let _ = MCIMovie::Close(self.raw);
            if !(*self.raw).mName.is_null() {
                libcshim::cnc_free((*self.raw).mName as *mut c_void);
            }
            drop(Box::from_raw(self.raw));
        }
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut McimovieStubRecord {
    init();
    unsafe { generated::CNC_MCIMOVIE_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MCIMOVIE_Record_Reset() }
}

pub fn open_set(result: i32, device_id: u32) {
    unsafe { generated::CNC_MCIMOVIE_Open_Set(result, device_id) }
}

pub fn where_set(result: i32, left: i32, top: i32, right: i32, bottom: i32) {
    unsafe { generated::CNC_MCIMOVIE_Where_Set(result, left, top, right, bottom) }
}

pub fn break_set(result: i32) {
    unsafe { generated::CNC_MCIMOVIE_Break_Set(result) }
}

pub fn play_set(result: i32) {
    unsafe { generated::CNC_MCIMOVIE_Play_Set(result) }
}

pub fn pause_set(result: i32) {
    unsafe { generated::CNC_MCIMOVIE_Pause_Set(result) }
}

pub fn close_set(result: i32) {
    unsafe { generated::CNC_MCIMOVIE_Close_Set(result) }
}

pub fn put_set(result: i32) {
    unsafe { generated::CNC_MCIMOVIE_Put_Set(result) }
}

pub fn window_set(result: i32) {
    unsafe { generated::CNC_MCIMOVIE_Window_Set(result) }
}

pub fn client_rect_set(left: i32, top: i32, right: i32, bottom: i32) {
    unsafe { generated::CNC_MCIMOVIE_ClientRect_Set(left, top, right, bottom) }
}

pub fn screen_offset_set(dx: i32, dy: i32) {
    unsafe { generated::CNC_MCIMOVIE_ScreenOffset_Set(dx, dy) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mcimovie_snapshot`).
pub const SNAPSHOT_LEN: usize = 25;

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

/// The numeric snapshot: movie fields (string pointers hashed, the
/// duplicated name hashed by content), then the recorder counters.
pub fn snapshot_values(m: *const MCIMovie) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !m.is_null() {
            let this = &*m;
            out[0] = this.mMainWindow as i64;
            out[1] = this.mMCIWindow as i64;
            out[2] = this.mName.is_null() as i64;
            out[3] = hash_cstr(this.mName);
            out[4] = this.mDeviceID as i64;
            out[5] = this.mWidth;
            out[6] = this.mHeight;
            out[7] = this.mOpenParm.wDeviceID as i64;
            out[8] = hash_cstr(this.mOpenParm.lpstrDeviceType);
            out[9] = hash_cstr(this.mOpenParm.lpstrElementName);
            out[10] = this.mOpenParm.dwCallback as i64;
            out[11] = this.mPlayParm.dwCallback as i64;
            out[12] = this.mPlayParm.dwFrom as i64;
            out[13] = this.mPlayParm.dwTo as i64;
        }
        out[14] = r.SendCalls as i64;
        out[15] = r.LastDevice as i64;
        out[16] = r.LastCommand as i64;
        out[17] = r.LastFlags as i64;
        out[18] = (r.LastParam != 0) as i64;
        out[19] = r.GetErrorStringCalls as i64;
        out[20] = r.LastErrorCode as i64;
        out[21] = hash_cstr(r.LastErrorText.as_ptr());
        out[22] = r.GetClientRectCalls as i64;
        out[23] = r.ClientToScreenCalls as i64;
        out[24] = r.OpenResult as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_new(main_window: *mut c_void) -> *mut c_void {
    let m = Movie::new(main_window);
    Box::into_raw(Box::new(m)) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut Movie));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_open(
    ptr: *mut c_void,
    name: *const c_char,
    device: *const c_char,
) -> i32 {
    let m = &mut *(ptr as *mut Movie);
    m.open(name, device) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_play(ptr: *mut c_void, window: *mut c_void) -> i32 {
    let m = &mut *(ptr as *mut Movie);
    m.play(window) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_pause(ptr: *mut c_void) -> i32 {
    let m = &mut *(ptr as *mut Movie);
    m.pause() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_close(ptr: *mut c_void) -> i32 {
    let m = &mut *(ptr as *mut Movie);
    m.close() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_get_width(ptr: *mut c_void) -> i64 {
    let m = &*(ptr as *mut Movie);
    m.get_width()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_get_height(ptr: *mut c_void) -> i64 {
    let m = &*(ptr as *mut Movie);
    m.get_height()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_record_get() -> *mut McimovieStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_open_set(result: i32, device_id: u32) {
    open_set(result, device_id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_where_set(
    result: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) {
    where_set(result, left, top, right, bottom)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_break_set(result: i32) {
    break_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_play_set(result: i32) {
    play_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_pause_set(result: i32) {
    pause_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_close_set(result: i32) {
    close_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_put_set(result: i32) {
    put_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_window_set(result: i32) {
    window_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_client_rect_set(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) {
    client_rect_set(left, top, right, bottom)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_screen_offset_set(dx: i32, dy: i32) {
    screen_offset_set(dx, dy)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_snapshot(
    ptr: *mut c_void,
    out: *mut i64,
    len: i32,
) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut Movie)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

/// Field pokes for the harness: 0 mDeviceID, 1 mWidth, 2 mHeight,
/// 3 mMainWindow (pointer value), 4 mMCIWindow (pointer value).
#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_set_field(ptr: *mut c_void, field: i32, value: i64) {
    if ptr.is_null() {
        return;
    }
    let m = &mut *(*(ptr as *mut Movie)).raw;
    match field {
        0 => m.mDeviceID = value as u32,
        1 => m.mWidth = value,
        2 => m.mHeight = value,
        3 => m.mMainWindow = value as *mut c_void,
        4 => m.mMCIWindow = value as *mut c_void,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mcimovie_sizeof() -> i32 {
    std::mem::size_of::<MCIMovie>() as i32
}
