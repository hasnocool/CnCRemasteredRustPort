//! `MixFileClass` from `TIBERIANDAWN/MIXFILE.CPP` -- the Tiberian Dawn MIX
//! archive reader.
//!
//! This is the legacy format: a 6-byte header (`short count; long size;`), a
//! table of 12-byte index entries (`long CRC; long Offset; long Size;`, sorted
//! by signed CRC), and the embedded data. There is no digest and no encrypted
//! index here -- those are the Red Alert `mixfile` crate's format, and its
//! constants must not be carried over: the header is 6 bytes, not the extended
//! 4-byte prefix plus header, and `MixFileClass` has no flags at all.
//!
//! The module reads its archives through `FileStub`, the POSIX equivalent of
//! the six `CCFileClass` members it uses, and it derives from `LinkClass` --
//! the shipped `link.h`/`link.cpp` list closure is translated with it, so the
//! static list of open archives is the same last-in list the original keeps.
//!
//! What the translation needed lives in `tools/prepare_mixfile_td.py` /
//! `tools/patch_mixfile_td_output.py`: the Win32 `long` pin (every offset and
//! size is 32 bits, and the 6-byte header depends on it), the packed header,
//! the hoisted `LinkClass` fields (cpp2rust drops the base), the list
//! overload numbering, and the `DataSize` array frees. The destructor is
//! re-emitted here, over the hoisted links, the way the Red Alert crate does.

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
    use cnc_support::{libcshim::*, postfix::*};
    include!("generated.rs");

    /// `~FileStub`: the C++ stub object closes its handle and frees the name
    /// it strdup'd. cpp2rust drops destructors, so the shape is re-emitted.
    impl Drop for FileStub {
        fn drop(&mut self) {
            unsafe {
                if !self.Handle.is_null() {
                    cnc_fclose(self.Handle);
                    self.Handle = std::ptr::null_mut();
                }
                if !self.Name.is_null() {
                    cnc_free(self.Name as *mut c_void);
                    self.Name = std::ptr::null_mut();
                }
            }
        }
    }

    /// `~MixFileClass`: free the filename, the cached data block (`new
    /// char[DataSize]`) and the index table (`new SubBlock[Count]`), then
    /// unlink the node exactly as the shipped destructor does.
    impl Drop for MixFileClass {
        fn drop(&mut self) {
            unsafe {
                if !self.Filename.is_null() {
                    cnc_free(self.Filename as *mut c_void);
                    self.Filename = std::ptr::null();
                }
                if !self.Data.is_null() {
                    let len = self.DataSize.max(0) as usize;
                    drop(Box::from_raw(std::slice::from_raw_parts_mut(
                        self.Data as *mut c_char,
                        len,
                    )));
                    self.Data = std::ptr::null_mut();
                }
                if !self.Buffer.is_null() {
                    let len = self.Count.max(0) as usize;
                    drop(Box::from_raw(std::slice::from_raw_parts_mut(
                        self.Buffer,
                        len,
                    )));
                    self.Buffer = std::ptr::null_mut();
                }

                let first = *First_6_get_mut();
                if std::ptr::eq(first, self as *mut Self) {
                    *First_6_get_mut() =
                        LinkClass::Get_Next(&*(self as *const Self as *const LinkClass))
                            as *mut MixFileClass;
                } else {
                    LinkClass::Remove(&mut *(self as *mut Self as *mut LinkClass));
                }
            }
        }
    }
}

/// Where one embedded file lives (`MixFileClass::Offset`).
///
/// `offset` is the block's offset relative to the data section while the
/// archive is uncached; the shipped `Offset` adds the header and index sizes
/// unless the archive is cached, and so does this wrapper. `cached` records
/// whether the data block was resident (the shipped `realptr` decision).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Placement {
    /// Offset of the file's first byte, in the shipped units.
    pub offset: i32,
    /// Size in bytes.
    pub size: i32,
    /// Whether the archive's data section was cached (a RAM pointer was set).
    pub cached: i32,
}

