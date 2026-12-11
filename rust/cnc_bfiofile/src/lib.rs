//! `BufferIOFileClass` from `REDALERT/BFIOFILE.CPP` / `BFIOFILE.H`.
//!
//! A buffered file object: it caches part of a disk file in RAM and commits the
//! changes on `Close`. It is the last unit in the survey's "concrete
//! inheritance" bucket, and the reason it took a new pre-pass is that its own
//! logic is written against the *base's* raw primitives -- seven of its methods
//! are qualified `RawFileClass::` calls (`Open`, `Read`, `Seek`, `Write`,
//! `Close`, `Set_Name`, `Is_Available`) that reach the disk, and those bodies
//! live in `RAWFILE.CPP` over the DOS file API, which is not in the closure.
//!
//! So the base is spelled over stdio in `bfiostub.h`, member for member, from
//! `RAWFILE.CPP`'s non-WIN32 branches. The measured detail that made it work is
//! one property of that stub: its members are **non-virtual and inline**. A
//! virtual base member declared without a body makes cpp2rust emit nothing for
//! it, and the module's seven qualified calls then point at a definition that
//! does not exist; made non-virtual, cpp2rust emits all 21 of the base's members
//! into `impl RawFileClass` *and* keeps the calls' `RawFileClass::` spelling, so
//! the dispatch the C++ makes is the dispatch Rust makes.
//!
//! What the pre-pass costs, documented rather than hidden:
//!
//! * The base's own primitives are non-virtual, so a call from inside one of
//!   them binds to the base instead of dispatching to the derived override. In
//!   the shipped tree that reaches `BufferIOFileClass`'s notion of openness;
//!   here the base's primitives use their own. The module does not drive the two
//!   apart -- it calls the base only when there is no buffer, where they agree.
//! * `Filename` in the shipped base is `char const * const` and re-assigns
//!   through a cast; here it is a plain member, the only shape change.
//! * The shipped `RawFileClass::Error` body is empty, so it is a no-op.
//!
//! Two shipped surprises the tests pin rather than assume:
//!
//! * `Cache` sets `IsAllocated` **even when the caller supplied the buffer**, so
//!   `Free` then `delete[]`s a pointer the caller owns and the process dies in
//!   the allocator. The differential harness therefore never supplies a
//!   pointer, and the Rust test asserts the guarded half only.
//! * `Is_Available` with `UseBuffer` is unconditionally true: a buffered object
//!   reports itself available before anything has been read from disk.
//!
//! Win32 `long` is pinned to 32 bits, so `Size` and the byte counts are 32-bit
//! as the original's are.

use std::ffi::{c_char, c_void};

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
    use cnc_support::libcshim::*;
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

/// A file object with an in-RAM cache in front of it.
///
/// The wrapper owns the C++ object and nothing else: the buffer is the object's
/// own, allocated by `Cache` and released by `Free`, exactly as the original
/// does.
pub struct BufferedFile {
    raw: generated::BufferIOFileClass,
}

