//! `CDFileClass` -- `REDALERT/CDFILE.CPP`, translated.
//!
//! The file object that searches a list of paths for a name before falling back
//! to the base's plain open. Its own logic is the search-path chain (`First`,
//! `RawPath`, `CurrentCDDrive`/`LastCDDrive`), the two `Open` forms and
//! `Set_Name`; every raw open/close is a qualified `BufferIOFileClass::` call
//! into the base, which `cdfilestub.h` spells over stdio, non-virtual and
//! inline.
//!
//! Measured with `tools/measure_units.py --defines shipped`: the unit is **158
//! own live lines** and its class set is `['BufferIOFileClass', 'CDFileClass']`
//! -- the base and the module's own class. The two classes that `CDFILE.CPP`
//! *uses* but does not own are the base (closure) and `Get_CD_Index`, the CD
//! probe a `?:` search-path entry asks for. The probe is the differential
//! harness's input, so `cnc_cdfile_get_cd_index` is the shared stub ABI: the
//! C++ extraction and the Rust translation both call this crate's
//! `#[no_mangle]` symbol, which is what makes the two sides read one answer.
//!
//! The shipped `Is_Disk_Inserted` under `WIN32` discards its argument and
//! returns true (`CDFILE.CPP:117-128`); the DOS probe behind it is in a
//! `#if (0)`. `harderr_handler` returns 0.
//!
//! Win32 `long` is not used by this unit; `Get_CD_Index`'s timeout is an `int`
//! and stays 32-bit.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use crate::libcshim::*;
use std::cell::Cell;
use std::ffi::{c_char, CStr, CString};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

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

/// The access modes `Open` takes, as the DOS headers spelt them.
pub const READ: i32 = 1;
/// Write access.
pub const WRITE: i32 = 2;

/// `strcat`: append `src` at `dest`'s terminator and return `dest`.
///
/// # Safety
/// `dest` must have room for both strings; both must be NUL-terminated.
pub unsafe fn cnc_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    let end = cnc_strlen(dest) as isize;
    cnc_strcpy(dest.offset(end), src);
    dest
}

thread_local! {
    /// libc `strtok`'s static cursor, per thread so parallel tests do not
    /// interleave each other's token streams.
    static STRTOK_CURSOR: Cell<*mut c_char> = const { Cell::new(std::ptr::null_mut()) };
}

fn is_delim(byte: c_char, delim: *const c_char) -> bool {
    let mut i = 0isize;
    unsafe {
        loop {
            let d = *delim.offset(i);
            if d == 0 {
                return false;
            }
            if d == byte {
                return true;
            }
            i += 1;
        }
    }
}

/// `strtok`: the C contract, including the `NULL` continuation call.
///
/// # Safety
/// `s` must be NUL-terminated (or null after the first call); `delim` must be
/// NUL-terminated.
pub unsafe fn cnc_strtok(s: *mut c_char, delim: *const c_char) -> *mut c_char {
    let mut cursor = if s.is_null() {
        STRTOK_CURSOR.with(Cell::get)
    } else {
        s
    };
    if cursor.is_null() {
        return std::ptr::null_mut();
    }

    while *cursor != 0 && is_delim(*cursor, delim) {
        cursor = cursor.add(1);
    }
    if *cursor == 0 {
        STRTOK_CURSOR.with(|c| c.set(cursor));
        return std::ptr::null_mut();
    }

    let token = cursor;
    while *cursor != 0 && !is_delim(*cursor, delim) {
        cursor = cursor.add(1);
    }
    if *cursor == 0 {
        STRTOK_CURSOR.with(|c| c.set(cursor));
    } else {
        *cursor = 0;
        STRTOK_CURSOR.with(|c| c.set(cursor.add(1)));
    }
    token
}

// ---------------------------------------------------------------------------
// The CD probe (`EXTERNS.H:389`), the harness's input.
// ---------------------------------------------------------------------------

/// What `Get_CD_Index` answers: `-1` is the shipped "no CD" result, and the
/// index into the game's disc list otherwise. Zero-valued probes are allowed.
static CD_INDEX_RESULT: AtomicI32 = AtomicI32::new(-1);
/// How many times the unit asked.
static CD_INDEX_CALLS: AtomicU32 = AtomicU32::new(0);
/// The `drive` argument of the last probe.
static CD_INDEX_DRIVE: AtomicI32 = AtomicI32::new(0);
/// The `timeout` argument of the last probe.
static CD_INDEX_TIMEOUT: AtomicI32 = AtomicI32::new(0);

/// Set the value the CD probe answers.
pub fn set_cd_index_result(value: i32) {
    CD_INDEX_RESULT.store(value, Ordering::Relaxed);
}

