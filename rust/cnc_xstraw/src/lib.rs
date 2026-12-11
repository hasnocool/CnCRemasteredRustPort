//! `BufferStraw`/`FileStraw` and `BufferPipe`/`FilePipe` from
//! `REDALERT/XSTRAW.CPP` and `REDALERT/XPIPE.CPP`.
//!
//! Four classes that adapt the stream layer to a concrete source: a straw and a
//! pipe over an in-memory `Buffer`, and a straw and a pipe over a `FileClass`.
//!
//! The `Buffer` halves were already inside every straw/pipe closure in this
//! repository; the `File` halves were dropped, because `wwfile.h`'s `FileClass`
//! is a pure abstract base with no bodies anywhere in the closure -- the
//! original E0038 blocker. `cnc_ramfile` reopens them, and the measurement is
//! the same one `bfiostub.h` recorded: **a base member whose body is in the
//! translation unit is emitted, and one that is not leaves its call sites
//! dangling.** Measured on this unit:
//!
//! | Shape of `FileClass` | Result |
//! |---|---|
//! | shipped, pure virtuals, no bodies | the module's four classes lower; the base's 15 members do not, and every `FileClass::Is_Open(...)` call points at nothing |
//! | routed at `xstub.h`, non-virtual inline | all 51 lower |
//!
//! So the closure is complete with no operating system in it: `xstub.h` spells
//! `FileClass` over stdio, member for member from `RawFileClass`'s six file
//! members. Both halves of the differential harness compile the same extraction,
//! so what is compared is the four classes' own logic, with the file layer
//! shared.
//!
//! Two shipped surprises the tests pin rather than assume:
//!
//! * `FileStraw::Get` opens the file, reads, and closes it again -- and it only
//!   closes what it opened (`HasOpened`), so a straw whose file the caller
//!   opened themselves leaves that handle alone;
//! * `FilePipe::Put` on a closed file opens it for writing and *never* closes
//!   it: only `End` and the destructor release a handle `Put` opened. The
//!   written bytes are flushed, which is what the shipped DOS write did.
//!
//! Win32 `long` is pinned to 32 bits, so the byte counts are 32-bit as the
//! original's are.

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

/// The pointer a zero-length buffer is handed.
///
/// An empty Rust slice's `as_ptr` is `NonNull::dangling`, which is not
/// dereferenceable -- and the shipped `Get` reads `slen` bytes from an
/// *empty* buffer, because `len` is only clamped when `Get_Size()` is non-zero.
/// So a one-byte static stands in: the read stays inside it rather than in
/// another mapping, which is as close to the C++ zero-length array as Rust gets
/// without `unsafe` that is worse than the bug it papers over.
static EMPTY_BUFFER: [u8; 1] = [0];

/// The pointer and length a buffer of the caller's bytes translates to.
fn buffer_view(bytes: &[u8]) -> (*const u8, usize) {
    if bytes.is_empty() {
        (EMPTY_BUFFER.as_ptr(), 0)
    } else {
        (bytes.as_ptr(), bytes.len())
    }
}

/// A `Buffer`, the in-memory block the `Buffer` variants of both the straw and
/// the pipe are instantiated over.
///
/// The wrapper owns the bytes and the C++ object owns the view over them: it
/// records the pointer, the length and whether it allocated -- and it allocates
/// nothing here, because the bytes are the wrapper's. `Reset` on drop is a
/// no-op then, exactly as the shipped code is for a borrowed buffer.
pub struct Buffer {
    raw: generated::Buffer,
    _backing: Vec<u8>,
}

impl Buffer {
    /// `Buffer(void const *buffer, int length)`: a buffer over the wrapper's own
    /// bytes, which the object does not own.
    pub fn over(bytes: &[u8]) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        let backing = bytes.to_vec();
        unsafe {
            generated::Buffer::construct_3(
                &mut raw,
                backing.as_ptr() as *const c_void,
                backing.len() as i64,
            )
        };
        Self {
            raw,
            _backing: backing,
        }
    }

    /// `Is_Valid`.
    pub fn is_valid(&self) -> bool {
        unsafe { generated::Buffer::Is_Valid(&self.raw as *const _ as *mut _) }
    }

    /// The bytes, for a test to read back.
    pub fn as_bytes(&self) -> &[u8] {
        &self._backing
    }

    /// The bytes, mutably.
    pub fn as_bytes_mut(&mut self) -> &mut [u8] {
        &mut self._backing
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // `~Buffer`: release what it allocated. It allocated none of these
        // bytes, so the destructor only clears the fields.
        unsafe { generated::Buffer::Reset(&mut self.raw) };
    }
}

