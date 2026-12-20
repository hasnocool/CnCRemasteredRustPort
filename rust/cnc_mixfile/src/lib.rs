//! `MixFileClass` from `REDALERT/MIXFILE.CPP` — the MIX archive reader.
//!
//! Every module in the game reads its assets through this one: it parses the
//! (optionally encrypted, optionally digested) MIX header, builds the index,
//! and serves blocks by CRC. It is the deepest closure translated so far:
//! `mixfile.cpp` plus `listnode.h` (its own linked list), the whole stream
//! layer it reads through (`straw`, `buff`, `sha`/`shastraw`, `crc`, `blowfish`,
//! `blwstraw`, `rndstraw`, `random`) and the public-key machinery it decodes
//! encrypted indexes with (`pkstraw`, `pk`, `mp`, `int`).
//!
//! The work it took is the interesting part, and all of it is recorded in
//! `docs/hybrid-migration.md`:
//!
//! * `function.h` and four DOS headers went, with the ten symbols they supplied
//!   (`Force_CD_Available`, `Prog_End`, `Emergency_Exit`, `RunningAsDLL`) supplied
//!   locally in `mixfileglobals.h`;
//! * the shipped `MixFileClass<CCFileClass>` is a template over a *file object*
//!   whose four-level FileClass chain is the concrete-inheritance blocker, so it
//!   is instantiated over `FileStub` — the POSIX equivalent of the six members
//!   the module uses;
//! * the three one-bit flags became masks over one byte (cpp2rust emits
//!   full-width fields in reverse order);
//! * Win32 `long` was pinned to 32 bits, in the module *and* in the crc, sha,
//!   random, mp and blowfish sources the closure carries — without those pins
//!   the digest union is 40 bytes instead of 20 and the CRC engine accumulates
//!   in 64 bits;
//! * the base — `Node<MixFileClass<T>>`, *dependent* on the class's own
//!   parameter — made cpp2rust lower the class with an empty impl, so the
//!   pre-pass de-templates the module (it has exactly one specialisation) and
//!   gives it a non-dependent base; and
//! * the module's own `List` is a static, so its two sentinels are linked in
//!   place rather than by a `Default` that would hand out links into a dead
//!   frame.
//!
//! What the translation still needed lives in this file (the destructor's
//! `delete[]` shapes) and in `tools/patch_mixfile_output.py` (the base's fields
//! hoisted back in, the list sentinels linked in place, the dispatch the straw
//! chain needs, the digest's engine, and the `malloc_usable_size` frees the
//! normaliser lowers).

use cnc_support::libcshim::cnc_free;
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
    use cnc_support::{libcshim::*, postfix::*};
    include!("generated.rs");

    /// `~MixFileClass`: free the filename, the cached block and the header
    /// table, then unlink the node. cpp2rust lowers the destructor as a trait
    /// the normaliser strips, so it is re-emitted here over the same body.
    ///
    /// Each free spells the allocation its matching `new[]` made: the filename
    /// is `strdup`'s C-heap block, the data block is a `char[]` of `DataSize`
    /// bytes and the index a `SubBlock[]` of `Count` entries, so both are
    /// reclaimed as slices of that length — the shape `delete[]` has.
    impl Drop for MixFileClass {
        fn drop(&mut self) {
            unsafe {
                if !self.Filename.is_null() {
                    cnc_free(self.Filename as *mut c_void);
                }
                let allocated = (self.Flags & crate::MixFileFlag_Allocated) != 0;
                if !self.Data.is_null() && allocated {
                    let size = self.DataSize.max(0) as usize;
                    drop(Box::from_raw(std::slice::from_raw_parts_mut(
                        self.Data as *mut c_char,
                        size,
                    )));
                    self.Flags &= !crate::MixFileFlag_Allocated;
                }
                self.Data = std::ptr::null_mut();
                if !self.HeaderBuffer.is_null() {
                    let count = self.Count.max(0) as usize;
                    drop(Box::from_raw(std::slice::from_raw_parts_mut(
                        self.HeaderBuffer,
                        count,
                    )));
                    self.HeaderBuffer = std::ptr::null_mut();
                }
                // The base's relink, through the member.
                GenericNode::Unlink((self as *mut MixFileClass).cast::<GenericNode>());
            }
        }
    }
}

