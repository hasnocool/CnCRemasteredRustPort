//! `MCI` from `REDALERT/MCI.CPP`, translated.
//!
//! The MCI device helpers: `GetDeviceCount`/`GetDeviceName`
//! (`MCI_SYSINFO`), `GetProductName` (`MCI_INFO`), `OpenDevice` /
//! `CloseDevice`, `GetCapability` (`MCI_GETDEVCAPS`),
//! `GetDeviceDescription` (open, probe caps, close),
//! `GetDeviceTypeName` (static id-to-name table), and
//! `EnumerateDevices` (count, then per-device description through
//! the caller's callback).
//!
//! The shipped body sits under `#ifdef MCIMPEG`, which the shipped
//! `DEFINES.H:133` leaves commented out (measured 0 own live lines
//! with `--defines shipped`); per the assignment this unit is
//! translated with the guard defined in the stub header (the
//! `cnc_mcimovie` precedent), so the shipped body reaches the
//! translator verbatim.
//!
//! **The closure** (`cpp/extracted/mci/mcistub.h`) carries the
//! reached Win32 MCI surface over a scripted recorder: the
//! `MCI_*_PARMS` structs, per-command `mciSendCommand` results
//! (sysinfo count/names, product name, open device id, capability
//! values). The stub TU is translated with the unit; this crate
//! mirrors the record accessors. `tools/patch_mci_output.py`
//! stabilises the recorder names and reroutes the stub's
//! `snprintf` sites to `cnc_sprintf`.
//!
//! Win32 width pin: MCI.H `unsigned long` type/capItem/result,
//! `dwReturn`, the MCI_*_PARMS DWORD fields (dwCallback/dwItem/
//! dwRetSize/dwNumber), mciSendCommand's dwFlags/MCIERROR, and the
//! recorder mirrors are 32-bit; prepare_mci.py / mcistub.h pin them
//! to `uint32_t`. DWORD_PTR pointer fields stay host-width.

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
    _MCIDevice, tagMCI_GENERIC_PARMS, tagMCI_GETDEVCAPS_PARMS, tagMCI_INFO_PARMS,
    tagMCI_OPEN_PARMS, tagMCI_SYSINFO_PARMS, McistubRecord, MCI,
};

/// Shipped typedef name for the device-capabilities struct.
pub type MCIDevice = _MCIDevice;

use std::ffi::{c_char, c_void, CStr};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MCI` helper object (stateless in the shipped header).
pub struct Mci {
    raw: *mut MCI,
}

impl Mci {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MCI>() }));
        Self { raw }
    }

    pub fn raw(&self) -> *mut MCI {
        self.raw
    }

    pub fn get_device_count(&mut self) -> u32 {
        unsafe { MCI::GetDeviceCount(self.raw) }
    }

    pub fn get_device_name(&mut self, item: u32, buffer: *mut c_char) -> bool {
        unsafe { MCI::GetDeviceName(self.raw, item, buffer) }
    }

    pub fn get_product_name(&mut self, id: u32, buffer: *mut c_char) -> bool {
        unsafe { MCI::GetProductName(self.raw, id, buffer) }
    }

    pub fn open_device(&mut self, name: *const c_char) -> u32 {
        unsafe { MCI::OpenDevice(self.raw, name) }
    }

    pub fn close_device(&mut self, id: u32) {
        unsafe { MCI::CloseDevice(self.raw, id) }
    }

    pub fn get_device_description(&mut self, name: *const c_char, caps: *mut MCIDevice) -> bool {
        unsafe { MCI::GetDeviceDescription(self.raw, name, caps) }
    }

    pub fn get_capability(&mut self, id: u32, item: u32, result: *mut u32) -> bool {
        unsafe { MCI::GetCapability(self.raw, id, item, result) }
    }

    pub fn get_device_type_name(&mut self, ty: u32) -> *const c_char {
        unsafe { MCI::GetDeviceTypeName(self.raw, ty) }
    }

    pub fn enumerate_devices(
        &mut self,
        callback: Option<unsafe fn(*mut MCIDevice, *mut c_void) -> bool>,
        context: *mut c_void,
    ) -> bool {
        unsafe { MCI::EnumerateDevices(self.raw, callback, context) }
    }
}

impl Drop for Mci {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut McistubRecord {
    init();
    unsafe { generated::CNC_MCI_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MCI_Record_Reset() }
}

pub fn sysinfo_set(result: i32, count: u32) {
    unsafe { generated::CNC_MCI_Sysinfo_Set(result, count) }
}

pub fn info_set(result: i32, product: *const c_char) {
    unsafe { generated::CNC_MCI_Info_Set(result, product) }
}

pub fn open_set(result: i32, device_id: u32) {
    unsafe { generated::CNC_MCI_Open_Set(result, device_id) }
}

pub fn close_set(result: i32) {
    unsafe { generated::CNC_MCI_Close_Set(result) }
}

pub fn caps_set(result: i32, item: u32, value: u32) {
    unsafe { generated::CNC_MCI_Caps_Set(result, item, value) }
}

pub fn device_name_set(index1based: i32, name: *const c_char) {
    unsafe { generated::CNC_MCI_DeviceName_Set(index1based, name) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mci_snapshot`).
