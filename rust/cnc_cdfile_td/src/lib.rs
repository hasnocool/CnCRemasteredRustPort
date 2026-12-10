//! `CDFileClass` -- `TIBERIANDAWN/CDFILE.CPP`, translated.
//!
//! The file object that searches a list of paths before giving up. Its own
//! logic is the search-path chain (`First`, `RawPath`) and the two `Open`
//! forms; every raw read/write/seek is a qualified `RawFileClass::` call into
//! the base, which `cdfilestub.h` spells over stdio, non-virtual and inline.
//!
//! Win32 `long` is pinned to 32 bits, so the byte counts and seeks are 32-bit
//! as the original's are.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use crate::libcshim::*;
use std::cell::Cell;
use std::ffi::{c_char, c_void, CStr, CString};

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
/// `SEEK_SET`.
pub const SEEK_SET: i32 = 0;
/// `SEEK_CUR`.
pub const SEEK_CUR: i32 = 1;
/// `SEEK_END`.
pub const SEEK_END: i32 = 2;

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

/// One `CDFileClass` object.
pub struct CDFile {
    raw: CDFileClass,
}

impl CDFile {
    /// `CDFileClass(void)`: the base's defaults with no name.
    pub fn new() -> Self {
        let mut raw: CDFileClass = unsafe { std::mem::zeroed() };

        raw.Rights = READ;
        raw.BiasStart = 0;
        raw.BiasLength = -1;
        raw.Handle = std::ptr::null_mut();
        raw.Filename = std::ptr::null();
        raw.Allocated = false;
        raw.IsDisabled = 0;

        CDFile { raw }
    }

