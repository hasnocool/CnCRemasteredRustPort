//! `RawFileClass` from `TIBERIANDAWN/RAWFILE.CPP` / `RAWFILE.H`.
//!
//! The first class in the file chain that actually performs I/O: a disk file
//! over the DOS file API (`_dos_open`, `_dos_creat`, `_dos_read`, `_dos_write`,
//! `_dos_close`, `_dos_getftime`, `_dos_setftime`, `filelength`, `lseek`).
//! Measured with `tools/measure_units.py --defines shipped`: 301 own live
//! lines, reaching only `RawFileClass` itself.
//!
//! The DOS API is spelled over stdio in `cpp/extracted/rawfile_td/rawfilestub.h`
//! -- the same trimming `bfiostub.h` applies to this class for the `bfiofile`
//! slice -- and both halves of the differential harness compile that same
//! stub, so what is compared is the module's own logic. Three DOS-only pieces
//! have no stdio spelling and are documented in the stub: the share mode, the
//! critical-error flag, and `_dos_read`'s error return (a stream read cannot
//! tell a hard error from end of file, so the module's `actual != desired`
//! test ends the loop, which is the branch the shipped code takes at EOF).
//!
//! The two `_dos_*ftime` calls have no stdio spelling either, so they route
//! at `cnc_dos_getftime`/`cnc_dos_setftime` below: real implementations over
//! `fstat`/`futimens`, converting between the DOS packed date/time word and
//! the file's mtime. The C++ half links the same symbols out of this crate's
//! staticlib, so both halves read and write the same word.
//!
//! What the pre-pass costs, documented rather than hidden (see
//! `tools/prepare_rawfile_td.py`): `wwfile.h`'s data-less `FileClass` ABC is
//! dropped and the class de-virtualised, because with the base in place
//! cpp2rust lowers an empty impl and drops every body; the filename member
//! is a plain pointer instead of `char const * const` re-assigned through a
//! cast; `Allocated` is a `bool` instead of a one-bit field; Win32 `long` is
//! pinned to 32 bits. The ABC has no state, so no behaviour of this module
//! depends on the dispatch that goes.
//!
//! Shipped surprises the tests pin rather than assume:
//!
//! * `Open` loops forever when the open keeps failing: `Error` is a no-op in
//!   this build, so the retry `continue` never exits. Opening a missing file
//!   for read (or with an unrecognised rights value) therefore hangs, on both
//!   halves alike. `Is_Available` is the probing member that does not.
//! * `Size` on an unbiased file *sets* `BiasLength` to the file size as a
//!   side effect, so a later `Seek`/`Read`/`Write` runs biased, and a second
//!   `Size` after the file changed underneath returns the stale length.
//! * `Read`/`Write` on a closed file open it transiently and close it again;
//!   a transient `Write` opens with `WRITE`, which truncates the file.
//! * `Set_Date_Time` on an open file only takes effect when `Rights == READ`;
//!   opened for write it falls through and returns false.
//! * `Seek` on a closed file calls the raw seek on a null handle.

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
    use super::{cnc_dos_getftime, cnc_dos_setftime};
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

/// A disk file object: `RawFileClass` over the stdio-spelled DOS API.
///
/// The wrapper owns the C++ object and nothing else. The filename string is
/// the object's own once `Set_Name` has strdup'd it; the filename
/// constructor borrows the caller's string, exactly as the original does, so
/// `with_name` leaks its `CString` to keep that borrow valid for the object's
/// lifetime (and the object, seeing `Allocated == false`, never frees it).
pub struct RawFile {
    raw: generated::RawFileClass,
}

fn c_str_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe {
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(ptr.cast::<u8>(), len)).into_owned()
    }
}