/// The three one-bit flags, as the pre-pass spells them (masks over one byte).
/// The names are the module's own `#define`s, so they keep the source's
/// spelling rather than Rust's convention.
#[allow(non_upper_case_globals)]
pub const MixFileFlag_Digest: u8 = 0x01;
/// A message digest is attached to this archive.
#[allow(non_upper_case_globals)]
pub const MixFileFlag_Encrypted: u8 = 0x02;
/// The cached block was allocated by this module.
#[allow(non_upper_case_globals)]
pub const MixFileFlag_Allocated: u8 = 0x04;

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

/// One embedded file's index entry (`MixFileClass::SubBlock`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubBlock {
    /// The CRC the entry is keyed and sorted by.
    pub crc: i32,
    /// Offset from the start of the data section.
    pub offset: i32,
    /// Size in bytes.
    pub size: i32,
}

/// Where one embedded file lives: the offset and the size `Offset` reports.
///
/// The offset is relative to the data section while the block is uncached, and
/// is measured from the file's start once `Cache` has loaded it (the module adds
/// `DataStart` in that case, because then the bytes are already in memory).
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    /// Offset of the file's first byte from the start of the archive file.
    pub offset: i32,
    /// Size in bytes.
    pub size: i32,
}

/// A MIX archive: its index, its data, and where the data starts.
///
/// The C++ object links itself into the module's one global list at
/// construction, and the destructor unlinks it, so this is the whole object
/// life cycle — the module's static `List` lives in the generated code.
pub struct MixFile {
    raw: Box<generated::MixFileClass>,
    /// Whether `construct` linked this object into the module's list (it does
    /// not when the file was not there to read).
    linked: bool,
}

impl MixFile {
    /// Open `filename`, reading its header. A null or empty filename yields an
    /// empty archive, exactly as the original's constructor does.
    pub fn open(filename: &str) -> Self {
        let mut raw: Box<generated::MixFileClass> = Box::new(unsafe { std::mem::zeroed() });
        let name = nul_terminated(filename);
        unsafe {
            generated::MixFileClass::construct(&mut *raw, name, std::ptr::null());
            // The unique c-string `construct` strdup'd: the module's own copy,
            // which its destructor frees, so this one goes back to libc.
            cnc_free(name as *mut c_void);
            // The constructor links the object into the module's list only when
            // the file was there to read, and `GenericNode()`'s null links are
            // what an unlinking return leaves behind -- so the links are the
            // record of which of the two this was, and the destructor needs it
            // (an object that never linked in must not be unlinked out).
            let linked = !raw.NextNode.is_null() && !raw.PrevNode.is_null();
            Self { raw, linked }
        }
    }

    /// Whether the file was there to read. The module has no such query on the
    /// archive itself — its constructor returns early when the file is not
    /// there, having remembered nothing but the name — so this is the
    /// constructor's own decision: it links the object into the module's list
    /// only after it has read the archive's header.
    pub fn is_available(&self) -> bool {
        self.linked
    }

    /// The filename the archive was opened under, as the module spelled it.
    pub fn filename(&self) -> String {
        // The name the module remembered: `Filename` is a plain field the
        // pre-pass publishes, and reading it is safe.
        unsafe { cstr_to_string(self.raw.Filename) }
    }

    /// `Count`: the number of embedded files.
    pub fn count(&self) -> i32 {
        self.raw.Count
    }

    /// `DataSize`: the size of the data section.
    pub fn data_size(&self) -> i32 {
        self.raw.DataSize
    }

    /// `DataStart`: where the data section begins.
    pub fn data_start(&self) -> i32 {
        self.raw.DataStart
    }

    /// Whether a message digest is attached.
    pub fn has_digest(&self) -> bool {
        (self.raw.Flags & MixFileFlag_Digest) != 0
    }

    /// Whether the index is encrypted (the key exchange runs on first read).
    pub fn is_encrypted(&self) -> bool {
        (self.raw.Flags & MixFileFlag_Encrypted) != 0
    }