    /// `CDFileClass(char const *)`.
    ///
    /// # Safety
    /// `filename` must be NUL-terminated, or null.
    pub unsafe fn new_named(filename: *const c_char) -> Self {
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

    /// The base view the qualified `RawFileClass::` calls take. C++'s single
    /// inheritance puts the base at offset zero; the patch spells the same.
    fn base(&self) -> *const RawFileClass {
        (&raw const self.raw).cast()
    }

    fn base_mut(&mut self) -> *mut RawFileClass {
        (&raw mut self.raw).cast()
    }

    /// `Set_Name`.
    pub fn set_name(&mut self, filename: &CStr) -> *const c_char {
        unsafe { CDFileClass::Set_Name(&raw mut self.raw, filename.as_ptr()) }
    }

    /// `File_Name`.
    pub fn file_name(&self) -> *const c_char {
        unsafe { RawFileClass::File_Name(self.base()) }
    }

    /// `Searching`: enables or disables the path search on this object.
    pub fn searching(&mut self, on: bool) {
        unsafe { CDFileClass::Searching(&raw mut self.raw, on as i32) };
    }

    /// `Is_Available`.
    pub fn is_available(&mut self, forced: bool) -> bool {
        unsafe { RawFileClass::Is_Available(self.base_mut(), forced as i32) != 0 }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe { RawFileClass::Is_Open(self.base()) != 0 }
    }

    /// `Open(int rights)`.
    pub fn open(&mut self, rights: i32) -> bool {
        unsafe { CDFileClass::Open_6(&raw mut self.raw, rights) != 0 }
    }

    /// `Open(char const *, int rights)`.
    pub fn open_named(&mut self, filename: &CStr, rights: i32) -> bool {
        unsafe { CDFileClass::Open_5(&raw mut self.raw, filename.as_ptr(), rights) != 0 }
    }

    /// `Create`.
    pub fn create_file(&mut self) -> bool {
        unsafe { RawFileClass::Create(self.base_mut()) != 0 }
    }

    /// `Delete`.
    pub fn delete(&mut self) -> bool {
        unsafe { RawFileClass::Delete(self.base_mut()) != 0 }
    }

    /// `Read`.
    pub fn read(&mut self, buffer: *mut c_void, size: i32) -> i32 {
        unsafe { RawFileClass::Read(self.base_mut(), buffer, size) }
    }

    /// `Write`.
    pub fn write(&mut self, buffer: *const c_void, size: i32) -> i32 {
        unsafe { RawFileClass::Write(self.base_mut(), buffer, size) }
    }

    /// `Seek`.
    pub fn seek(&mut self, pos: i32, dir: i32) -> i32 {
        unsafe { RawFileClass::Seek(self.base_mut(), pos, dir) }
    }

    /// `Size`.
    pub fn size(&mut self) -> i32 {
        unsafe { RawFileClass::Size(self.base_mut()) }
    }

    /// `Close`.
    pub fn close(&mut self) {
        unsafe { RawFileClass::Close(self.base_mut()) };
    }

    /// `Bias`.
    pub fn bias(&mut self, start: i32, length: i32) {
        unsafe { RawFileClass::Bias(self.base_mut(), start, length) };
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
    }
}

/// `Is_Disk_Inserted`: the shipped function returns true unconditionally; the
/// DOS probe behind it is compiled out (`CDFILE.CPP:54-63`).
pub fn is_disk_inserted(_disk: i32) -> bool {
    unsafe { Is_Disk_Inserted_5(_disk) != 0 }
}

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

/// The free `Get_CD_Drive` at the end of the unit.
pub fn free_get_cd_drive() -> i32 {
    unsafe { Get_CD_Drive_10() }
}

/// The unit's four statics, reset so a case observes no previous state.
pub fn reset_state() {
    clear_search_drives();
    unsafe {
        *CurrentCDDrive_3_get_mut() = 0;
        *LastCDDrive_4_get_mut() = 0;
        RawPath_2_get_mut().fill(0);
    }
}

/// The static raw path list, copied out.
pub fn raw_path() -> String {
    let bytes: Vec<u8> = unsafe {
        RawPath_2_get()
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

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_create() -> *mut CDFile {
    Box::into_raw(Box::new(CDFile::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_create_named(filename: *const c_char) -> *mut CDFile {
    Box::into_raw(Box::new(CDFile::new_named(filename)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_destroy(this: *mut CDFile) {
    if !this.is_null() {
        drop(unsafe { Box::from_raw(this) });
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_file_name(
    this: *const CDFile,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let name = (*this).file_name();
    if name.is_null() || out.is_null() || capacity <= 0 {
        return 0;
    }
    let length = cnc_strlen(name);
    let take = length.min((capacity - 1) as usize);
    std::ptr::copy_nonoverlapping(name, out, take);
    *out.add(take) = 0;
    take as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_is_available(this: *mut CDFile, forced: i32) -> i32 {
    (*this).is_available(forced != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_is_open(this: *const CDFile) -> i32 {
    (*this).is_open() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_open(this: *mut CDFile, rights: i32) -> i32 {
    (*this).open(rights) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_open_named(
    this: *mut CDFile,
    filename: *const c_char,
    rights: i32,
) -> i32 {
    let name = path_from_c(filename);
    (*this).open_named(&name, rights) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_set_name(
    this: *mut CDFile,
    filename: *const c_char,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let name = path_from_c(filename);
    let result = (*this).set_name(&name);
    if result.is_null() || out.is_null() || capacity <= 0 {
        return 0;
    }
    let length = cnc_strlen(result);
    let take = length.min((capacity - 1) as usize);
    std::ptr::copy_nonoverlapping(result, out, take);
    *out.add(take) = 0;
    take as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_create_file(this: *mut CDFile) -> i32 {
    (*this).create_file() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_delete(this: *mut CDFile) -> i32 {
    (*this).delete() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_read(this: *mut CDFile, out: *mut c_void, len: i32) -> i32 {
    (*this).read(out, len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_write(
    this: *mut CDFile,
    src: *const c_void,
    len: i32,
) -> i32 {
    (*this).write(src, len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_seek(this: *mut CDFile, pos: i32, dir: i32) -> i32 {
    (*this).seek(pos, dir)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_size(this: *mut CDFile) -> i32 {
    (*this).size()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_close(this: *mut CDFile) {
    (*this).close();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_searching(this: *mut CDFile, on: i32) {
    (*this).searching(on != 0);
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_is_disk_inserted(disk: i32) -> i32 {
    is_disk_inserted(disk) as i32
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_set_search_drives(pathlist: *const c_char) -> i32 {
    if pathlist.is_null() {
        return 0;
    }
    let text = unsafe { CStr::from_ptr(pathlist) }.to_string_lossy();
    set_search_drives(&text)
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_add_search_drive(path: *const c_char) {
    if path.is_null() {
        return;
    }
    let text = unsafe { CStr::from_ptr(path) }.to_string_lossy();
    add_search_drive(&text);
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_clear_search_drives() {
    clear_search_drives();
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_refresh_search_drives() {
    refresh_search_drives();
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_set_cd_drive(drive: i32) {
    set_cd_drive(drive);
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_get_cd_drive() -> i32 {
    get_cd_drive()
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_get_last_cd_drive() -> i32 {
    get_last_cd_drive()
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_is_there_search_drives() -> i32 {
    is_there_search_drives() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_get_search_path(
    index: i32,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    match get_search_path(index) {
        None => 0,
        Some(text) => {
            if out.is_null() || capacity <= 0 {
                return 0;
            }
            let bytes = text.as_bytes();
            let take = bytes.len().min((capacity - 1) as usize);
            std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out, take);
            *out.add(take) = 0;
            take as i32
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cdfile_td_raw_path(out: *mut c_char, capacity: i32) -> i32 {
    let text = raw_path();
    if out.is_null() || capacity <= 0 {
        return 0;
    }
    let bytes = text.as_bytes();
    let take = bytes.len().min((capacity - 1) as usize);
    std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out, take);
    *out.add(take) = 0;
    take as i32
}

#[no_mangle]
pub extern "C" fn cnc_cdfile_td_reset_state() {
    reset_state();
}