/// A straw over a buffer the wrapper owns.
///
/// The C++ object keeps a `Buffer` that may or may not own its memory; this
/// wrapper always owns what it hands over, and the object's `Reset` releases
/// what it allocated -- the same shape `cnc_buff` spells.
pub struct BufferStraw {
    raw: generated::BufferStraw,
    _backing: Option<Vec<u8>>,
}

impl BufferStraw {
    /// `BufferStraw(void const *buffer, int length)`: a straw over the caller's
    /// bytes, which the object does not own.
    pub fn over(bytes: &[u8]) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        // The buffer must outlive the `Get` calls this object serves, so the
        // wrapper holds a copy rather than borrowing.
        let backing = bytes.to_vec();
        unsafe {
            generated::BufferStraw::construct_2(
                &mut raw,
                backing.as_ptr() as *mut c_void,
                backing.len() as i32,
            )
        };
        Self {
            raw,
            _backing: Some(backing),
        }
    }

    /// `BufferStraw(Buffer const &buffer)`: a straw over an owning buffer, which
    /// the caller keeps alive.
    pub fn from_buffer(buffer: &Buffer) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::BufferStraw::construct_1(&mut raw, &buffer.raw as *const _) };
        Self {
            raw,
            _backing: None,
        }
    }

    /// `Is_Valid`: a straw is valid when its buffer is.
    pub fn is_valid(&self) -> bool {
        unsafe { generated::BufferStraw::Is_Valid(&self.raw as *const _ as *mut _) }
    }

    /// `Get`: copy out of the buffer, up to what is left in it.
    pub fn get(&mut self, dest: &mut [u8]) -> i32 {
        if dest.is_empty() {
            return 0;
        }
        unsafe {
            generated::BufferStraw::Get(
                &mut self.raw,
                dest.as_mut_ptr() as *mut c_void,
                dest.len() as i32,
            )
        }
    }
}

impl Drop for BufferStraw {
    fn drop(&mut self) {
        // `Buffer`'s destructor releases what it allocated, and it allocated
        // nothing when the wrapper handed it the pointer -- so this only clears
        // the fields, which is the shipped behaviour for a borrowed buffer.
        unsafe { generated::Buffer::Reset(&mut self.raw.BufferPtr) };
    }
}

/// A pipe over a buffer the wrapper owns.
pub struct BufferPipe {
    raw: generated::BufferPipe,
    _backing: Option<Vec<u8>>,
}

impl BufferPipe {
    /// `BufferPipe(void *buffer, int length)`: a pipe over the caller's buffer,
    /// which must outlive the pipe -- the shipped contract, and the one the C
    /// ABI takes so the C++ side and this one write into the same memory.
    pub fn over(bytes: &mut [u8]) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        let (ptr, len) = buffer_view(bytes);
        unsafe { generated::BufferPipe::construct_2(&mut raw, ptr as *mut c_void, len as i32) };
        Self {
            raw,
            _backing: None,
        }
    }

    /// A pipe over a buffer this wrapper owns, so the object can allocate or
    /// free as the original does. The bytes are reachable through `written`.
    pub fn owning(len: usize) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        let mut backing = vec![0u8; len.max(1)];
        unsafe {
            generated::BufferPipe::construct_2(
                &mut raw,
                backing.as_mut_ptr() as *mut c_void,
                len as i32,
            )
        };
        Self {
            raw,
            _backing: Some(backing),
        }
    }

    /// `BufferPipe(Buffer const &buffer)`.
    pub fn from_buffer(buffer: &Buffer) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::BufferPipe::construct_1(&mut raw, &buffer.raw as *const _) };
        Self {
            raw,
            _backing: None,
        }
    }

    /// `Is_Valid`.
    pub fn is_valid(&self) -> bool {
        unsafe { generated::BufferPipe::Is_Valid(&self.raw as *const _ as *mut _) }
    }

    /// `Put`: copy into the buffer, up to how much room is left in it.
    pub fn put(&mut self, src: &[u8]) -> i32 {
        if src.is_empty() {
            return 0;
        }
        unsafe {
            generated::BufferPipe::Put(
                &mut self.raw,
                src.as_ptr() as *const c_void,
                src.len() as i32,
            )
        }
    }

    /// The bytes the object has written into the buffer it owns, up to the
    /// object's own position.
    pub fn written(&self) -> &[u8] {
        let Some(backing) = self._backing.as_deref() else {
            return &[];
        };
        let take = std::cmp::min(self.raw.Index.max(0) as usize, backing.len());
        &backing[..take]
    }
}