/// Why a nested archive would not open: the inner's name, as it was looked up
/// in the outer, and what failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedMixError {
    /// The inner's name as it was looked up in the outer.
    pub inner: String,
    /// What failed.
    pub reason: String,
}

impl std::fmt::Display for NestedMixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.inner, self.reason)
    }
}

impl std::error::Error for NestedMixError {}

/// Opening a nested archive: one entry's bytes, opened as an archive of their
/// own.
pub type NestedMixResult<T> = Result<T, NestedMixError>;

/// A MIX archive: its index, and (after `cache`) its data.
pub struct MixFile {
    raw: Box<generated::MixFileClass>,
    linked: bool,
}

fn list_contains(target: &generated::MixFileClass) -> bool {
    unsafe {
        let mut ptr = *generated::First_6_get_mut();
        while !ptr.is_null() {
            if std::ptr::eq(ptr, target as *const generated::MixFileClass) {
                return true;
            }
            ptr = generated::LinkClass::Get_Next(
                &*(ptr as *const generated::MixFileClass as *const generated::LinkClass),
            ) as *mut generated::MixFileClass;
        }
    }
    false
}

fn c_string(name: &str) -> CString {
    CString::new(name.as_bytes()).unwrap_or_default()
}

impl MixFile {
    /// `MixFileClass(char const *filename)`: parse the header and index. A
    /// missing file leaves the object unlinked, exactly like the original.
    pub fn open(filename: &str) -> Self {
        let name = c_string(filename);
        let mut raw: Box<generated::MixFileClass> = Box::new(unsafe { std::mem::zeroed() });
        unsafe { generated::MixFileClass::construct(&mut *raw, name.as_ptr()) };
        let linked = list_contains(&raw);
        Self { raw, linked }
    }

    /// Whether the constructor reached the point of linking the object --
    /// which it does only after the archive header has been read.
    pub fn is_linked(&self) -> bool {
        self.linked
    }

    /// `Count`: the number of embedded files.
    pub fn count(&self) -> i32 {
        self.raw.Count
    }

    /// `DataSize`: the size of the data section.
    pub fn data_size(&self) -> i32 {
        self.raw.DataSize
    }

    /// The filename the constructor remembered (`Filename`).
    pub fn filename(&self) -> Option<&CStr> {
        if self.raw.Filename.is_null() {
            None
        } else {
            Some(unsafe { CStr::from_ptr(self.raw.Filename) })
        }
    }

    /// One index entry as `(CRC, Offset, Size)`.
    pub fn entry(&self, index: i32) -> Option<(i32, i32, i32)> {
        if index < 0 || index >= self.raw.Count || self.raw.Buffer.is_null() {
            return None;
        }
        let block = unsafe { &*self.raw.Buffer.add(index as usize) };
        Some((block.CRC, block.Offset, block.Size))
    }

    /// Every index entry, in the shipped (CRC-sorted) order.
    pub fn entries(&self) -> Vec<(i32, i32, i32)> {
        (0..self.raw.Count.max(0))
            .filter_map(|index| self.entry(index))
            .collect()
    }

    /// `Cache(void)`: load the data section. A missing archive returns false.
    pub fn cache(&mut self) -> bool {
        unsafe { generated::MixFileClass::Cache_6(&mut *self.raw) }
    }

    /// Whether the data section is resident.
    pub fn is_cached(&self) -> bool {
        !self.raw.Data.is_null()
    }

    /// `Free(void)`: drop the cached data block, keep the index.
    pub fn free(&mut self) {
        unsafe { generated::MixFileClass::Free_5(&mut *self.raw) }
    }

    /// The cached data, if `cache` has run.
    pub fn cached_data(&self) -> Option<&[u8]> {
        if self.raw.Data.is_null() {
            return None;
        }
        let len = self.raw.DataSize.max(0) as usize;
        Some(unsafe { std::slice::from_raw_parts(self.raw.Data as *const u8, len) })
    }

    /// One byte of the cached data; -1 when not cached or out of range.
    pub fn byte_at(&self, index: i32) -> i32 {
        match self.cached_data() {
            Some(data) if index >= 0 && (index as usize) < data.len() => {
                i32::from(data[index as usize])
            }
            _ => -1,
        }
    }