impl RawFile {
    /// `RawFileClass(void)`: a null file object -- no handle, no filename,
    /// `Rights(READ)`, unbiased.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::RawFileClass::default_construct(&mut raw) };
        Self { raw }
    }

    /// `RawFileClass(char const *filename)`: named, closed, `Rights(0)`,
    /// unbiased. The string is borrowed, not copied -- see the type docs.
    pub fn with_name(filename: &str) -> Self {
        let owned = std::ffi::CString::new(filename.split('\0').next().unwrap_or(""))
            .expect("a filename with no NUL");
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::RawFileClass::construct_1(&mut raw, owned.into_raw()) };
        Self { raw }
    }

    /// `File_Name`: the associated filename, or empty when there is none.
    pub fn file_name(&self) -> String {
        unsafe { c_str_to_string(generated::RawFileClass::File_Name(&self.raw)) }
    }

    /// `Set_Name`: assign (a copy of) `filename`; `None` clears the name.
    /// Returns the name now associated, or `None` when there is none.
    pub fn set_name(&mut self, filename: Option<&str>) -> Option<String> {
        let ptr = match filename {
            None => unsafe { generated::RawFileClass::Set_Name(&mut self.raw, std::ptr::null()) },
            Some(name) => {
                let owned = std::ffi::CString::new(name.split('\0').next().unwrap_or(""))
                    .expect("a filename with no NUL");
                unsafe { generated::RawFileClass::Set_Name(&mut self.raw, owned.as_ptr()) }
            }
        };
        if ptr.is_null() {
            None
        } else {
            Some(c_str_to_string(ptr))
        }
    }

    /// `Open(int rights)`. WARNING, shipped behaviour: if the open keeps
    /// failing this never returns -- see the module docs.
    pub fn open(&mut self, rights: i32) -> bool {
        unsafe { generated::RawFileClass::Open_13(&mut self.raw, rights) != 0 }
    }

    /// `Open(char const *filename, int rights)`: `Set_Name`, then `Open`.
    pub fn open_named(&mut self, filename: &str, rights: i32) -> bool {
        let owned = std::ffi::CString::new(filename.split('\0').next().unwrap_or(""))
            .expect("a filename with no NUL");
        unsafe { generated::RawFileClass::Open_12(&mut self.raw, owned.as_ptr(), rights) != 0 }
    }

    /// `Is_Available`: whether the named file can be opened. With `forced`
    /// it opens and closes it on the spot.
    pub fn is_available(&mut self, forced: bool) -> bool {
        // `Is_Available` opens and closes the file, so it takes `&mut self`
        // like the C++ method's `this`: a `*mut` derived from a shared
        // reference would let the compiler keep the handle value it first
        // read across the open that follows.
        unsafe { generated::RawFileClass::Is_Available(&mut self.raw, i32::from(forced)) != 0 }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe { generated::RawFileClass::Is_Open(&self.raw) != 0 }
    }

    /// `Read`: on a closed file this opens it for read, reads, and closes it
    /// again. A zero-length read still runs that transient open.
    pub fn read(&mut self, dest: &mut [u8]) -> i32 {
        let mut dummy = 0u8;
        let ptr = if dest.is_empty() {
            &mut dummy as *mut u8 as *mut c_void
        } else {
            dest.as_mut_ptr() as *mut c_void
        };
        unsafe { generated::RawFileClass::Read(&mut self.raw, ptr, dest.len() as i32) }
    }

    /// `Write`: on a closed file this opens it for write -- truncating it --
    /// writes, and closes it again.
    pub fn write(&mut self, src: &[u8]) -> i32 {
        let dummy = 0u8;
        let ptr = if src.is_empty() {
            &dummy as *const u8 as *const c_void
        } else {
            src.as_ptr() as *const c_void
        };
        unsafe { generated::RawFileClass::Write(&mut self.raw, ptr, src.len() as i32) }
    }

    /// `Seek`: biased to `[BiasStart, BiasStart + BiasLength)` when a bias is
    /// set, clamped at both ends.
    pub fn seek(&mut self, pos: i32, dir: i32) -> i32 {
        unsafe { generated::RawFileClass::Seek(&mut self.raw, pos, dir) }
    }

    /// `Size`: the (biased) length. On an unbiased file this also *sets* the
    /// bias length to the file size -- see the module docs.
    pub fn size(&mut self) -> i32 {
        // `Size` writes `BiasLength` (and may open and close the file), so
        // it takes `&mut self` -- see `is_available`.
        unsafe { generated::RawFileClass::Size(&mut self.raw) }
    }

    /// `Close`.
    pub fn close(&mut self) {
        unsafe { generated::RawFileClass::Close(&mut self.raw) }
    }

    /// `Create`: truncate (or create) the named file, then close it.
    pub fn create(&mut self) -> bool {
        unsafe { generated::RawFileClass::Create(&mut self.raw) != 0 }
    }

    /// `Delete`: remove the named file from disk.
    pub fn delete(&mut self) -> bool {
        unsafe { generated::RawFileClass::Delete(&mut self.raw) != 0 }
    }

    /// `Bias`: make the sub-portion starting at `start` appear as the whole
    /// file. `start == 0` resets the bias, whatever `length` says.
    pub fn bias(&mut self, start: i32, length: i32) {
        unsafe { generated::RawFileClass::Bias(&mut self.raw, start, length) }
    }

    /// `Get_Date_Time`: the packed DOS date/time of the last modification,
    /// or zero when the file is unavailable or the time cannot be read.
    pub fn get_date_time(&mut self) -> u32 {
        // On a closed file this opens and closes it, so it takes `&mut self`
        // -- see `is_available`.
        unsafe { generated::RawFileClass::Get_Date_Time(&mut self.raw) }
    }

    /// `Set_Date_Time`: stamp the packed DOS date/time. On an open file this
    /// only takes effect when `Rights == READ` -- see the module docs.
    pub fn set_date_time(&mut self, datetime: u32) -> bool {
        unsafe { generated::RawFileClass::Set_Date_Time(&mut self.raw, datetime) }
    }

    /// `Error`: a no-op in this build (the shipped body is empty); it exists
    /// so callers written against the interface have somewhere to stand.
    pub fn error(&mut self, code: i32) {
        unsafe { generated::RawFileClass::Error(&mut self.raw, code, 0, std::ptr::null()) }
    }

    /// The access rights the file was last opened with.
    pub fn rights(&self) -> i32 {
        self.raw.Rights
    }

    /// The bias start, in bytes.
    pub fn bias_start(&self) -> i32 {
        self.raw.BiasStart
    }

    /// The bias length in bytes, or -1 when unbiased.
    pub fn bias_length(&self) -> i32 {
        self.raw.BiasLength
    }
}

