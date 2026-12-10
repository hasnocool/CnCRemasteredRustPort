//! `CCFileClass` -- `REDALERT/CCFILE.CPP`, translated.
//!
//! A file object that knows about mixfiles. Its 217 own live lines route four
//! ways:
//!
//! * a name that resolves to a resident mixfile member is "opened" by pointing
//!   a `Buffer` at the archive's RAM image, and `Read` is a `memmove`;
//! * a name that resolves to a member of a mixfile on disk opens the archive
//!   file, renames the object back to the requested name, and biases the
//!   handle into the member's byte range, so `Read`/`Seek`/`Size` are relative
//!   to the embedded file;
//! * a name that is not in any mixfile falls through to the ordinary file;
//! * the compatibility shim keeps ten open objects by index.
//!
//! The base is `ccfilestub.h`'s `CDFileClass`: the raw layer spelled over
//! stdio, non-virtual and inline (the same substitution `bfiostub.h` makes for
//! `BufferIOFileClass`). `MixFileClass::Offset` is the extraction's synthetic
//! probe: names beginning ``MIX!`` report a resident member, ``MIXDISK!`` a
//! member of `ARCHIVE.MIX` on disk, and every other name is not in a mixfile.
//! That is what lets the differential harness drive every branch without the
//! archive reader, which is not in the closure.
//!
//! Win32 `long` is pinned to 32 bits, so `Position`, `BiasStart`/`BiasLength`
//! and the byte counts are 32-bit as the original's are.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use crate::libcshim::*;
use std::ffi::{c_char, c_void};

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

/// Where a `Seek` is relative to, as the DOS headers spelt them.
pub const SEEK_SET: i32 = 0;
/// Relative to the current position.
pub const SEEK_CUR: i32 = 1;
/// Relative to the end.
pub const SEEK_END: i32 = 2;

/// A mixfile-aware file object, owning the translated `CCFileClass`.
pub struct GameFile {
    inner: CCFileClass,
}

impl GameFile {
    /// `CCFileClass(void)`.
    pub fn new() -> Self {
        let mut inner: CCFileClass = unsafe { std::mem::zeroed() };
        unsafe { CCFileClass::construct(&raw mut inner) };
        GameFile { inner }
    }

    /// `CCFileClass(char const *)`.
    ///
    /// # Safety
    /// `filename` must be NUL-terminated, or null.
    pub unsafe fn new_named(filename: *const c_char) -> Self {
        let mut inner: CCFileClass = std::mem::zeroed();
        unsafe { CCFileClass::construct_2(&raw mut inner, filename) };
        GameFile { inner }
    }

    /// `Is_Resident`: the object points at a mixfile's RAM image.
    pub fn is_resident(&self) -> bool {
        unsafe { CCFileClass::Is_Resident(&self.inner) }
    }

    /// `Is_Available`.
    pub fn is_available(&mut self, forced: bool) -> bool {
        unsafe { CCFileClass::Is_Available(&mut self.inner, forced as i32) != 0 }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe { CCFileClass::Is_Open(&self.inner) != 0 }
    }

    /// `Open(int)`.
    pub fn open(&mut self, rights: i32) -> bool {
        unsafe { self.inner.Open_8(rights) != 0 }
    }

    /// `Open(char const *, int)`; the shipped `CCFileClass` default `rights`
    /// is `READ`.
    ///
    /// # Safety
    /// `filename` must be NUL-terminated, or null.
    pub unsafe fn open_named(&mut self, filename: *const c_char, rights: i32) -> bool {
        self.inner.Open_7(filename, rights) != 0
    }

    /// `Read`.
    ///
    /// # Safety
    /// `out` must be writable for `len` bytes.
    pub unsafe fn read(&mut self, out: *mut c_void, len: i32) -> i32 {
        self.inner.Read(out, len)
    }

    /// `Write`.
    ///
    /// # Safety
    /// `src` must be readable for `len` bytes.
    pub unsafe fn write(&mut self, src: *const c_void, len: i32) -> i32 {
        self.inner.Write(src, len)
    }

    /// `Seek`.
    pub fn seek(&mut self, pos: i32, dir: i32) -> i32 {
        unsafe { self.inner.Seek(pos, dir) }
    }

    /// `Size`.
    pub fn size(&mut self) -> i32 {
        unsafe { self.inner.Size() }
    }

    /// `Close`.
    pub fn close(&mut self) {
        unsafe { self.inner.Close() }
    }

    /// `File_Name`.
    pub fn file_name(&self) -> *const c_char {
        self.inner.Filename
    }

    /// `Set_Name`.
    ///
    /// # Safety
    /// `filename` must be NUL-terminated, or null.
    pub unsafe fn set_name(&mut self, filename: *const c_char) -> *const c_char {
        CDFileClass::Set_Name(
            (&mut self.inner) as *mut CCFileClass as *mut CDFileClass,
            filename,
        )
    }

    /// `Get_Date_Time`, including the nested-archive recursion.
    pub fn get_date_time(&mut self) -> u32 {
        unsafe { self.inner.Get_Date_Time() }
    }

    /// `Set_Date_Time`, including the nested-archive recursion.
    pub fn set_date_time(&mut self, datetime: u32) -> bool {
        unsafe { self.inner.Set_Date_Time(datetime) }
    }

    /// The flattened raw layer's bias range, as `(start, length)`.
    pub fn bias(&self) -> (i32, i32) {
        (self.inner.BiasStart, self.inner.BiasLength)
    }