impl Drop for BufferPipe {
    fn drop(&mut self) {
        unsafe { generated::Buffer::Reset(&mut self.raw.BufferPtr) };
    }
}

/// A straw over a file.
pub struct FileStraw {
    raw: generated::FileStraw,
}

impl FileStraw {
    /// `FileStraw(FileClass *file)`.
    pub fn new(file: &mut FileObject) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::FileStraw::construct_2(&mut raw, &mut file.raw as *mut generated::FileClass)
        };
        Self { raw }
    }

    /// `Get`: copy out of the file. The first `Get` opens the file, reads and
    /// closes it again -- and only closes what it opened.
    pub fn get(&mut self, dest: &mut [u8]) -> i32 {
        if dest.is_empty() {
            return 0;
        }
        unsafe {
            generated::FileStraw::Get(
                &mut self.raw,
                dest.as_mut_ptr() as *mut c_void,
                dest.len() as i32,
            )
        }
    }
}

impl Drop for FileStraw {
    fn drop(&mut self) {
        // `~FileStraw`: close what this object opened, and forget the file. The
        // normaliser strips the module's own destructor with the rest of the
        // `libcc2rs` runtime traits, so it is re-emitted here, spelled from the
        // C++ body.
        unsafe {
            if !self.raw.File.is_null() && self.raw.HasOpened {
                generated::FileClass::Close(self.raw.File);
                self.raw.HasOpened = false;
                self.raw.File = std::ptr::null_mut();
            }
        }
    }
}

/// A pipe into a file.
pub struct FilePipe {
    raw: generated::FilePipe,
}

impl FilePipe {
    /// `FilePipe(FileClass *file)`.
    pub fn new(file: &mut FileObject) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::FilePipe::construct_2(&mut raw, &mut file.raw as *mut generated::FileClass)
        };
        Self { raw }
    }

    /// `Put`: copy into the file. When the file is not open, the first `Put`
    /// opens it for writing -- and leaves it open: only `End` and the destructor
    /// release a handle `Put` opened.
    pub fn put(&mut self, src: &[u8]) -> i32 {
        if src.is_empty() {
            return 0;
        }
        unsafe {
            generated::FilePipe::Put(
                &mut self.raw,
                src.as_ptr() as *const c_void,
                src.len() as i32,
            )
        }
    }

    /// `End`: the pipe's own end, then close what this object opened.
    pub fn end(&mut self) -> i32 {
        unsafe { generated::FilePipe::End(&mut self.raw) }
    }
}

impl Drop for FilePipe {
    fn drop(&mut self) {
        // `~FilePipe`: clear the flag, close what this object opened, forget the
        // file -- in that order, which is the shipped order. Re-emitted here for
        // the same reason as `FileStraw`'s.
        unsafe {
            if !self.raw.File.is_null() && self.raw.HasOpened {
                self.raw.HasOpened = false;
                generated::FileClass::Close(self.raw.File);
                self.raw.File = std::ptr::null_mut();
            }
        }
    }
}

/// The file object the `File` variants are instantiated over: a complete
/// `FileClass` implementation with no operating system in it, spelled in
/// `xstub.h` the way `RAMFileClass` spells it.
pub struct FileObject {
    pub(crate) raw: generated::FileClass,
}

