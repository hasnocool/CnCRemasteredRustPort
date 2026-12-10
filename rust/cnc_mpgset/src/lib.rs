//! `MPGSettings` from `REDALERT/MPGSET.CPP`, translated.
//!
//! The MPEG playback settings holder: construction from a device
//! name or from the config INI (`MovieSettings/Device`), `Save`
//! back to the config file, and the modal `Dialog` (OK / Test /
//! Cancel over the device list, with the original selection
//! restored on cancel).
//!
//! The shipped body sits under `#ifdef DVD`, which the shipped
//! `DEFINES.H` defines unconditionally, so this code is live in
//! the shipped build (254 own live lines with the umbrella on);
//! the inner `MCIMPEG` blocks stay off, exactly as shipped, which
//! leaves the file constructor always selecting the default
//! device and the dialog list holding only the DirectX Media
//! entry.
//!
//! **The closure** (`cpp/extracted/mpgset/mpgsetstub.h`) carries
//! the reached surface over a scripted recorder: `INIClass` load
//! result and device value, `FileClass`/`RawFileClass` name
//! capture, gadget/list classes with a scripted `Input()` queue,
//! and the dialog backdrop/theme/mouse recorders. The stub TU is
//! translated with the unit; this crate mirrors the record
//! accessors. `tools/patch_mpgset_output.py` flattens the class
//! chains, stabilises the recorder names, and reroutes the
//! stub's `snprintf` sites to `cnc_sprintf`.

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
    AllSurfacesClass, FileClass, GadgetClass, INIClass, ListClass, MPGSettings, MpgsetStubRecord,
    PaletteClass, RawFileClass, TextButtonClass, ThemeClass,
};

use std::ffi::{c_char, c_void, CStr};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MPGSettings` (device name duplicated, freed on drop).
pub struct Settings {
    raw: *mut MPGSettings,
}

impl Settings {
    pub fn new(device_name: *const c_char) -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MPGSettings>() }));
        unsafe { MPGSettings::construct_1(raw, device_name) };
        Self { raw }
    }

    pub fn from_file(file: *mut FileClass) -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MPGSettings>() }));
        unsafe { MPGSettings::construct_2(raw, file) };
        Self { raw }
    }

    pub fn raw(&self) -> *mut MPGSettings {
        self.raw
    }

    pub fn set_device_name(&mut self, name: *const c_char) {
        unsafe { MPGSettings::SetDeviceName(self.raw, name) }
    }

    pub fn get_device_name(&self) -> *const c_char {
        unsafe { MPGSettings::GetDeviceName(self.raw) }
    }

    pub fn save(&mut self, file: *mut FileClass) -> bool {
        unsafe { MPGSettings::Save(self.raw, file) }
    }

    pub fn dialog(&mut self) {
        unsafe { MPGSettings::Dialog(self.raw) }
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        unsafe {
            // Shipped dtor body (cpp2rust drops it): free the name.
            if !(*self.raw).mDeviceName.is_null() {
                libcshim::cnc_free((*self.raw).mDeviceName as *mut c_void);
            }
            drop(Box::from_raw(self.raw));
        }
    }
}

pub fn new_file(name: *const c_char) -> *mut FileClass {
    init();
    let f = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<FileClass>() }));
    unsafe { FileClass::construct_1(f, name) };
    f
}

pub fn destroy_file(ptr: *mut FileClass) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MpgsetStubRecord {
    init();
    unsafe { generated::CNC_MPGSET_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MPGSET_Record_Reset() }
}

pub fn ini_load_set(result: i32) {
    unsafe { generated::CNC_MPGSET_IniLoad_Set(result) }
}

pub fn ini_device_set(value: *const c_char) {
    unsafe { generated::CNC_MPGSET_IniDevice_Set(value) }
}

pub fn input_set(index: i32, keynum: i32) {
    unsafe { generated::CNC_MPGSET_Input_Set(index, keynum) }
}

pub fn input_clear() {
    unsafe { generated::CNC_MPGSET_Input_Clear() }
}

pub fn surfaces_set(value: i32) {
    unsafe { generated::CNC_MPGSET_Surfaces_Set(value) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mpgset_snapshot`).
pub const SNAPSHOT_LEN: usize = 48;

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

