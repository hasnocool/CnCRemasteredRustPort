//! `RAMFileClass` from `REDALERT/RAMFILE.CPP` / `RAMFILE.H`.
//!
//! A file object whose storage is a caller-owned buffer instead of a disk: the
//! same twelve members `RawFileClass` has (`Open`, `Read`, `Seek`, `Size`,
//! `Write`, `Close`, `Error`, …), over memory the caller supplies. The use case
//! is an algorithm written against the file interface that was later retargeted
//! at a buffer -- which is what makes it worth translating: it is the *only*
//! unit in the survey's ready bucket that is a complete `FileClass`
//! implementation and needs nothing from an operating system.
//!
//! What it took is one line of pre-pass, and the measurement behind it is worth
//! recording, because the feasibility note's prediction was wrong:
//!
//! * `wwfile.h`'s `FileClass` is a **pure abstract base with no data
//!   members** -- the case the note says flattens. It does not. With the base
//!   in place, cpp2rust lowers `RAMFileClass` with an *empty* impl: the
//!   constructor and the destructor survive and all twelve method bodies are
//!   dropped, because every one of them is a `virtual` override.
//! * Dropping the base but leaving the members `virtual` drops them just the
//!   same.
//! * Dropping `virtual` from the twelve declarations lowers all of them: 19
//!   functions instead of 3.
//!
//! So the class is de-virtualised. That is the same shape of trim the `xstraw`
//! pre-passes apply to the `File` variants and `prepare_ini.py` applies to the
//! file overloads: remove the interface the translation cannot carry, keep the
//! module's own logic. What goes is the ABC's *dispatch* -- and the ABC has no
//! state, so no behaviour of this module depends on it. The differential
//! harness compiles the identical header on the C++ side.
//!
//! Win32 `long` is pinned to 32 bits in the four signatures that use it, so
//! `Size` and the byte counts are 32-bit as the original's are.

use std::ffi::c_void;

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
    use crate::postfix::*;

    include!("generated.rs");
}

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

/// A file over a caller-owned buffer.
///
/// The C++ object owns the buffer only when its constructor was given a null
/// buffer with a non-zero length, in which case it allocated it -- so this
/// wrapper keeps the same rule, and frees it in `Drop` with the length the
/// constructor allocated (`MaxLength`), which is the shape `delete[]` has.
pub struct RamFile {
    raw: generated::RAMFileClass,
    /// Whether this object owns the buffer and must free it.
    owned: bool,
}