impl FileObject {
    /// A file object with no name yet.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        // The normaliser strips the module's own default constructor; the
        // filename form spelled with a null name is what `FileClass(void)`
        // builds -- `Set_Name(NULL)`, a file object with no name.
        unsafe { generated::FileClass::construct_1(&mut raw, std::ptr::null()) };
        Self { raw }
    }

    /// `FileClass(char const *)`.
    pub fn with_name(filename: &str) -> Self {
        let owned = std::ffi::CString::new(filename.split('\0').next().unwrap_or(""))
            .expect("a filename with no NUL");
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::FileClass::construct_1(&mut raw, owned.as_ptr()) };
        Self { raw }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe { generated::FileClass::Is_Open(&self.raw as *const _ as *mut _) != 0 }
    }

    /// `Is_Available`.
    pub fn is_available(&self) -> bool {
        unsafe { generated::FileClass::Is_Available(&self.raw as *const _ as *mut _, 0) != 0 }
    }

    /// `Open(int)`.
    pub fn open(&mut self, rights: i32) -> bool {
        unsafe { generated::FileClass::Open_9(&mut self.raw, rights) != 0 }
    }

    /// `Read`.
    pub fn read(&mut self, dest: &mut [u8]) -> i32 {
        if dest.is_empty() {
            return 0;
        }
        unsafe {
            generated::FileClass::Read(
                &mut self.raw,
                dest.as_mut_ptr() as *mut c_void,
                dest.len() as i32,
            )
        }
    }

    /// `Seek`.
    pub fn seek(&mut self, pos: i32, dir: i32) -> i32 {
        unsafe { generated::FileClass::Seek(&mut self.raw, pos, dir) }
    }

    /// `Size`.
    pub fn size(&self) -> i32 {
        unsafe { generated::FileClass::Size(&self.raw as *const _ as *mut _) }
    }

    /// `Close`.
    pub fn close(&mut self) {
        unsafe { generated::FileClass::Close(&mut self.raw) }
    }

    /// `Write`.
    pub fn write(&mut self, src: &[u8]) -> i32 {
        if src.is_empty() {
            return 0;
        }
        unsafe {
            generated::FileClass::Write(
                &mut self.raw,
                src.as_ptr() as *const c_void,
                src.len() as i32,
            )
        }
    }

    /// `Bias`: the offset the reader's own view starts from.
    pub fn bias(&mut self, bias: i32) {
        unsafe { generated::FileClass::Bias(&mut self.raw, bias) };
    }
}

impl Default for FileObject {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for FileObject {
    fn drop(&mut self) {
        // `~FileClass`: `Close()`, then release the name it allocated.
        unsafe {
            generated::FileClass::Close(&mut self.raw);
            if self.raw.Allocated && !self.raw.Filename.is_null() {
                let name = self.raw.Filename as *mut c_char;
                cnc_support::libcshim::cnc_free(name as *mut c_void);
                self.raw.Filename = std::ptr::null();
            }
        }
    }
}
// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `BufferStraw(void const *, int)`.
///
/// # Safety
/// `buffer` must be readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_buffer_straw(
    buffer: *const c_void,
    len: i32,
) -> *mut BufferStraw {
    let bytes = unsafe { std::slice::from_raw_parts(buffer as *const u8, len.max(0) as usize) };
    Box::into_raw(Box::new(BufferStraw::over(bytes)))
}

/// # Safety
/// `handle` must come from `cnc_xstraw_buffer_straw`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_buffer_straw_destroy(handle: *mut BufferStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `BufferStraw::Is_Valid`.
///
/// # Safety
/// `handle` must be a live straw, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_buffer_straw_is_valid(handle: *const BufferStraw) -> i32 {
    handle.as_ref().map_or(0, |s| i32::from(s.is_valid()))
}

/// `BufferStraw::Get`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_buffer_straw_get(
    handle: *mut BufferStraw,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(s) => {
            let bytes =
                unsafe { std::slice::from_raw_parts_mut(out as *mut u8, len.max(0) as usize) };
            s.get(bytes)
        }
        None => 0,
    }
}

/// `BufferPipe(void *, int)`.
///
/// # Safety
/// `buffer` must be writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_buffer_pipe(buffer: *mut c_void, len: i32) -> *mut BufferPipe {
    let bytes = unsafe { std::slice::from_raw_parts_mut(buffer as *mut u8, len.max(0) as usize) };
    Box::into_raw(Box::new(BufferPipe::over(bytes)))
}