impl BufferedFile {
    /// `BufferIOFileClass(void)`: a file object with no name yet.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        // The normaliser strips the module's own default constructor; the
        // filename form spelled with a null name is what `BufferIOFileClass(void)`
        // builds -- `Set_Name(NULL)`, which is a file object with no name.
        unsafe { generated::BufferIOFileClass::construct_1(&mut raw, std::ptr::null()) };
        Self { raw }
    }

    /// `BufferIOFileClass(char const *filename)`.
    pub fn with_name(filename: &str) -> Self {
        let owned = std::ffi::CString::new(filename.split('\0').next().unwrap_or(""))
            .expect("a filename with no NUL");
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::BufferIOFileClass::construct_1(&mut raw, owned.as_ptr()) };
        Self { raw }
    }

    /// `File_Name`.
    pub fn file_name(&self) -> String {
        unsafe {
            let base =
                &self.raw as *const generated::BufferIOFileClass as *mut generated::RawFileClass;
            let ptr = generated::RawFileClass::File_Name(base);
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

    /// `Is_Available`.
    pub fn is_available(&self) -> bool {
        // The C++ `Is_Available(int)` reads nothing, but cpp2rust lowers it
        // over a `*mut Self`, so the pointer goes through a const cast.
        unsafe {
            let p = &self.raw as *const generated::BufferIOFileClass
                as *mut generated::BufferIOFileClass;
            generated::BufferIOFileClass::Is_Available(p, 0) != 0
        }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe {
            let p = &self.raw as *const generated::BufferIOFileClass
                as *mut generated::BufferIOFileClass;
            generated::BufferIOFileClass::Is_Open(p) != 0
        }
    }

    /// `Open(int rights)`.
    pub fn open(&mut self, rights: i32) -> bool {
        unsafe { generated::BufferIOFileClass::Open_11(&mut self.raw, rights) != 0 }
    }

    /// `Open(char const *filename, int rights)`.
    pub fn open_named(&mut self, filename: &str, rights: i32) -> bool {
        let owned = std::ffi::CString::new(filename.split('\0').next().unwrap_or(""))
            .expect("a filename with no NUL");
        unsafe { generated::BufferIOFileClass::Open_10(&mut self.raw, owned.as_ptr(), rights) != 0 }
    }

    /// `Create`.
    pub fn create(&mut self) -> bool {
        unsafe {
            let base =
                &mut self.raw as *mut generated::BufferIOFileClass as *mut generated::RawFileClass;
            generated::RawFileClass::Create(base) != 0
        }
    }

    /// `Delete`.
    pub fn delete(&mut self) -> bool {
        unsafe {
            let base =
                &mut self.raw as *mut generated::BufferIOFileClass as *mut generated::RawFileClass;
            generated::RawFileClass::Delete(base) != 0
        }
    }

    /// `Cache(int size, void *ptr)`.
    ///
    /// A pointer is accepted but not exposed: the shipped function sets
    /// `IsAllocated` even when the caller supplied the buffer, so `Free` would
    /// release a pointer the caller owns.
    pub fn cache(&mut self, size: i32) -> bool {
        unsafe { generated::BufferIOFileClass::Cache(&mut self.raw, size, std::ptr::null_mut()) }
    }

    /// `Free`: release the cache.
    pub fn free(&mut self) {
        unsafe { generated::BufferIOFileClass::Free(&mut self.raw) }
    }

    /// `Commit`: write the cache back to the file.
    pub fn commit(&mut self) -> bool {
        unsafe { generated::BufferIOFileClass::Commit(&mut self.raw) }
    }

    /// `Read`: copy out of the file, through the cache when there is one.
    pub fn read(&mut self, dest: &mut [u8]) -> i32 {
        if dest.is_empty() {
            return 0;
        }
        unsafe {
            generated::BufferIOFileClass::Read(
                &mut self.raw,
                dest.as_mut_ptr() as *mut c_void,
                dest.len() as i32,
            )
        }
    }

    /// `Write`: copy into the file, through the cache when there is one.
    pub fn write(&mut self, src: &[u8]) -> i32 {
        if src.is_empty() {
            return 0;
        }
        unsafe {
            generated::BufferIOFileClass::Write(
                &mut self.raw,
                src.as_ptr() as *const c_void,
                src.len() as i32,
            )
        }
    }

    /// `Seek`.
    pub fn seek(&mut self, pos: i32, dir: i32) -> i32 {
        unsafe { generated::BufferIOFileClass::Seek(&mut self.raw, pos, dir) }
    }

    /// `Size`.
    pub fn size(&self) -> i32 {
        unsafe {
            let p = &self.raw as *const generated::BufferIOFileClass
                as *mut generated::BufferIOFileClass;
            generated::BufferIOFileClass::Size(p)
        }
    }

    /// `Close`.
    pub fn close(&mut self) {
        unsafe { generated::BufferIOFileClass::Close(&mut self.raw) }
    }

    /// `Set_Name`.
    pub fn set_name(&mut self, filename: &str) -> String {
        let owned = std::ffi::CString::new(filename.split('\0').next().unwrap_or(""))
            .expect("a filename with no NUL");
        unsafe {
            let ptr = generated::BufferIOFileClass::Set_Name(&mut self.raw, owned.as_ptr());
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
}

impl Default for BufferedFile {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for BufferedFile {
    fn drop(&mut self) {
        // `~BufferIOFileClass` is `Free()`.
        self.free();
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Nothing; a null-named file object is a legal empty one.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_create() -> *mut BufferedFile {
    Box::into_raw(Box::new(BufferedFile::new()))
}

/// `BufferIOFileClass(char const *)`.
///
/// # Safety
/// `filename` must be a NUL-terminated string, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_create_named(filename: *const c_char) -> *mut BufferedFile {
    let name = if filename.is_null() {
        ""
    } else {
        let mut len = 0usize;
        while *filename.add(len) != 0 {
            len += 1;
        }
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(filename.cast::<u8>(), len))
    };
    Box::into_raw(Box::new(BufferedFile::with_name(name)))
}

/// # Safety
/// `handle` must come from one of the constructors, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_destroy(handle: *mut BufferedFile) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `File_Name`.
///
/// # Safety
/// `handle` must be live; `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_file_name(
    handle: *const BufferedFile,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let Some(f) = handle.as_ref() else { return 0 };
    let name = f.file_name();
    let bytes = name.as_bytes();
    let take = std::cmp::min(capacity.max(0) as usize, bytes.len());
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast(), take) };
    if (take as i32) < capacity && !out.is_null() {
        unsafe { *out.add(take) = 0 };
        return take as i32 + 1;
    }
    take as i32
}

/// `Is_Available`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_is_available(handle: *const BufferedFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_available()))
}