/// The probe's call count.
pub fn cd_index_calls() -> u32 {
    CD_INDEX_CALLS.load(Ordering::Relaxed)
}

/// The `drive` of the last probe.
pub fn cd_index_drive() -> i32 {
    CD_INDEX_DRIVE.load(Ordering::Relaxed)
}

/// The `timeout` of the last probe.
pub fn cd_index_timeout() -> i32 {
    CD_INDEX_TIMEOUT.load(Ordering::Relaxed)
}

/// Reset the probe's recorded inputs.
pub fn reset_cd_index() {
    CD_INDEX_RESULT.store(-1, Ordering::Relaxed);
    CD_INDEX_CALLS.store(0, Ordering::Relaxed);
    CD_INDEX_DRIVE.store(0, Ordering::Relaxed);
    CD_INDEX_TIMEOUT.store(0, Ordering::Relaxed);
}

/// `Get_CD_Index`: the one external call this unit makes. The C++ extraction
/// and the Rust translation both resolve to this symbol.
///
/// # Safety
/// Nothing; the function reads only the harness's state.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_get_cd_index(drive: i32, timeout: i32) -> i32 {
    CD_INDEX_CALLS.fetch_add(1, Ordering::Relaxed);
    CD_INDEX_DRIVE.store(drive, Ordering::Relaxed);
    CD_INDEX_TIMEOUT.store(timeout, Ordering::Relaxed);
    CD_INDEX_RESULT.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------------------
// The object.
// ---------------------------------------------------------------------------

/// One `CDFileClass` object.
pub struct CDFile {
    raw: CDFileClass,
}

impl CDFile {
    /// `CDFileClass(void)`: the base's defaults, no name, searching enabled.
    pub fn new() -> Self {
        let mut raw: CDFileClass = unsafe { std::mem::zeroed() };
        raw.Rights = 0;
        raw.Filename = std::ptr::null_mut();
        raw.Handle = std::ptr::null_mut();
        raw.IsDisabled = 0;
        CDFile { raw }
    }

    /// `CDFileClass(char const *)`: the base's name setter, then the search.
    ///
    /// # Safety
    /// `filename` must be NUL-terminated, or null.
    pub unsafe fn with_name(filename: *const c_char) -> Self {
        let mut raw: CDFileClass = std::mem::zeroed();
        unsafe { CDFileClass::construct_1(&raw mut raw, filename) };
        CDFile { raw }
    }

    /// The live object, for the wrapper's own differential helpers.
    pub fn raw(&self) -> &CDFileClass {
        &self.raw
    }

    /// The live object, mutably.
    pub fn raw_mut(&mut self) -> &mut CDFileClass {
        &mut self.raw
    }

    fn base(&self) -> *const BufferIOFileClass {
        (&raw const self.raw).cast()
    }

    fn base_mut(&mut self) -> *mut BufferIOFileClass {
        (&raw mut self.raw).cast()
    }

    /// `Set_Name`: the base's name setter, then the directory search.
    pub fn set_name(&mut self, filename: &CStr) -> *const c_char {
        unsafe { CDFileClass::Set_Name(&raw mut self.raw, filename.as_ptr()) }
    }

    /// `File_Name`.
    pub fn file_name(&self) -> Option<String> {
        let ptr = unsafe { BufferIOFileClass::File_Name(self.base()) };
        if ptr.is_null() {
            None
        } else {
            Some(
                unsafe { CStr::from_ptr(ptr) }
                    .to_string_lossy()
                    .into_owned(),
            )
        }
    }

    /// `Searching`: enables or disables the path search on this object.
    pub fn searching(&mut self, on: bool) {
        unsafe { CDFileClass::Searching(&raw mut self.raw, on as i32) };
    }

    /// Whether this object's search is enabled.
    pub fn is_searching(&self) -> bool {
        self.raw.IsDisabled == 0
    }

    /// `Is_Available`.
    pub fn is_available(&mut self, forced: bool) -> bool {
        unsafe { BufferIOFileClass::Is_Available(self.base_mut(), forced as i32) != 0 }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe { BufferIOFileClass::Is_Open(self.base()) != 0 }
    }

    /// `Open(int rights)`.
    pub fn open(&mut self, rights: i32) -> bool {
        unsafe { CDFileClass::Open_6(&raw mut self.raw, rights) != 0 }
    }

    /// `Open(char const *, int rights)`.
    pub fn open_named(&mut self, filename: &CStr, rights: i32) -> bool {
        unsafe { CDFileClass::Open_5(&raw mut self.raw, filename.as_ptr(), rights) != 0 }
    }

    /// `Close`.
    pub fn close(&mut self) {
        unsafe { BufferIOFileClass::Close(self.base_mut()) };
    }
}

