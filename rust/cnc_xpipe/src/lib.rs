//! `BufferPipe`/`FilePipe` -- `REDALERT/XPIPE.CPP` / `XPIPE.H`, translated.
//!
//! The standalone `xpipe` crate: the same closure `cnc_xstraw` uses
//! (`pipe.cpp`, `buff.cpp`, `xstub.h`), minus the straw halves.
//!
//! Shipped shape pinned here and in `cpp/harness/xpipe_diff.cpp`:
//!
//! * `BufferPipe::Put` (`XPIPE.CPP:67-88`): when the buffer is valid,
//!   the source non-null and `slen > 0`, copy `min(slen, size - Index)`
//!   bytes (the clamp applies only when `Get_Size() != 0`) at
//!   `Index`, advance `Index`, and return the count; otherwise 0.
//! * `FilePipe::Put` (`XPIPE.CPP:152-163`): when the file is valid,
//!   the source non-null and `slen > 0`, open the file for writing on
//!   first use (`HasOpened = true; File->Open(WRITE)`) and return
//!   `File->Write(source, slen)`; otherwise 0. The handle `Put` opened
//!   stays open.
//! * `FilePipe::End` (`XPIPE.CPP:124-132`): `Pipe::End()` (the chain
//!   flush), then close what `Put` opened.
//! * `~FilePipe` (`XPIPE.CPP:95-102`): clear `HasOpened`, close what
//!   this object opened, forget the file -- in that order. The
//!   normaliser drops the destructor, so [`file_pipe_destroy`]
//!   re-emits it from the shipped body, as `cnc_xstraw` does.
//!
//! **The closure** is the stream layer (`Pipe`, `Buffer`) and the file
//! layer (`xstub.h`'s POSIX `FileClass`, spelled non-virtual so
//! cpp2rust emits the base's members -- see `tools/prepare_xpipe.py`).
//! Both harness halves compile the same extraction, so what is
//! compared is the two pipe classes' own logic, with the file layer
//! shared.
//!
//! `tools/patch_xpipe_output.py` publishes the fields and methods,
//! spells the buffer's `delete[]` with its allocation length,
//! re-emits `Pipe::End`, and routes the `libc` spellings onto the shim.
//!
//! **Win32 width adaptations.** The shipped `long` is 32-bit; on this
//! host it is 64-bit, so every `long`-origin width is pinned to `i32`:
//! `Buffer::Size`, its constructors and `Get_Size` (`BUFF.H:60-63,73,86`)
//! -- `tools/prepare_xpipe.py` pins the extracted `buff.*` to
//! `int32_t`, and `tools/patch_xpipe_output.py` maps
//! `::libc::c_long`/`c_ulong` to `i32`/`u32` (including `xstub.h`'s
//! `32000L` clamp). `BufferPipe::Index`, the pipe `Put` lengths and
//! `FileClass`'s `cnc_long` members (`xstub.h` spells `cnc_long` as
//! `int32_t`) were already `i32`. Kept 64-bit: only the host stdio
//! boundary inside `FileClass::Seek`/`Size` -- `cnc_fseek`/`cnc_ftell`
//! take/return the host `long` (`i64`), truncated to `i32` at the
//! Win32 return. Values above 2^31 are out of range, as shipped.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{Buffer, BufferPipe, FileClass, FilePipe, Pipe};

use std::ffi::{c_char, c_void};