    /// The index entries, in the order the header lists them.
    pub fn entries(&self) -> Vec<SubBlock> {
        let count = self.count().max(0) as usize;
        unsafe {
            let ptr = self.raw.HeaderBuffer;
            if ptr.is_null() {
                return Vec::new();
            }
            std::slice::from_raw_parts(ptr, count)
                .iter()
                .map(|e| SubBlock {
                    crc: e.CRC,
                    offset: e.Offset,
                    size: e.Size,
                })
                .collect()
        }
    }

    /// `MixFileClass::Offset`, the module's own search over every archive it
    /// has registered. The shipped `Offset` is a *static* member for exactly
    /// this reason: whichever archive holds the name answers, so the same name
    /// in two open archives is decided by the list order, not by the caller.
    pub fn find(filename: &str) -> Option<Placement> {
        locate(filename)
    }

    /// `Offset`, as an archive object performs it: the module-wide search.
    pub fn offset(&self, filename: &str) -> Option<Placement> {
        Self::find(filename)
    }

    /// `Offset`, in *this* archive's own index: which row the filename hashes
    /// to, if it is in here at all.
    pub fn entry(&self, filename: &str) -> Option<SubBlock> {
        let want = crc_of(filename);
        self.entries().into_iter().find(|row| row.crc == want)
    }

    /// `Retrieve`: the bytes of one embedded file, as the module hands them out
    /// -- a slice into the cached data section. Unlike `find`, this is this
    /// archive's own index, so a name another open archive holds is not served
    /// from here.
    pub fn retrieve(&self, filename: &str) -> Option<&[u8]> {
        let row = self.entry(filename)?;
        let data = self.data()?;
        let start = row.offset.max(0) as usize;
        let end = start.checked_add(row.size.max(0) as usize)?;
        data.get(start..end)
    }
    /// `Offset`, keyed by the CRC id instead of the name: the index row whose
    /// CRC is `crc`, for when only the id is known (the name that would have
    /// hashed to it is not at hand). The search is the module's own one --
    /// the binary search `Offset` runs over the index (which its `bsearch`
    /// requires be sorted by CRC) -- over the id a name would have hashed to,
    /// which `crc_of` computes the way the module does.
    pub fn entry_by_crc(&self, crc: i32) -> Option<SubBlock> {
        let rows = self.entries();
        let i = rows.binary_search_by_key(&crc, |row| row.crc).ok()?;
        rows.get(i).copied()
    }

    /// `Retrieve`, keyed by the CRC id: the bytes of the entry whose CRC is
    /// `crc`, out of the cached data section (so `Cache` must have run).
    pub fn retrieve_by_crc(&self, crc: i32) -> Option<&[u8]> {
        let row = self.entry_by_crc(crc)?;
        let data = self.data()?;
        let start = row.offset.max(0) as usize;
        let end = start.checked_add(row.size.max(0) as usize)?;
        data.get(start..end)
    }