/// The numeric snapshot: device-name state, then the recorder
/// counters and last-call arguments (strings hashed).
pub fn snapshot_values(s: *const MPGSettings) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !s.is_null() {
            out[0] = (*s).mDeviceName.is_null() as i64;
            out[1] = hash_cstr((*s).mDeviceName);
        }
        out[2] = r.IniLoadResult as i64;
        out[3] = r.IniGetStringCalls as i64;
        out[4] = hash_cstr(r.LastGetSection.as_ptr());
        out[5] = hash_cstr(r.LastGetKey.as_ptr());
        out[6] = r.IniPutStringCalls as i64;
        out[7] = hash_cstr(r.LastPutSection.as_ptr());
        out[8] = hash_cstr(r.LastPutKey.as_ptr());
        out[9] = hash_cstr(r.LastPutValue.as_ptr());
        out[10] = r.IniSaveCalls as i64;
        out[11] = r.LoadTitleCalls as i64;
        out[12] = r.DialogBoxCalls as i64;
        out[13] = r.LastBoxX as i64;
        out[14] = r.LastBoxY as i64;
        out[15] = r.LastBoxW as i64;
        out[16] = r.LastBoxH as i64;
        out[17] = r.DrawCaptionCalls as i64;
        out[18] = hash_cstr(r.LastCaption.as_ptr());
        out[19] = r.FancyCalls as i64;
        out[20] = r.LastFancyText as i64;
        out[21] = r.LastFancyX as i64;
        out[22] = r.LastFancyY as i64;
        out[23] = r.LastFancyFore as i64;
        out[24] = r.LastFancyBack as i64;
        out[25] = r.LastFancyFlags as i64;
        out[26] = r.HideMouseCalls as i64;
        out[27] = r.ShowMouseCalls as i64;
        out[28] = r.KeyboardClearCalls as i64;
        out[29] = r.SetLogicPageCalls as i64;
        out[30] = r.MFCDCalls as i64;
        out[31] = hash_cstr(r.LastMFCDName.as_ptr());
        out[32] = r.CallBackCalls as i64;
        out[33] = r.ThemeFadeCalls as i64;
        out[34] = r.QueueSongCalls as i64;
        out[35] = r.LastSong as i64;
        out[36] = r.VisibleClearCalls as i64;
        out[37] = r.PaletteSetCalls as i64;
        out[38] = r.InputCalls as i64;
        out[39] = r.InputPos as i64;
        out[40] = r.RawFileCtorCalls as i64;
        out[41] = hash_cstr(r.LastRawFileName.as_ptr());
        out[42] = r.TextButtonCtorCalls as i64;
        out[43] = r.ListCtorCalls as i64;
        out[44] = r.AddTailCalls as i64;
        out[45] = r.AddItemCalls as i64;
        out[46] = hash_cstr(r.LastItem.as_ptr());
        out[47] = (*generated::AllSurfaces_9_get()).SurfacesRestored as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_new(name: *const c_char) -> *mut c_void {
    Box::into_raw(Box::new(Settings::new(name))) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_new_from_file(file: *mut FileClass) -> *mut c_void {
    Box::into_raw(Box::new(Settings::from_file(file))) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut Settings));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_set_device_name(ptr: *mut c_void, name: *const c_char) {
    (*(ptr as *mut Settings)).set_device_name(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_get_device_name(ptr: *mut c_void) -> *const c_char {
    (*(ptr as *mut Settings)).get_device_name()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_save(ptr: *mut c_void, file: *mut FileClass) -> i32 {
    (*(ptr as *mut Settings)).save(file) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_dialog(ptr: *mut c_void) {
    (*(ptr as *mut Settings)).dialog()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_new_file(name: *const c_char) -> *mut FileClass {
    new_file(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_destroy_file(ptr: *mut FileClass) {
    destroy_file(ptr)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_record_get() -> *mut MpgsetStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_ini_load_set(result: i32) {
    ini_load_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_ini_device_set(value: *const c_char) {
    ini_device_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_input_set(index: i32, keynum: i32) {
    input_set(index, keynum)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_input_clear() {
    input_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_surfaces_set(value: i32) {
    surfaces_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_snapshot(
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
        (*(ptr as *mut Settings)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_sizeof() -> i32 {
    std::mem::size_of::<MPGSettings>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mpgset_unused(_p: *mut c_void) {}