    /// Where the data section begins, from the start of the archive file:
    /// the 6-byte header plus the index table.
    pub fn data_start(&self) -> i32 {
        sub_block_size() * self.raw.Count + file_header_size()
    }

    /// The index row whose CRC is `crc`, for when only the id is known (the
    /// name that would have hashed to it is not at hand). The index is the
    /// shipped CRC-sorted table, so the lookup is the shipped `bsearch`
    /// order.
    pub fn entry_by_crc(&self, crc: i32) -> Option<(i32, i32, i32)> {
        let rows = self.entries();
        let i = rows.binary_search_by_key(&crc, |row| row.0).ok()?;
        rows.get(i).copied()
    }

    /// The bytes of the entry whose CRC is `crc`, out of the cached data
    /// section (so `cache` must have run).
    pub fn retrieve_by_crc(&self, crc: i32) -> Option<&[u8]> {
        let row = self.entry_by_crc(crc)?;
        let data = self.cached_data()?;
        let start = row.1.max(0) as usize;
        let end = start.checked_add(row.2.max(0) as usize)?;
        data.get(start..end)
    }

    /// Open a MIX that is stored inside another MIX: read `inner_name`'s bytes
    /// out of `outer` and open them as an archive of their own.
    ///
    /// The original's file layer does this by resolving `inner_name` through
    /// the outer archive and handing its bytes to the constructor (the
    /// module's constructor reads an archive through a file object --
    /// `MIXFILE.CPP`, `MixFileClass(filename)`); this is the same over a
    /// private temporary file, because the module opens archives by filename
    /// and its `Cache` re-reads the file by that name, which is why the
    /// temporary is left in place until the returned archive is dropped.
    ///
    /// A truncated inner archive -- whose header still claims a data section
    /// the entry's bytes do not hold -- is an error that names it.
    pub fn open_nested(outer: &mut Self, inner_name: &str) -> NestedMixResult<Self> {
        let row = outer.entry_by_crc(crc_of(inner_name)).ok_or_else(|| NestedMixError {
            inner: inner_name.to_owned(),
            reason: "not an entry of the outer archive".to_owned(),
        })?;
        if !outer.cache() {
            return Err(NestedMixError {
                inner: inner_name.to_owned(),
                reason: "the outer archive's data section could not be cached".to_owned(),
            });
        }
        let Some(data) = outer.cached_data() else {
            return Err(NestedMixError {
                inner: inner_name.to_owned(),
                reason: "the outer archive's data section is not cached".to_owned(),
            });
        };
        let start = row.1.max(0) as usize;
        let end = match start.checked_add(row.2.max(0) as usize) {
            Some(end) => end,
            None => {
                return Err(NestedMixError {
                    inner: inner_name.to_owned(),
                    reason: "the entry's offsets overflow".to_owned(),
                })
            }
        };
        let blob = match data.get(start..end) {
            Some(blob) => blob,
            None => {
                return Err(NestedMixError {
                    inner: inner_name.to_owned(),
                    reason: "the entry's offsets run past the cached data section".to_owned(),
                })
            }
        };
        let path = nested_stage_path(crc_of(inner_name));
        if let Err(io) = std::fs::write(&path, blob) {
            return Err(NestedMixError {
                inner: inner_name.to_owned(),
                reason: format!("the inner archive could not be staged: {io}"),
            });
        }
        let file = Self::open(path.to_str().expect("the staged path is ASCII"));
        if !file.is_linked() {
            return Err(NestedMixError {
                inner: inner_name.to_owned(),
                reason: "the inner archive's header is not readable".to_owned(),
            });
        }
        let extent = file.data_start().max(0) as usize + file.data_size().max(0) as usize;
        if extent > blob.len() {
            return Err(NestedMixError {
                inner: inner_name.to_owned(),
                reason: format!(
                    "the inner archive's data section runs {extent} bytes but the entry holds {} (truncated)",
                    blob.len()
                ),
            });
        }
        Ok(file)
    }
}

