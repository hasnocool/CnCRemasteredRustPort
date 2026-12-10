//! `CCFileClass` -- `TIBERIANDAWN/CCFILE.CPP`, translated.
//!
//! The Tiberian Dawn mixfile-aware file object. Its 207 own live lines route
//! four ways:
//!
//! * a name that resolves to a resident member sets `Pointer`/`Length` and
//!   `Read` is a `Mem_Copy` out of the archive's RAM image;
//! * a name that resolves to a member of an archive on disk records
//!   `Start`/`Length`, opens the archive, renames the object back, and reads
//!   by seeking the archive to `Start + Position` each time;
//! * a name in no mixfile falls through to the ordinary file;
//! * the compatibility shim keeps ten open objects by index.
//!
//! This is the older of the two copies: it keeps the four fields explicit
//! (`FromDisk`, `Pointer`, `Start`, `Position`, `Length`) where the Red Alert
//! twin holds a `::Buffer`, and it has no `Get_Date_Time`/`Set_Date_Time`
//! overrides. The base is `ccfilestub.h`'s `CDFileClass`: the raw layer over
//! stdio, non-virtual and inline. `MixFileClass::Offset` is the extraction's
//! synthetic probe -- ``MIX!`` a resident member, ``MIXDISK!`` plus an archive
//! path a member on disk, anything else not in a mixfile -- so the harness can
//! drive every branch without the archive reader.
//!
//! Win32 `long` is pinned to 32 bits, so the five fields and the byte counts
//! are 32-bit as the original's are.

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

/// The access modes `Open` takes.
pub const READ: i32 = 1;
/// Write access.
pub const WRITE: i32 = 2;
/// `SEEK_SET`.
pub const SEEK_SET: i32 = 0;
/// `SEEK_CUR`.
pub const SEEK_CUR: i32 = 1;
/// `SEEK_END`.
pub const SEEK_END: i32 = 2;

/// A mixfile-aware file object.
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

    /// `Pointer != 0`: the object points at an archive's RAM image.
    pub fn is_pointer_resident(&self) -> bool {
        !self.inner.Pointer.is_null()
    }

    /// `FromDisk`: the member lives in an archive on disk.
    pub fn is_from_disk(&self) -> bool {
        self.inner.FromDisk
    }

    /// `Is_Available`.
    pub fn is_available(&mut self, forced: bool) -> bool {
        unsafe { self.inner.Is_Available(forced as i32) != 0 }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe { self.inner.Is_Open() != 0 }
    }

    /// `Open(int)`.
    pub fn open(&mut self, rights: i32) -> bool {
        unsafe { self.inner.Open_5(rights) != 0 }
    }

    /// `Open(char const *, int)`.
    ///
    /// # Safety
    /// `filename` must be NUL-terminated, or null.
    pub unsafe fn open_named(&mut self, filename: *const c_char, rights: i32) -> bool {
        self.inner.Open_4(filename, rights) != 0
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

    /// The five shipped fields, for the harness's branch checks.
    pub fn state(&self) -> (bool, *mut c_void, i32, i32, i32) {
        (
            self.inner.FromDisk,
            self.inner.Pointer,
            self.inner.Start,
            self.inner.Position,
            self.inner.Length,
        )
    }

    /// The raw layer's bias range.
    pub fn bias(&self) -> (i32, i32) {
        (self.inner.BiasStart, self.inner.BiasLength)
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
            CCFileClass::Close(&mut self.inner);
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
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_create() -> *mut GameFile {
    Box::into_raw(Box::new(GameFile::new()))
}

/// # Safety
/// `filename` must be NUL-terminated, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_create_named(filename: *const c_char) -> *mut GameFile {
    Box::into_raw(Box::new(GameFile::new_named(filename)))
}

/// # Safety
/// `handle` must come from a constructor, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_destroy(handle: *mut GameFile) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_is_available(handle: *mut GameFile, forced: i32) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(f.is_available(forced != 0)))
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_is_open(handle: *const GameFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_open()))
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_is_pointer_resident(handle: *const GameFile) -> i32 {
    handle
        .as_ref()
        .map_or(0, |f| i32::from(f.is_pointer_resident()))
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_is_from_disk(handle: *const GameFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_from_disk()))
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_open(handle: *mut GameFile, rights: i32) -> i32 {
    handle.as_mut().map_or(0, |f| i32::from(f.open(rights)))
}