impl Default for CDFile {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CDFile {
    fn drop(&mut self) {
        self.close();
        let name = self.raw.Filename;
        if !name.is_null() {
            unsafe { cnc_free(name.cast()) };
            self.raw.Filename = std::ptr::null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// The static search-path list.
// ---------------------------------------------------------------------------

/// `Set_Search_Drives`: parse `pathlist`, appending to the static `RawPath`.
pub fn set_search_drives(pathlist: &str) -> i32 {
    let mut bytes = pathlist.as_bytes().to_vec();
    bytes.push(0);
    unsafe { CDFileClass::Set_Search_Drives(bytes.as_mut_ptr() as *mut c_char) }
}

/// `Add_Search_Drive`.
pub fn add_search_drive(path: &str) {
    let mut bytes = path.as_bytes().to_vec();
    bytes.push(0);
    unsafe { CDFileClass::Add_Search_Drive(bytes.as_mut_ptr() as *mut c_char) };
}

/// `Clear_Search_Drives`.
pub fn clear_search_drives() {
    unsafe { CDFileClass::Clear_Search_Drives() };
}

/// `Refresh_Search_Drives`.
pub fn refresh_search_drives() {
    unsafe { CDFileClass::Refresh_Search_Drives() };
}

/// `Set_CD_Drive`: remembers the previous drive.
pub fn set_cd_drive(drive: i32) {
    unsafe { CDFileClass::Set_CD_Drive(drive) };
}

/// `CDFileClass::Get_CD_Drive`.
pub fn get_cd_drive() -> i32 {
    unsafe { CDFileClass::Get_CD_Drive() }
}

/// `CDFileClass::Get_Last_CD_Drive`.
pub fn get_last_cd_drive() -> i32 {
    unsafe { CDFileClass::Get_Last_CD_Drive() }
}

/// `Is_There_Search_Drives`.
pub fn is_there_search_drives() -> bool {
    unsafe { CDFileClass::Is_There_Search_Drives() }
}

/// `Get_Search_Path`, copied out of the static chain.
pub fn get_search_path(index: i32) -> Option<String> {
    let ptr = unsafe { CDFileClass::Get_Search_Path(index) };
    if ptr.is_null() {
        return None;
    }
    Some(
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// `Is_Disk_Inserted`: the shipped function returns true unconditionally; the
/// DOS probe behind it is compiled out.
pub fn is_disk_inserted(disk: i32) -> bool {
    unsafe { Is_Disk_Inserted_7(disk) != 0 }
}

/// The unit's four statics, reset so a case observes no previous state.
pub fn reset_state() {
    clear_search_drives();
    unsafe {
        *CurrentCDDrive_4_get_mut() = 0;
        *LastCDDrive_5_get_mut() = 0;
        RawPath_3_get_mut().fill(0);
    }
}

/// The static raw path list, copied out.
pub fn raw_path() -> String {
    let bytes: Vec<u8> = unsafe {
        RawPath_3_get()
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect()
    };
    String::from_utf8_lossy(&bytes).into_owned()
}

fn path_from_c(filename: *const c_char) -> CString {
    if filename.is_null() {
        CString::new("").unwrap()
    } else {
        unsafe { CStr::from_ptr(filename) }.to_owned()
    }
}

fn copy_out(src: *const c_char, out: *mut c_char, capacity: i32) -> i32 {
    if src.is_null() || out.is_null() || capacity <= 0 {
        return 0;
    }
    let bytes = unsafe { CStr::from_ptr(src) }.to_bytes();
    let take = std::cmp::min(capacity as usize - 1, bytes.len());
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast(), take) };
    unsafe { *out.add(take) = 0 };
    take as i32
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Nothing; an empty file object is legal.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_create() -> *mut CDFile {
    Box::into_raw(Box::new(CDFile::new()))
}

/// `CDFileClass(char const *)`.
///
/// # Safety
/// `filename` must be a NUL-terminated string, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_create_named(filename: *const c_char) -> *mut CDFile {
    Box::into_raw(Box::new(unsafe { CDFile::with_name(filename) }))
}

/// # Safety
/// `handle` must come from one of the constructors, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_destroy(handle: *mut CDFile) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// `Set_Name`, copied into `out`.
///
/// # Safety
/// `handle` must be live; `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_set_name(
    handle: *mut CDFile,
    filename: *const c_char,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let Some(file) = handle.as_mut() else {
        return 0;
    };
    let ptr = file.set_name(&path_from_c(filename));
    copy_out(ptr, out, capacity)
}

/// `File_Name`, copied into `out`.
///
/// # Safety
/// `handle` must be live; `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_file_name(
    handle: *const CDFile,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let Some(file) = handle.as_ref() else {
        return 0;
    };
    let ptr = unsafe { BufferIOFileClass::File_Name((&raw const file.raw).cast()) };
    copy_out(ptr, out, capacity)
}

/// `Searching`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_searching(handle: *mut CDFile, on: i32) {
    if let Some(file) = handle.as_mut() {
        file.searching(on != 0);
    }
}

/// Whether the search is enabled.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_is_searching(handle: *const CDFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_searching()))
}