/// The staged-file name of a nested open, keyed by the inner's name CRC so
/// nested opens of the same inner never clobber each other's staging while
/// both are open.
fn nested_stage_path(crc: i32) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cnc_mixfile_td_nested_{crc:08x}.mix"))
}

/// `Offset`'s name hash: the CRC over the upper-cased name, exactly as the
/// shipped `Offset` computes it before its `bsearch`. Public because the
/// crate's CRC-keyed API hands its ids back out to callers and the
/// nested-archive staging is keyed by the same one.
pub fn crc_of(name: &str) -> i32 {
    let upper = name.to_ascii_uppercase();
    crc(upper.as_bytes()) as i32
}

/// `Calculate_CRC`: the hash `Offset` keys every index entry by.
pub fn crc(data: &[u8]) -> u32 {
    unsafe { generated::Calculate_CRC_9(data.as_ptr().cast(), data.len() as i32) as u32 }
}

/// `MixFileClass::Offset(filename, ...)`: search the open archives for the
/// file, returning its placement. `None` means no archive had it.
pub fn offset(filename: &str) -> Option<Placement> {
    let name = c_string(filename);
    let mut placement = Placement::default();
    let mut realptr: *mut c_void = std::ptr::null_mut();
    let found = unsafe {
        generated::MixFileClass::Offset_8(
            name.as_ptr(),
            &mut realptr,
            std::ptr::null_mut(),
            &mut placement.offset,
            &mut placement.size,
        )
    };
    if !found {
        return None;
    }
    placement.cached = i32::from(!realptr.is_null());
    Some(placement)
}

/// `MixFileClass::Retrieve`: the RAM pointer, or null when not cached.
pub fn retrieve(filename: &str) -> *const c_void {
    let name = c_string(filename);
    unsafe { generated::MixFileClass::Retrieve(name.as_ptr()) }
}

/// `MixFileClass::Free(char const *)`: uncache a named archive.
pub fn free_named(filename: &str) -> bool {
    let name = c_string(filename);
    unsafe { generated::MixFileClass::Free_3(name.as_ptr()) }
}

/// `MixFileClass::Cache(char const *)`: cache a named archive.
pub fn cache_named(filename: &str) -> bool {
    let name = c_string(filename);
    unsafe { generated::MixFileClass::Cache_7(name.as_ptr()) }
}

/// The shipped header layout, so the differential harness and the tests can
/// compare it against `sizeof` on the C++ side.
pub fn file_header_size() -> i32 {
    std::mem::size_of::<generated::MixFileClass_FileHeader>() as i32
}

/// The shipped index-entry layout (`MixFileClass::SubBlock`).
pub fn sub_block_size() -> i32 {
    std::mem::size_of::<generated::MixFileClass_SubBlock>() as i32
}

// ---------------------------------------------------------------------------
// C ABI boundary for the differential harness.
// ---------------------------------------------------------------------------

/// The `Placement` the C harness reads.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CncMixfileTdPlacement {
    pub offset: i32,
    pub size: i32,
    pub cached: i32,
}

/// `MixFileClass(char const *)`.
///
/// # Safety
/// `filename` must be a NUL-terminated C string, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_open(filename: *const c_char) -> *mut MixFile {
    if filename.is_null() {
        return std::ptr::null_mut();
    }
    let text = CStr::from_ptr(filename).to_string_lossy().into_owned();
    Box::into_raw(Box::new(MixFile::open(&text)))
}

/// # Safety
/// `handle` must come from `cnc_mixfile_td_open`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_destroy(handle: *mut MixFile) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// Whether the constructor linked the object into the archive list.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_is_linked(handle: *const MixFile) -> i32 {
    handle.as_ref().map_or(0, |mix| i32::from(mix.is_linked()))
}

/// `MixFileClass::Count`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_count(handle: *const MixFile) -> i32 {
    handle.as_ref().map_or(0, |mix| mix.count())
}