/// `Is_Open`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_is_open(handle: *const BufferedFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_open()))
}

/// `Open(int)`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_open(handle: *mut BufferedFile, rights: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.open(rights)),
        None => 0,
    }
}

/// `Open(char const *, int)`.
///
/// # Safety
/// `handle` must be live and `filename` a NUL-terminated string, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_open_named(
    handle: *mut BufferedFile,
    filename: *const c_char,
    rights: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            let name = if filename.is_null() {
                ""
            } else {
                let mut len = 0usize;
                while *filename.add(len) != 0 {
                    len += 1;
                }
                std::str::from_utf8_unchecked(std::slice::from_raw_parts(
                    filename.cast::<u8>(),
                    len,
                ))
            };
            i32::from(f.open_named(name, rights))
        }
        None => 0,
    }
}

/// `Create`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_create_file(handle: *mut BufferedFile) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.create()),
        None => 0,
    }
}

/// `Delete`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_delete(handle: *mut BufferedFile) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.delete()),
        None => 0,
    }
}

/// `Cache(int, void *)`. A pointer is never passed: see the module docs.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_cache(handle: *mut BufferedFile, size: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.cache(size)),
        None => 0,
    }
}

/// `Free`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_free(handle: *mut BufferedFile) {
    if let Some(f) = handle.as_mut() {
        f.free();
    }
}

/// `Commit`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_commit(handle: *mut BufferedFile) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.commit()),
        None => 0,
    }
}

/// `Read`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_read(
    handle: *mut BufferedFile,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            let bytes =
                unsafe { std::slice::from_raw_parts_mut(out as *mut u8, len.max(0) as usize) };
            f.read(bytes)
        }
        None => 0,
    }
}

/// `Write`.
///
/// # Safety
/// `handle` must be live and `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_write(
    handle: *mut BufferedFile,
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

/// `Seek`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_seek(handle: *mut BufferedFile, pos: i32, dir: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => f.seek(pos, dir),
        None => 0,
    }
}

/// `Size`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_size(handle: *const BufferedFile) -> i32 {
    handle.as_ref().map_or(0, |f| f.size())
}

/// `Close`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_close(handle: *mut BufferedFile) {
    if let Some(f) = handle.as_mut() {
        f.close();
    }
}

/// `Set_Name`.
///
/// # Safety
/// `handle` must be live; `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_bfiofile_set_name(
    handle: *mut BufferedFile,
    filename: *const c_char,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let Some(f) = handle.as_mut() else { return 0 };
    let name = if filename.is_null() {
        ""
    } else {
        let mut len = 0usize;
        while *filename.add(len) != 0 {
            len += 1;
        }
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(filename.cast::<u8>(), len))
    };
    let got = f.set_name(name);
    let bytes = got.as_bytes();
    let take = std::cmp::min(capacity.max(0) as usize, bytes.len());
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast(), take) };
    take as i32
}