/// # Safety
/// `handle` must be live and `filename` NUL-terminated, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_open_named(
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
pub unsafe extern "C" fn cnc_ccfile_td_read(
    handle: *mut GameFile,
    out: *mut c_void,
    len: i32,
) -> i32 {
    handle.as_mut().map_or(0, |f| f.read(out, len))
}

/// # Safety
/// `handle` must be live; `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_write(
    handle: *mut GameFile,
    src: *const c_void,
    len: i32,
) -> i32 {
    handle.as_mut().map_or(0, |f| f.write(src, len))
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_seek(handle: *mut GameFile, pos: i32, dir: i32) -> i32 {
    handle.as_mut().map_or(-1, |f| f.seek(pos, dir))
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_size(handle: *mut GameFile) -> i32 {
    handle.as_mut().map_or(0, |f| f.size())
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_close(handle: *mut GameFile) {
    if let Some(f) = handle.as_mut() {
        f.close();
    }
}

/// # Safety
/// `handle` must be live; `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_file_name(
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
pub unsafe extern "C" fn cnc_ccfile_td_set_name(
    handle: *mut GameFile,
    filename: *const c_char,
) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(!f.set_name(filename).is_null()))
}

/// The five shipped fields: `FromDisk`, `Pointer`, `Start`, `Position`,
/// `Length`.
///
/// # Safety
/// `handle` must be live, or null; the three out-pointers may be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_state(
    handle: *const GameFile,
    from_disk: *mut i32,
    pointer: *mut *mut c_void,
    start: *mut i32,
    position: *mut i32,
    length: *mut i32,
) {
    if let Some(f) = handle.as_ref() {
        let (fd, ptr, st, pos, len) = f.state();
        unsafe {
            if !from_disk.is_null() {
                *from_disk = i32::from(fd);
            }
            if !pointer.is_null() {
                *pointer = ptr;
            }
            if !start.is_null() {
                *start = st;
            }
            if !position.is_null() {
                *position = pos;
            }
            if !length.is_null() {
                *length = len;
            }
        }
    }
}

/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_bias(
    handle: *const GameFile,
    start: *mut i32,
    length: *mut i32,
) {
    if let Some(f) = handle.as_ref() {
        let (s, l) = f.bias();
        unsafe {
            if !start.is_null() {
                *start = s;
            }
            if !length.is_null() {
                *length = l;
            }
        }
    }
}

// The compatibility shim.

/// # Safety
/// `file_name` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_open_file(file_name: *const c_char, mode: i32) -> i32 {
    Open_File_7(file_name, mode)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_close_file(handle: i32) {
    Close_File_8(handle)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1; `buf` writable for
/// `bytes`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_read_file(handle: i32, buf: *mut c_void, bytes: u32) -> i32 {
    Read_File_9(handle, buf, bytes)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1; `buf` readable for
/// `bytes`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_write_file(
    handle: i32,
    buf: *const c_void,
    bytes: u32,
) -> i32 {
    Write_File_10(handle, buf, bytes)
}

/// # Safety
/// `file_name` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_find_file(file_name: *const c_char) -> i32 {
    Find_File_11(file_name)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_file_size(handle: i32) -> u32 {
    File_Size_14(handle)
}

/// # Safety
/// `handle` must be an index the shim returned, or -1.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_seek_file(handle: i32, offset: i32, starting: i32) -> u32 {
    Seek_File_15(handle, offset, starting)
}

/// # Safety
/// `name` must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_load_alloc_data(name: *const c_char) -> *mut c_void {
    Load_Alloc_Data_12(name, 0)
}

/// # Safety
/// The ten slots must not be in use.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_wwdos_shutdown() {
    WWDOS_Shutdown_16()
}

/// # Safety
/// Nothing; the shipped body is empty.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccfile_td_unfragment_file_cache() {
    Unfragment_File_Cache_17()
}