pub const SNAPSHOT_LEN: usize = 28;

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

/// The numeric snapshot: recorder counters, capability values, then
/// hashes of the scripted device names.
pub fn snapshot_values() -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        out[0] = r.SendCalls as i64;
        out[1] = r.LastDevice as i64;
        out[2] = r.LastCommand as i64;
        out[3] = r.LastFlags as i64;
        out[4] = (r.LastParam != 0) as i64;
        out[5] = r.SysinfoResult as i64;
        out[6] = r.SysinfoCount as i64;
        out[7] = r.SysinfoNumber as i64;
        out[8] = r.SysinfoRetSize as i64;
        out[9] = r.InfoResult as i64;
        out[10] = hash_cstr(r.ProductName.as_ptr());
        out[11] = r.OpenResult as i64;
        out[12] = r.OpenDeviceID as i64;
        out[13] = r.CloseResult as i64;
        out[14] = r.CapsResult as i64;
        out[15] = r.CapsCalls as i64;
        for i in 0..9 {
            out[16 + i] = r.CapsValues[1 + i] as i64;
        }
        out[25] = hash_cstr(r.DeviceNames[0].as_ptr());
        out[26] = hash_cstr(r.DeviceNames[1].as_ptr());
        out[27] = hash_cstr(r.DeviceNames[2].as_ptr());
        out
    }
}

/// Snapshot of one device-capabilities struct (name/description
/// hashed by content, then type and the eight capability flags).
pub const DEVICE_SNAPSHOT_LEN: usize = 11;

pub fn device_snapshot_values(d: *const MCIDevice) -> [i64; DEVICE_SNAPSHOT_LEN] {
    let mut out = [0i64; DEVICE_SNAPSHOT_LEN];
    if d.is_null() {
        return out;
    }
    unsafe {
        let d = &*d;
        out[0] = hash_cstr(d.name.as_ptr());
        out[1] = hash_cstr(d.description.as_ptr());
        out[2] = d.type_ as i64;
        out[3] = d.canEject as i64;
        out[4] = d.canPlay as i64;
        out[5] = d.canRecord as i64;
        out[6] = d.canSave as i64;
        out[7] = d.usesDevElem as i64;
        out[8] = d.hasAudio as i64;
        out[9] = d.hasVideo as i64;
        out[10] = d.reqElemFile as i64;
    }
    out
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_new() -> *mut c_void {
    Box::into_raw(Box::new(Mci::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut Mci));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_get_device_count(ptr: *mut c_void) -> u32 {
    (*(ptr as *mut Mci)).get_device_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_get_device_name(
    ptr: *mut c_void,
    item: u32,
    buffer: *mut c_char,
) -> i32 {
    (*(ptr as *mut Mci)).get_device_name(item, buffer) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_get_product_name(
    ptr: *mut c_void,
    id: u32,
    buffer: *mut c_char,
) -> i32 {
    (*(ptr as *mut Mci)).get_product_name(id, buffer) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_open_device(ptr: *mut c_void, name: *const c_char) -> u32 {
    (*(ptr as *mut Mci)).open_device(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_close_device(ptr: *mut c_void, id: u32) {
    (*(ptr as *mut Mci)).close_device(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_new_device() -> *mut MCIDevice {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MCIDevice>() }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_destroy_device(ptr: *mut MCIDevice) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_get_device_description(
    ptr: *mut c_void,
    name: *const c_char,
    caps: *mut MCIDevice,
) -> i32 {
    (*(ptr as *mut Mci)).get_device_description(name, caps) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_get_capability(
    ptr: *mut c_void,
    id: u32,
    item: u32,
    result: *mut u32,
) -> i32 {
    (*(ptr as *mut Mci)).get_capability(id, item, result) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_get_device_type_name(ptr: *mut c_void, ty: u32) -> *const c_char {
    (*(ptr as *mut Mci)).get_device_type_name(ty)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_enumerate_devices(
    ptr: *mut c_void,
    callback: *mut c_void,
    context: *mut c_void,
) -> i32 {
    let cb: Option<unsafe fn(*mut MCIDevice, *mut c_void) -> bool> = std::mem::transmute(callback);
    (*(ptr as *mut Mci)).enumerate_devices(cb, context) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_record_get() -> *mut McistubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_sysinfo_set(result: i32, count: u32) {
    sysinfo_set(result, count)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_info_set(result: i32, product: *const c_char) {
    info_set(result, product)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_open_set(result: i32, device_id: u32) {
    open_set(result, device_id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_close_set(result: i32) {
    close_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_caps_set(result: i32, item: u32, value: u32) {
    caps_set(result, item, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_device_name_set(index1based: i32, name: *const c_char) {
    device_name_set(index1based, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_snapshot(out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let values = snapshot_values();
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_device_snapshot(
    ptr: *mut MCIDevice,
    out: *mut i64,
    len: i32,
) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let values = device_snapshot_values(ptr);
    let n = (len as usize).min(DEVICE_SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mci_sizeof() -> i32 {
    std::mem::size_of::<MCIDevice>() as i32
}