    /// The position the module keeps for a resident member or a biased file.
    pub fn position(&self) -> i32 {
        self.inner.Position
    }
}

impl Default for GameFile {
    fn default() -> Self {
        GameFile::new()
    }
}

impl Drop for GameFile {
    fn drop(&mut self) {
        unsafe {
            // `~CCFileClass` sets `Position = 0`; the base closes the handle and
            // frees the name; the `Buffer` member releases whatever `Cache`
            // allocated.
            CCFileClass::Close(&mut self.inner);
            Buffer::Reset(&raw mut self.inner.Data);
            if !self.inner.Filename.is_null() && self.inner.Allocated {
                cnc_free(self.inner.Filename as *mut c_void);
                self.inner.Filename = std::ptr::null();
                self.inner.Allocated = false;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Nothing; a null-named file object is a legal empty one.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_create() -> *mut GameFile {
    Box::into_raw(Box::new(GameFile::new()))
}

/// `CCFileClass(char const *)`.
///
/// # Safety
/// `filename` must be NUL-terminated, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_create_named(filename: *const c_char) -> *mut GameFile {
    Box::into_raw(Box::new(GameFile::new_named(filename)))
}

/// # Safety
/// `handle` must come from one of the constructors, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_destroy(handle: *mut GameFile) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_is_resident(handle: *const GameFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_resident()))
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_is_available(handle: *mut GameFile, forced: i32) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(f.is_available(forced != 0)))
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_is_open(handle: *const GameFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_open()))
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_open(handle: *mut GameFile, rights: i32) -> i32 {
    handle.as_mut().map_or(0, |f| i32::from(f.open(rights)))
}

/// # Safety
/// `handle` must be live and `filename` NUL-terminated, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_open_named(
    handle: *mut GameFile,
    filename: *const c_char,
    rights: i32,
) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(f.open_named(filename, rights)))
}

/// # Safety
/// `handle` must be live; `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_read(handle: *mut GameFile, out: *mut c_void, len: i32) -> i32 {
    handle.as_mut().map_or(0, |f| f.read(out, len))
}

/// # Safety
/// `handle` must be live; `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_write(
    handle: *mut GameFile,
    src: *const c_void,
    len: i32,
) -> i32 {
    handle.as_mut().map_or(0, |f| f.write(src, len))
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_seek(handle: *mut GameFile, pos: i32, dir: i32) -> i32 {
    handle.as_mut().map_or(-1, |f| f.seek(pos, dir))
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_size(handle: *mut GameFile) -> i32 {
    handle.as_mut().map_or(0, |f| f.size())
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_close(handle: *mut GameFile) {
    if let Some(f) = handle.as_mut() {
        f.close();
    }
}

/// # Safety
/// `handle` must be live; `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_file_name(
    handle: *const GameFile,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let Some(f) = handle.as_ref() else { return 0 };
    let name = f.file_name();
    if name.is_null() || out.is_null() || capacity < 1 {
        return 0;
    }
    let mut i = 0;
    while i < capacity - 1 {
        let ch = *name.add(i as usize);
        *out.add(i as usize) = ch;
        if ch == 0 {
            return i;
        }
        i += 1;
    }
    *out.add((capacity - 1) as usize) = 0;
    capacity - 1
}

/// # Safety
/// `handle` must be live and `filename` NUL-terminated, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_set_name(
    handle: *mut GameFile,
    filename: *const c_char,
) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(!f.set_name(filename).is_null()))
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_get_date_time(handle: *mut GameFile) -> u32 {
    handle.as_mut().map_or(0, |f| f.get_date_time())
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_set_date_time(handle: *mut GameFile, datetime: u32) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(f.set_date_time(datetime)))
}

/// The flattened base's bias range, for the harness's mixfile-on-disk case.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_bias(
    handle: *const GameFile,
    start: *mut i32,
    length: *mut i32,
) {
    if let Some(f) = handle.as_ref() {
        unsafe {
            if !start.is_null() {
                *start = f.inner.BiasStart;
            }
            if !length.is_null() {
                *length = f.inner.BiasLength;
            }
        }
    }
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_position(handle: *const GameFile) -> i32 {
    handle.as_ref().map_or(0, |f| f.position())
}

// The compatibility shim, which the module owns.

/// # Safety
/// `file_name` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_open_file(file_name: *const c_char, mode: i32) -> i32 {
    Open_File_6(file_name, mode)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_close_file(handle: i32) {
    Close_File_7(handle)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1; `buf` writable for
/// `bytes`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_read_file(handle: i32, buf: *mut c_void, bytes: u32) -> i32 {
    Read_File_8(handle, buf, bytes)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1; `buf` readable for
/// `bytes`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_write_file(handle: i32, buf: *const c_void, bytes: u32) -> i32 {
    Write_File_9(handle, buf, bytes)
}

/// # Safety
/// `file_name` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_find_file(file_name: *const c_char) -> i32 {
    Find_File_10(file_name)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_file_size(handle: i32) -> u32 {
    File_Size_13(handle)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_seek_file(handle: i32, offset: i32, starting: i32) -> u32 {
    Seek_File_14(handle, offset, starting)
}

/// # Safety
/// `name` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_load_alloc_data(name: *const c_char) -> *mut c_void {
    Load_Alloc_Data_11(name, 0)
}

/// # Safety
/// Nothing; the shipped body is empty.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_unfragment_file_cache() {
    Unfragment_File_Cache_15()
}