/// # Safety
/// `handle` must come from `cnc_xstraw_buffer_pipe`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_buffer_pipe_destroy(handle: *mut BufferPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `BufferPipe::Is_Valid`.
///
/// # Safety
/// `handle` must be a live pipe, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_buffer_pipe_is_valid(handle: *const BufferPipe) -> i32 {
    handle.as_ref().map_or(0, |p| i32::from(p.is_valid()))
}

/// `BufferPipe::Put`.
///
/// # Safety
/// `handle` must be live and `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_buffer_pipe_put(
    handle: *mut BufferPipe,
    src: *const c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(p) => {
            let bytes =
                unsafe { std::slice::from_raw_parts(src as *const u8, len.max(0) as usize) };
            p.put(bytes)
        }
        None => 0,
    }
}

/// `FileStraw(FileClass *)`.
///
/// # Safety
/// `file` must be a live file object, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_straw(file: *mut FileObject) -> *mut FileStraw {
    match file.as_mut() {
        Some(f) => Box::into_raw(Box::new(FileStraw::new(f))),
        None => std::ptr::null_mut(),
    }
}

/// # Safety
/// `handle` must come from `cnc_xstraw_file_straw`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_straw_destroy(handle: *mut FileStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `FileStraw::Get`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_straw_get(
    handle: *mut FileStraw,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(s) => {
            let bytes =
                unsafe { std::slice::from_raw_parts_mut(out as *mut u8, len.max(0) as usize) };
            s.get(bytes)
        }
        None => 0,
    }
}

/// `FilePipe(FileClass *)`.
///
/// # Safety
/// `file` must be a live file object, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_pipe(file: *mut FileObject) -> *mut FilePipe {
    match file.as_mut() {
        Some(f) => Box::into_raw(Box::new(FilePipe::new(f))),
        None => std::ptr::null_mut(),
    }
}

/// # Safety
/// `handle` must come from `cnc_xstraw_file_pipe`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_pipe_destroy(handle: *mut FilePipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `FilePipe::Put`.
///
/// # Safety
/// `handle` must be live and `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_pipe_put(
    handle: *mut FilePipe,
    src: *const c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(p) => {
            let bytes =
                unsafe { std::slice::from_raw_parts(src as *const u8, len.max(0) as usize) };
            p.put(bytes)
        }
        None => 0,
    }
}

/// `FilePipe::End`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_pipe_end(handle: *mut FilePipe) -> i32 {
    match handle.as_mut() {
        Some(p) => p.end(),
        None => 0,
    }
}

/// `FileClass(char const *)`.
///
/// # Safety
/// `filename` must be a NUL-terminated string, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object(filename: *const c_char) -> *mut FileObject {
    let name = if filename.is_null() {
        ""
    } else {
        let mut len = 0usize;
        while *filename.add(len) != 0 {
            len += 1;
        }
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(filename.cast::<u8>(), len))
    };
    Box::into_raw(Box::new(FileObject::with_name(name)))
}

/// # Safety
/// `handle` must come from `cnc_xstraw_file_object`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_destroy(handle: *mut FileObject) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `FileClass::Is_Available`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_is_available(handle: *const FileObject) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_available()))
}

/// `FileClass::Is_Open`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_is_open(handle: *const FileObject) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_open()))
}

/// `FileClass::Open(int)`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_open(handle: *mut FileObject, rights: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.open(rights)),
        None => 0,
    }
}

/// `FileClass::Read`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_read(
    handle: *mut FileObject,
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

/// `FileClass::Write`.
///
/// # Safety
/// `handle` must be live and `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_write(
    handle: *mut FileObject,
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

/// `FileClass::Seek`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_seek(
    handle: *mut FileObject,
    pos: i32,
    dir: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => f.seek(pos, dir),
        None => 0,
    }
}

/// `FileClass::Size`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_size(handle: *const FileObject) -> i32 {
    handle.as_ref().map_or(0, |f| f.size())
}

/// `FileClass::Close`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_xstraw_file_object_close(handle: *mut FileObject) {
    if let Some(f) = handle.as_mut() {
        f.close();
    }
}