impl Default for RawFile {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RawFile {
    fn drop(&mut self) {
        // `~RawFileClass`: close, then free the filename when the object
        // allocated it (`Set_Name`'s strdup). The normaliser strips the
        // destructor, so the wrapper re-emits the same body.
        unsafe {
            generated::RawFileClass::Close(&mut self.raw);
            if self.raw.Allocated && !self.raw.Filename.is_null() {
                cnc_support::libcshim::cnc_free(self.raw.Filename as *mut c_void);
                self.raw.Filename = std::ptr::null();
                self.raw.Allocated = false;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The DOS date/time calls stdio cannot spell (`rawfilestub.h` routes the
// `_dos_*ftime` helpers here). Both halves of the differential harness link
// these symbols, so the word each side reads is the word the other wrote.
// DOS packs (date << 16) | time; date is day | month << 5 | (year-1980) << 9,
// time is second/2 | minute << 5 | hour << 11. Zero is success, matching the
// DOS convention the module branches on.
// ---------------------------------------------------------------------------

#[repr(C)]
struct Tm {
    tm_sec: i32,
    tm_min: i32,
    tm_hour: i32,
    tm_mday: i32,
    tm_mon: i32,
    tm_year: i32,
    tm_wday: i32,
    tm_yday: i32,
    tm_isdst: i32,
    tm_gmtoff: i64,
    tm_zone: *const c_char,
}

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}

extern "C" {
    fn fileno(stream: *mut c_void) -> i32;
    fn futimens(fd: i32, times: *const Timespec) -> i32;
    fn localtime_r(timep: *const i64, result: *mut Tm) -> *mut Tm;
    fn mktime(tm: *mut Tm) -> i64;
}

/// The UTIME_OMIT sentinel for `futimens`: leave that timestamp alone.
const UTIME_OMIT: i64 = (1 << 30) - 2;

fn fd_of(handle: *mut c_void) -> i32 {
    if handle.is_null() {
        return -1;
    }
    unsafe { fileno(handle) }
}

/// `_dos_getftime`: pack the handle's mtime into DOS date/time words.
/// Returns 0 on success, 1 on failure.
///
/// # Safety
/// `handle` must be a live `FILE *` from the DOS shim (or null); `date` and
/// `time` must be writable, or null to fail.
#[no_mangle]
pub unsafe extern "C" fn cnc_dos_getftime(
    handle: *mut c_void,
    date: *mut u16,
    time: *mut u16,
) -> i32 {
    if date.is_null() || time.is_null() {
        return 1;
    }
    let fd = fd_of(handle);
    if fd < 0 {
        return 1;
    }
    let file: std::mem::ManuallyDrop<std::fs::File> =
        std::mem::ManuallyDrop::new(std::os::unix::io::FromRawFd::from_raw_fd(fd));
    let Ok(mtime) = file.metadata().and_then(|m| m.modified()) else {
        return 1;
    };
    let Ok(dur) = mtime.duration_since(std::time::UNIX_EPOCH) else {
        return 1;
    };
    let secs = dur.as_secs() as i64;
    let mut tm = Tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    };
    if localtime_r(&secs, &mut tm).is_null() {
        return 1;
    }
    let year = tm.tm_year - 80;
    if !(0..=127).contains(&year) || !(1..=12).contains(&(tm.tm_mon + 1)) {
        return 1;
    }
    *date = (tm.tm_mday as u16) | (((tm.tm_mon + 1) as u16) << 5) | ((year as u16) << 9);
    *time = ((tm.tm_sec / 2) as u16) | ((tm.tm_min as u16) << 5) | ((tm.tm_hour as u16) << 11);
    0
}

/// `_dos_setftime`: stamp the handle's mtime from DOS date/time words,
/// leaving the atime alone. Returns 0 on success, 1 on failure.
///
/// # Safety
/// `handle` must be a live `FILE *` from the DOS shim (or null).
#[no_mangle]
pub unsafe extern "C" fn cnc_dos_setftime(handle: *mut c_void, date: u16, time: u16) -> i32 {
    let fd = fd_of(handle);
    if fd < 0 {
        return 1;
    }
    let day = (date & 0x1f) as i32;
    let month = ((date >> 5) & 0xf) as i32;
    let year = ((date >> 9) & 0x7f) as i32;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return 1;
    }
    let mut tm = Tm {
        tm_sec: ((time & 0x1f) as i32) * 2,
        tm_min: ((time >> 5) & 0x3f) as i32,
        tm_hour: ((time >> 11) & 0x1f) as i32,
        tm_mday: day,
        tm_mon: month - 1,
        tm_year: 1980 + year - 1900,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: -1,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    };
    let secs = mktime(&mut tm);
    if secs < 0 {
        return 1;
    }
    let times = [
        Timespec {
            tv_sec: 0,
            tv_nsec: UTIME_OMIT,
        },
        Timespec {
            tv_sec: secs,
            tv_nsec: 0,
        },
    ];
    if futimens(fd, times.as_ptr()) != 0 {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

fn copy_name_out(name: &str, out: *mut c_char, capacity: i32) -> i32 {
    let bytes = name.as_bytes();
    let take = std::cmp::min(capacity.max(0) as usize, bytes.len());
    if !out.is_null() && take > 0 {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast(), take) };
    }
    if (take as i32) < capacity && !out.is_null() {
        unsafe { *out.add(take) = 0 };
        return take as i32 + 1;
    }
    take as i32
}

fn read_c_name(ptr: *const c_char) -> String {
    c_str_to_string(ptr)
}

/// `RawFileClass(void)`.
///
/// # Safety
/// Nothing; a null file object is a legal empty one.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_create() -> *mut RawFile {
    Box::into_raw(Box::new(RawFile::new()))
}

/// `RawFileClass(char const *)`.
///
/// # Safety
/// `filename` must be a NUL-terminated string, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_create_named(filename: *const c_char) -> *mut RawFile {
    Box::into_raw(Box::new(RawFile::with_name(&read_c_name(filename))))
}

/// # Safety
/// `handle` must come from one of the constructors, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_destroy(handle: *mut RawFile) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `File_Name`.
///
/// # Safety
/// `handle` must be live; `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_file_name(
    handle: *const RawFile,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let Some(f) = handle.as_ref() else { return 0 };
    copy_name_out(&f.file_name(), out, capacity)
}