/// `READ` (`xstub.h`, the DOS headers' spelling).
pub const READ: i32 = 1;
/// `WRITE` (`xstub.h`).
pub const WRITE: i32 = 2;

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- Buffer (the closure's in-memory block) --------------------------------

/// `Buffer(void *buffer, long size)` over caller storage.
pub fn buffer_create(ptr: *mut c_void, size: i32) -> *mut Buffer {
    init();
    let mut boxed: Box<Buffer> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe { Buffer::construct_3(&mut *boxed, ptr, size) };
    Box::into_raw(boxed)
}

/// `Buffer(long size)`: allocates `size` bytes.
pub fn buffer_create_alloc(size: i32) -> *mut Buffer {
    init();
    let mut boxed: Box<Buffer> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe { Buffer::construct_1(&mut *boxed, size) };
    Box::into_raw(boxed)
}

/// Destroy a `Buffer`: `~Buffer` releases what it allocated (`Reset`).
pub fn buffer_destroy(buffer: *mut Buffer) {
    if buffer.is_null() {
        return;
    }
    unsafe {
        Buffer::Reset(buffer);
        drop(Box::from_raw(buffer));
    }
}

/// `Buffer::Is_Valid`.
pub fn buffer_is_valid(buffer: *const Buffer) -> bool {
    unsafe { Buffer::Is_Valid(buffer) }
}

/// `Buffer::Get_Size`.
pub fn buffer_get_size(buffer: *const Buffer) -> i32 {
    unsafe { Buffer::Get_Size(buffer) }
}

/// `Buffer::Get_Buffer`.
pub fn buffer_get_buffer(buffer: *const Buffer) -> *mut c_void {
    unsafe { Buffer::Get_Buffer(buffer) }
}

// --- BufferPipe --------------------------------------------------------------

/// `BufferPipe(void *buffer, int length)`.
pub fn buffer_pipe_create(ptr: *mut c_void, length: i32) -> *mut BufferPipe {
    init();
    let mut boxed: Box<BufferPipe> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe { BufferPipe::construct_2(&mut *boxed, ptr, length) };
    Box::into_raw(boxed)
}

/// `BufferPipe(Buffer const &buffer)`: copies the `Buffer` view.
pub fn buffer_pipe_create_buffer(buffer: *const Buffer) -> *mut BufferPipe {
    init();
    let mut boxed: Box<BufferPipe> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe { BufferPipe::construct_1(&mut *boxed, buffer) };
    Box::into_raw(boxed)
}

/// Destroy a `BufferPipe`: the shipped implicit destructor destroys the
/// `Buffer` member (`Reset` releases what it allocated -- nothing for a
/// borrowed buffer, as `cnc_xstraw` spells it).
pub fn buffer_pipe_destroy(pipe: *mut BufferPipe) {
    if pipe.is_null() {
        return;
    }
    unsafe {
        Buffer::Reset(&mut (*pipe).BufferPtr);
        drop(Box::from_raw(pipe));
    }
}

/// `BufferPipe::Is_Valid` (private in shipped, reached via `Put`).
pub fn buffer_pipe_is_valid(pipe: *mut BufferPipe) -> bool {
    unsafe { BufferPipe::Is_Valid(pipe) }
}

/// `BufferPipe::Put` (`XPIPE.CPP:67-88`).
pub fn buffer_pipe_put(pipe: *mut BufferPipe, source: *const c_void, slen: i32) -> i32 {
    if pipe.is_null() {
        return 0;
    }
    unsafe { BufferPipe::Put(&mut *pipe, source, slen) }
}

/// `BufferPipe::Index` (private in shipped; published for the harness).
pub fn buffer_pipe_index(pipe: *const BufferPipe) -> i32 {
    if pipe.is_null() {
        return 0;
    }
    unsafe { (*pipe).Index }
}

// --- FileClass (the closure's file layer) ------------------------------------

/// `FileClass(char const *filename)`. A null name spells the default
/// constructor's state (`cnc_xstraw`'s `FileObject::new` shape).
pub fn file_create(name: *const c_char) -> *mut FileClass {
    init();
    let mut boxed: Box<FileClass> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe { FileClass::construct_1(&mut *boxed, name) };
    Box::into_raw(boxed)
}

/// Destroy a `FileClass`: `~FileClass` closes, then releases the
/// allocated name (`xstub.h`).
pub fn file_destroy(file: *mut FileClass) {
    if file.is_null() {
        return;
    }
    unsafe {
        FileClass::Close(file);
        if (*file).Allocated && !(*file).Filename.is_null() {
            libcshim::cnc_free((*file).Filename as *mut c_void);
            (*file).Filename = std::ptr::null();
        }
        drop(Box::from_raw(file));
    }
}

/// `FileClass::Is_Open`.
pub fn file_is_open(file: *const FileClass) -> i32 {
    unsafe { FileClass::Is_Open(file) }
}

/// `FileClass::Close`.
pub fn file_close(file: *mut FileClass) {
    unsafe { FileClass::Close(file) }
}

// --- FilePipe ------------------------------------------------------------------

/// `FilePipe(FileClass *file)`.
pub fn file_pipe_create(file: *mut FileClass) -> *mut FilePipe {
    init();
    let mut boxed: Box<FilePipe> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe { FilePipe::construct_2(&mut *boxed, file) };
    Box::into_raw(boxed)
}

/// Destroy a `FilePipe`: `~FilePipe` (`XPIPE.CPP:95-102`) -- clear the
/// flag, close what this object opened, forget the file, in that order.
pub fn file_pipe_destroy(pipe: *mut FilePipe) {
    if pipe.is_null() {
        return;
    }
    unsafe {
        if FilePipe::Valid_File(pipe) && (*pipe).HasOpened {
            (*pipe).HasOpened = false;
            FileClass::Close((*pipe).File);
            (*pipe).File = std::ptr::null_mut();
        }
        drop(Box::from_raw(pipe));
    }
}

/// `FilePipe::Valid_File`.
pub fn file_pipe_valid_file(pipe: *mut FilePipe) -> bool {
    unsafe { FilePipe::Valid_File(pipe) }
}

/// `FilePipe::HasOpened` (private in shipped; published for the harness).
pub fn file_pipe_has_opened(pipe: *const FilePipe) -> bool {
    if pipe.is_null() {
        return false;
    }
    unsafe { (*pipe).HasOpened }
}

/// `FilePipe::Put` (`XPIPE.CPP:152-163`).
pub fn file_pipe_put(pipe: *mut FilePipe, source: *const c_void, slen: i32) -> i32 {
    if pipe.is_null() {
        return 0;
    }
    unsafe { FilePipe::Put(&mut *pipe, source, slen) }
}

/// `FilePipe::End` (`XPIPE.CPP:124-132`).
pub fn file_pipe_end(pipe: *mut FilePipe) -> i32 {
    if pipe.is_null() {
        return 0;
    }
    unsafe { FilePipe::End(&mut *pipe) }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_create(ptr: *mut c_void, size: i32) -> *mut Buffer {
    buffer_create(ptr, size)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_create_alloc(size: i32) -> *mut Buffer {
    buffer_create_alloc(size)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_destroy(buffer: *mut Buffer) {
    buffer_destroy(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_is_valid(buffer: *const Buffer) -> i32 {
    buffer_is_valid(buffer) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_get_size(buffer: *const Buffer) -> i32 {
    buffer_get_size(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_pipe_create(
    ptr: *mut c_void,
    length: i32,
) -> *mut BufferPipe {
    buffer_pipe_create(ptr, length)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_pipe_create_buffer(
    buffer: *const Buffer,
) -> *mut BufferPipe {
    buffer_pipe_create_buffer(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_pipe_destroy(pipe: *mut BufferPipe) {
    buffer_pipe_destroy(pipe)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_pipe_is_valid(pipe: *mut BufferPipe) -> i32 {
    buffer_pipe_is_valid(pipe) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_pipe_put(
    pipe: *mut BufferPipe,
    source: *const c_void,
    slen: i32,
) -> i32 {
    buffer_pipe_put(pipe, source, slen)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_buffer_pipe_index(pipe: *const BufferPipe) -> i32 {
    buffer_pipe_index(pipe)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_create(name: *const c_char) -> *mut FileClass {
    file_create(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_destroy(file: *mut FileClass) {
    file_destroy(file)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_is_open(file: *const FileClass) -> i32 {
    file_is_open(file)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_close(file: *mut FileClass) {
    file_close(file)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_pipe_create(file: *mut FileClass) -> *mut FilePipe {
    file_pipe_create(file)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_pipe_destroy(pipe: *mut FilePipe) {
    file_pipe_destroy(pipe)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_pipe_valid_file(pipe: *mut FilePipe) -> i32 {
    file_pipe_valid_file(pipe) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_pipe_has_opened(pipe: *const FilePipe) -> i32 {
    file_pipe_has_opened(pipe) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_pipe_put(
    pipe: *mut FilePipe,
    source: *const c_void,
    slen: i32,
) -> i32 {
    file_pipe_put(pipe, source, slen)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_xpipe_file_pipe_end(pipe: *mut FilePipe) -> i32 {
    file_pipe_end(pipe)
}