/// `Is_Available`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_is_available(handle: *mut CDFile, forced: i32) -> i32 {
    match handle.as_mut() {
        Some(file) => i32::from(file.is_available(forced != 0)),
        None => 0,
    }
}

/// `Is_Open`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_is_open(handle: *const CDFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_open()))
}

/// `Open(int)`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_open(handle: *mut CDFile, rights: i32) -> i32 {
    match handle.as_mut() {
        Some(file) => i32::from(file.open(rights)),
        None => 0,
    }
}

/// `Open(char const *, int)`.
///
/// # Safety
/// `handle` must be live and `filename` NUL-terminated, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_open_named(
    handle: *mut CDFile,
    filename: *const c_char,
    rights: i32,
) -> i32 {
    match handle.as_mut() {
        Some(file) => i32::from(file.open_named(&path_from_c(filename), rights)),
        None => 0,
    }
}

/// `Close`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_close(handle: *mut CDFile) {
    if let Some(file) = handle.as_mut() {
        file.close();
    }
}

/// `Set_Search_Drives`.
///
/// # Safety
/// `pathlist` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_set_search_drives(pathlist: *const c_char) -> i32 {
    // The shipped function answers 0 for a null list before touching it
    // (`CDFILE.CPP:379`).
    if pathlist.is_null() {
        return 0;
    }
    let mut bytes = unsafe { CStr::from_ptr(pathlist) }.to_bytes().to_vec();
    bytes.push(0);
    unsafe { CDFileClass::Set_Search_Drives(bytes.as_mut_ptr() as *mut c_char) }
}

/// `Add_Search_Drive`.
///
/// # Safety
/// `path` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_add_search_drive(path: *const c_char) {
    if path.is_null() {
        return;
    }
    let mut bytes = unsafe { CStr::from_ptr(path) }.to_bytes().to_vec();
    bytes.push(0);
    unsafe { CDFileClass::Add_Search_Drive(bytes.as_mut_ptr() as *mut c_char) };
}

/// `Clear_Search_Drives`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_clear_search_drives() {
    unsafe { CDFileClass::Clear_Search_Drives() };
}

/// `Refresh_Search_Drives`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_refresh_search_drives() {
    unsafe { CDFileClass::Refresh_Search_Drives() };
}

/// `Set_CD_Drive`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_set_cd_drive(drive: i32) {
    unsafe { CDFileClass::Set_CD_Drive(drive) };
}

/// `Get_CD_Drive`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_get_cd_drive() -> i32 {
    unsafe { CDFileClass::Get_CD_Drive() }
}

/// `Get_Last_CD_Drive`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_get_last_cd_drive() -> i32 {
    unsafe { CDFileClass::Get_Last_CD_Drive() }
}

/// `Is_There_Search_Drives`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_is_there_search_drives() -> i32 {
    i32::from(unsafe { CDFileClass::Is_There_Search_Drives() })
}

/// `Is_Disk_Inserted`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_is_disk_inserted(disk: i32) -> i32 {
    unsafe { Is_Disk_Inserted_7(disk) }
}

/// `Get_Search_Path`, copied into `out`.
///
/// # Safety
/// `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_get_search_path(
    index: i32,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let ptr = unsafe { CDFileClass::Get_Search_Path(index) };
    copy_out(ptr, out, capacity)
}

/// `Reset_Raw_Path`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_reset_raw_path() {
    unsafe { CDFileClass::Reset_Raw_Path() };
}

/// The raw path list, copied into `out`.
///
/// # Safety
/// `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_raw_path(out: *mut c_char, capacity: i32) -> i32 {
    let text = raw_path();
    if out.is_null() || capacity <= 0 {
        return 0;
    }
    let bytes = text.as_bytes();
    let take = std::cmp::min(capacity as usize - 1, bytes.len());
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast(), take) };
    unsafe { *out.add(take) = 0 };
    take as i32
}

/// Reset the unit's statics between harness cases.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_reset_state() {
    reset_state();
}

/// The CD probe's knob and record.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_set_cd_index_result(value: i32) {
    set_cd_index_result(value);
}

/// The probe's call count.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_cd_index_calls() -> u32 {
    cd_index_calls()
}

/// The probe's last `drive`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_cd_index_drive() -> i32 {
    cd_index_drive()
}

/// The probe's last `timeout`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_cd_index_timeout() -> i32 {
    cd_index_timeout()
}

/// Reset the probe's record.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_reset_cd_index() {
    reset_cd_index();
}