/// `MixFileClass::DataSize`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_data_size(handle: *const MixFile) -> i32 {
    handle.as_ref().map_or(0, |mix| mix.data_size())
}

/// The remembered filename, or null.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_filename(handle: *const MixFile) -> *const c_char {
    match handle.as_ref().and_then(|mix| mix.filename()) {
        Some(name) => name.as_ptr(),
        None => std::ptr::null(),
    }
}

/// Write the index as `(CRC, Offset, Size)` triplets. Returns the number of
/// entries written (at most `capacity`).
///
/// # Safety
/// `handle` must be live; `out` must hold `3 * capacity` `i32`s.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_entries(
    handle: *const MixFile,
    out: *mut i32,
    capacity: i32,
) -> i32 {
    let Some(mix) = handle.as_ref() else {
        return 0;
    };
    if out.is_null() || capacity <= 0 {
        return 0;
    }
    let mut written = 0;
    for index in 0..mix.count().min(capacity) {
        if let Some((crc, offset, size)) = mix.entry(index) {
            let base = out.add((written * 3) as usize);
            base.write(crc);
            base.add(1).write(offset);
            base.add(2).write(size);
            written += 1;
        }
    }
    written
}

/// `Cache(void)`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_cache(handle: *mut MixFile) -> i32 {
    handle.as_mut().map_or(0, |mix| i32::from(mix.cache()))
}

/// Whether the data section is resident.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_is_cached(handle: *const MixFile) -> i32 {
    handle.as_ref().map_or(0, |mix| i32::from(mix.is_cached()))
}

/// `Free(void)`: drop the cached data block. Always reports success, as the
/// shipped void function does.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_free(handle: *mut MixFile) -> i32 {
    if let Some(mix) = handle.as_mut() {
        mix.free();
        1
    } else {
        0
    }
}

/// One byte of the cached data, or -1.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_byte_at(handle: *const MixFile, index: i32) -> i32 {
    handle.as_ref().map_or(-1, |mix| mix.byte_at(index))
}

/// `MixFileClass::Offset` across the archives this crate's side opened.
///
/// # Safety
/// `filename` must be a NUL-terminated C string; `placement` may be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_offset(
    filename: *const c_char,
    placement: *mut CncMixfileTdPlacement,
) -> i32 {
    if filename.is_null() {
        return 0;
    }
    let text = CStr::from_ptr(filename).to_string_lossy().into_owned();
    match offset(&text) {
        Some(found) => {
            if let Some(out) = placement.as_mut() {
                out.offset = found.offset;
                out.size = found.size;
                out.cached = found.cached;
            }
            1
        }
        None => 0,
    }
}

/// `MixFileClass::Retrieve`.
///
/// # Safety
/// `filename` must be a NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_retrieve(filename: *const c_char) -> *const c_void {
    if filename.is_null() {
        return std::ptr::null();
    }
    let text = CStr::from_ptr(filename).to_string_lossy().into_owned();
    retrieve(&text)
}

/// `MixFileClass::Free(char const *)`.
///
/// # Safety
/// `filename` must be a NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_free_named(filename: *const c_char) -> i32 {
    if filename.is_null() {
        return 0;
    }
    let text = CStr::from_ptr(filename).to_string_lossy().into_owned();
    i32::from(free_named(&text))
}

/// `Calculate_CRC`, so the harness can prove both sides hash the same way.
///
/// # Safety
/// `buffer` must point at `length` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_td_crc(buffer: *const c_void, length: i32) -> i32 {
    if buffer.is_null() || length < 0 {
        return 0;
    }
    let bytes = std::slice::from_raw_parts(buffer as *const u8, length as usize);
    crc(bytes) as i32
}

/// `sizeof(FileHeader)` on the Rust side: the shipped TD value is 6.
#[no_mangle]
pub extern "C" fn cnc_mixfile_td_file_header_size() -> i32 {
    file_header_size()
}

/// `sizeof(SubBlock)` on the Rust side: the shipped TD value is 12.
#[no_mangle]
pub extern "C" fn cnc_mixfile_td_sub_block_size() -> i32 {
    sub_block_size()
}