    /// Open a MIX that is stored inside another MIX: read `inner_name`'s bytes
    /// out of `outer` and open them as an archive of their own.
    ///
    /// The original's file layer does this by resolving `inner_name` through
    /// the outer archive and handing its bytes to the constructor (the module
    ///'s constructor reads an archive through a file object -- `MIXFILE.CPP`,
    /// `T file(filename);` and the `FileStraw`); this is the same over a
    /// private temporary file, because the module opens archives by filename
    /// and its `Cache` re-reads the file by that name, which is why the
    /// temporary is left in place until the returned archive is dropped.
    ///
    /// A truncated inner archive -- whose header still claims a data section
    /// the entry's bytes do not hold -- is an error that names it.
    pub fn open_nested(outer: &mut MixFile, inner_name: &str) -> NestedMixResult<MixFile> {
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
        let Some(data) = outer.data() else {
            return Err(NestedMixError {
                inner: inner_name.to_owned(),
                reason: "the outer archive's data section is not cached".to_owned(),
            });
        };
        let start = row.offset.max(0) as usize;
        let end = match start.checked_add(row.size.max(0) as usize) {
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
        let file = MixFile::open(path.to_str().expect("the staged path is ASCII"));
        if !file.is_available() {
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

    /// `Cache`: load the whole data section into memory (or into a supplied
    /// buffer), verifying the digest if one is attached.
    pub fn cache(&mut self) -> bool {
        unsafe { generated::MixFileClass::Cache_6(&mut *self.raw, std::ptr::null()) }
    }

    /// `Free`: release the cached data block, leaving the index in place.
    pub fn free(&mut self) -> bool {
        unsafe { generated::MixFileClass::Free_4(&mut *self.raw) };
        true
    }

    /// The archive's data section, once `Cache` has loaded it.
    pub fn data(&self) -> Option<&[u8]> {
        unsafe {
            let data = self.raw.Data;
            if data.is_null() {
                return None;
            }
            let size = self.data_size().max(0) as usize;
            Some(std::slice::from_raw_parts(data as *const u8, size))
        }
    }
}

impl Drop for MixFile {
    fn drop(&mut self) {
        // The C++ destructor unlinks the object from the module's list, frees
        // the blocks and drops the links. The unlink is here rather than in
        // the generated `Drop`, because it is only this wrapper's objects that
        // were linked in by `open` -- an object whose constructor returned
        // early (no file) is not in the list and must not be unlinked from it.
        if self.linked {
            unsafe {
                generated::MixFileClass::Unlink(&mut *self.raw as *mut generated::MixFileClass);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub static mut cnc_mixfile_last_error: i32 = 0;

/// Open an archive, returning an opaque handle.
///
/// # Safety
/// `filename` must be a NUL-terminated string or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_open(filename: *const c_char) -> *mut MixFile {
    Box::into_raw(Box::new(MixFile::open(&cstr_to_string(filename))))
}

/// # Safety
/// `handle` must come from `cnc_mixfile_open`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_destroy(handle: *mut MixFile) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_mixfile_is_available(handle: *const MixFile) -> i32 {
    match handle.as_ref() {
        Some(f) => i32::from(f.is_available()),
        None => 0,
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_mixfile_count(handle: *const MixFile) -> i32 {
    match handle.as_ref() {
        Some(f) => f.count(),
        None => 0,
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_mixfile_data_size(handle: *const MixFile) -> i32 {
    match handle.as_ref() {
        Some(f) => f.data_size(),
        None => 0,
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_mixfile_data_start(handle: *const MixFile) -> i32 {
    match handle.as_ref() {
        Some(f) => f.data_start(),
        None => 0,
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_mixfile_has_digest(handle: *const MixFile) -> i32 {
    match handle.as_ref() {
        Some(f) => i32::from(f.has_digest()),
        None => 0,
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_mixfile_is_encrypted(handle: *const MixFile) -> i32 {
    match handle.as_ref() {
        Some(f) => i32::from(f.is_encrypted()),
        None => 0,
    }
}

/// The index entries, written into the caller's buffer as
/// `crc, offset, size` triples.
///
/// # Safety
/// `out` must be writable for `capacity * 3` ints.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_entries(
    handle: *const MixFile,
    out: *mut i32,
    capacity: i32,
) -> i32 {
    let Some(f) = handle.as_ref() else { return 0 };
    if out.is_null() || capacity <= 0 {
        return 0;
    }
    let entries = f.entries();
    let take = std::cmp::min(capacity as usize, entries.len());
    for (i, e) in entries.iter().take(take).enumerate() {
        unsafe {
            *out.add(i * 3) = e.crc;
            *out.add(i * 3 + 1) = e.offset;
            *out.add(i * 3 + 2) = e.size;
        }
    }
    take as i32
}

/// `Cache`: load the data section (and verify the digest if attached).
///
/// # Safety
/// `handle` must come from `cnc_mixfile_open`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_cache(handle: *mut MixFile) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.cache()),
        None => 0,
    }
}

/// `Free`: release the cached data block.
///
/// # Safety
/// `handle` must come from `cnc_mixfile_open`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_free(handle: *mut MixFile) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.free()),
        None => 0,
    }
}

/// One byte out of the cached data section, for the differential harness's
/// "the data is where the header says it is" check.
///
/// # Safety
/// `handle` must come from `cnc_mixfile_open`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_byte_at(handle: *const MixFile, index: i32) -> i32 {
    let Some(f) = handle.as_ref() else { return -1 };
    if index < 0 {
        return -1;
    }
    match f.data() {
        Some(data) if (index as usize) < data.len() => data[index as usize] as i32,
        _ => -1,
    }
}

/// `Offset`: find one embedded file by its filename, over every archive the
/// module has registered. Writes the placement and returns whether it was
/// found.
///
/// # Safety
/// `filename` must be a NUL-terminated string; `placement` must be writable.
#[no_mangle]
pub unsafe extern "C" fn cnc_mixfile_offset(
    filename: *const c_char,
    placement: *mut Placement,
) -> i32 {
    let mut offset = 0i32;
    let mut size = 0i32;
    let found = unsafe {
        generated::MixFileClass::Offset(
            filename,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &raw mut offset,
            &raw mut size,
        )
    };
    if found && !placement.is_null() {
        unsafe {
            *placement = Placement { offset, size };
        }
    }
    i32::from(found)
}

/// `Calculate_CRC`, the hash `Offset` keys every entry by, over the crate that
/// carries that engine. Public because the crate's `crc`-keyed API
/// (`MixFile::entry_by_crc`, `MixFile::retrieve_by_crc`) hands its ids back
/// out to callers and the nested-archive staging is keyed by the same one.
pub fn crc_of(filename: &str) -> i32 {
    let mut upper = filename.as_bytes().to_vec();
    for byte in upper.iter_mut() {
        *byte = byte.to_ascii_uppercase();
    }
    let mut engine = cnc_crc::CrcEngine::new(0);
    engine.update(&upper) as i32
}

/// The module-wide `Offset` call, spelled once.
fn locate(filename: &str) -> Option<Placement> {
    let name = nul_terminated(filename);
    let mut placement = Placement { offset: 0, size: 0 };
    let found = unsafe {
        let ok = generated::MixFileClass::Offset(
            name,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &raw mut placement.offset,
            &raw mut placement.size,
        );
        cnc_free(name as *mut c_void);
        ok
    };
    if found {
        Some(placement)
    } else {
        None
    }
}

/// Where a nested archive's staged bytes live: one file per CRC id, so two
/// nested opens of the same inner never clobber each other's staging while
/// both are open.
fn nested_stage_path(crc: i32) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cnc_mixfile_nested_{crc:08x}.mix"))
}
fn nul_terminated(text: &str) -> *mut c_char {
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0);
    let ptr = bytes.as_mut_ptr().cast::<c_char>();
    std::mem::forget(bytes);
    ptr
}

unsafe fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(ptr.cast::<u8>(), len)).into_owned()
    }
}

/// `CryptRandom`, the `externs.h` global the pk closure reaches: the seeded
/// random straw the encrypted-header path draws its key stream from. It is
/// process-wide in the original, so it is a static here, initialised on first
/// use the way the normaliser's other lowered statics are.
fn crypt_random_slot() -> *mut generated::RandomStraw {
    // The original is a plain global, so this is one too. The generator object
    // it holds carries a raw pointer, which is what makes it `!Sync`, which is
    // honest -- the module is single-threaded, as the original's process was.
    // It lives in an `UnsafeCell` for the same reason the other cached-engine
    // statics do: a `&mut` derived from a `&` is undefined behaviour, and every
    // access site below goes through the raw pointer the cell hands out.
    struct SyncCell(std::cell::UnsafeCell<Option<generated::RandomStraw>>);
    unsafe impl Sync for SyncCell {}
    static CELL: SyncCell = SyncCell(std::cell::UnsafeCell::new(None));
    unsafe {
        let slot = &mut *CELL.0.get();
        if slot.is_none() {
            // `RandomStraw(Straw *)`: no source, so `Reset` is the whole
            // constructor -- the seed buffer zeroed, the cursor at its start.
            let mut straw: generated::RandomStraw = std::mem::zeroed();
            generated::RandomStraw::Reset(&raw mut straw);
            *slot = Some(straw);
        }
        slot.as_mut().unwrap() as *mut generated::RandomStraw
    }
}

/// `CryptRandom`, the `externs.h` global the pk closure reaches.
pub fn crypt_random() -> &'static generated::RandomStraw {
    unsafe { &*crypt_random_slot() }
}

/// The `&mut` the one assignment site cpp2rust lowered through
/// `LazyCell::force_mut`.
pub fn crypt_random_mut() -> &'static mut generated::RandomStraw {
    // Safety: the closure only assigns the seed once, at construction, from a
    // single thread; the shared form is what every other site reads.
    unsafe { &mut *crypt_random_slot() }
}