impl RamFile {
    /// `RAMFileClass(void *buffer, int len)`: a file over `buffer`, or a
    /// freshly allocated one when the buffer is null and `len` is non-zero.
    pub fn new(buffer: Option<&mut [u8]>) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        let (ptr, len) = match buffer {
            Some(bytes) => (bytes.as_mut_ptr() as *mut c_void, bytes.len() as i32),
            None => (std::ptr::null_mut(), 0),
        };
        unsafe { generated::RAMFileClass::construct(&mut raw, ptr, len) };
        // The constructor sets `IsAllocated` exactly when it allocated.
        let owned = raw.IsAllocated;
        Self { raw, owned }
    }

    /// The constructor's second half: a null buffer with a non-zero length, so
    /// the object allocates its own and frees it on the way out. `None` in
    /// `new` is this with length zero -- which is a legal file with nothing in
    /// it, and is what the shipped constructor makes of that pair.
    pub fn allocating(len: usize) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::RAMFileClass::construct(&mut raw, std::ptr::null_mut(), len as i32) };
        let owned = raw.IsAllocated;
        Self { raw, owned }
    }

    /// A file over a buffer the wrapper allocates itself, by way of a `Vec` the
    /// object takes ownership of.
    pub fn allocated(len: usize) -> Self {
        Self::from_buffer(vec![0u8; len])
    }

    /// A file over a buffer this wrapper owns, so the object can allocate or
    /// free it as the original does.
    pub fn from_buffer(mut buffer: Vec<u8>) -> Self {
        let out = Self::new(Some(&mut buffer));
        // The buffer's lifetime becomes the object's: the original takes the
        // pointer as given and never copies out of it.
        std::mem::forget(buffer);
        out
    }

    /// `File_Name`: this file object has no name, and says so.
    pub fn file_name(&self) -> String {
        unsafe {
            let ptr = generated::RAMFileClass::File_Name(&self.raw);
            if ptr.is_null() {
                return String::new();
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            String::from_utf8_lossy(std::slice::from_raw_parts(ptr.cast::<u8>(), len)).into_owned()
        }
    }

    /// `Is_Available`: a RAM file is always available.
    pub fn is_available(&self) -> bool {
        // The C++ `Is_Available(int)` is const in the original's sense but
        // cpp2rust lowers it over a `*mut Self`; the method itself only reads.
        unsafe {
            generated::RAMFileClass::Is_Available(
                &self.raw as *const generated::RAMFileClass as *mut generated::RAMFileClass,
                0,
            ) != 0
        }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe { generated::RAMFileClass::Is_Open(&self.raw) != 0 }
    }

    /// `Open(int access)`: open the buffer for reading, writing or both.
    pub fn open(&mut self, access: i32) -> bool {
        unsafe { generated::RAMFileClass::Open_10(&mut self.raw, access) != 0 }
    }

    /// `Open(char const *filename, int access)`: the filename form, which for a
    /// RAM file can only ever fail.
    pub fn open_named(&mut self, _filename: &str, access: i32) -> bool {
        unsafe { generated::RAMFileClass::Open_9(&mut self.raw, std::ptr::null(), access) != 0 }
    }

    /// `Create`: clear the buffer's contents, which is the only "create" a RAM
    /// file has.
    pub fn create(&mut self) -> bool {
        unsafe { generated::RAMFileClass::Create(&mut self.raw) != 0 }
    }

    /// `Delete`: the same reset, under the other name.
    pub fn delete(&mut self) -> bool {
        unsafe { generated::RAMFileClass::Delete(&mut self.raw) != 0 }
    }

    /// `Read`: copy out of the buffer, limited by how much is left in it.
    pub fn read(&mut self, dest: &mut [u8]) -> i32 {
        if dest.is_empty() {
            return 0;
        }
        unsafe {
            generated::RAMFileClass::Read(
                &mut self.raw,
                dest.as_mut_ptr() as *mut c_void,
                dest.len() as i32,
            )
        }
    }

    /// `Write`: copy into the buffer, limited by how much room is left, and
    /// extending the file's length when it grows.
    pub fn write(&mut self, src: &[u8]) -> i32 {
        if src.is_empty() {
            return 0;
        }
        unsafe {
            generated::RAMFileClass::Write(
                &mut self.raw,
                src.as_ptr() as *const c_void,
                src.len() as i32,
            )
        }
    }

    /// `Seek`: move the read/write position, clamped to the buffer.
    pub fn seek(&mut self, pos: i32, dir: i32) -> i32 {
        unsafe { generated::RAMFileClass::Seek(&mut self.raw, pos, dir) }
    }

    /// `Size`: how many bytes the file currently holds.
    pub fn size(&self) -> i32 {
        unsafe {
            generated::RAMFileClass::Size(
                &self.raw as *const generated::RAMFileClass as *mut generated::RAMFileClass,
            )
        }
    }

    /// `Close`: a RAM file has nothing to flush, so this only clears the flag.
    pub fn close(&mut self) {
        unsafe { generated::RAMFileClass::Close(&mut self.raw) }
    }

    /// The buffer, as the object sees it.
    pub fn as_bytes(&self) -> &[u8] {
        unsafe {
            if self.raw.Buffer.is_null() {
                return &[];
            }
            let len = self.raw.MaxLength.max(0) as usize;
            std::slice::from_raw_parts(self.raw.Buffer as *const u8, len)
        }
    }

    /// The buffer, mutably, for a test to write through.
    pub fn as_bytes_mut(&mut self) -> &mut [u8] {
        unsafe {
            if self.raw.Buffer.is_null() {
                return &mut [];
            }
            let len = self.raw.MaxLength.max(0) as usize;
            std::slice::from_raw_parts_mut(self.raw.Buffer as *mut u8, len)
        }
    }
}