/// `Set_Name`.
///
/// # Safety
/// `handle` must be live; `filename` a NUL-terminated string or null;
/// `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_set_name(
    handle: *mut RawFile,
    filename: *const c_char,
    out: *mut c_char,
    capacity: i32,
) -> i32 {
    let Some(f) = handle.as_mut() else { return 0 };
    let got = if filename.is_null() {
        f.set_name(None)
    } else {
        f.set_name(Some(&read_c_name(filename)))
    };
    copy_name_out(got.as_deref().unwrap_or(""), out, capacity)
}

/// `Is_Available(int forced)`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_is_available(handle: *mut RawFile, forced: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.is_available(forced != 0)),
        None => 0,
    }
}

/// `Is_Open`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_is_open(handle: *const RawFile) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_open()))
}

/// `Open(int rights)`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_open(handle: *mut RawFile, rights: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.open(rights)),
        None => 0,
    }
}

/// `Open(char const *, int rights)`.
///
/// # Safety
/// `handle` must be live; `filename` a NUL-terminated string, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_open_named(
    handle: *mut RawFile,
    filename: *const c_char,
    rights: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            if filename.is_null() {
                i32::from(f.open_named("", rights))
            } else {
                let name = read_c_name(filename);
                i32::from(f.open_named(&name, rights))
            }
        }
        None => 0,
    }
}