impl Drop for RamFile {
    fn drop(&mut self) {
        // `~RAMFileClass`: `Close()`, then `delete[] Buffer` when the
        // constructor allocated it. The allocation was `new char[len]` where
        // `len` is the object's `MaxLength`, so the free spells exactly that --
        // the same shape the Buff/MixFile/Buff slices spell theirs.
        unsafe {
            generated::RAMFileClass::Close(&mut self.raw);
            if self.owned && !self.raw.Buffer.is_null() {
                drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
                    self.raw.Buffer,
                    self.raw.MaxLength.max(0) as usize,
                )));
                self.raw.Buffer = std::ptr::null_mut();
            }
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// `buffer` must be writable for `len` bytes, or null with `len` non-zero to
/// have the object allocate its own.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_create(buffer: *mut c_void, len: i32) -> *mut RamFile {
    let bytes = if buffer.is_null() {
        None
    } else {
        Some(std::slice::from_raw_parts_mut(
            buffer as *mut u8,
            len.max(0) as usize,
        ))
    };
    Box::into_raw(Box::new(RamFile::new(bytes)))
}

/// The constructor's second half: a null buffer with `len` bytes, so the object
/// allocates its own.
///
/// # Safety
/// Nothing; the allocation is the object's.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_create_allocating(len: i32) -> *mut RamFile {
    Box::into_raw(Box::new(RamFile::allocating(len.max(0) as usize)))
}

/// # Safety
/// `handle` must come from one of the constructors, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_destroy(handle: *mut RamFile) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `RAMFileClass::Is_Available`.
///
/// # Safety
/// `handle` must be a live file, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_is_available(handle: *const RamFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_available()))
}

/// `RAMFileClass::Is_Open`.
///
/// # Safety
/// `handle` must be a live file, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_is_open(handle: *const RamFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_open()))
}

/// `RAMFileClass::Open(int)`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_open(handle: *mut RamFile, access: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.open(access)),
        None => 0,
    }
}

/// `RAMFileClass::Create`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_create_file(handle: *mut RamFile) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.create()),
        None => 0,
    }
}

/// `RAMFileClass::Delete`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_delete(handle: *mut RamFile) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.delete()),
        None => 0,
    }
}

/// `RAMFileClass::Read`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_read(handle: *mut RamFile, out: *mut c_void, len: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            let bytes =
                unsafe { std::slice::from_raw_parts_mut(out as *mut u8, len.max(0) as usize) };
            f.read(bytes)
        }
        None => 0,
    }
}

/// `RAMFileClass::Write`.
///
/// # Safety
/// `handle` must be live and `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_write(
    handle: *mut RamFile,
    src: *const c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            let bytes =
                unsafe { std::slice::from_raw_parts(src as *const u8, len.max(0) as usize) };
            f.write(bytes)
        }
        None => 0,
    }
}

/// `RAMFileClass::Seek`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_seek(handle: *mut RamFile, pos: i32, dir: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => f.seek(pos, dir),
        None => 0,
    }
}

/// `RAMFileClass::Size`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_size(handle: *const RamFile) -> i32 {
    handle.as_ref().map_or(0, |f| f.size())
}

/// `RAMFileClass::Close`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_close(handle: *mut RamFile) {
    if let Some(f) = handle.as_mut() {
        f.close();
    }
}

/// One byte out of the buffer, for the differential harness's
/// "the pointer really names the memory the size claims" check.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_byte_at(handle: *const RamFile, index: i32) -> i32 {
    let Some(f) = handle.as_ref() else { return -1 };
    if index < 0 || index as usize >= f.as_bytes().len() {
        return -1;
    }
    f.as_bytes()[index as usize] as i32
}

/// The buffer's whole content, for the harness to compare byte for byte.
///
/// # Safety
/// `handle` must be live and `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ramfile_dump(
    handle: *const RamFile,
    out: *mut u8,
    capacity: i32,
) -> i32 {
    let Some(f) = handle.as_ref() else { return 0 };
    let bytes = f.as_bytes();
    let take = std::cmp::min(capacity.max(0) as usize, bytes.len());
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, take) };
    take as i32
}