/// `Create`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_create_file(handle: *mut RawFile) -> i32 {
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
pub unsafe extern "C" fn cnc_rawfile_td_delete(handle: *mut RawFile) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.delete()),
        None => 0,
    }
}

/// `Read`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_read(
    handle: *mut RawFile,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            let slice = if out.is_null() || len <= 0 {
                &mut []
            } else {
                std::slice::from_raw_parts_mut(out.cast::<u8>(), len as usize)
            };
            // A zero-length read still runs the transient open; route it
            // through the wrapper's own empty handling rather than skipping.
            if len <= 0 {
                f.read(&mut [])
            } else {
                f.read(slice)
            }
        }
        None => 0,
    }
}

/// `Write`.
///
/// # Safety
/// `handle` must be live and `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_write(
    handle: *mut RawFile,
    src: *const c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            let slice = if src.is_null() || len <= 0 {
                &[]
            } else {
                std::slice::from_raw_parts(src.cast::<u8>(), len as usize)
            };
            f.write(slice)
        }
        None => 0,
    }
}

/// `Seek`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_seek(handle: *mut RawFile, pos: i32, dir: i32) -> i32 {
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
pub unsafe extern "C" fn cnc_rawfile_td_size(handle: *mut RawFile) -> i32 {
    match handle.as_mut() {
        Some(f) => f.size(),
        None => 0,
    }
}

/// `Close`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_close(handle: *mut RawFile) {
    if let Some(f) = handle.as_mut() {
        f.close();
    }
}

/// `Bias`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_bias(handle: *mut RawFile, start: i32, length: i32) {
    if let Some(f) = handle.as_mut() {
        f.bias(start, length);
    }
}

/// `Get_Date_Time`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_get_date_time(handle: *mut RawFile) -> u32 {
    match handle.as_mut() {
        Some(f) => f.get_date_time(),
        None => 0,
    }
}

/// `Set_Date_Time`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_set_date_time(handle: *mut RawFile, datetime: u32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.set_date_time(datetime)),
        None => 0,
    }
}

/// `Error` (a no-op in this build).
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_error(handle: *mut RawFile, code: i32) {
    if let Some(f) = handle.as_mut() {
        f.error(code);
    }
}

/// The `Rights` field, for the harness's state snapshot.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_rights(handle: *const RawFile) -> i32 {
    handle.as_ref().map_or(0, |f| f.rights())
}

/// The `BiasStart` field.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_bias_start(handle: *const RawFile) -> i32 {
    handle.as_ref().map_or(0, |f| f.bias_start())
}

/// The `BiasLength` field.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_rawfile_td_bias_length(handle: *const RawFile) -> i32 {
    handle.as_ref().map_or(0, |f| f.bias_length())
}
